//! A StarView picture pasted from another drawing: its part has the name and the media type of its kind, and the drawing saved as `.vsdx` or as `.odg` opens again with it.

#[path = "../../../../metafile/it/svm/build.rs"]
#[expect(dead_code, reason = "the builder of StarView files has more than this file reads; its other test files read the rest")]
mod build;

use std::sync::Arc;

use diacraft_doc::{Media, Owner, ShapeType};
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::support::odg_build::{Dir, Drawing, id_of, open_drawing};
use crate::{blank_session, run};

/// A red rectangle that fills the frame of the file.
fn starview() -> Vec<u8> {
    build::file(&[build::fill_color(0x00FF_0000), build::rect(0, 0, 400, 300)])
}

/// The page of a drawing whose picture frame `P` shows `Pictures/p.svm`.
fn frame() -> &'static str {
    "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"P\" svg:width=\"4cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\"><draw:image xlink:href=\"Pictures/p.svm\" xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"/></draw:frame>"
}

/// The picture of shape `id` of the first page.
fn picture_of(s: &Session, id: u32) -> Arc<Media> {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), id).unwrap()).unwrap();
    Arc::clone(shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).expect("the shape has a picture"))
}

/// The picture of the drawing that holds one picture frame only.
fn only_picture(s: &Session) -> Arc<Media> {
    let d = doc(s);
    let shape = d.pages.get(0).unwrap().shapes.iter().find(|shape| shape.foreign.is_some()).expect("a picture shape");
    Arc::clone(shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref()).expect("the shape has a picture"))
}

/// The picture of the drawing that the file at `path` opens as.
fn reopened(path: &str) -> Arc<Media> {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    only_picture(&s)
}

#[test]
fn a_starview_picture_pasted_from_another_drawing_is_named_and_typed_as_one_and_saves_and_opens_again() {
    let svm = starview();
    let dir = Dir::new();
    let mut source = open_drawing(&dir, &Drawing::new().page(frame()).file("Pictures/p.svm", &svm));
    let id = id_of(source.document().unwrap(), 0, "P");
    run(&mut source, "edit.copy", json!({"ids": [id]}));
    let fragment = source.clipboard_fragment().unwrap().unwrap().fragment;

    let mut s = blank_session();
    s.receive_clipboard(ClipboardOffer::Shapes(&fragment)).unwrap();
    let pasted = run(&mut s, "edit.paste", json!({}));
    let pasted_id = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    let media = picture_of(&s, pasted_id);
    assert_eq!(&*media.bytes, &svm[..]);
    assert!(media.part.ends_with(".svm"), "{}", media.part);
    assert_eq!(&*media.content_type, "image/x-svm");

    let (vsdx, odg, odg_from_vsdx) = (dir.path("out.vsdx"), dir.path("out.odg"), dir.path("again.odg"));
    run(&mut s, "file.save_as", json!({"path": vsdx}));
    run(&mut s, "file.save_as", json!({"path": odg}));

    let kept = reopened(&odg);
    assert_eq!(&*kept.bytes, &svm[..], "the .odg gives back the picture it was pasted with");
    assert!(kept.part.ends_with(".svm"), "{}", kept.part);
    assert_eq!(&*kept.content_type, "image/x-svm");

    // A `.vsdx` reader gives a picture that it cannot draw no media type of its kind. The bytes still tell it: an `.odg` saved from there names the part for it.
    let mut from_vsdx = Session::isolated();
    run(&mut from_vsdx, "file.open", json!({"path": vsdx}));
    assert_eq!(&*only_picture(&from_vsdx).bytes, &svm[..], "the .vsdx gives back the picture it was pasted with");
    run(&mut from_vsdx, "file.save_as", json!({"path": odg_from_vsdx}));
    let kept = reopened(&odg_from_vsdx);
    assert_eq!(&*kept.bytes, &svm[..]);
    assert!(kept.part.ends_with(".svm"), "{}", kept.part);

    // And it is a picture that Convert to Group takes apart, so that the words that list the kinds name it.
    let answer = run(&mut s, "shape.convert_to_group", json!({"ids": [pasted_id]}));
    assert_eq!(answer["converted"][0]["shapes"], 1, "{answer}");
    let d = doc(&s);
    let group = d
        .shape(
            &d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), u32::try_from(answer["converted"][0]["group"].as_u64().unwrap()).unwrap())
                .unwrap(),
        )
        .unwrap();
    assert_eq!(group.kind, ShapeType::Group);
}
