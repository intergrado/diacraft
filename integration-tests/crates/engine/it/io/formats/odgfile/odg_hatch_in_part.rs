//! **A fill that a style says in part is that of the nearest style that says each of its properties**: the kind, the name of the hatch, the switch of its
//! ground and the fill colour. What the file holds of the fill, what a save writes and what a copy carries go by that: the lines of the hatch are `FillForegnd` and the
//! colour behind them is `FillBkgnd`, before a save and after it.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::clipboard::external_paste::pixels;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, P1, content_of, open_bytes_in, rect_on};

const HATCHES: &str = r##"<draw:hatch draw:name="H" draw:style="single" draw:color="#0000ff" draw:distance="0.2cm" draw:rotation="450"/><draw:hatch draw:name="H2" draw:style="double" draw:color="#ff00ff" draw:distance="0.1cm" draw:rotation="0"/>"##;

/// What the shape's own style can say of each.
const OWN: [&str; 4] = [r#"draw:fill="hatch""#, r#"draw:fill-hatch-name="H2""#, r#"draw:fill-hatch-solid="true""#, r##"draw:fill-color="#00ffff""##];

/// The common styles above: a solid hatch, one with no colour for its ground, a solid fill, no fill, and a colour alone.
const HATCHED: Says = [
    Some(r#"draw:fill="hatch""#),
    Some(r#"draw:fill-hatch-name="H""#),
    Some(r#"draw:fill-hatch-solid="true""#),
    Some(r##"draw:fill-color="#ff0000""##),
];

const UNCOLOURED: Says = [HATCHED[0], HATCHED[1], HATCHED[2], None];
const SOLID: Says = [Some(r#"draw:fill="solid""#), None, None, HATCHED[3]];
const EMPTY: Says = [Some(r#"draw:fill="none""#), None, None, None];
const COLOURED: Says = [None, None, None, HATCHED[3]];

/// The cells of a fill.
const CELLS: [&str; 6] = ["FillPattern", "FillForegnd", "FillBkgnd", "FillBkgndTrans", "FillForegndTrans", "FillGradientEnabled"];

/// The box's own frame on the page, in centimetres from its top left: place and size.
const BOX: (f64, f64, f64, f64) = (2.0, 2.0, 4.0, 3.0);

const RED: [u8; 3] = [0xff, 0x00, 0x00];
const MAGENTA: [u8; 3] = [0xff, 0x00, 0xff];
const GREEN: [u8; 3] = [0x00, 0xff, 0x00];
const BOX_2: (f64, f64, f64, f64) = (8.0, 2.0, 4.0, 3.0);

/// What a person does with the box before the drawing is saved.
#[derive(Clone, Copy, Debug)]
enum Deed {
    Nothing,
    Lines,
    Ground,
    Plain,
    Copy,
}

/// How the drawing is saved and opened again: into itself, under another name, or by way of another kind of file and then as `.odg`.
#[derive(Clone, Copy, Debug)]
enum Way {
    Save,
    As(&'static str),
    By(&'static str),
}

/// The properties of a fill a style can say: the kind, the hatch's name, the switch of its ground and the fill colour.
type Says = [Option<&'static str>; 4];

/// A drawing of one box whose own style says `own`, under the common style that says `above`.
fn drawing(above: &str, own: &str) -> Drawing {
    let common = format!(r#"<style:style style:name="above" style:family="graphic"><style:graphic-properties {above}/></style:style>"#);
    let mut drawing = Drawing::new().common(&format!("{HATCHES}{common}"));
    drawing.auto = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="above"><style:graphic-properties {own}/></style:style>{P1}"#
    );
    drawing.page(&rect_on("gr1", "Box", BOX, ""))
}

fn joined(says: Says) -> String {
    says.iter().flatten().copied().collect::<Vec<_>>().join(" ")
}

/// The own style's attributes for the properties of `mask`, as said in part, and the same written out whole: each property from the own style, else from the one above.
fn forms(above: Says, mask: u8) -> (String, String) {
    let is_said = |at: usize| mask & (1 << at) != 0;
    let own = |at: usize| is_said(at).then_some(OWN[at]);
    let part: Says = std::array::from_fn(own);
    let whole: Says = std::array::from_fn(|at| own(at).or(above[at]));
    (joined(part), joined(whole))
}

/// The fill cells of the shape `id`, as it is drawn: a colour in small letters, and black and white of the palette by their `#rrggbb`.
fn fills(s: &mut Session, id: u32) -> Vec<String> {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let value = |s: &mut Session, cell: &str| run(s, "sheet.cell", json!({ "id": id, "page": page, "cell": cell }))["value"].clone();
    let written = |value: Value| match value.to_string().to_ascii_lowercase() {
        text if text == r#""0""# => r##""#000000""##.to_owned(),
        text if text == r#""1""# => r##""#ffffff""##.to_owned(),
        text => text,
    };
    CELLS.iter().map(|cell| written(value(s, cell))).collect()
}

/// Does `deed` to the box and gives the shapes whose fill a save keeps.
fn act(s: &mut Session, deed: Deed) -> Vec<u32> {
    let cell = |s: &mut Session, name: &str, formula: &str| {
        run(s, "sheet.set_cell", json!({ "id": 1, "cell": name, "formula": formula }));
    };
    match deed {
        Deed::Nothing => vec![1],
        Deed::Lines => {
            cell(s, "FillForegnd", "RGB(0,255,0)");
            vec![1]
        }
        Deed::Ground => {
            cell(s, "FillBkgnd", "RGB(255,255,0)");
            vec![1]
        }
        Deed::Plain => {
            cell(s, "FillPattern", "1");
            cell(s, "FillForegnd", "RGB(0,170,0)");
            vec![1]
        }
        Deed::Copy => {
            let copied = run(s, "shape.duplicate", json!({ "ids": [1] }));
            let id = u32::try_from(copied["ids"][0].as_u64().unwrap()).unwrap();
            vec![1, id]
        }
    }
}

/// Saves the drawing that was opened from the file `from` in the way `way` and opens what was written.
fn saved_and_opened(dir: &Dir, s: &mut Session, from: &str, way: Way) -> Session {
    let reopen = |name: &str| {
        let mut next = Session::isolated();
        run(&mut next, "file.open", json!({ "path": dir.path(name) }));
        next
    };
    let save_as = |s: &mut Session, name: &str| {
        run(s, "file.save_as", json!({ "path": dir.path(name) }));
    };
    match way {
        Way::Save => {
            run(s, "file.save", json!({}));
            reopen(from)
        }
        Way::As(kind) => {
            let name = format!("b.{kind}");
            save_as(s, &name);
            reopen(&name)
        }
        Way::By(kind) => {
            let name = format!("b.{kind}");
            save_as(s, &name);
            let mut other = reopen(&name);
            save_as(&mut other, "c.odg");
            reopen("c.odg")
        }
    }
}

/// The fills of the shapes that `deed` keeps, before the save and after it. The drawing is opened from the `.fodg` or the `.odg` that `from` says.
fn outcome(above: &str, own: &str, from: &str, (deed, way): (Deed, Way)) -> (Vec<Vec<String>>, Vec<Vec<String>>) {
    let dir = Dir::new();
    let drawn = drawing(above, own);
    let bytes = if from == "a.fodg" { drawn.flat_bytes() } else { drawn.bytes() };
    let mut s = open_bytes_in(&dir, from, &bytes);
    let ids = act(&mut s, deed);
    let before = ids.iter().map(|&id| fills(&mut s, id)).collect();
    let mut after = saved_and_opened(&dir, &mut s, from, way);
    (before, ids.iter().map(|&id| fills(&mut after, id)).collect())
}

/// Every way to say the hatch in part over `above`, through every deed and save of a drawing opened from `from`: the fill stays, and it is that of the same style written out whole.
#[track_caller]
fn walk(above: Says, from: &str) {
    let all = [Way::Save, Way::As("odg"), Way::By("vsdx"), Way::By("diacraft")];
    let edits = &all[..2];
    let deeds = [(Deed::Nothing, &all[..]), (Deed::Lines, edits), (Deed::Ground, edits), (Deed::Plain, edits), (Deed::Copy, edits)];
    let mut wrong = Vec::new();
    for mask in 1..16u8 {
        let (part, whole) = forms(above, mask);
        for (deed, ways) in deeds {
            for &way in ways {
                let found = outcome(&joined(above), &part, from, (deed, way));
                let wanted = outcome(&joined(above), &whole, from, (deed, way));
                if found.0 != found.1 {
                    wrong.push(format!("[{part}] {deed:?} {way:?}: before {:?}, after {:?}", found.0, found.1));
                } else if found != wanted {
                    wrong.push(format!("[{part}] {deed:?} {way:?}: {:?}, written out whole {:?}", found.1, wanted.1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} of them: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
}

#[test]
fn a_hatch_said_in_part_over_a_hatch_keeps_its_fill_from_a_fodg() {
    walk(HATCHED, "a.fodg");
}

#[test]
fn a_hatch_said_in_part_over_a_hatch_keeps_its_fill_from_an_odg() {
    walk(HATCHED, "a.odg");
}

#[test]
fn a_hatch_said_in_part_over_a_hatch_with_no_colour_for_its_ground_keeps_its_fill_from_a_fodg() {
    walk(UNCOLOURED, "a.fodg");
}

#[test]
fn a_hatch_said_in_part_over_a_hatch_with_no_colour_for_its_ground_keeps_its_fill_from_an_odg() {
    walk(UNCOLOURED, "a.odg");
}

/// As LibreOffice's `standard` is: the parts of a hatch over a solid fill are that fill's, as before.
#[test]
fn a_hatch_said_in_part_over_a_solid_fill_keeps_its_fill_from_a_fodg() {
    walk(SOLID, "a.fodg");
}

#[test]
fn a_hatch_said_in_part_over_a_solid_fill_keeps_its_fill_from_an_odg() {
    walk(SOLID, "a.odg");
}

#[test]
fn a_hatch_said_in_part_over_no_fill_keeps_its_fill_from_a_fodg() {
    walk(EMPTY, "a.fodg");
}

#[test]
fn a_hatch_said_in_part_over_no_fill_keeps_its_fill_from_an_odg() {
    walk(EMPTY, "a.odg");
}

#[test]
fn a_hatch_said_in_part_over_a_colour_alone_keeps_its_fill_from_a_fodg() {
    walk(COLOURED, "a.fodg");
}

#[test]
fn a_hatch_said_in_part_over_a_colour_alone_keeps_its_fill_from_an_odg() {
    walk(COLOURED, "a.odg");
}

/// The colour that most of the inside of the frame `(x, y, width, height)` (centimetres from the page's top left) is drawn in, and whether any of it is near `lines`.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the test's frame lies inside the picture")]
fn inside(dir: &Dir, s: &mut Session, (x, y, width, height): (f64, f64, f64, f64), lines: [u8; 3]) -> ([u8; 3], bool) {
    run(s, "file.export", json!({ "path": dir.path("page.png"), "dpi": 96 }));
    let (w, _, px) = pixels(&dir.read("page.png"));
    let at = |cm: f64| (cm / 2.54 * 96.0) as usize;
    let mut counts = std::collections::HashMap::new();
    let mut seen_lines = false;
    for row in at(y + 0.3)..at(y + height - 0.3) {
        for col in at(x + 0.3)..at(x + width - 0.3) {
            let [r, g, b, _] = px[row * w as usize + col];
            *counts.entry([r, g, b]).or_insert(0_usize) += 1;
            // (The thin lines are smoothed: a pixel of one is at least half way from the ground to their colour.)
            seen_lines |= [r, g, b].iter().zip(lines).all(|(&found, wanted)| found.abs_diff(wanted) <= 128);
        }
    }
    (counts.into_iter().max_by_key(|&(colour, count)| (count, colour)).unwrap().0, seen_lines)
}

/// Two boxes over the hatch `H` on a red ground: the first names the hatch `H2` and no more, the second says that it is a hatch too.
fn two_boxes() -> Drawing {
    let mut drawing = drawing(&joined(HATCHED), r#"draw:fill-hatch-name="H2""#);
    drawing.auto.push_str(
        r#"<style:style style:name="gr2" style:family="graphic" style:parent-style-name="above"><style:graphic-properties draw:fill="hatch" draw:fill-hatch-name="H2"/></style:style>"#,
    );
    let pages = drawing.pages.replace("</draw:page>", &format!("{}</draw:page>", rect_on("gr2", "Other", BOX_2, "")));
    drawing.pages = pages;
    drawing
}

/// The attributes of the automatic style that the shape called `name` names in the `.odg` file of `bytes`.
fn style_of_box(bytes: &[u8], name: &str) -> String {
    let content = content_of(bytes);
    let shape = content.find(&format!(r#"draw:name="{name}""#)).unwrap();
    let start = content[..shape].rfind('<').unwrap();
    let style = content[start..].split_once(r#"draw:style-name=""#).unwrap().1.split_once('"').unwrap().0;
    let found = &content[content.find(&format!(r#"<style:style style:name="{style}""#)).unwrap()..];
    found[..found.find("</style:style>").unwrap()].to_owned()
}

/// The box that names a hatch and no kind over a hatch keeps its red ground and its magenta lines by every way of saving it, in the drawing and in the picture.
#[test]
fn a_named_hatch_over_a_hatch_keeps_its_ground_and_its_lines_when_saved_with_no_edit() {
    for way in [Way::As("odg"), Way::By("vsdx"), Way::By("diacraft")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", &two_boxes().flat_bytes());
        let (first, second) = (fills(&mut s, 1), fills(&mut s, 2));
        assert_eq!(first[1..3], [r##""#ff00ff""##.to_owned(), r##""#ff0000""##.to_owned()], "as it was opened");
        let mut after = saved_and_opened(&dir, &mut s, "a.fodg", way);
        assert_eq!((fills(&mut after, 1), fills(&mut after, 2)), (first, second), "{way:?}");
        assert_eq!(inside(&dir, &mut after, BOX, MAGENTA), (RED, true), "{way:?}");
        let written = if matches!(way, Way::As(_)) { "b.odg" } else { "c.odg" };
        let style = style_of_box(&dir.read(written), "Box");
        assert!(!style.contains(r##"draw:fill-color="#ff00ff""##), "{way:?}: the lines are no colour of the ground: {style}");
    }
}

/// A new colour of its lines leaves its ground red, by `Save` and by `Save As`.
#[test]
fn a_new_colour_of_the_lines_leaves_the_ground_of_a_named_hatch_red() {
    for way in [Way::Save, Way::As("odg")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", &two_boxes().flat_bytes());
        act(&mut s, Deed::Lines);
        let mut after = saved_and_opened(&dir, &mut s, "a.fodg", way);
        let found = fills(&mut after, 1);
        assert_eq!(found[1..3], [r##""#00ff00""##.to_owned(), r##""#ff0000""##.to_owned()], "{way:?}");
        assert_eq!(inside(&dir, &mut after, BOX, GREEN), (RED, true), "{way:?}");
    }
}

/// A copy of the box that says that it is a hatch and names it, and takes the ground and its colour from above, has them.
#[test]
fn a_copy_of_a_hatch_said_in_part_has_the_ground_from_above() {
    for way in [Way::Save, Way::As("odg")] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", &two_boxes().flat_bytes());
        let original = fills(&mut s, 2);
        // A whole number of pixels away, so that the thin lines meet the pixels as they do in the original.
        let copied = run(&mut s, "shape.duplicate", json!({ "ids": [2], "dx": 0.25, "dy": -0.25 }));
        let id = u32::try_from(copied["ids"][0].as_u64().unwrap()).unwrap();
        let mut after = saved_and_opened(&dir, &mut s, "a.fodg", way);
        assert_eq!(fills(&mut after, id), original, "{way:?}");
        let document = after.document().unwrap();
        let placed = diacraft_engine::draw::shape_frame(document, document.pages.get(0).unwrap().id, id).unwrap();
        let pin = (placed.pin_x * 2.54, 29.7 - placed.pin_y * 2.54);
        let frame = (pin.0 - BOX_2.2 / 2.0, pin.1 - BOX_2.3 / 2.0, BOX_2.2, BOX_2.3);
        assert_eq!(inside(&dir, &mut after, frame, MAGENTA), (RED, true), "{way:?}: the copy");
    }
}

/// A style that says that the fill is a hatch and turns its ground on, over a style whose hatch has a clear one, draws the ground; an opacity of 25 percent makes it that clear.
#[test]
fn a_style_that_turns_the_ground_on_takes_the_clearness_of_the_ground_above_back() {
    let above = r##"draw:fill="hatch" draw:fill-hatch-name="H" draw:fill-color="#ff0000" draw:fill-hatch-solid="false""##;
    let owns = [
        r#"draw:fill="hatch" draw:fill-hatch-name="H" draw:fill-hatch-solid="true""#,
        r#"draw:fill="hatch" draw:fill-hatch-solid="true""#,
        r#"draw:fill-hatch-name="H" draw:fill-hatch-solid="true""#,
        r#"draw:fill-hatch-solid="true""#,
    ];
    for own in owns {
        for (opacity, share) in [("", 0.0), (r#" draw:opacity="25%""#, 0.75)] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.fodg", &drawing(above, &format!("{own}{opacity}")).flat_bytes());
            let clear = |s: &mut Session| {
                let page = s.document().unwrap().pages.get(0).unwrap().id;
                run(s, "sheet.cell", json!({ "id": 1, "page": page, "cell": "FillBkgndTrans" }))["value"].as_f64().unwrap()
            };
            assert!((clear(&mut s) - share).abs() < 1e-9, "{own}{opacity}: {}", clear(&mut s));
            if opacity.is_empty() {
                assert_eq!(inside(&dir, &mut s, BOX, [0, 0, 0xff]).0, RED, "{own}");
            }
            let first = fills(&mut s, 1);
            for way in [Way::As("odg"), Way::By("vsdx")] {
                let mut after = saved_and_opened(&dir, &mut s, "a.fodg", way);
                assert_eq!(fills(&mut after, 1), first, "{own}{opacity} {way:?}");
            }
        }
    }
}

/// A file saved with no edit into itself keeps its bytes, as a package and as one document.
#[test]
fn a_hatch_said_in_part_keeps_its_bytes_when_saved_with_no_edit() {
    for above in [HATCHED, UNCOLOURED, SOLID, COLOURED] {
        for mask in 1..16u8 {
            let (part, _) = forms(above, mask);
            let drawn = drawing(&joined(above), &part);
            for (name, bytes) in [("a.fodg", drawn.flat_bytes()), ("a.odg", drawn.bytes())] {
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, name, &bytes);
                let answer = run(&mut s, "file.save", json!({}));
                assert_eq!(answer["edited"], Value::Bool(false), "{name} [{part}]: {answer}");
                assert_eq!(dir.read(name), bytes, "{name} [{part}]");
            }
        }
    }
}
