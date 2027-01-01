//! **The lines of an `.odg` that 0.3.0 saved have the round ends that it showed**: it named no cap in the file. They keep them when another shape is edited and the file is saved, and in a file of
//! another kind. A line of LibreOffice in the same file has flat ends, as LibreOffice draws it.
//!
//! The markup and DiaCraft's data are what the program of 0.3.0 wrote of lines drawn in a new drawing.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use super::odg_text::style_letters::{opened, picture};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, rect};

/// The dashes that the file defines: the patterns 2 and 10 of DiaCraft, for round ends, and one of LibreOffice's.
const DASHES: &str = concat!(
    r#"<draw:stroke-dash draw:name="DiaCraft_20_dash_20_2" draw:display-name="DiaCraft dash 2" draw:style="rect" draw:dots1="1" draw:dots1-length="700%" draw:distance="500%"/>"#,
    r#"<draw:stroke-dash draw:name="DiaCraft_20_dash_20_10" draw:display-name="DiaCraft dash 10" draw:style="rect" draw:dots1="1" draw:dots1-length="0%" draw:distance="300%"/>"#,
    r#"<draw:stroke-dash draw:name="Dot" draw:style="rect" draw:dots1="1" draw:dots1-length="100%" draw:distance="200%"/>"#
);

/// The lines of the file from the top, each with how its style says the stroke and whether DiaCraft drew it: three of 0.3.0's, and two of LibreOffice's.
const LINES: [(&str, &str, bool); 5] = [
    ("Solid", r#"draw:stroke="solid""#, true),
    ("Dashes", r#"draw:stroke="dash" draw:stroke-dash="DiaCraft_20_dash_20_2""#, true),
    ("Dots", r#"draw:stroke="dash" draw:stroke-dash="DiaCraft_20_dash_20_10""#, true),
    ("Plain", r#"draw:stroke="solid""#, false),
    ("Dotted", r#"draw:stroke="dash" draw:stroke-dash="Dot""#, false),
];

/// DiaCraft's data on a line of 7 cm that it drew.
const DRAWN: &str = concat!(
    r#"<Sheet><Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/><Cell N="NoLine" V="0"/><Cell N="NoQuickDrag" V="0"/><Cell N="NoShow" V="0"/><Cell N="NoSnap" V="0"/>"#,
    r#"<Row T="MoveTo" IX="1"><Cell N="X" V="0" F="Width*0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2.755905511811024" F="Width*1"/><Cell N="Y" V="0"/></Row></Section></Sheet>"#
);

/// None on what DiaCraft drew, whose ends are then the round ones of the root, and the flat one on what LibreOffice drew.
const AS_DRAWN: [Option<f64>; 6] = [None, None, None, Some(1.0), Some(1.0), None];

/// The drawing, `cap` being what the lines of DiaCraft say of their ends, and `cap_elsewhere` those of LibreOffice.
fn drawing(cap: &str, cap_elsewhere: &str) -> Drawing {
    let mut drawing = Drawing::new().common(DASHES);
    drawing.generator = "DiaCraft/0.3.0".to_owned();
    let mut shapes = String::new();
    for (at, (name, stroke, is_drawn)) in LINES.iter().enumerate() {
        let geometry = DRAWN.replace('<', "&lt;").replace('"', "&quot;");
        let data = format!(
            r#" xmlns:diacraft="urn:app.diacraft:extension" diacraft:version="1" diacraft:id="{}" diacraft:s-Geometry-0="{geometry}" diacraft:gone="s.Connection._" diacraft:glue="own""#,
            at + 1
        );
        let (data, cap) = if *is_drawn { (data.as_str(), cap) } else { ("", cap_elsewhere) };
        drawing.auto.push_str(&format!(
            r##"<style:style style:name="line{at}" style:family="graphic"><style:graphic-properties {stroke} svg:stroke-color="#000000" svg:stroke-width="0.4cm"{cap}{data}/></style:style>"##
        ));
        let y = 2 + 2 * at;
        shapes.push_str(&format!(
            r#"<draw:line draw:style-name="line{at}" draw:name="{name}" svg:x1="2cm" svg:y1="{y}cm" svg:x2="9cm" svg:y2="{y}cm"/>"#
        ));
    }
    drawing.auto.push_str(
        r##"<style:style style:name="box" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="dash" draw:stroke-dash="DiaCraft_20_dash_20_2" svg:stroke-color="#000000" svg:stroke-width="0.4cm"@CAP@/></style:style>"##,
    );
    drawing.auto = drawing.auto.replace("@CAP@", cap);
    let the_box = rect("Outline", (12.0, 2.0, 5.0, 6.0), "").replace(r#"draw:style-name="gr1""#, r#"draw:style-name="box""#);
    drawing.page(&format!("{shapes}{the_box}{}", rect("Other", (14.0, 14.0, 3.0, 2.0), "")))
}

fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The own cap of each line of the drawing, and of the dashed outline.
fn caps(s: &Session) -> Vec<Option<f64>> {
    let names = LINES.iter().map(|(name, ..)| *name).chain(["Outline"]);
    names.map(|name| shape(s.document().unwrap(), name).sheet.cells.get("LineCap").and_then(|cell| cell.value.as_ref()?.number())).collect()
}

fn move_the_other(s: &mut Session) {
    let other = id_of(s.document().unwrap(), 0, "Other");
    run(s, "shape.move_by", json!({ "ids": [other], "dx": 0.5, "dy": 0.0 }));
}

#[test]
fn the_lines_of_an_earlier_release_have_round_ends_and_those_of_another_program_flat_ones() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing("", "").bytes());
    dir.write("said.odg", &drawing(r#" svg:stroke-linecap="round""#, r#" svg:stroke-linecap="butt""#).bytes());
    let s = opened(&dir, "a.odg");
    assert_eq!(caps(&s), AS_DRAWN);
    assert!(picture(&s) == picture(&opened(&dir, "said.odg")), "the page is drawn as one whose file says each cap");
    // A cap that the file says counts.
    dir.write("flat.odg", &drawing(r#" svg:stroke-linecap="butt""#, "").bytes());
    let flat = opened(&dir, "flat.odg");
    assert_eq!(caps(&flat), [Some(1.0); 6]);
    assert!(picture(&flat) != picture(&s), "and is seen");
}

/// The save writes nothing into the lines that nobody touched, and a file of any later save shows them so again.
#[test]
fn the_ends_stay_after_a_save_of_the_file() {
    let dir = Dir::new();
    let bytes = drawing("", "").bytes();
    dir.write("a.odg", &bytes);
    let mut s = opened(&dir, "a.odg");
    run(&mut s, "file.save", json!({}));
    assert!(dir.read("a.odg") == bytes, "a save with no edit leaves the bytes");
    for turn in ["one edit", "a second one"] {
        move_the_other(&mut s);
        let shown = picture(&s);
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{turn}");
        assert!(!content_of(&dir.read("a.odg")).contains("stroke-linecap"), "{turn}: no cap is written");
        s = opened(&dir, "a.odg");
        assert_eq!(caps(&s), AS_DRAWN, "{turn}");
        assert!(picture(&s) == shown, "{turn}: the page");
    }
}

/// The pattern, the weight (in millionths of an inch) and the cap of each line and of the dashed outline, a cap of none being the round one of the root.
fn looks(s: &Session) -> Vec<[f64; 3]> {
    let doc = s.document().unwrap();
    let number = |name: &str, cell: &str| shape(doc, name).sheet.cells.get(cell).and_then(|cell| cell.value.as_ref()?.number());
    let names = LINES.iter().map(|(name, ..)| *name).chain(["Outline"]);
    names
        .map(|name| {
            [("LinePattern", 1.0), ("LineWeight", 1e6), ("LineCap", 1.0)]
                .map(|(cell, steps)| (number(name, cell).unwrap_or_default() * steps).round())
        })
        .collect()
}

/// An edited line shows in the file what it shows in the window. (The note that the file named no cap goes with an edit that names one, and the dash of the file with one that sets another pattern.)
#[test]
fn an_edited_line_keeps_its_ends() {
    for (cell, formula) in [("LineWeight", "6 pt"), ("LinePattern", "3"), ("LinePattern", "1"), ("LineCap", "1"), ("LineCap", "2")] {
        let dir = Dir::new();
        dir.write("a.odg", &drawing("", "").bytes());
        let mut s = opened(&dir, "a.odg");
        for name in ["Solid", "Dashes", "Dots", "Plain", "Dotted", "Outline"] {
            let id = id_of(s.document().unwrap(), 0, name);
            run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
        }
        let shown = (looks(&s), picture(&s));
        let said = run(&mut s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{cell} {formula}: the check after the save");
        let again = opened(&dir, "a.odg");
        assert_eq!(looks(&again), shown.0, "{cell} {formula}");
        assert!(picture(&again) == shown.1, "{cell} {formula}: the page");
    }
}

/// Saved as a file of another kind, and as an `.odg` made anew from that, the lines have the same ends.
#[test]
fn the_other_formats_get_the_ends_as_they_were() {
    for name in ["b.vsdx", "b.diacraft"] {
        let dir = Dir::new();
        dir.write("a.odg", &drawing("", "").bytes());
        let mut s = opened(&dir, "a.odg");
        let shown = picture(&s);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let mut s = opened(&dir, name);
        assert!(picture(&s) == shown, "{name}: the page");
        run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
        assert!(picture(&opened(&dir, "c.odg")) == shown, "{name}, and an .odg made of it");
    }
}
