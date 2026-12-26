//! A scene opens as shapes, even when an ordinary picture name hides it.
use crate::{run, support::native_common::Dir};
use diacraft_engine::{Session, memory::Budget, scenejsonfile};
use diacraft_scenejson::write::carrier;
use diacraft_testkit::{
    scenejson::{encoded, rect},
    scenejson_media::png,
};
use serde_json::json;

const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><rect width="12" height="12"/></svg>"#;

fn pictures(input: &[u8]) -> [(&'static str, Vec<u8>); 2] {
    [("plain.png", carrier::png(&png(), input).unwrap()), ("plain.svg", carrier::svg(SVG, input).unwrap())]
}

#[test]
fn opens_the_editable_scene_with_or_without_a_window() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    let scene = encoded(&[rect("a", 0., 0., 96., 48.), rect("b", 120., 0., 60., 60.)]);
    for (name, bytes) in pictures(&scene) {
        let path = dir.write(name, &bytes);
        assert_eq!(diacraft_engine::drop_kind(std::path::Path::new(&path)).unwrap(), diacraft_engine::DropKind::Open);
        let mut s = Session::with_budget(budget.clone());
        let answer = run(&mut s, "file.open", json!({"path":path}));
        assert_eq!(answer["file"]["variant"], "excalidraw");
        assert_eq!(answer["file"]["form"], name.split_once('.').unwrap().1);
        assert_eq!(answer["file"]["bytes"], bytes.len());
        assert!(s.source().is_none());
        assert!(!s.is_dirty());
        let page = s.document().unwrap().first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 2);
        assert!(page.shapes.iter().all(|shape| shape.foreign.is_none()));
        let (doc, _) = scenejsonfile::read_unattended(&bytes, name).unwrap().unwrap();
        assert_eq!(doc.first_foreground_page().unwrap().shapes.len(), 2);
        assert_eq!(std::fs::read(path).unwrap(), bytes);
    }
}

#[test]
fn conversion_respects_the_same_svg_prolog_limit_as_open() {
    let scene = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let mut bytes = format!("<!--{}-->", "x".repeat(70 << 10)).into_bytes();
    bytes.extend_from_slice(&carrier::svg(SVG, &scene).unwrap());
    assert!(scenejsonfile::read_unattended(&bytes, "long.svg").unwrap().is_none());
}

#[test]
fn damaged_scene_opens_only_the_picture_and_says_so() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    for (name, bytes) in pictures(br#"{"type":"excalidraw","elements":5}"#) {
        let mut s = Session::with_budget(budget.clone());
        let result = run(&mut s, "file.open", json!({"path":dir.write(name, &bytes)}));
        assert!(result["file"]["warnings"].to_string().contains("embedded scene"), "{result}");
        let page = s.document().unwrap().first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 1);
        assert!(page.shapes.iter().next().unwrap().foreign.is_some());
        let (doc, notes) = scenejsonfile::read_unattended(&bytes, name).unwrap().unwrap();
        assert_eq!(notes.notes[0].class, "scenejson_picture_only");
        assert!(doc.first_foreground_page().unwrap().shapes.iter().next().unwrap().foreign.is_some());
    }
    for plain in [png(), SVG.to_vec()] {
        assert!(scenejsonfile::read_unattended(&plain, "picture").unwrap().is_none());
    }
}

#[test]
fn a_large_png_can_supply_a_scene_but_is_too_large_as_a_fallback_picture() {
    let budget = Budget::private();
    let _entered = budget.enter();
    let scene = encoded(&[rect("a", 0., 0., 96., 48.)]);
    let mut bytes = carrier::png(&png(), &scene).unwrap();
    bytes.resize(diacraft_render::limits::MAX_PICTURE_BYTES + 1, 0);
    let (doc, _) = scenejsonfile::read_unattended(&bytes, "scene.png").unwrap().unwrap();
    assert!(doc.first_foreground_page().unwrap().shapes.iter().all(|s| s.foreign.is_none()));
    // Damage the text chunk's checksum. Opening the picture instead would exceed the renderer's limit.
    let size = u32::from_be_bytes(bytes[33..37].try_into().unwrap()) as usize;
    bytes[41 + size] ^= 1;
    let reason = scenejsonfile::read_unattended(&bytes, "scene.png").err().unwrap();
    assert!(reason.contains("64 MiB") && reason.contains("too big"), "{reason}");
}

#[test]
fn a_png_without_pixels_cannot_replace_a_drawing_when_its_scene_is_damaged() {
    let budget = Budget::private();
    let _entered = budget.enter();
    let dir = Dir::new();
    let mut bytes = carrier::png(&png(), b"{}").unwrap();
    let at = bytes.windows(4).position(|chunk| chunk == b"IDAT").unwrap();
    bytes.truncate(at - 4);
    let mut s = Session::with_budget(budget.clone());
    run(&mut s, "file.new", json!({}));
    let before = crate::snapshot(&s);
    let result = s.execute("file.open", &json!({"path":dir.write("cut.png", &bytes)}));
    let reason = result.unwrap_err().to_string();
    assert!(reason.contains("neither the embedded scene nor the picture"), "{reason}");
    assert_eq!(crate::snapshot(&s), before);
}
