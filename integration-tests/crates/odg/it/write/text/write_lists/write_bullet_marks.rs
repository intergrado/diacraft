//! The marks of the bullets 1 to 7 in an `.odg`: a new list says them in the symbol face of LibreOffice, both ways of reading the file back give the numbers,
//! a mark or a face of a person's own stays, and the list that another program makes of the same marks stays its character, face and size.

use std::ops::ControlFlow;
use std::sync::Arc;

use diacraft_doc::{Shape, Text, TextPart};
use diacraft_odg::{Limits, read, read_frame, read_parts};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, part, real, shape_mut};
use crate::write::text::write_runs::{chars, row_cell, set_parts, set_row, shape, the_shape};

/// The marks of `Bullet` 1 to 7 in the face OpenSymbol.
const MARKS: [&str; 7] = ["\u{25CF}", "\u{25CB}", "\u{25AA}", "\u{2751}", "\u{2756}", "\u{27A2}", "\u{2713}"];
const SYMBOL: &str = r#"<style:text-properties fo:font-family="OpenSymbol" style:font-charset="x-symbol""#;
/// DiaCraft's word that the mark of a level is a number.
const SAID: &str = r#"diacraft:bullet-number="true""#;

/// A shape of a file with seven lines, the line `n` on `Paragraph` row `n` with `Bullet` `n`.
fn seven() -> Open {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>zero</text:p>")));
    let mut parts = vec![chars("zero")];
    for n in 1..=7u32 {
        set_row(&mut o, "Paragraph", n, &[("Bullet", f64::from(n))]);
        parts.extend([chars("\n"), TextPart::Pp(n), chars("item")]);
    }
    set_parts(&mut o, parts);
    o
}

#[track_caller]
fn saved(o: &Open) -> Vec<u8> {
    let first = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save was refused: {e}"));
    let again = real(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("the second save was refused: {e}"));
    assert!(!again.edited && again.bytes == first.bytes, "the second save is no edit");
    first.bytes
}

/// Each list style of `content` by its mark, with what follows the mark in its level.
fn levels(content: &str) -> Vec<(&str, &str)> {
    content
        .split("<text:list-level-style-bullet ")
        .skip(1)
        .map(|level| {
            let level = level.split("</text:list-level-style-bullet>").next().unwrap();
            let mark = level.split("text:bullet-char=\"").nth(1).unwrap().split('"').next().unwrap();
            (mark, level)
        })
        .collect()
}

/// The `Bullet` of the row each line stands on, and whether any row holds `BulletStr` or `BulletFont`.
fn kinds(shape: &Shape) -> (Vec<f64>, bool) {
    let mut row = 0;
    let mut out = Vec::new();
    for piece in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match piece {
            TextPart::Pp(ix) => row = *ix,
            TextPart::Chars(chars) => {
                out.extend(chars.matches("item").map(|_| row_cell(shape, "Paragraph", row, "Bullet").unwrap_or(0.0)));
            }
            _ => {}
        }
    }
    let own = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Paragraph").flat_map(|s| s.rows.iter()).any(|row| {
        ["BulletStr", "BulletFont"]
            .iter()
            .any(|name| row.cells.get(*name).and_then(|c| c.value.as_ref()).is_some_and(|v| !matches!(v.text(), "" | "0")))
    });
    (out, own)
}

#[test]
fn odg_bullet_marks_the_seven_are_written_in_the_symbol_face_and_read_back_as_their_numbers_both_ways() {
    let bytes = saved(&seven());
    let content = part(&bytes, "content.xml");
    let levels = levels(&content);
    assert_eq!(levels.iter().map(|(mark, _)| *mark).collect::<Vec<_>>(), MARKS, "{content}");
    for (mark, level) in levels {
        assert!(level.contains(SYMBOL) && !level.contains("style:font-name=") && !level.contains("diacraft:"), "{mark}: {level}");
    }
    let numbers: Vec<f64> = (1..=7).map(f64::from).collect();

    let (doc, _) = read(&bytes, &Limits::default()).unwrap();
    assert_eq!(kinds(the_shape(&doc)), (numbers.clone(), false), "{content}");

    let (frame, _) = read_frame(&bytes, &Limits::default()).unwrap();
    let mut shapes: Vec<Arc<Shape>> = Vec::new();
    read_parts(&bytes, &Limits::default(), &frame, 1 << 20, &mut |found| {
        shapes.extend(found.shapes.iter().cloned());
        ControlFlow::Continue(())
    })
    .unwrap();
    assert_eq!(kinds(shapes.iter().find(|s| s.name.as_deref() == Some("x")).unwrap()), (numbers, false), "{content}");
}

/// A list style of one level with the mark `mark` and the text properties `look`.
fn list(name: &str, mark: &str, look: &str) -> String {
    format!(
        r#"<text:list-style style:name="{name}"><text:list-level-style-bullet text:level="1" text:bullet-char="{mark}"><style:list-level-properties text:space-before="0.3cm" text:min-label-width="0.9cm"/><style:text-properties {look}/></text:list-level-style-bullet></text:list-style>"#
    )
}

/// The size of the bullet of the row each line stands on.
fn sizes(shape: &Shape) -> Vec<Option<f64>> {
    let mut row = 0;
    let mut out = Vec::new();
    for piece in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match piece {
            TextPart::Pp(ix) => row = *ix,
            TextPart::Chars(chars) => out.extend(chars.matches("item").map(|_| row_cell(shape, "Paragraph", row, "BulletFontSize"))),
            _ => {}
        }
    }
    out
}

/// What the one line of a file's shape reads as, its list in the styles `style`: `Bullet`, `BulletStr`, `BulletFont` and `BulletFontSize`.
fn read_as(mark: &str, look: &str) -> (Option<f64>, String, String, Option<f64>) {
    let line = r#"<text:list text:style-name="L"><text:list-item><text:p>item</text:p></text:list-item></text:list>"#;
    let o = open(&Drawing::a4().auto(&list("L", mark, look)).page(&shape("x", "1cm", line)));
    let shape = the_shape(&o.doc);
    let text = |name: &str| {
        let rows = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Paragraph").flat_map(|s| s.rows.iter());
        let value = rows.filter_map(|row| row.cells.get(name)).find_map(|cell| cell.value.as_ref());
        value.map_or_else(String::new, |v| v.text().to_owned())
    };
    (row_cell(shape, "Paragraph", 0, "Bullet"), text("BulletStr"), text("BulletFont"), row_cell(shape, "Paragraph", 0, "BulletFontSize"))
}

/// The text properties of the level of the list that LibreOffice makes, at `size`.
fn usual(size: &str) -> String {
    format!(r#"fo:font-family="OpenSymbol" style:font-charset="x-symbol" style:use-window-font-color="true" fo:font-size="{size}""#)
}

#[test]
fn odg_bullet_marks_of_a_file_read_by_their_face() {
    let none = String::new;
    // What our list says in the symbol face at its own size, and with DiaCraft's word at a size of a person's.
    let own = r#"fo:font-family="OpenSymbol" fo:font-size="100%""#;
    assert_eq!(read_as("\u{25CF}", own), (Some(1.0), none(), none(), None));
    assert_eq!(read_as("\u{2751}", own), (Some(4.0), none(), none(), None));
    assert_eq!(read_as("\u{25AA}", own), (Some(3.0), none(), none(), None));
    let said = r#"fo:font-family="OpenSymbol" fo:font-size="45%" xmlns:diacraft="urn:app.diacraft:extension" diacraft:bullet-number="true""#;
    assert_eq!(read_as("\u{25CF}", said), (Some(1.0), none(), none(), Some(-0.45)));
    // The marks that an older DiaCraft wrote, in no face.
    assert_eq!(read_as("\u{25C6}", ""), (Some(2.0), none(), none(), Some(-0.45)));
    assert_eq!(read_as("\u{2022}", ""), (Some(1.0), none(), none(), Some(-0.45)));
    // A new mark in another face is a mark of the person's own, and keeps its face.
    assert_eq!(read_as("\u{25CB}", r#"fo:font-family="Arial""#), (Some(1.0), "\u{25CB}".to_owned(), "Arial".to_owned(), Some(-0.45)));
    assert_eq!(read_as("\u{25CF}", ""), (Some(1.0), "\u{25CF}".to_owned(), none(), Some(-0.45)));
}

#[test]
fn odg_bullet_marks_of_another_programs_list_stay_a_character_with_its_face_and_size() {
    for mark in ["\u{25CF}", "\u{25CB}", "\u{25AA}", "\u{27A2}", "\u{2713}"] {
        for (size, share) in [("45%", -0.45), ("75%", -0.75)] {
            let expected = (Some(1.0), mark.to_owned(), "OpenSymbol".to_owned(), Some(share));
            assert_eq!(read_as(mark, &usual(size)), expected, "{mark} at {size}");
        }
    }
}

#[test]
fn odg_bullet_marks_of_another_programs_list_keep_its_style_when_something_else_is_saved() {
    let line = r#"<text:list text:style-name="L"><text:list-item><text:p>item</text:p></text:list-item></text:list>"#;
    let style = list("L", "\u{25CF}", &usual("45%"));
    let shapes = format!("{}{}", shape("x", "1cm", line), shape("y", "6cm", "<text:p>other</text:p>"));
    let mut o = open(&Drawing::a4().auto(&style).page(&shapes));
    let other = o.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some("y")).unwrap().id;
    shape_mut(&mut o.doc, 0, other).text = Some(Arc::new(Text { parts: vec![chars("changed")], ..Default::default() }));
    let content = part(&saved(&o), "content.xml");
    assert!(content.contains(&style) && content.contains("changed"), "{content}");
}

#[test]
fn odg_bullet_marks_of_a_size_that_a_person_chose_are_said_to_be_numbers_and_read_back_so() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>zero</text:p>")));
    set_row(&mut o, "Paragraph", 1, &[("Bullet", 1.0), ("BulletFontSize", -0.45)]);
    set_row(&mut o, "Paragraph", 2, &[("Bullet", 3.0), ("BulletFontSize", -0.75)]);
    set_parts(&mut o, vec![chars("zero\n"), TextPart::Pp(1), chars("item\n"), TextPart::Pp(2), chars("item")]);
    let bytes = saved(&o);
    let content = part(&bytes, "content.xml");
    for (mark, level) in levels(&content) {
        assert!(level.contains(SYMBOL) && level.contains(SAID), "{mark}: {level}");
    }
    let (doc, _) = read(&bytes, &Limits::default()).unwrap();
    assert_eq!(kinds(the_shape(&doc)), (vec![1.0, 3.0], false), "{content}");
    assert_eq!(sizes(the_shape(&doc)), [Some(-0.45), Some(-0.75)], "{content}");
}

#[test]
fn odg_bullet_marks_a_face_of_a_persons_own_keeps_the_mark_of_the_number_and_the_face() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>zero</text:p>")));
    set_row(&mut o, "Paragraph", 1, &[("Bullet", 2.0)]);
    let id = crate::write::text::write_runs::id_of(&o.doc);
    let sheet = Arc::make_mut(&mut crate::write::plan::write_core::shape_mut(&mut o.doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Paragraph").unwrap();
    let row = Arc::make_mut(section).rows.iter_mut().find(|row| row.ix == Some(1)).unwrap();
    let face = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("Arial"));
    Arc::make_mut(row).cells.insert(diacraft_doc::CellName::new("BulletFont"), face);
    set_parts(&mut o, vec![chars("zero\n"), TextPart::Pp(1), chars("item")]);
    let content = part(&saved(&o), "content.xml");
    let levels = levels(&content);
    assert_eq!(levels.len(), 1, "{content}");
    assert_eq!(levels[0].0, "\u{25C6}", "{content}");
    assert!(levels[0].1.contains("style:font-name=") && !levels[0].1.contains("OpenSymbol"), "{content}");
}
