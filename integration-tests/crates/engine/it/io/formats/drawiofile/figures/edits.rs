//! The shapes draw.io draws itself after an edit in DiaCraft: what leaves them the figure, and what makes them an outline of their own.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section};
use diacraft_engine::Session;
use serde_json::json;

use super::round_trip::{OWN_OUTLINES, first_shape};
use crate::io::formats::drawiofile::drawio_library::{cell_of, file_of, lab, named, number, opened, saved};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, key_of, reopen, style_of};
use crate::run;

/// A resize and a new fill are cell writes that leave the outline the figure's: the save still writes the name, with the new size and fill.
#[test]
fn an_outline_draw_io_draws_itself_resized_and_filled_keeps_its_name() {
    for (name, style, values) in OWN_OUTLINES {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let (shape, page) = first_shape(&s);
        run(&mut s, "sheet.set_cell", json!({"id": shape, "page": page, "cell": "Width", "formula": "2.4"}));
        run(&mut s, "sheet.set_cell", json!({"id": shape, "page": page, "cell": "Height", "formula": "0.5"}));
        run(&mut s, "sheet.set_cell", json!({"id": shape, "page": page, "cell": "FillForegnd", "formula": "RGB(255,204,0)"}));
        let doc = s.document().unwrap();
        let xml = saved(doc);
        let id = cell_of(doc);
        let written = style_of(&xml, &id);
        assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{written}");
        for (key, value) in values {
            assert_eq!(key_of(&xml, &id, key).as_deref(), Some(*value), "{written}");
        }
        if name != "curlyBracket" {
            assert_eq!(key_of(&xml, &id, "fillColor").as_deref(), Some("#FFCC00"), "{written}");
        }
        let element = cell(&xml, &id);
        assert!(element.contains("width=\"240\"") && element.contains("height=\"50\""), "the new size: {element}");
    }
}

/// An outline changed in DiaCraft is written with its own outline and without the draw.io name, so that draw.io does not draw the figure over it.
#[test]
fn an_outline_draw_io_draws_itself_with_an_edited_row_is_written_as_its_own_outline() {
    for (name, style, _) in OWN_OUTLINES {
        let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let (id, page) = first_shape(&s);
        // The first row of each is a MoveTo, none of whose points is at 0.1 of the height from the top (the folders' is 14 px down the 80, the rounded lifeline's 12).
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Geometry1.Y1", "formula": "Height*0.9"}));
        let doc = s.document().unwrap();
        let xml = saved(doc);
        let written = style_of(&xml, &cell_of(doc));
        assert!(!written.contains(&format!("shape={name}")), "{written}");
        assert!(written.contains("shape=stencil("), "{written}");
        for key in [
            "arrowWidth=",
            "arrowSize=",
            "size=",
            "jettyWidth=",
            "tabHeight=",
            "folderSymbol=",
            "boundedLbl=",
            "darkOpacity=",
            "pointerEvents=",
            "position=",
            "perimeter=",
            "participant=",
            "lifelineMirror=",
        ] {
            assert!(!written.contains(&format!(";{key}")), "no value of the figure: {written}");
        }
    }
}

/// Makes the outline of the first shape of the page the plain box.
pub(crate) fn make_the_box(session: &mut Session) {
    let edited = session.edit("outline", |d| {
        let part = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let shape = Arc::make_mut(part.shapes.get_mut(0).expect("a shape"));
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|s| s.name.as_str() != "Geometry");
        let mut section = Section::new("Geometry", Some(0));
        let corners =
            [("MoveTo", "0", "0"), ("LineTo", "Width", "0"), ("LineTo", "Width", "Height"), ("LineTo", "0", "Height"), ("LineTo", "0", "0")];
        for (ix, (kind, x, y)) in corners.into_iter().enumerate() {
            let mut row = Row { ix: Some(u32::try_from(ix + 1).unwrap()), row_type: Some(Arc::from(kind)), ..Row::default() };
            row.put_cell(&CellName::new("X"), Cell::with_formula(x, None)).unwrap();
            row.put_cell(&CellName::new("Y"), Cell::with_formula(y, None)).unwrap();
            section.rows.push(Arc::new(row));
        }
        sheet.sections.push(Arc::new(section));
        Ok(())
    });
    edited.unwrap();
}

/// An outline made the box in DiaCraft is that box, not the figure: a stand-in's box goes back by its name, a figure's does not.
#[test]
fn an_outline_draw_io_draws_itself_made_the_box_is_written_as_the_box() {
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=cloud;", "", 100.0, 100.0, 120.0, 80.0)));
    make_the_box(&mut s);
    let doc = s.document().unwrap();
    let written = style_of(&saved(doc), &cell_of(doc));
    assert!(!written.contains("shape=cloud"), "{written}");
    assert!(written.contains("rounded=0"), "the box: {written}");
}

/// Sets each of `cells` of the first shape to 1 and gives the style its save writes.
fn style_with_flags(style: &str, cells: &[&str]) -> String {
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
    let (id, page) = first_shape(&s);
    for cell in cells {
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": "1"}));
    }
    let doc = s.document().unwrap();
    style_of(&saved(doc), &cell_of(doc))
}

/// A line or a fill taken from one part alone has no key in draw.io's style, so the shape is written as its own outline; taken from every part, it is the style's `none`.
#[test]
fn a_part_of_a_figure_without_its_line_or_its_fill_is_not_drawn_again_after_a_save() {
    for (style, cell) in [
        ("shape=cube;", "Geometry2.NoLine"),
        ("shape=folder;folderSymbol=triangle;", "Geometry2.NoLine"),
        ("shape=umlFrame;", "Geometry1.NoLine"),
        ("shape=umlLifeline;", "Geometry2.NoLine"),
        ("shape=umlLifeline;lifelineMirror=1;", "Geometry2.NoFill"),
    ] {
        let written = style_with_flags(style, &[cell]);
        assert!(written.contains("shape=stencil("), "{style} {cell}: {written}");
    }
    let written = style_with_flags("shape=cube;", &["Geometry1.NoLine", "Geometry2.NoLine"]);
    assert!(written.contains("shape=cube;") && written.contains("strokeColor=none"), "{written}");
    let written = style_with_flags("shape=cube;", &["Geometry1.NoFill"]);
    assert!(written.contains("shape=cube;") && written.contains("fillColor=none"), "the edges have no fill to take: {written}");
}

/// A rounded arrow and a rounded bracket keep their rounding when saved by name: draw.io's `arcSize` of a polygon is the corner's px twice over.
#[test]
fn a_rounded_outline_draw_io_draws_itself_keeps_its_rounding_by_name() {
    for style in ["shape=singleArrow;rounded=1;arcSize=30;", "shape=doubleArrow;rounded=1;", "shape=curlyBracket;rounded=1;arcSize=16;"] {
        let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", style, "", 100.0, 100.0, 120.0, 80.0)));
        let doc = s.document().unwrap();
        let before = number(&named(doc)[0], "Rounding");
        let xml = saved(doc);
        let cell = cell_of(doc);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "rounded").as_deref(), Some("1"), "{written}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{written}");
        assert!((number(&again[0], "Rounding") - before).abs() < 1e-9, "{written}");
    }
    // A folder keeps its own `arcSize`, a share: its corners are rows, and no `Rounding` of the shape says it in px.
    let (mut s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=folder;rounded=1;arcSize=0.2;", "", 100.0, 100.0, 120.0, 80.0)));
    let written = style_of(&saved(s.document().unwrap()), &cell_of(s.document().unwrap()));
    assert_eq!((written.matches("rounded=").count(), written.matches("arcSize=").count()), (1, 1), "{written}");
    // A `Rounding` given to it in DiaCraft rounds its tab too, which draw.io's folder never does: it is written as its own outline.
    let (id, page) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Rounding", "formula": "0.05"}));
    let written = style_of(&saved(s.document().unwrap()), &cell_of(s.document().unwrap()));
    assert!(written.contains("shape=stencil(") && !written.contains("shape=folder"), "{written}");
    // Not rounded, it says nothing of it.
    let (s, _dir, _) = opened("own.drawio", &file_of(&lab("a", "shape=singleArrow;", "", 100.0, 100.0, 120.0, 80.0)));
    let doc = s.document().unwrap();
    let xml = saved(doc);
    assert_eq!(key_of(&xml, &cell_of(doc), "rounded"), None, "{}", style_of(&xml, &cell_of(doc)));
}
