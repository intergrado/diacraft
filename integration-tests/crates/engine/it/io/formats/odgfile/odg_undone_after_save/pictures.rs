//! The pictures of a frame that holds more than one: DiaCraft shows the first that it can draw, and keeps the others with their entries of the package.

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;

use super::*;
use crate::io::across::across::png;
use crate::support::odg_build::{Drawing, GR1, content_of, open_drawing, part_bytes, part_names};

/// A picture of another program that DiaCraft does not draw.
const PLAN: &[u8] = b"%PDF-1.4 THE-PLAN-AS-A-PDF";
const SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#cc0000"/></svg>"##;

fn image(name: &str) -> String {
    format!(r#"<draw:image xlink:href="Pictures/{name}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#)
}

/// The frame called `name`, `x` cm from the left, that holds the pictures `names` of the package.
fn frame(name: &str, x: u32, names: &[&str]) -> String {
    let images: String = names.iter().map(|name| image(name)).collect();
    format!(
        r#"<draw:frame draw:style-name="gr1" draw:name="{name}" svg:width="4cm" svg:height="2cm" svg:x="{x}cm" svg:y="3cm">{images}</draw:frame>"#
    )
}

/// A drawing of `shapes` whose package holds `files`.
fn drawing(shapes: &str, files: &[(&str, &[u8])]) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto = GR1.to_owned();
    files.iter().fold(drawing.page(shapes), |drawing, (name, bytes)| drawing.file(&format!("Pictures/{name}"), bytes))
}

/// A frame of two PNG pictures, the second with an entry of its own name.
fn two() -> Drawing {
    drawing(&frame("F", 3, &["a.png", "b.png"]), &[("a.png", &png(77)), ("b.png", &png(120))])
}

/// The bytes of the pictures that the images of `file` lead to, of the pages and then of the background pages, in the order of the file.
fn pictures(file: &[u8]) -> Vec<Vec<u8>> {
    let parts = Parts::of(file);
    let images = |part: &El| -> Vec<Vec<u8>> {
        let of = outermost(part, "draw:image").into_iter().map(|el| part_bytes(file, attr(el, "xlink:href").unwrap()).unwrap_or_default());
        of.collect()
    };
    [images(&parts.content), images(&parts.styles)].concat()
}

/// How many entries of pictures the package `file` has.
fn entries(file: &[u8]) -> usize {
    part_names(file).iter().filter(|name| name.starts_with("Pictures/")).count()
}

/// Opens `file`, takes the shape 1 away and saves; then takes that back and saves, does it again and saves, and takes it back and saves. The pictures are in the file each time that the shape is, and
/// each of those saves has `notes` notes.
#[track_caller]
fn come_back(what: &str, file: &[u8], notes: usize) {
    let first = pictures(file);
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", file);
    run(&mut s, "shape.delete", json!({ "ids": [1] }));
    for turn in ["the undo", "the redo", "the undo of the redo"] {
        let is_back = turn != "the redo";
        assert!(pictures(&saved(&mut s, &dir, what)).len() < first.len() || !is_back, "{what}, before {turn}");
        run(&mut s, if is_back { "edit.undo" } else { "edit.redo" }, json!({}));
        let said = save(&mut s)["warnings"].as_array().map_or(0, Vec::len);
        assert_eq!(said, if is_back { notes } else { 0 }, "{what}, {turn}");
        let bytes = dir.read("a.odg");
        assert_eq!(pictures(&bytes) == first, is_back, "{what}, {turn}: {}", content_of(&bytes));
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        if is_back {
            assert_eq!(entries(&bytes), entries(file), "{what}, {turn}: each picture has one entry");
        }
    }
}

#[test]
fn every_picture_of_a_frame_comes_back() {
    let (a, b) = (png(77), png(120));
    come_back("two of one kind", &two().bytes(), 0);
    let files: [(&str, &[u8]); 4] = [("a.png", &a), ("b.png", &b), ("c.pdf", PLAN), ("d.svg", SVG)];
    for names in [
        &["a.png", "c.pdf"][..],
        &["c.pdf", "a.png"],
        &["d.svg", "a.png"],
        &["a.png", "d.svg"],
        &["d.svg", "a.png", "c.pdf"],
        &["a.png", "b.png", "c.pdf"],
    ] {
        let held: Vec<(&str, &[u8])> = files.iter().copied().filter(|(name, _)| names.contains(name)).collect();
        // The save writes a PNG of its own beside an SVG picture that the frame shows, and says that the element of the file's is gone.
        let notes = usize::from(names.starts_with(&["d.svg"]));
        come_back(&names.join(" and "), &drawing(&frame("F", 3, names), &held).bytes(), notes);
    }
}

/// The name of the entry is another's when the frame comes back: another frame has the picture too.
#[test]
fn a_picture_that_another_frame_has_too_comes_back() {
    let shapes = frame("F", 3, &["a.png", "b.png"]) + &frame("G", 9, &["b.png", "a.png"]);
    let file = drawing(&shapes, &[("a.png", &png(77)), ("b.png", &png(120))]).bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    run(&mut s, "shape.delete", json!({ "ids": [1] }));
    assert_eq!(pictures(&saved(&mut s, &dir, "one frame less")), [png(120), png(77)]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(pictures(&saved(&mut s, &dir, "the undo")), pictures(&file));
    // Both go, and both come back.
    run(&mut s, "shape.delete", json!({ "ids": [1, 2] }));
    let gone = saved(&mut s, &dir, "no frame");
    assert_eq!(entries(&gone), 0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(pictures(&saved(&mut s, &dir, "both again")), pictures(&file));
}

#[test]
fn a_copy_of_a_frame_has_all_its_pictures() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &two());
    run(&mut s, "shape.duplicate", json!({ "ids": [1] }));
    assert_eq!(pictures(&saved(&mut s, &dir, "a copy")), [png(77), png(120), png(77), png(120)]);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    run(&mut s, "edit.cut", json!({ "ids": [1] }));
    assert_eq!(pictures(&saved(&mut s, &dir, "the first is cut")), [png(77), png(120)]);
    run(&mut s, "edit.paste", json!({}));
    assert_eq!(pictures(&saved(&mut s, &dir, "and pasted")), [png(77), png(120), png(77), png(120)]);
}

/// A background page stands in `styles.xml`.
#[test]
fn a_copy_on_a_background_page_has_all_its_pictures() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &two().page(""));
    let second = s.document().unwrap().pages.get(1).unwrap().id;
    run(&mut s, "page.type", json!({ "page": second, "type": "background" }));
    save(&mut s);
    run(&mut s, "edit.copy", json!({ "ids": [1] }));
    run(&mut s, "edit.paste", json!({ "page": second }));
    let bytes = saved(&mut s, &dir, "on the background page");
    assert_eq!(pictures(&bytes), [png(77), png(120), png(77), png(120)], "{}", part_of(&bytes, "styles.xml"));
}

/// A flat drawing holds its pictures in its markup.
#[test]
fn the_pictures_of_a_flat_drawing_come_back() {
    let held =
        [png(77), png(120)].map(|bytes| format!("<draw:image><office:binary-data>{}</office:binary-data></draw:image>", STANDARD.encode(bytes)));
    let shape = frame("F", 3, &[]).replace("</draw:frame>", &format!("{}</draw:frame>", held.concat()));
    let file = drawing(&shape, &[]).flat_bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.fodg", &file);
    run(&mut s, "shape.delete", json!({ "ids": [1] }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(save(&mut s)["warnings"], json!([]));
    let text = String::from_utf8(dir.read("a.fodg")).unwrap().replace('\n', "");
    let of = |bytes: &[u8]| STANDARD.encode(bytes);
    let (a, b) = (text.find(&of(&png(77))), text.find(&of(&png(120))));
    assert!(a.is_some() && a < b, "{text}");
}

/// A file of many frames is saved again after an undo with work that the pictures cost, and no picture is held twice for the history.
#[test]
fn many_frames_that_share_a_second_picture_come_back_with_one_entry_of_it() {
    let shapes: String = (0..60).map(|at| frame(&format!("F{at}"), 1 + at % 15, &["a.png", "b.png"])).collect();
    let file = drawing(&shapes, &[("a.png", &png(77)), ("b.png", &png(120))]).bytes();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &file);
    run(&mut s, "shape.delete", json!({ "ids": (1..=60).collect::<Vec<u32>>() }));
    save(&mut s);
    run(&mut s, "edit.undo", json!({}));
    let bytes = saved(&mut s, &dir, "the undo");
    assert_eq!(pictures(&bytes), pictures(&file));
    assert_eq!(entries(&bytes), 2);
}
