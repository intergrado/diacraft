//! A radial gradient from the middle of an edge: direction 4 starts at the middle of the top edge and 5
//! at the middle of the bottom edge. `shape.gradient` names them `top` and `bottom`, and a VSDX or `.diacraft` file holds the number as it is.

use diacraft_container::zip::Archive;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::formatting::shape_cells::format::{local, number, px, render};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

fn black_to_white() -> Value {
    json!([{"position": 0, "color": "#000000"}, {"position": 1, "color": "#FFFFFF"}])
}

/// A 2 by 1 inch box about (`x`, 4) on the landscape page.
fn add_box(s: &mut Session, x: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shape.resize", json!({"id": id, "page": 1, "x": x - 1.0, "y": 3.5, "width": 2.0, "height": 1.0}));
    id
}

fn direction_of(s: &Session, id: u32) -> f64 {
    number(&local(doc(s), id, "FillGradientDir").unwrap())
}

fn origin_said(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0]["gradient"]["origin"].clone()
}

/// The grey at the middle of the top edge and at the middle of the bottom edge of the box about (3, 4), a little inside it.
fn edges(s: &Session) -> (u8, u8) {
    let r = render(s);
    (px(&r, 3.0, 4.45)[0], px(&r, 3.0, 3.55)[0])
}

#[test]
fn the_words_top_and_bottom_and_the_numbers_4_and_5_name_the_edge_the_gradient_starts_at() {
    for (params, dir, word) in [
        (json!({"kind": "radial", "origin": "top"}), 4, "top"),
        (json!({"kind": "radial", "origin": "bottom"}), 5, "bottom"),
        (json!({"direction": 4}), 4, "top"),
        (json!({"direction": 5}), 5, "bottom"),
    ] {
        let mut s = blank_session();
        let id = add_box(&mut s, 3.0);
        let mut call = params.clone();
        call["ids"] = json!([id]);
        call["stops"] = black_to_white();
        run(&mut s, "shape.gradient", call);
        assert_eq!(direction_of(&s, id), f64::from(dir), "{params}");
        assert_eq!(origin_said(&mut s, id), json!(word), "{params}");
        let (top, bottom) = edges(&s);
        let (near, far) = if word == "top" { (top, bottom) } else { (bottom, top) };
        assert!(near < 60 && far > 190, "{params}: dark at the {word} edge ({near}), light at the other ({far})");
    }
}

/// The entry `name` of the package at `path`, as text.
fn entry(path: &str, name: &str) -> String {
    let bytes = std::fs::read(path).unwrap();
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
    let at = archive.position(name).unwrap_or_else(|| panic!("no entry {name}"));
    String::from_utf8(archive.inflate(at, &mut diacraft_container::Work::default()).unwrap()).unwrap()
}

#[test]
fn a_vsdx_and_a_diacraft_file_hold_4_as_4_and_5_as_5() {
    let mut s = blank_session();
    let (top, bottom) = (add_box(&mut s, 3.0), add_box(&mut s, 7.0));
    for (id, dir) in [(top, 4), (bottom, 5)] {
        run(&mut s, "shape.gradient", json!({"ids": [id], "direction": dir, "stops": black_to_white()}));
    }
    let dir = Dir::new();
    for (name, part) in [("a.vsdx", "visio/pages/page1.xml"), ("a.diacraft", "pages/page1.xml")] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let page = entry(&path, part);
        for cell in [r#"N="FillGradientDir" V="4""#, r#"N="FillGradientDir" V="5""#] {
            assert_eq!(page.matches(cell).count(), 1, "{name}: {cell}");
        }
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!((direction_of(&back, top), direction_of(&back, bottom)), (4.0, 5.0), "{name}");
    }
}
