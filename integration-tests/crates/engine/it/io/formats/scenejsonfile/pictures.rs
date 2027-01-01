//! File > Open of a picture that carries a scene, whatever the picture is called.
use crate::{run, support::native_common::Dir};
use diacraft_container::png_text::insert;
use diacraft_engine::{DropKind, EngineError, ImportRefusal, OpenProblem, Session, import, memory::Budget, scenejsonfile};
use diacraft_scenejson::write::carrier;
use diacraft_testkit::{
    scenejson::{encoded, rect},
    scenejson_media::png,
};
use serde_json::json;

const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="12" height="12"><rect width="12" height="12"/></svg>"#;
const DAMAGED: &str = "this file is damaged (scenejson_picture_damaged): the scene inside the picture is damaged or cut short; the picture itself can be inserted into a drawing";

fn scene() -> Vec<u8> {
    encoded(&[rect("a", 0., 0., 96., 48.), rect("b", 120., 0., 60., 60.)])
}

fn pictures(input: &[u8]) -> [(&'static str, Vec<u8>); 2] {
    [("plain.png", carrier::png(&png(), input).unwrap()), ("plain.svg", carrier::svg(SVG, input).unwrap())]
}

/// What `file.open` says of a file it refuses, with the drawing that was open left as it was.
fn refusal(budget: &Budget, path: &str) -> (OpenProblem, Option<ImportRefusal>, String) {
    let mut s = Session::with_budget(budget.clone());
    run(&mut s, "file.new", json!({}));
    let before = crate::snapshot(&s);
    let error = s.execute("file.open", &json!({"path":path})).unwrap_err();
    assert_eq!(crate::snapshot(&s), before);
    let EngineError::CannotOpen { problem, refusal, msg, .. } = error else { panic!("{error}") };
    (problem, refusal, msg)
}

#[test]
fn opens_the_editable_scene_with_or_without_a_window() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    for (name, bytes) in pictures(&scene()) {
        let path = dir.write(name, &bytes);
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
fn the_card_says_that_the_scene_came_out_of_a_picture_that_stays() {
    let budget = Budget::private();
    let _entered = budget.enter();
    for (name, bytes) in pictures(&scene()) {
        let name = name.replace('.', ".excalidraw.");
        let (doc, imported) = scenejsonfile::read_unattended(&bytes, &name).unwrap().unwrap();
        assert_eq!(&*doc.title, "plain");
        let card = import::words(&imported);
        assert_eq!(card[0], format!("{name} was opened as a new drawing. Save asks for a new file, and {name} stays as it is."));
        assert_eq!(card[1], "The shapes come from the scene inside the picture.");
        let again = import::Imported::from_json(&imported.to_json()).unwrap();
        assert_eq!(import::words(&again), card);
    }
    let (_, file) = scenejsonfile::read_unattended(&scene(), "plain.excalidraw").unwrap().unwrap();
    assert!(!import::words(&file).concat().contains("picture"), "a scene of its own came out of none");
}

#[test]
fn a_picture_dropped_or_inserted_is_one_picture() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    for (name, bytes) in pictures(&scene()) {
        let path = dir.write(name, &bytes);
        assert_eq!(diacraft_engine::drop_kind(std::path::Path::new(&path)).unwrap(), DropKind::Picture);
        let mut s = Session::with_budget(budget.clone());
        run(&mut s, "file.new", json!({}));
        run(&mut s, "insert.picture", json!({"page":1,"path":path}));
        let page = s.document().unwrap().first_foreground_page().unwrap();
        assert_eq!(page.shapes.len(), 1);
        assert!(page.shapes.iter().next().unwrap().foreign.is_some());
    }
}

#[test]
fn a_picture_with_a_diagram_and_a_scene_opens_as_the_diagram() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    let diagram = br#"<mxGraphModel><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="D" vertex="1" parent="1"><mxGeometry width="80" height="40" as="geometry"/></mxCell></root></mxGraphModel>"#;
    let with_scene = carrier::png(&png(), &scene()).unwrap();
    let diagram_first = insert(&with_scene, b"mxGraphModel", diagram, 1 << 20).unwrap();
    let scene_first = carrier::png(&insert(&png(), b"mxGraphModel", diagram, 1 << 20).unwrap(), &scene()).unwrap();
    for (name, bytes) in [("a.png", diagram_first), ("b.png", scene_first)] {
        let mut s = Session::with_budget(budget.clone());
        let answer = run(&mut s, "file.open", json!({"path":dir.write(name, &bytes)}));
        assert_eq!(answer["file"]["variant"], "drawio", "{name}");
    }
}

#[test]
fn conversion_respects_the_same_svg_prolog_limit_as_open() {
    let mut bytes = format!("<!--{}-->", "x".repeat(70 << 10)).into_bytes();
    bytes.extend_from_slice(&carrier::svg(SVG, &scene()).unwrap());
    assert!(scenejsonfile::read_unattended(&bytes, "long.svg").unwrap().is_none());
}

#[test]
fn a_damaged_scene_is_refused_in_words_and_the_open_drawing_is_kept() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    let mut files: Vec<(&str, Vec<u8>)> = pictures(br#"{"type":"excalidraw","elements":5}"#).into();
    let [(_, mut checksum), (_, svg)] = pictures(&scene());
    let size = u32::from_be_bytes(checksum[33..37].try_into().unwrap()) as usize;
    checksum[41 + size] ^= 1;
    files.push(("checksum.png", checksum));
    files.push(("cut.svg", String::from_utf8(svg).unwrap().replace("<!-- payload-end -->", "").into_bytes()));
    for (name, bytes) in files {
        let (problem, _, words) = refusal(&budget, &dir.write(name, &bytes));
        assert_eq!((problem, words.as_str()), (OpenProblem::Damaged, DAMAGED), "{name}");
        assert_eq!(scenejsonfile::read_unattended(&bytes, name).err().as_deref(), Some(DAMAGED), "{name}");
    }
}

#[test]
fn a_png_that_only_shows_something_is_told_to_be_a_picture() {
    let dir = Dir::new();
    let budget = Budget::private();
    let _entered = budget.enter();
    let second = insert(&carrier::png(&png(), &scene()).unwrap(), b"Software", b"x", 1 << 20).unwrap();
    for (name, bytes) in [("photo.png", png()), ("second.png", second)] {
        let (problem, refusal, words) = refusal(&budget, &dir.write(name, &bytes));
        assert_eq!((problem, refusal), (OpenProblem::NotAPackage, Some(ImportRefusal::Refused)), "{name}");
        assert_eq!(words, "This picture holds no scene or diagram to open. To use it, open or make a drawing and choose Insert > Pictures.");
        assert!(scenejsonfile::read_unattended(&bytes, name).unwrap().is_none());
    }
    assert!(scenejsonfile::read_unattended(SVG, "picture.svg").unwrap().is_none());
    let mut s = Session::with_budget(budget.clone());
    let answer = run(&mut s, "file.open", json!({"path":dir.write("picture.svg", SVG)}));
    assert_eq!(answer["file"]["variant"], "svg", "a plain SVG opens as a picture, as before");
}

/// The scene of a picture is read whatever the picture's own size and pixels are.
#[test]
fn a_large_or_cut_png_still_gives_its_scene() {
    let budget = Budget::private();
    let _entered = budget.enter();
    let whole = carrier::png(&png(), &scene()).unwrap();
    let mut large = whole.clone();
    large.resize(diacraft_render::limits::MAX_PICTURE_BYTES + 1, 0);
    let pixels = whole.windows(4).position(|chunk| chunk == b"IDAT").unwrap();
    for bytes in [large.as_slice(), &whole[..pixels - 4]] {
        let (doc, _) = scenejsonfile::read_unattended(bytes, "scene.png").unwrap().unwrap();
        assert!(doc.first_foreground_page().unwrap().shapes.iter().all(|s| s.foreign.is_none()));
    }
}
