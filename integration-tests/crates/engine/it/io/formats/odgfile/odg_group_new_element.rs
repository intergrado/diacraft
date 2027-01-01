//! A group of another program's `.odg` is cut and pasted, copied to a page of its own or given words in the window, and the drawing is saved into the file more than once: no save is refused, the file
//! opened again holds the group as the window showed it, and a save with nothing changed is no edit.

use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, open_drawing};

/// Two rectangles in `unit`, of which a centimetre is `per_cm`.
fn members(unit: &str, per_cm: f64) -> String {
    let member = |x: f64| {
        let [x, y, side] = [x, 5.0, 2.0].map(|cm| format!("{}{unit}", cm * per_cm));
        format!(r#"<draw:rect draw:style-name="gr1" svg:x="{x}" svg:y="{y}" svg:width="{side}" svg:height="{side}"/>"#)
    };
    format!("{}{}", member(1.0), member(4.0))
}

/// A drawing whose page of centimetres holds a group with the attributes `attrs` and members in millimetres.
fn with_a_group(attrs: &str) -> Drawing {
    Drawing::new().page(&format!(r#"<draw:g{attrs}><draw:glue-point draw:id="4" svg:x="1cm" svg:y="1cm"/>{}</draw:g>"#, members("mm", 10.0)))
}

/// The group that page `page` starts with: its color, the unit its width is shown in where the group has a name (a file keeps no unit for one without), its words, and how many connection points it has.
fn group(s: &Session, page: usize) -> (u32, [String; 3], usize) {
    let doc = s.document().expect("a document");
    let group = doc.pages.get(page).and_then(|p| p.shapes.iter().find(|shape| !shape.children.is_empty())).expect("the group");
    let color = group.sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map_or_else(String::new, |value| value.text().to_uppercase());
    let unit =
        group.sheet.cell("Width").filter(|_| group.name.is_some()).and_then(|cell| cell.unit.as_ref()).map_or_else(String::new, ToString::to_string);
    let words = group.text.iter().flat_map(|text| text.parts.iter());
    let words: String =
        words.filter_map(|part| if let diacraft_doc::TextPart::Chars(chars) = part { Some(chars.to_string()) } else { None }).collect();
    let points = group.sheet.section(&diacraft_doc::SectionKey::new("Connection", None)).map_or(0, |section| section.rows.len());
    (group.id, [color, unit, words.trim().to_owned()], points)
}

/// Saves the drawing, which is an edit, and once more, which is none, and opens the file: the groups of its first `pages` pages are the window's.
fn saved_once(dir: &Dir, s: &mut Session, pages: usize) {
    let saved = save(s);
    assert_eq!(saved["edited"], true, "{saved}");
    let again = save(s);
    assert_eq!(again["edited"], false, "a save with nothing changed is no edit: {again}");
    let back = open_bytes_in(dir, "b.odg", &dir.read("a.odg"));
    for page in 0..pages {
        let ((_, seen, points), (_, was, of_window)) = (group(&back, page), group(s, page));
        assert_eq!((seen, points), (was, of_window), "the group of page {page}, opened again");
    }
}

/// The group that is cut and pasted, or copied and its first one deleted, is written as a new element: its fill and the glue point of its own, which its markup gave it, go with it.
#[test]
fn a_group_that_is_cut_and_pasted_keeps_its_fill_and_its_glue_point_in_the_file() {
    for copied in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &with_a_group(r#" draw:name="Box" draw:style-name="gr1""#));
        let (id, seen, points) = group(&s, 0);
        assert!(!seen[0].is_empty() && points == 5, "the fill of its style, and its glue point: {seen:?} {points}");
        if copied {
            run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
            run(&mut s, "shape.delete", json!({ "ids": [id] }));
        } else {
            run(&mut s, "edit.cut", json!({ "ids": [id] }));
            run(&mut s, "edit.paste", json!({ "x": 3.0, "y": 5.0 }));
        }
        assert_eq!(group(&s, 0).1, seen, "the window shows the group as it was");
        saved_once(&dir, &mut s, 1);
    }
}

/// A group with no name, as other programs write them, is given words, in bold too: the save is made, and so is every save after it.
#[test]
fn a_group_with_no_name_is_given_words_and_every_save_is_made() {
    for attrs in ["", r#" draw:style-name="gr1""#] {
        for bold in [false, true] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &with_a_group(attrs));
            let id = group(&s, 0).0;
            run(&mut s, "shape.set_text", json!({ "id": id, "text": "A pump" }));
            if bold {
                run(&mut s, "text.format", json!({ "ids": [id], "bold": true }));
            }
            saved_once(&dir, &mut s, 1);
            run(&mut s, "shape.draw", json!({ "page": 0, "tool": "rectangle", "points": [[1, 1], [2, 2]] }));
            saved_once(&dir, &mut s, 1);
        }
    }
}

/// A group is given a fill, the drawing is saved, and the page with the group is duplicated: one save writes the copy, and none after it writes the file again.
#[test]
fn a_page_with_a_group_in_another_unit_is_duplicated_and_saved_once() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &with_a_group(r#" draw:name="Box""#));
    let id = group(&s, 0).0;
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "FillForegnd", "formula": "RGB(9,27,63)" }));
    saved_once(&dir, &mut s, 1);
    run(&mut s, "page.duplicate", json!({}));
    saved_once(&dir, &mut s, 2);
}

/// Words that the file gave a group with no name are deleted: the save is made, and so is every save after it.
#[test]
fn a_group_with_no_name_loses_its_words_again_and_every_save_is_made() {
    for attrs in ["", r#" draw:style-name="gr1""#] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &with_a_group(attrs));
        let id = group(&s, 0).0;
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "A pump" }));
        saved_once(&dir, &mut s, 1);
        run(&mut s, "file.open", json!({ "path": dir.path("a.odg") }));
        let id = group(&s, 0).0;
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
        for corner in [1, 3] {
            saved_once(&dir, &mut s, 1);
            run(&mut s, "shape.draw", json!({ "page": 0, "tool": "rectangle", "points": [[corner, 1], [corner + 1, 2]] }));
        }
        saved_once(&dir, &mut s, 1);
    }
}
