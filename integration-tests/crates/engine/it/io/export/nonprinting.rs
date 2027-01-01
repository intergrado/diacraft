//! What a picture leaves out: a shape marked `NonPrinting` and a shape on a layer whose `Print` is 0 are left out of pixels and PDFs,
//! and drawn by SVG and EMF and `page.picture`.

use std::path::Path;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use serde_json::json;

use super::picture_types::{Raster, portrait, red, written};
use crate::draw::copy::clip_picture::{Image, readback, rectangle};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{run, snapshot};

const RED: [u8; 3] = [255, 0, 0];
const GREEN: [u8; 3] = [0, 255, 0];
const BLUE: [u8; 3] = [0, 0, 255];

struct Three {
    s: diacraft_engine::Session,
    plain: u32,
    off: u32,
    layered: u32,
}

fn three() -> Three {
    let mut s = portrait();
    let plain = red(&mut s, 1.0, 5.0, 2.0, 1.5);
    let off = rectangle(&mut s, 3.5, 5.0, 1.5, 1.5, "");
    run(&mut s, "shape.format", json!({"ids": [off], "fill": "#00ff00", "weight": 0.75}));
    run(&mut s, "shape.set_behavior", json!({"ids": [off], "non_printing": true}));
    let layered = rectangle(&mut s, 6.0, 5.0, 1.5, 1.5, "");
    run(&mut s, "shape.format", json!({"ids": [layered], "fill": "#0000ff", "weight": 0.75}));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Screen only", "print": false}));
    run(&mut s, "layer.assign", json!({"ids": [layered], "layers": ["Screen only"]}));
    Three { s, plain, off, layered }
}

fn has(picture: &Raster, colour: [u8; 3]) -> bool {
    picture.rgb.iter().any(|pixel| match colour {
        RED => pixel[0] > 150 && pixel[1] < 90 && pixel[2] < 90,
        GREEN => pixel[1] > 150 && pixel[0] < 90 && pixel[2] < 90,
        BLUE => pixel[2] > 150 && pixel[0] < 90 && pixel[1] < 90,
        _ => false,
    })
}

fn pdf_has(seen: &readback::Seen, colour: [u8; 3]) -> bool {
    !seen.with_colour(colour).is_empty()
}

fn emf_has(bytes: &[u8], colour: [u8; 3]) -> bool {
    let picture = diacraft_metafile::parse(bytes).expect("an EMF");
    picture.items.iter().any(|item| match &item.drawn {
        diacraft_metafile::Drawn::Path(path) => match path.fill.as_ref().map(|fill| &fill.paint) {
            Some(diacraft_metafile::Paint::Solid(rgba)) => [rgba[0], rgba[1], rgba[2]] == colour,
            _ => false,
        },
        _ => false,
    })
}

#[test]
fn file_export_of_pixels_leaves_out_what_does_not_print() {
    let dir = Dir::new();
    let mut drawing = three();
    let selected = json!({
        "scope": "selection",
        "shapes": [drawing.plain, drawing.off, drawing.layered],
        "screen_ppi": 120,
    });
    for (name, params) in [("page.png", json!({})), ("page.jpg", json!({})), ("chosen.png", selected.clone()), ("chosen.jpg", selected.clone())] {
        let (answer, bytes) = written(&mut drawing.s, &dir, name, params);
        let picture = Raster::of(name, &bytes);
        assert!(has(&picture, RED), "{name}: the plain shape is drawn");
        assert!(!has(&picture, GREEN), "{name}: the non-printing shape is left out");
        assert!(!has(&picture, BLUE), "{name}: the shape on a layer that does not print is left out");
        if name.starts_with("chosen") {
            let width = answer["part"]["width"].as_f64().expect("a part width");
            assert!(width < 3.0, "{name}: the extent leaves out what is not drawn, not {width} inches");
        }
    }
}

#[test]
fn file_export_of_pdf_leaves_out_what_does_not_print() {
    let dir = Dir::new();
    let mut drawing = three();
    let selected = json!({"scope": "selection", "shapes": [drawing.plain, drawing.off, drawing.layered]});
    let mut sizes = Vec::new();
    for (name, params) in [("page.pdf", json!({})), ("chosen.pdf", selected)] {
        let (_, bytes) = written(&mut drawing.s, &dir, name, params);
        let seen = readback::read(&bytes);
        assert!(pdf_has(&seen, RED), "{name}: the plain shape is drawn");
        assert!(!pdf_has(&seen, GREEN), "{name}: the non-printing shape is left out");
        assert!(!pdf_has(&seen, BLUE), "{name}: the shape on a layer that does not print is left out");
        sizes.push(seen.size);
    }
    assert_eq!(sizes[1], sizes[0], "a selection is published on the whole page, so no box of it can grow by what is left out");
}

#[test]
fn file_export_of_svg_and_emf_and_page_picture_draw_all_three() {
    let dir = Dir::new();
    let mut drawing = three();
    let selected = json!({"scope": "selection", "shapes": [drawing.plain, drawing.off, drawing.layered]});
    for (name, params) in [("page.svg", json!({})), ("chosen.svg", selected.clone()), ("page.emf", json!({})), ("chosen.emf", selected)] {
        let (_, bytes) = written(&mut drawing.s, &dir, name, params);
        if name.ends_with(".svg") {
            let text = String::from_utf8(bytes).expect("SVG text").to_lowercase();
            assert!(text.contains("#ff0000"), "{name}: the plain shape is drawn");
            assert!(text.contains("#00ff00"), "{name}: the non-printing shape is drawn");
            assert!(text.contains("#0000ff"), "{name}: the shape on a layer that does not print is drawn");
        } else {
            assert!(emf_has(&bytes, RED), "{name}: the plain shape is drawn");
            assert!(emf_has(&bytes, GREEN), "{name}: the non-printing shape is drawn");
            assert!(emf_has(&bytes, BLUE), "{name}: the shape on a layer that does not print is drawn");
        }
    }
    let answer = run(&mut drawing.s, "page.picture", json!({}));
    let png = STANDARD.decode(answer["png"].as_str().expect("the PNG in base64")).expect("base64");
    let image = Image::of(&png);
    assert!(image.has(RED), "page.picture: the plain shape is drawn");
    assert!(image.has(GREEN), "page.picture: the non-printing shape is drawn");
    assert!(image.has(BLUE), "page.picture: the shape on a layer that does not print is drawn");
}

#[test]
fn a_selection_of_nothing_that_prints_is_refused_in_words_and_writes_no_file() {
    let dir = Dir::new();
    let mut drawing = three();
    let before = snapshot(&drawing.s);
    let shapes = [("nothing", drawing.off), ("nothing-layer", drawing.layered)];
    for (name, shape) in shapes.iter().flat_map(|(name, shape)| [(format!("{name}.png"), *shape), (format!("{name}.pdf"), *shape)]) {
        let name = name.as_str();
        let params = json!({"path": dir.path(name), "scope": "selection", "shapes": [shape]});
        let error = drawing.s.execute("file.export", &params).expect_err("refused").to_string();
        assert!(error.contains("Nothing was exported"), "{name}: {error}");
        assert!(!Path::new(&dir.path(name)).exists(), "{name}: no file is written");
    }
    assert_eq!(snapshot(&drawing.s), before);
}

#[test]
fn file_export_of_an_excalidraw_picture_keeps_what_does_not_print() {
    let dir = Dir::new();
    let mut drawing = three();
    let (_, bytes) = written(&mut drawing.s, &dir, "a.excalidraw.png", json!({"dpi": 48}));
    let picture = Raster::of("a.excalidraw.png", &bytes);
    assert!(has(&picture, RED), "the plain shape is drawn");
    assert!(has(&picture, GREEN), "the non-printing shape is drawn, as the scene inside holds it");
    assert!(has(&picture, BLUE), "the shape on a layer that does not print is drawn, as the scene inside holds it");
}
