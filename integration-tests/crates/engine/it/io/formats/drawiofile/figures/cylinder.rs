//! draw.io's old cylinder: its lid follows its height as the length `MIN(Height*0.2,0.4)`, and it goes back by its name without a `size` while
//! its outline stays that figure.

use diacraft_doc::Value;
use diacraft_engine::Session;
use serde_json::json;

use super::round_trip::{first_shape, own_geometry};
use crate::io::formats::drawiofile::drawio_library::{cell_of, file_of, lab, named, number, opened, saved, shapes, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::{check_session, run};

const STYLE: &str = "shape=cylinder;whiteSpace=wrap;html=1;boundedLbl=1;backgroundOutline=1;";

fn drawing(style: &str, w: f64, h: f64) -> Vec<u8> {
    file_of(&lab("a", style, "EH", 100.0, 100.0, w, h))
}

fn set(session: &mut Session, cell: &str, formula: &str) {
    let (id, page) = first_shape(session);
    run(session, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// The depth of the lid of the only shape, in inches: the `Y` of the bottom wall of its first section.
fn lid(session: &Session) -> f64 {
    let shape = shapes(session.document().unwrap())[0].clone();
    let section = own_geometry(&shape)[0].clone();
    section.rows[2].cells.get("Y").and_then(|c| c.value.as_ref()).and_then(Value::number).expect("the bottom wall's Y")
}

#[test]
fn the_old_cylinders_lid_follows_a_resize_in_diacraft() {
    let (mut s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 40.0));
    assert!((lid(&s) - 0.08).abs() < 1e-9, "8 px at 40 px high");
    set(&mut s, "Height", "3");
    assert!((lid(&s) - 0.4).abs() < 1e-9, "40 px at 300 px high");
    let (mut s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 220.0));
    assert!((lid(&s) - 0.4).abs() < 1e-9, "40 px at 220 px high");
    set(&mut s, "Height", "0.4");
    assert!((lid(&s) - 0.08).abs() < 1e-9, "8 px at 40 px high");
}

#[test]
fn the_old_cylinder_goes_back_by_its_name() {
    for (height, d) in [20.0, 30.0, 40.0, 60.0, 80.0, 100.0, 150.0, 220.0].into_iter().zip([4.0, 6.0, 8.0, 12.0, 16.0, 20.0, 30.0, 40.0]) {
        let (s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, height));
        let doc = s.document().unwrap();
        let all = named(doc);
        assert_eq!(all.len(), 1, "{height}: a library shape");
        let shape = &all[0];
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some("cylinder"), "{height}");
        assert_eq!(user(shape, "drawio_library_values").as_deref(), Some("boundedLbl=1"), "{height}");
        let (xml, cell) = (saved(doc), cell_of(doc));
        let style = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("cylinder"), "{height}: {style}");
        assert_eq!(key_of(&xml, &cell, "boundedLbl").as_deref(), Some("1"), "{height}: {style}");
        assert_eq!(key_of(&xml, &cell, "size"), None, "{height}: {style}");
        assert!(!style.contains("stencil("), "{height}: {style}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{height}");
        assert!((number(&again[0], "Height") - height / 100.0).abs() < 1e-6, "{height}");
        let wall =
            own_geometry(&again[0])[0].rows[2].cells.get("Y").and_then(|c| c.value.as_ref()).and_then(Value::number).expect("the bottom wall's Y");
        assert!((wall * 100.0 - d).abs() < 1e-6, "{height}: the lid is still {d} px");
        assert_eq!(saved(&back), xml, "{height}: the same bytes");
        assert_eq!(check_session(&s), Ok(()), "{height}");
    }
    for file in ["old.diacraft", "old.vsdx"] {
        let (mut s, dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 40.0));
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({"path": path, "force": true}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path}));
        let doc = again.document().unwrap();
        let (xml, cell) = (saved(doc), cell_of(doc));
        let style = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("cylinder"), "{file}: {style}");
        assert_eq!(key_of(&xml, &cell, "boundedLbl").as_deref(), Some("1"), "{file}: {style}");
        assert_eq!(key_of(&xml, &cell, "size"), None, "{file}: {style}");
        assert!(!style.contains("stencil("), "{file}: {style}");
    }
    let (mut s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 40.0));
    set(&mut s, "Height", "3");
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let style = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some("cylinder"), "300 px high: {style}");
    assert_eq!(key_of(&xml, &cell, "boundedLbl").as_deref(), Some("1"), "300 px high: {style}");
    assert_eq!(key_of(&xml, &cell, "size"), None, "300 px high: {style}");
    assert!(!style.contains("stencil("), "300 px high: {style}");
    let back = reopen(&xml);
    assert_eq!(named(&back).len(), 1, "300 px high");
    let (mut s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 40.0));
    let (id, page) = first_shape(&s);
    let added = run(&mut s, "sheet.add_row", json!({"id": id, "page": page, "section": "Geometry1", "type": "LineTo"}));
    let row = added["row"].as_u64().expect("the row's number");
    set(&mut s, &format!("Geometry1.X{row}"), "Width*0.5");
    set(&mut s, &format!("Geometry1.Y{row}"), "Height*0.5");
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let style = style_of(&xml, &cell);
    assert!(style.contains("shape=stencil("), "a LineTo added: {style}");
    assert_eq!(key_of(&xml, &cell, "boundedLbl"), None, "a LineTo added: {style}");
    let (mut s, _dir, _) = opened("old.drawio", &drawing(STYLE, 100.0, 40.0));
    set(&mut s, "Geometry1.Y1", "Height*0.5");
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let style = style_of(&xml, &cell);
    assert!(style.contains("shape=stencil("), "its lid drawn deeper: {style}");
    assert_eq!(key_of(&xml, &cell, "boundedLbl"), None, "its lid drawn deeper: {style}");
    let (s, _dir, _) = opened("old.drawio", &drawing("shape=cylinder;whiteSpace=wrap;html=1;size=5;", 100.0, 60.0));
    let doc = s.document().unwrap();
    assert!(named(doc).is_empty(), "with size=5: no library name");
    let cell = format!("s{}", shapes(doc)[0].id);
    let xml = saved(doc);
    let style = style_of(&xml, &cell);
    assert!(style.contains("shape=stencil("), "with size=5: {style}");
}
