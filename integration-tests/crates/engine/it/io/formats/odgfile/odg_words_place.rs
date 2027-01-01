//! **The words of a connector stand in the same place here and in an `.odg`** (`docs/commands/connectors.md` "The label"). LibreOffice puts them in the middle of
//! the smallest upright box round the line it draws, a curve with its bulge, and moves them by the paddings of the line's text area. A drawing read from a file of
//! another program keeps that rule, and a drawing made here is saved with the paddings that put the words where this window shows them.

use diacraft_container::xml::El;
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of};
use crate::io::check::save_check_misses::{all, parse};
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};
use crate::{blank_session, run};

const CM: f64 = 1.0 / 2.54;
/// How near two places must be, in inches: a path is held to hundredths of a millimetre.
const NEAR: f64 = 0.002;

/// Our connectors, each with its words, its two ends (from the left and the top of the page) and whether its style is curved. The words of the first three and of the
/// last stand elsewhere than the middle of the line's box; a straight line's stand there. `delta` is upright and no longer than the page's block and space between shapes together, so it is
/// straight: a longer one steps out to the side.
const OURS: [(&str, Place, Place, bool); 5] = [
    ("alpha", (1.2, 1.4), (3.3, 3.4), false),
    ("bravo", (4.8, 1.4), (6.9, 2.0), false),
    ("charlie", (1.2, 5.4), (2.04, 7.8), false),
    ("delta", (4.8, 5.4), (4.8, 5.9), false),
    ("echo", (6.0, 3.6), (8.1, 5.6), true),
];

const STYLES: &str = concat!(
    r##"<style:style style:name="line" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-color="#000000"/></style:style>"##,
    r##"<style:style style:name="above" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-color="#000000" fo:padding-bottom="1cm"/></style:style>"##,
    r##"<style:style style:name="rightward" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-color="#000000" draw:textarea-horizontal-align="right"/></style:style>"##,
);

/// The connectors of a drawing of another program: words, style, ends in centimetres and path in hundredths of a millimetre. `one` turns twice near its begin; the others
/// run outside the box of their two ends, `three` as a curve.
const THEIRS: [(&str, &str, [f64; 4], &str); 6] = [
    ("one", "line", [2.0, 2.0, 8.0, 5.0], "M 2000 2000 h 500 v 3000 h 5500"),
    ("two", "line", [2.0, 7.0, 6.0, 7.0], "M 2000 7000 v 2000 h 4000 v -2000"),
    ("three", "line", [11.0, 2.0, 15.0, 2.0], "M 11000 2000 c 0 2000 4000 2000 4000 0"),
    ("four", "above", [11.0, 7.0, 17.0, 9.0], "M 11000 7000 h 7000 v 2000 h -1000"),
    ("five", "rightward", [2.0, 12.0, 8.0, 14.0], "M 2000 12000 h -1000 v 2000 h 7000"),
    ("six", "line", [11.0, 12.0, 17.0, 12.0], "M 11000 12000 h 500 v 1500 h 4000 v -1500 h 1500"),
];

/// The `ID`s of the connectors of [`theirs`] by their words, `one` to `seven`.
const IDS: [(u32, &str); 7] = [(1, "one"), (2, "two"), (3, "three"), (4, "four"), (5, "five"), (6, "six"), (10, "seven")];

/// A place on the page in inches, from its left and its top.
type Place = (f64, f64);

#[track_caller]
fn assert_near(got: Place, want: Place, what: &str) {
    assert!((got.0 - want.0).hypot(got.1 - want.1) < NEAR, "{what}: {got:?}, want {want:?}");
}

/// The height of the first page, in inches.
fn page_height(s: &Session) -> f64 {
    doc(s).pages.get(0).unwrap().sheet.cell("PageHeight").unwrap().value.as_ref().unwrap().number().unwrap()
}

/// The middle of the words of connector `id` as this window shows them.
fn here(s: &mut Session, id: u32) -> Place {
    let height = page_height(s);
    let block = run(s, "text.block", json!({ "id": id }));
    (block["pin"][0].as_f64().unwrap(), height - block["pin"][1].as_f64().unwrap())
}

/// The numbers of a path as the writer and these drawings write it: `M` then `h`, `v`, `l` and `c`, the last four from the pen. → every point of the line, a
/// curve at 512 places along it.
fn points(d: &str) -> Vec<(f64, f64)> {
    let spaced: String = d.chars().flat_map(|c| if c.is_ascii_alphabetic() { vec![' ', c, ' '] } else { vec![c] }).collect();
    let mut tokens = spaced.split_ascii_whitespace();
    let (mut pen, mut out, mut command) = ((0.0, 0.0), Vec::new(), ' ');
    while let Some(token) = tokens.next() {
        let mut first = token.parse::<f64>().ok();
        if first.is_none() {
            command = token.chars().next().unwrap();
        }
        let mut next = || first.take().unwrap_or_else(|| tokens.next().unwrap().parse().unwrap());
        match command {
            'M' => pen = (next(), next()),
            'h' => pen.0 += next(),
            'v' => pen.1 += next(),
            'l' => pen = (pen.0 + next(), pen.1 + next()),
            'c' => {
                let [a, b, c, d, e, f] = std::array::from_fn(|_| next());
                let (c1, c2, end) = ((pen.0 + a, pen.1 + b), (pen.0 + c, pen.1 + d), (pen.0 + e, pen.1 + f));
                for i in 1..512 {
                    let t = f64::from(i) / 512.0;
                    let u = 1.0 - t;
                    let mix = |p: f64, q: f64, r: f64, s: f64| u * u * u * p + 3.0 * u * u * t * q + 3.0 * u * t * t * r + t * t * t * s;
                    out.push((mix(pen.0, c1.0, c2.0, end.0), mix(pen.1, c1.1, c2.1, end.1)));
                }
                pen = end;
            }
            other => panic!("a path command {other} in {d}"),
        }
        out.push(pen);
    }
    out
}

/// The middle and the sides of the upright box round the path `d` (hundredths of a millimetre), in inches.
fn box_of(d: &str) -> (Place, (f64, f64)) {
    let points = points(d);
    let ends = |of: fn(&(f64, f64)) -> f64| points.iter().map(of).fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
    let ((x0, x1), (y0, y1)) = (ends(|p| p.0), ends(|p| p.1));
    let inch = 1.0 / 2540.0;
    (((x0 + x1) / 2.0 * inch, (y0 + y1) / 2.0 * inch), ((x1 - x0) * inch, (y1 - y0) * inch))
}

/// A length as the file writes one, in inches.
fn length(text: &str) -> f64 {
    let (number, per_inch) = [("cm", 2.54), ("mm", 25.4), ("in", 1.0), ("pt", 72.0)]
        .into_iter()
        .find_map(|(unit, per_inch)| Some((text.strip_suffix(unit)?, per_inch)))
        .unwrap_or_else(|| panic!("a length {text}"));
    number.parse::<f64>().unwrap() / per_inch
}

/// How far LibreOffice moves the words along a side `size` long of the box when the two paddings there differ by `difference` (measured with LibreOffice 26.8).
fn moved(difference: f64, size: f64) -> f64 {
    if size < NEAR || difference.abs() <= size { difference / 2.0 } else { difference.signum() * (size / 2.0 + (difference.abs() - size) / 4.0) }
}

/// The connector of `root` that says `words`.
fn connector<'a>(root: &'a El, words: &str) -> &'a El {
    let mut elements = Vec::new();
    all(root, &mut elements);
    elements
        .into_iter()
        .find(|e| {
            let mut inside = Vec::new();
            all(e, &mut inside);
            e.name == "draw:connector" && inside.iter().any(|i| i.text().contains(words))
        })
        .unwrap_or_else(|| panic!("no connector says {words}"))
}

/// Where LibreOffice puts the middle of the words of the connector that says `words` in the drawing `bytes`, by the rule this module's comment gives.
fn there(bytes: &[u8], words: &str) -> Place {
    let root = parse(&content_of(bytes));
    let line = connector(&root, words);
    let ((x, y), (w, h)) = box_of(line.attr("svg:d").expect("a path"));
    let mut elements = Vec::new();
    all(&root, &mut elements);
    let name = line.attr("draw:style-name").expect("a style");
    let style = elements.iter().find(|e| e.name == "style:style" && e.attr("style:name") == Some(name)).expect("the line's style");
    let padding = |side: &str| style.child("graphic-properties").and_then(|p| p.attr(&format!("fo:padding-{side}"))).map_or(0.0, length);
    (x + moved(padding("left") - padding("right"), w), y + moved(padding("top") - padding("bottom"), h))
}

/// The middle of the box round the path of the connector that says `words`.
fn middle_of_box(bytes: &[u8], words: &str) -> Place {
    let root = parse(&content_of(bytes));
    box_of(connector(&root, words).attr("svg:d").expect("a path")).0
}

/// A session with [`OURS`] on its page. → the session and the connectors' `ID`s.
fn ours() -> (Session, Vec<u32>) {
    let mut s = blank_session();
    let height = page_height(&s);
    let ids = OURS
        .iter()
        .map(|&(words, from, to, curved)| {
            let end = |(x, y): Place| json!({ "x": x, "y": height - y });
            let id = id_of(&run(&mut s, "connector.add", json!({ "from": end(from), "to": end(to) })));
            if curved {
                run(&mut s, "connector.style", json!({ "ids": [id], "style": "curved" }));
            }
            run(&mut s, "shape.set_text", json!({ "id": id, "text": words }));
            id
        })
        .collect();
    (s, ids)
}

/// The words of every connector of [`OURS`] stand in the drawing `bytes` where `s` shows them.
#[track_caller]
fn assert_ours_stand(s: &mut Session, ids: &[u32], bytes: &[u8], when: &str) {
    for (&id, &(words, ..)) in ids.iter().zip(&OURS) {
        assert_near(there(bytes, words), here(s, id), &format!("{when}: the words {words} in LibreOffice"));
    }
}

#[test]
fn the_words_of_our_lines_stand_in_a_saved_odg_where_they_do_here() {
    let (mut s, ids) = ours();
    let dir = Dir::new();
    let path = dir.path("ours.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let bytes = dir.read("ours.odg");
    for (at, &(words, ..)) in OURS.iter().enumerate() {
        let apart = (here(&mut s, ids[at]).0 - middle_of_box(&bytes, words).0).hypot(here(&mut s, ids[at]).1 - middle_of_box(&bytes, words).1);
        assert_eq!(apart > 0.05, words != "delta", "{words}: its words here are {apart} inches from the middle of its box");
    }
    assert_ours_stand(&mut s, &ids, &bytes, "saved");
}

#[test]
fn a_drawing_of_ours_opened_from_odg_and_saved_twice_keeps_its_words_and_its_bytes() {
    let (mut s, ids) = ours();
    let shown: Vec<Place> = ids.iter().map(|&id| here(&mut s, id)).collect();
    let dir = Dir::new();
    let first = dir.path("first.odg");
    run(&mut s, "file.save_as", json!({ "path": first }));
    let mut path = first;
    let mut content = content_of(&dir.read("first.odg"));
    for name in ["second.odg", "third.odg"] {
        let mut back = opened(&path);
        for (&id, &at) in ids.iter().zip(&shown) {
            assert_near(here(&mut back, id), at, &format!("{name}: the words of {id} after the open"));
        }
        path = dir.path(name);
        run(&mut back, "file.save_as", json!({ "path": path }));
        let bytes = dir.read(name);
        assert_ours_stand(&mut back, &ids, &bytes, name);
        assert_eq!(content_of(&bytes), content, "{name}: a save with no edit writes the same content");
        content = content_of(&bytes);
    }
}

/// The place half way along the path `d` (hundredths of a millimetre), in inches.
fn half_way(d: &str) -> Place {
    let line = points(d);
    let lengths: Vec<f64> = line.windows(2).map(|pair| (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1)).collect();
    let mut left = lengths.iter().sum::<f64>() / 2.0;
    let inch = 1.0 / 2540.0;
    for (pair, length) in line.windows(2).zip(lengths) {
        if left <= length && length > 0.0 {
            let t = left / length;
            return ((pair[0].0 + (pair[1].0 - pair[0].0) * t) * inch, (pair[0].1 + (pair[1].1 - pair[0].1) * t) * inch);
        }
        left -= length;
    }
    panic!("no line in {d}")
}

#[test]
fn a_moved_end_of_our_line_that_went_through_odg_keeps_its_words_half_way_along() {
    let (mut s, ids) = ours();
    let dir = Dir::new();
    let path = dir.path("moved.odg");
    run(&mut s, "file.save_as", json!({ "path": path }));
    let mut back = opened(&path);
    let height = page_height(&back);
    // Alpha keeps its corners and moves them, bravo becomes straight and level, charlie turns, delta gets corners, and echo keeps its curve.
    let moves = [(0, (3.0, 4.6)), (1, (6.9, 1.4)), (2, (3.4, 6.0)), (3, (5.9, 7.4)), (4, (9.0, 5.0))];
    for (at, (x, y)) in moves {
        run(&mut back, "connector.reconnect", json!({ "id": ids[at], "end": "end", "target": { "x": x, "y": height - y } }));
    }
    // Alpha's level leg goes up, so that its place half way along is not the middle of its box.
    run(&mut back, "connector.edit_path", json!({ "id": ids[0], "leg": 1, "to": height - 2.0 }));
    run(&mut back, "file.save", json!({}));
    let bytes = dir.read("moved.odg");
    for (&id, &(words, ..)) in ids.iter().zip(&OURS) {
        let along = half_way(connector(&parse(&content_of(&bytes)), words).attr("svg:d").expect("a path"));
        assert_near(here(&mut back, id), along, &format!("the words {words} half way along"));
    }
    let apart = (here(&mut back, ids[0]).0 - middle_of_box(&bytes, "alpha").0).hypot(here(&mut back, ids[0]).1 - middle_of_box(&bytes, "alpha").1);
    assert!(apart > 0.05, "alpha's words are {apart} inches from the middle of its box");
    assert_ours_stand(&mut back, &ids, &bytes, "moved and saved");
}

/// [`THEIRS`], a rectangle that no connector meets, and two that a seventh connector, `seven`, is glued to. Their `ID`s are 1 to 10 in that order.
fn theirs() -> Drawing {
    let mut shapes: String = THEIRS
        .iter()
        .map(|(words, style, [x1, y1, x2, y2], d)| {
            format!(
                r#"<draw:connector draw:style-name="{style}" draw:text-style-name="P1" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm" svg:d="{d}" svg:viewBox="0 0 1 1"><text:p>{words}</text:p></draw:connector>"#
            )
        })
        .collect();
    let rectangle = |id: &str, x: f64, y: f64| {
        format!(r#"<draw:rect draw:style-name="gr1" draw:id="{id}" xml:id="{id}" svg:x="{x}cm" svg:y="{y}cm" svg:width="2cm" svg:height="2cm"/>"#)
    };
    shapes.push_str(&rectangle("alone", 17.0, 24.0));
    shapes.push_str(&rectangle("near", 2.0, 18.0));
    shapes.push_str(&rectangle("far", 8.0, 21.0));
    shapes.push_str(concat!(
        r#"<draw:connector draw:style-name="line" draw:text-style-name="P1" svg:x1="4cm" svg:y1="19cm" svg:x2="8cm" svg:y2="22cm" draw:start-shape="near" "#,
        r#"draw:start-glue-point="1" draw:end-shape="far" draw:end-glue-point="3" svg:d="M 4000 19000 h 2000 v 3000 h 2000" svg:viewBox="0 0 1 1">"#,
        r#"<text:p>seven</text:p></draw:connector>"#,
    ));
    let mut drawing = Drawing::new().page(&shapes);
    drawing.auto.push_str(STYLES);
    drawing
}

/// The middle of the box of each connector of [`theirs`] as its file has it, in inches.
fn theirs_boxes(drawing: &Drawing) -> Vec<Place> {
    IDS.iter().map(|(_, words)| middle_of_box(&drawing.bytes(), words)).collect()
}

#[test]
fn the_words_of_another_programs_lines_stand_in_the_middle_of_the_box_of_each() {
    let drawing = theirs();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    for ((id, words), at) in IDS.into_iter().zip(theirs_boxes(&drawing)) {
        assert_near(here(&mut s, id), at, words);
    }
    let [x1, y1, x2, y2] = THEIRS[0].2;
    assert_near(here(&mut s, 1), ((x1 + x2) / 2.0 * CM, (y1 + y2) / 2.0 * CM), "a line that stays between its ends");
}

#[test]
fn another_programs_lines_keep_their_words_in_the_middle_of_the_box_when_an_end_or_a_shape_moves() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &theirs());
    let height = page_height(&s);
    for (id, x, y) in [(1u32, 9.0, 4.0), (2, 4.0, 4.5), (6, 7.0, 6.5)] {
        run(&mut s, "connector.reconnect", json!({ "id": id, "end": "end", "target": { "x": x, "y": height - y } }));
    }
    run(&mut s, "shape.move", json!({ "ids": [9], "dx": 1.0, "dy": -0.5 }));
    // Into the top of the far shape: the line turns once, and the place half way along it is not the middle of its box.
    run(&mut s, "connector.reconnect", json!({ "id": 10, "end": "end", "target": { "id": 9, "point": 0 } }));
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.odg");
    for (id, words) in [(1, "one"), (2, "two"), (6, "six"), (10, "seven")] {
        let at = here(&mut s, id);
        assert_near(at, middle_of_box(&bytes, words), &format!("{words} after the move"));
        assert_near(there(&bytes, words), at, &format!("{words} in LibreOffice after the save"));
    }
    let along = half_way(connector(&parse(&content_of(&bytes)), "seven").attr("svg:d").expect("a path"));
    let apart = (here(&mut s, 10).0 - along.0).hypot(here(&mut s, 10).1 - along.1);
    assert!(apart > 0.05, "seven's words are {apart} inches from the place half way along");
}

#[test]
fn another_programs_drawing_keeps_its_bytes_with_no_edit_and_its_lines_when_another_shape_is_edited() {
    let drawing = theirs();
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing);
    run(&mut s, "file.save", json!({}));
    assert_eq!(content_of(&dir.read("a.odg")), drawing.content_xml(), "a save with no edit");
    run(&mut s, "shape.move", json!({ "ids": [7], "dx": -1.0, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    let saved = content_of(&dir.read("a.odg"));
    for (_, words) in IDS {
        let element = |content: &str| {
            let end = content.find(&format!("<text:p>{words}</text:p></draw:connector>")).unwrap();
            let start = content[..end].rfind("<draw:connector ").unwrap();
            content[start..end].to_owned()
        };
        assert_eq!(element(&saved), element(&drawing.content_xml()), "{words}");
    }
}

#[test]
fn a_line_edited_here_and_saved_still_keeps_its_words_in_the_middle_of_the_box() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &theirs());
    for (id, words) in [(1u32, "uno"), (2, "due")] {
        run(&mut s, "shape.set_text", json!({ "id": id, "text": words }));
    }
    run(&mut s, "file.save", json!({}));
    let mut back = opened(&dir.path("a.odg"));
    let height = page_height(&back);
    for (id, x, y) in [(1u32, 9.0, 4.0), (2, 4.0, 4.5)] {
        run(&mut back, "connector.reconnect", json!({ "id": id, "end": "end", "target": { "x": x, "y": height - y } }));
    }
    run(&mut back, "file.save", json!({}));
    let bytes = dir.read("a.odg");
    for (id, words) in [(1, "uno"), (2, "due")] {
        let at = here(&mut back, id);
        assert_near(at, middle_of_box(&bytes, words), &format!("{words} after the move"));
        assert_near(there(&bytes, words), at, &format!("{words} in LibreOffice after the save"));
    }
}

#[test]
fn a_label_a_person_moved_on_another_programs_line_stays_where_it_was_put() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &theirs());
    let was = here(&mut s, 2);
    run(&mut s, "text.block_move", json!({ "id": 2, "dx": 0.5, "dy": 0.25 }));
    let put = (was.0 + 0.5, was.1 - 0.25);
    assert_near(here(&mut s, 2), put, "moved");
    run(&mut s, "shape.move", json!({ "ids": [7], "dx": -1.0, "dy": 0.0 }));
    assert_near(here(&mut s, 2), put, "after an edit of another shape");
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.odg");
    assert_near(there(&bytes, "two"), put, "in LibreOffice");
    let mut back = opened(&dir.path("a.odg"));
    assert_near(here(&mut back, 2), put, "after the open");
}

#[test]
fn the_words_of_another_programs_lines_stay_in_their_places_in_each_format() {
    let drawing = theirs();
    let dir = Dir::new();
    for name in ["to.diacraft", "to.vsdx"] {
        let mut s = open_drawing(&dir, &drawing);
        let shown: Vec<Place> = IDS.iter().map(|&(id, _)| here(&mut s, id)).collect();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = opened(&path);
        for ((id, words), &at) in IDS.into_iter().zip(&shown) {
            assert_near(here(&mut back, id), at, &format!("{name}: {words}"));
        }
    }
}

#[test]
fn another_programs_flat_drawing_keeps_the_words_of_its_lines_in_their_places_when_it_is_saved() {
    let drawing = theirs();
    let dir = Dir::new();
    let path = dir.path("a.fodg");
    std::fs::write(&path, drawing.flat_bytes()).unwrap();
    let mut s = opened(&path);
    let shown: Vec<Place> = IDS.iter().map(|&(id, _)| here(&mut s, id)).collect();
    run(&mut s, "shape.move", json!({ "ids": [7], "dx": -1.0, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    let mut back = opened(&path);
    for ((id, words), &at) in IDS.into_iter().zip(&shown) {
        assert_near(here(&mut back, id), at, words);
    }
}
