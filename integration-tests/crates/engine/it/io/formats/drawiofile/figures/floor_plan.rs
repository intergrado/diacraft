//! The walls, doors and stairs of draw.io's floor plans: saved back by their names with their keys, through DiaCraft's
//! own file and a package file, after a resize and with members; and written as a stencil once their outline is another.

use diacraft_engine::Session;
use serde_json::json;

use super::round_trip::{first_shape, own_geometry};
use crate::io::formats::drawiofile::drawio_library::{cell_of, file_of, lab, named, number, opened, saved, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::{check_session, run};

const NINE: [&str; 9] = ["wall", "window", "room", "wallCorner", "wallU", "doorLeft", "doorRight", "doorDouble", "stairs"];

/// The keys each of the nine is opened with and written with again.
const KEYS: [&[(&str, &str)]; 6] = [
    &[],
    &[("wallThickness", "4")],
    &[("wallThickness", "0")],
    &[("wallThickness", "thick")],
    &[("wallThickness", "4"), ("direction", "south")],
    &[("direction", "west"), ("flipH", "1")],
];

/// The draw.io name of one of the nine.
fn full(name: &str) -> String {
    format!("mxgraph.floorplan.{name}")
}

/// A drawing of the shape `name` with the keys `more`, 120 by 80 px, labelled.
fn drawing(name: &str, more: &str) -> Vec<u8> {
    let style = format!("shape=mxgraph.floorplan.{name};fillColor=strokeColor;html=1;{more}");
    file_of(&lab("a", &style, "Text", 100.0, 100.0, 120.0, 80.0))
}

#[test]
fn v154_each_of_the_nine_is_saved_by_its_name_and_keys_and_opens_the_same() {
    for name in NINE {
        for keys in KEYS {
            let more: String = keys.iter().map(|(key, value)| format!("{key}={value};")).collect();
            let what = format!("{name} {more}");
            let (s, _dir, _) = opened("plan.drawio", &drawing(name, &more));
            let doc = s.document().unwrap();
            let first = named(doc);
            assert_eq!(first.len(), 1, "{what}");
            let xml = saved(doc);
            let cell = cell_of(doc);
            let written = style_of(&xml, &cell);
            assert_eq!(key_of(&xml, &cell, "shape"), Some(full(name)), "{what}: {written}");
            assert!(!written.contains("stencil("), "{what}: {written}");
            for (key, value) in keys {
                assert_eq!(key_of(&xml, &cell, key).as_deref(), Some(*value), "{what}: {written}");
                assert_eq!(written.matches(&format!(";{key}=")).count(), 1, "{what}: {key} once: {written}");
            }
            let back = reopen(&xml);
            let again = named(&back);
            assert_eq!(again.len(), 1, "{what}");
            assert_eq!(user(&again[0], "drawio_shape"), Some(full(name)), "{what}");
            assert_eq!(own_geometry(&again[0]), own_geometry(&first[0]), "{what}: the same outline");
            assert_eq!(check_session(&s), Ok(()), "{what}");
        }
    }
}

#[test]
fn m_geo_r11_each_of_the_nine_goes_back_by_its_name_from_a_native_and_a_package_file() {
    for name in NINE {
        let (mut s, dir, _) = opened("plan.drawio", &drawing(name, "wallThickness=4;direction=north;"));
        for file in ["plan.diacraft", "plan.vsdx"] {
            let path = dir.path(file);
            run(&mut s, "file.save_as", json!({"path": path, "force": true}));
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({"path": path}));
            let doc = again.document().unwrap();
            let (xml, cell) = (saved(doc), cell_of(doc));
            assert_eq!(key_of(&xml, &cell, "shape"), Some(full(name)), "{name} through {file}: {}", style_of(&xml, &cell));
            assert_eq!(key_of(&xml, &cell, "wallThickness").as_deref(), Some("4"), "{name} through {file}");
            assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("north"), "{name} through {file}");
        }
    }
}

/// Sets `cell` of the only shape to `formula`.
fn set(session: &mut Session, cell: &str, formula: &str) {
    let (id, page) = first_shape(session);
    run(session, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// The height of the bar of a wall in inches: the spread of the `Y` of its first section.
fn thickness(session: &Session) -> f64 {
    let shape = named(session.document().unwrap())[0].clone();
    let section = own_geometry(&shape)[0].clone();
    let ys: Vec<f64> =
        section.rows.iter().filter_map(|row| row.cells.get("Y").and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)).collect();
    ys.iter().copied().fold(f64::MIN, f64::max) - ys.iter().copied().fold(f64::MAX, f64::min)
}

#[test]
fn a_wall_made_longer_in_diacraft_keeps_its_thickness_and_its_name() {
    let (mut s, _dir, _) = opened("plan.drawio", &drawing("wall", "wallThickness=4;"));
    assert!((thickness(&s) - 0.04).abs() < 1e-9);
    set(&mut s, "Width", "8");
    set(&mut s, "Height", "0.5");
    assert!((thickness(&s) - 0.04).abs() < 1e-9, "4 px still");
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    assert_eq!(key_of(&xml, &cell, "shape"), Some(full("wall")), "{}", style_of(&xml, &cell));
    assert_eq!(key_of(&xml, &cell, "wallThickness").as_deref(), Some("4"));
    assert!((number(&named(&reopen(&xml))[0], "Width") - 8.0).abs() < 1e-6, "the new size");
}

#[test]
fn stairs_made_longer_or_shorter_are_saved_by_their_name() {
    for width in ["3", "0.6", "0.1", "200"] {
        let (mut s, _dir, _) = opened("plan.drawio", &drawing("stairs", ""));
        set(&mut s, "Width", width);
        let doc = s.document().unwrap();
        let (xml, cell) = (saved(doc), cell_of(doc));
        assert_eq!(key_of(&xml, &cell, "shape"), Some(full("stairs")), "{width}: {}", style_of(&xml, &cell));
    }
}

#[test]
fn a_floor_plan_shape_that_holds_members_is_saved_by_its_name_and_opens_the_same() {
    let member = "<mxCell id=\"m\" value=\"in\" style=\"rounded=0;\" vertex=\"1\" parent=\"a\"><mxGeometry x=\"30\" y=\"40\" width=\"40\" height=\"20\" as=\"geometry\"/></mxCell>";
    for name in NINE {
        let style = format!("shape=mxgraph.floorplan.{name};fillColor=strokeColor;html=1;wallThickness=4;container=1;");
        let holder = lab("a", &style, "Text", 100.0, 100.0, 120.0, 80.0);
        let first = reopen(&String::from_utf8(file_of(&format!("{holder}{member}"))).unwrap());
        let (before, xml) = (named(&first), saved(&first));
        assert_eq!(before.len(), 1, "{name}");
        let cell = format!("s{}", before[0].id);
        assert_eq!(key_of(&xml, &cell, "shape"), Some(full(name)), "{}", style_of(&xml, &cell));
        assert_eq!(key_of(&xml, &cell, "wallThickness").as_deref(), Some("4"), "{name}");
        let after = named(&reopen(&xml));
        assert_eq!(after[0].children.iter().count(), 1, "{name}: with its member");
        assert_eq!(own_geometry(&after[0]), own_geometry(&before[0]), "{name}: the same outline");
    }
}

#[test]
fn an_edited_outline_of_a_wall_is_written_as_a_stencil() {
    let (mut s, _dir, _) = opened("plan.drawio", &drawing("wall", "wallThickness=4;"));
    set(&mut s, "Geometry1.X2", "Width*0.5");
    let doc = s.document().unwrap();
    let written = style_of(&saved(doc), &cell_of(doc));
    assert!(written.contains("shape=stencil("), "{written}");
    assert!(!written.contains("floorplan") && !written.contains("wallThickness"), "{written}");
}
