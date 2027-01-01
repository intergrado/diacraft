//! **The words of a connector of another program stand in the box round its drawn line where that program puts them** (`docs/commands/connectors.md`): under its upper edge by the padding
//! above, over its lower edge by the padding below, or in the middle of what the two leave, as the line's text area says along its height.
//!
//! Every drawing is composed for the test, and the places are read off a picture of the page.

use diacraft_engine::Session;
use diacraft_render::View;
use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};

/// The picture's pixels to a centimetre.
const PX_PER_CM: f64 = 100.0;

/// How near a place must be, in centimetres: half a pixel at each end of the ink, and the face's own rounding.
const NEAR: f64 = 0.03;

/// The box of the two ends of each connector, in centimetres.
const BOX: (f64, f64) = (3.0, 4.0);

/// A way the text area places the words, the paddings above and below, and the middle of one line of 10 pt words under the upper edge of the box, in centimetres, as another program shows them.
const PLACES: [(&str, f64, f64, f64); 9] = [
    ("top", 0.1, 0.1, 0.296),
    ("top", 0.8, 0.1, 0.996),
    ("top", 0.1, 0.8, 0.296),
    ("middle", 0.1, 0.1, 1.999),
    ("middle", 0.8, 0.1, 2.349),
    ("middle", 0.1, 0.8, 1.649),
    ("bottom", 0.1, 0.1, 3.702),
    ("bottom", 0.8, 0.1, 3.702),
    ("bottom", 0.1, 0.8, 3.002),
];

/// The row of [`PLACES`] that says how far the middle of the ink lies from the middle of its line: words in the middle with equal paddings, which every program shows alike.
const EQUAL: usize = 3;

/// The upper left corner of the box of the connector at `at`, three to a row.
fn corner(at: usize) -> (f64, f64) {
    (1.0 + 5.0 * f64::from(u8::try_from(at % 3).unwrap()), 1.0 + 6.0 * f64::from(u8::try_from(at / 3).unwrap()))
}

/// A connector of the kind `kind` in each of [`PLACES`], with words and no line to be seen. A curve is given its path, which stays in the box.
fn drawing(kind: &str) -> Drawing {
    let mut styles = String::from(
        r##"<style:style style:name="words" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-size="10pt" fo:color="#000000"/></style:style>"##,
    );
    let mut connectors = String::new();
    for (at, (align, top, bottom, _)) in PLACES.iter().enumerate() {
        styles.push_str(&format!(
            r##"<style:style style:name="t{at}" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" draw:textarea-vertical-align="{align}" draw:textarea-horizontal-align="center" fo:padding-top="{top}cm" fo:padding-bottom="{bottom}cm" fo:padding-left="0.1cm" fo:padding-right="0.1cm"/></style:style>"##
        ));
        let (x, y) = corner(at);
        let (x2, y2) = (x + BOX.0, y + BOX.1);
        let path = if kind == "curve" {
            format!(r#" svg:d="M{} {}c0 2000 3000 2000 3000 4000" svg:viewBox="0 0 1 1""#, x * 1000.0, y * 1000.0)
        } else {
            String::new()
        };
        connectors.push_str(&format!(
            r#"<draw:connector draw:style-name="t{at}" draw:name="k{at}" draw:type="{kind}" svg:x1="{x}cm" svg:y1="{y}cm" svg:x2="{x2}cm" svg:y2="{y2}cm"{path}><text:p text:style-name="words">Hm</text:p></draw:connector>"#
        ));
    }
    let base = Drawing::new();
    Drawing { auto: format!("{}{styles}", base.auto), ..base }.page(&connectors)
}

/// The middle of the ink in the region round the connector at `at`, under and to the right of the upper left corner of its box, in centimetres.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place on the page is a few thousand pixels, and none is below zero")]
fn words_at(s: &Session, at: usize) -> (f64, f64) {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let picture = crate::support::untimed::renderer().render(doc, page, &View::fit_page(doc, page, PX_PER_CM * 2.54).unwrap());
    let (x, y) = corner(at);
    let px = |cm: f64| (cm * PX_PER_CM).round() as usize;
    let dark = |col: usize, row: usize| {
        let pixel = (row * picture.width as usize + col) * 4;
        picture.rgba_premul.get(pixel..pixel + 3).is_some_and(|rgb| rgb.iter().map(|v| u32::from(*v)).sum::<u32>() < 600)
    };
    let (cols, rows) = (px(x - 0.9)..px(x + BOX.0 + 0.9), px(y - 0.9)..px(y + BOX.1 + 0.9));
    let inked: Vec<(usize, usize)> = rows.flat_map(|row| cols.clone().map(move |col| (col, row))).filter(|&(col, row)| dark(col, row)).collect();
    assert!(!inked.is_empty(), "no ink round connector {at}");
    let middle = |of: fn(&(usize, usize)) -> usize| {
        let (least, most) = (inked.iter().map(of).min().unwrap(), inked.iter().map(of).max().unwrap());
        f64::from(u32::try_from(least + most + 1).unwrap()) / 2.0 / PX_PER_CM
    };
    (middle(|p| p.0) - x, middle(|p| p.1) - y)
}

/// The words of the nine connectors stand where [`PLACES`] says, measured from the row that every program shows alike.
#[track_caller]
fn assert_in_places(s: &Session, what: &str) {
    let found: Vec<(f64, f64)> = (0..PLACES.len()).map(|at| words_at(s, at)).collect();
    let off = found[EQUAL].1 - PLACES[EQUAL].3;
    let wrong: Vec<String> = PLACES
        .iter()
        .zip(&found)
        .enumerate()
        .filter(|(_, ((.., want), (x, y)))| (y - off - want).abs() > NEAR || (x - BOX.0 / 2.0).abs() > NEAR * 2.0)
        .map(|(at, ((align, top, bottom, want), (x, y)))| format!("{at} {align} {top}/{bottom}: ({x:.3}, {:.3}), want (1.500, {want:.3})", y - off))
        .collect();
    assert!(wrong.is_empty(), "{what}: {wrong:#?}");
}

#[test]
fn words_stand_by_their_paddings_and_vertical_place_in_the_box_of_a_connector_of_every_kind() {
    for kind in ["line", "standard", "lines", "curve"] {
        let dir = Dir::new();
        let s = open_drawing(&dir, &drawing(kind));
        assert_in_places(&s, kind);
    }
}

#[test]
fn words_read_from_a_file_and_written_to_a_new_one_keep_their_places() {
    for kind in ["line", "standard"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(kind));
        let path = dir.path("b.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_in_places(&back, &format!("{kind}, written and read"));
    }
}

/// The padding `side` that the style of the connector `name` states in `content`, in centimetres.
fn padding(content: &str, name: &str, side: &str) -> f64 {
    let element =
        content.split("<draw:connector ").find(|part| part.contains(&format!("draw:name=\"{name}\""))).unwrap_or_else(|| panic!("no {name}"));
    let after =
        |text: &str, key: &str| text.split_once(&format!("{key}=\"")).and_then(|(_, rest)| rest.split_once('"')).map(|(value, _)| value.to_owned());
    let style = after(element, "draw:style-name").unwrap_or_else(|| panic!("{name} has no style"));
    let held =
        content.split("<style:style ").find(|part| part.contains(&format!("style:name=\"{style}\""))).unwrap_or_else(|| panic!("no style {style}"));
    let value = after(held, side).unwrap_or_else(|| panic!("{style} has no {side}"));
    let (number, in_cm) = [("cm", 1.0), ("mm", 0.1), ("in", 2.54), ("pt", 2.54 / 72.0)]
        .into_iter()
        .find_map(|(unit, in_cm)| value.strip_suffix(unit).map(|number| (number, in_cm)))
        .unwrap_or_else(|| panic!("no unit in {value}"));
    number.parse::<f64>().unwrap() * in_cm
}

#[test]
fn words_stay_where_a_person_moved_them_and_follow_their_box_when_an_end_moves() {
    for kind in ["line", "standard"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(kind));
        let ids: Vec<u32> = (0..PLACES.len()).map(|at| crate::support::odg_build::id_of(s.document().unwrap(), 0, &format!("k{at}"))).collect();
        run(&mut s, "shape.move", json!({ "ids": ids, "dx": 0.5 / 2.54, "dy": 0.0 }));
        let off = |s: &Session, at: usize| {
            let (x, y) = words_at(s, at);
            (x - 0.5, y)
        };
        for (at, &(.., want)) in PLACES.iter().enumerate() {
            let (x, y) = off(&s, at);
            let equal = off(&s, EQUAL).1 - PLACES[EQUAL].3;
            assert!((y - equal - want).abs() <= NEAR && (x - 1.5).abs() <= NEAR * 2.0, "{kind} {at} after a move: ({x}, {})", y - equal);
        }
        // Words half a centimetre right, and a quarter down at the top and in the middle, a quarter up at the bottom: the padding of the side takes it.
        for (at, down, side) in [(0, 0.25, Some("fo:padding-top")), (EQUAL, 0.25, None), (6, -0.25, Some("fo:padding-bottom"))] {
            let was = words_at(&s, at);
            run(&mut s, "text.block_move", json!({ "id": ids[at], "dx": 0.5 / 2.54, "dy": -down / 2.54 }));
            let put = (was.0 + 0.5, was.1 + down);
            let now = words_at(&s, at);
            assert!((now.0 - put.0).hypot(now.1 - put.1) <= NEAR, "{kind} {at} moved: {now:?}, want {put:?}");
            let path = dir.path("m.odg");
            run(&mut s, "file.save_as", json!({ "path": path }));
            if let Some(side) = side {
                let held = padding(&content_of(&dir.read("m.odg")), &format!("k{at}"), side);
                assert!((held - 0.35).abs() < 0.01, "{kind} {at}: {side} {held}");
            }
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": path }));
            let again = words_at(&back, at);
            assert!((again.0 - put.0).hypot(again.1 - put.1) <= NEAR, "{kind} {at} moved, written and read: {again:?}, want {put:?}");
        }
    }
}

/// The words of a connector of each kind, which the file has in the middle: put at the top or the bottom they stand by the box in that step, and so they do in the drawing that is saved.
#[test]
fn words_that_a_person_puts_at_the_top_or_the_bottom_stand_by_the_box_at_once() {
    for kind in ["line", "standard", "lines", "curve"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(kind));
        let id = crate::support::odg_build::id_of(s.document().unwrap(), 0, &format!("k{EQUAL}"));
        let off = words_at(&s, EQUAL).1 - PLACES[EQUAL].3;
        for (side, row) in [("top", 0), ("bottom", 6), ("middle", EQUAL), ("top", 0)] {
            run(&mut s, "text.format", json!({ "ids": [id], "valign": side }));
            let (x, y) = words_at(&s, EQUAL);
            assert!((y - off - PLACES[row].3).abs() <= NEAR && (x - BOX.0 / 2.0).abs() <= NEAR * 2.0, "{kind} {side}: ({x}, {})", y - off);
        }
        let path = dir.path("top.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let again = words_at(&back, EQUAL);
        assert!((again.1 - off - PLACES[0].3).abs() <= NEAR, "{kind}, written and read: {}", again.1 - off);
    }
}
