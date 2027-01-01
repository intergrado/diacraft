//! A drawing kept in `.diacraft` keeps the PNG that a file held beside its picture: the picture that is shown is the same before the save, after it,
//! when it is opened, when what opened is saved as another format, and after a copy. Every file here is built in code.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::picture::webp_2x2;
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::io::across::across::png;
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, part_bytes};
use crate::{blank_session, run};

/// An SVG with a feature that DiaCraft does not draw: a picture inside it.
const UNDRAWN_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><image width="4" height="4" href="x.png"/></svg>"#;

/// An SVG that stops in the middle of an element.
const CUT_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="4""#;

/// An SVG with a filter, which DiaCraft does not draw.
const FILTERED_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><filter id="f"><feGaussianBlur stdDeviation="1"/></filter><rect width="40" height="20" filter="url(#f)"/></svg>"#;

/// One picture: its bytes, and the PNG that stands for it with whether a file held it.
type Shown = (Vec<u8>, Option<(Vec<u8>, bool)>);

/// The pictures that a file held with a PNG beside them, with each file's name and media type.
fn cases() -> [(&'static str, Vec<u8>, &'static str, &'static str); 3] {
    [
        ("an SVG with a picture in it", UNDRAWN_SVG.to_vec(), "svg", "image/svg+xml"),
        ("an SVG that is cut short", CUT_SVG.to_vec(), "svg", "image/svg+xml"),
        ("a WebP", webp_2x2(), "webp", "image/webp"),
    ]
}

/// An `.odg` drawing whose one frame holds `original` and, after it, the PNG `shown`.
fn source(original: &[u8], extension: &str, media_type: &str, shown: &[u8]) -> Vec<u8> {
    let image = |href: &str, media: &str| {
        format!(
            "<draw:image xlink:href=\"{href}\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\" draw:mime-type=\"{media}\"><text:p/></draw:image>"
        )
    };
    let frame = format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"Art\" svg:width=\"4cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"2cm\">{}{}</draw:frame>",
        image(&format!("Pictures/art.{extension}"), media_type),
        image("Pictures/art.png", "image/png")
    );
    Drawing::new().page(&frame).file(&format!("Pictures/art.{extension}"), original).file("Pictures/art.png", shown).bytes()
}

fn doc(s: &Session) -> &Document {
    s.document().expect("a drawing")
}

/// Every picture that the shapes of the pages and of the masters show, in order.
fn pictures(doc: &Document) -> Vec<Shown> {
    let mut out = Vec::new();
    let mut stack: Vec<&Arc<Shape>> = doc.masters.iter().flat_map(|m| m.shapes.iter()).collect();
    stack.extend(doc.pages.iter().flat_map(|p| p.shapes.iter()));
    while let Some(shape) = stack.pop() {
        stack.extend(shape.children.iter());
        if let Some(media) = shape.foreign.as_ref().and_then(|f| f.picture.as_ref()) {
            let stand_in = doc.stand_ins.png(media).map(|png| (png.bytes.to_vec(), doc.stand_ins.from_file(media)));
            out.push((media.bytes.to_vec(), stand_in));
        }
    }
    out
}

/// The one picture `original` with the PNG `shown` that a file held.
fn kept(original: &[u8], shown: &[u8]) -> Vec<Shown> {
    vec![(original.to_vec(), Some((shown.to_vec(), true)))]
}

fn opened(dir: &Dir, name: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": dir.path(name) }));
    s
}

/// The ID of the first page and of its first shape.
fn first_shape(s: &Session) -> (u32, u32) {
    let page = doc(s).pages.get(0).expect("a page");
    (page.id, page.shapes.get(0).expect("a shape").id)
}

/// The `.odg` of the undrawn SVG with the PNG of shade 10, opened.
fn undrawn(dir: &Dir) -> (Session, Vec<u8>) {
    let shown = png(10);
    (open_bytes_in(dir, "a.odg", &source(UNDRAWN_SVG, "svg", "image/svg+xml", &shown)), shown)
}

#[test]
fn a_diacraft_copy_keeps_the_png_that_the_file_held() {
    for (what, original, extension, media_type) in cases() {
        let dir = Dir::new();
        let shown = png(10);
        let mut s = open_bytes_in(&dir, "a.odg", &source(&original, extension, media_type, &shown));
        assert_eq!(pictures(doc(&s)), kept(&original, &shown), "{what}: as opened");
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
        assert_eq!(pictures(doc(&s)), kept(&original, &shown), "{what}: after the save");
        let mut native = opened(&dir, "a.diacraft");
        assert_eq!(pictures(doc(&native)), kept(&original, &shown), "{what}: the .diacraft copy opened");
        for name in ["b.odg", "b.vsdx"] {
            run(&mut native, "file.save_as", json!({ "path": dir.path(name) }));
            assert_eq!(pictures(doc(&opened(&dir, name))), kept(&original, &shown), "{what}: saved as {name}");
        }
    }
}

/// Bytes that are no SVG at all, under an SVG's name: the frame shows the PNG, which is the picture then, and it stays so.
#[test]
fn a_frame_whose_first_picture_is_no_picture_shows_the_png_in_a_diacraft_copy_too() {
    let dir = Dir::new();
    let shown = png(10);
    let mut s = open_bytes_in(&dir, "a.odg", &source(b"this is no picture", "svg", "image/svg+xml", &shown));
    let as_opened = pictures(doc(&s));
    assert_eq!(as_opened, [(shown.clone(), None)]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let mut native = opened(&dir, "a.diacraft");
    assert_eq!(pictures(doc(&native)), as_opened);
    run(&mut native, "file.save_as", json!({ "path": dir.path("b.odg") }));
    assert_eq!(pictures(doc(&opened(&dir, "b.odg"))), as_opened);
}

#[test]
fn a_shape_deleted_and_undone_keeps_the_png_in_a_diacraft_copy() {
    let dir = Dir::new();
    let (mut s, shown) = undrawn(&dir);
    let (page, id) = first_shape(&s);
    run(&mut s, "shape.delete", json!({ "ids": [id], "page": page }));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    assert_eq!(pictures(doc(&opened(&dir, "a.diacraft"))), kept(UNDRAWN_SVG, &shown));
}

#[test]
fn a_recovery_copy_keeps_the_png() {
    let dir = Dir::new();
    let (mut s, shown) = undrawn(&dir);
    let (page, id) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({ "id": id, "page": page, "cell": "PinX", "formula": "3" }));
    let capture = s.recovery_capture().expect("a drawing with a change gives a copy");
    let path = dir.path("copy.diacraft");
    capture.write(Path::new(&path)).expect("the copy is written");
    let mut back = blank_session();
    back.accept_recovery(diacraft_engine::recovery::read(Path::new(&path)).expect("the copy reads")).expect("the copy opens");
    assert_eq!(pictures(doc(&back)), kept(UNDRAWN_SVG, &shown));
}

#[test]
fn a_drawing_made_from_a_template_keeps_the_png() {
    let dir = Dir::new();
    let (mut s, shown) = undrawn(&dir);
    run(&mut s, "file.save_as", json!({ "path": dir.path("card.diacraft-template") }));
    assert_eq!(pictures(doc(&opened(&dir, "card.diacraft-template"))), kept(UNDRAWN_SVG, &shown));
}

#[test]
fn a_copy_pasted_into_another_drawing_keeps_the_png() {
    let dir = Dir::new();
    let (mut s, shown) = undrawn(&dir);
    let (page, id) = first_shape(&s);
    run(&mut s, "edit.copy", json!({ "ids": [id], "page": page }));
    let fragment = fragment_of(&s);
    let mut other = blank_session();
    paste_from(&mut other, &fragment);
    assert_eq!(pictures(doc(&other)), kept(UNDRAWN_SVG, &shown), "pasted");
    run(&mut other, "edit.undo", json!({}));
    run(&mut other, "edit.redo", json!({}));
    run(&mut other, "file.save_as", json!({ "path": dir.path("pasted.diacraft") }));
    assert_eq!(pictures(doc(&opened(&dir, "pasted.diacraft"))), kept(UNDRAWN_SVG, &shown), "undone, redone, saved and opened");
}

/// A stencil of DiaCraft's own, `badges.diacraft-stencil`, whose master `Badge` is made from the shape of the undrawn SVG with its PNG.
fn badges(dir: &Dir) -> Vec<u8> {
    let (mut s, shown) = undrawn(dir);
    let (page, id) = first_shape(&s);
    let mine = run(&mut s, "stencil.new", json!({}))["id"].as_str().expect("an id").to_owned();
    run(&mut s, "master.from_shapes", json!({ "stencil": mine, "page": page, "shapes": [id], "name": "Badge" }));
    run(&mut s, "stencil.save_as", json!({ "stencil": mine, "path": dir.path("badges.diacraft-stencil") }));
    shown
}

/// An `.odg` drawing whose one frame holds the undrawn SVG, with `shown` after it where there is one: else DiaCraft draws what stands for it.
fn holding(dir: &Dir, name: &str, shown: Option<&[u8]>) -> Session {
    let bytes = match shown {
        Some(shown) => source(UNDRAWN_SVG, "svg", "image/svg+xml", shown),
        None => {
            let frame = concat!(
                "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" svg:width=\"4cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"2cm\">",
                "<draw:image xlink:href=\"Pictures/art.svg\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\" draw:mime-type=\"image/svg+xml\">",
                "<text:p/></draw:image></draw:frame>"
            );
            Drawing::new().page(frame).file("Pictures/art.svg", UNDRAWN_SVG).bytes()
        }
    };
    open_bytes_in(dir, name, &bytes)
}

/// A master made from the shape goes into a stencil of DiaCraft's own, and comes back to a drawing by a drop and by a paste of the master.
#[test]
fn a_master_of_a_diacraft_stencil_brings_the_png() {
    let dir = Dir::new();
    let shown = badges(&dir);
    let stencil = |s: &mut Session| -> Value { run(s, "stencil.open", json!({ "path": dir.path("badges.diacraft-stencil") })) };
    let expected = kept(UNDRAWN_SVG, &shown);

    let mut dropped = blank_session();
    stencil(&mut dropped);
    let page = doc(&dropped).pages.get(0).expect("a page").id;
    run(&mut dropped, "shape.drop", json!({ "master": "Badge", "stencil": "file-1", "page": page, "x": 3.0, "y": 3.0 }));
    let all = pictures(doc(&dropped));
    assert!(!all.is_empty() && all.iter().all(|p| *p == expected[0]), "dropped: {all:?}");

    let mut pasted = blank_session();
    stencil(&mut pasted);
    run(&mut pasted, "stencil.copy", json!({ "masters": [{ "master": "Badge", "stencil": "file-1" }], "page": page }));
    run(&mut pasted, "edit.paste", json!({ "page": page }));
    let all = pictures(doc(&pasted));
    assert!(!all.is_empty() && all.iter().all(|p| *p == expected[0]), "copied from the stencil and pasted: {all:?}");
}

/// A picture that arrives with a PNG never changes what a picture of the drawing shows, though the two hold the same bytes: each has its own, and a `.diacraft` file
/// keeps both.
#[test]
fn a_paste_leaves_the_pictures_of_the_drawing_as_they_are() {
    let dir = Dir::new();
    let (mut s, arriving) = undrawn(&dir);
    let (page, id) = first_shape(&s);
    run(&mut s, "edit.copy", json!({ "ids": [id], "page": page }));
    let fragment = fragment_of(&s);
    let other = png(200);
    for (name, own) in [("bare.odg", None), ("other.odg", Some(other.as_slice()))] {
        let mut target = holding(&dir, name, own);
        let before = pictures(doc(&target));
        assert_eq!(before.len(), 1, "{name}: one picture");
        paste_from(&mut target, &fragment);
        let both = [before[0].clone(), (UNDRAWN_SVG.to_vec(), Some((arriving.clone(), true)))];
        let after = pictures(doc(&target));
        assert!(after.len() == 2 && both.iter().all(|p| after.contains(p)), "{name}: pasted");
        run(&mut target, "file.save_as", json!({ "path": dir.path("after.diacraft") }));
        let after = pictures(doc(&opened(&dir, "after.diacraft")));
        let kept_in_a_copy = |p: &Shown| p.1.as_ref().is_some_and(|(_, from_file)| *from_file);
        assert!(after.len() == 2 && both.iter().filter(|p| kept_in_a_copy(p)).all(|p| after.contains(p)), "{name}: saved and opened");
    }
}

#[test]
fn a_drop_from_a_stencil_leaves_the_pictures_of_the_drawing_as_they_are() {
    let dir = Dir::new();
    let arriving = badges(&dir);
    let mut target = holding(&dir, "bare.odg", None);
    let before = pictures(doc(&target));
    assert_eq!(before.len(), 1, "one picture");
    run(&mut target, "stencil.open", json!({ "path": dir.path("badges.diacraft-stencil") }));
    let page = doc(&target).pages.get(0).expect("a page").id;
    run(&mut target, "shape.drop", json!({ "master": "Badge", "stencil": "file-1", "page": page, "x": 3.0, "y": 3.0 }));
    let came = (UNDRAWN_SVG.to_vec(), Some((arriving, true)));
    let after = pictures(doc(&target));
    assert!(after.contains(&before[0]), "the drawing's own picture shows what it showed: {after:?}");
    assert!(after.len() > 1 && after.iter().all(|p| *p == before[0] || *p == came), "dropped: {after:?}");
}

/// The characters of the text of the first shape.
fn words(s: &Session) -> String {
    let shape = doc(s).pages.get(0).and_then(|p| p.shapes.get(0)).expect("a shape");
    let parts = shape.text.iter().flat_map(|text| text.parts.iter());
    parts.filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// A PNG before an SVG that is not drawn is the picture shown, and the SVG's words are the shape's: by way of a `.diacraft` copy into a new `.odg` both images are still there and the words
/// stand in the SVG.
#[test]
fn a_png_shown_for_an_svg_that_is_not_drawn_keeps_its_words_by_way_of_a_diacraft_copy() {
    let dir = Dir::new();
    let shown = png(10);
    let frame = concat!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" svg:width=\"4cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"2cm\">",
        "<draw:image xlink:href=\"Pictures/art.png\" draw:mime-type=\"image/png\"/>",
        "<draw:image xlink:href=\"Pictures/art.svg\" draw:mime-type=\"image/svg+xml\"><text:p>Valve</text:p></draw:image></draw:frame>"
    );
    let bytes = Drawing::new().page(frame).file("Pictures/art.png", &shown).file("Pictures/art.svg", FILTERED_SVG).bytes();
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let as_opened = pictures(doc(&s));
    assert_eq!(as_opened, [(shown.clone(), None)], "as opened");
    assert_eq!(words(&s), "Valve", "as opened");
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let mut native = opened(&dir, "a.diacraft");
    run(&mut native, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let content = String::from_utf8(part_bytes(&dir.read("b.odg"), "content.xml").expect("a content part")).expect("its text");
    let images: Vec<&str> = content.split("<draw:image").skip(1).collect();
    assert_eq!(images.len(), 2, "{content}");
    assert!(!images[0].contains("Valve") && images[1].contains("Valve"), "the words stand in the SVG: {content}");
    let again = opened(&dir, "b.odg");
    assert_eq!((pictures(doc(&again)), words(&again)), (as_opened, "Valve".to_owned()), "opened again");
}
