//! The pictures of the masters a copy brings: each held once however many masters show it, compared by its bytes, and charged to what a drawing may hold of pictures.

use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Master, Media, RawAttrs, Shape, ShapeList, ShapeType};

use super::super::{Copying, Identity, NotBrought, Refusal, bring_master};
use super::master;
use crate::draw::pictures::{MAX_DRAWING_MEDIA_BYTES, distinct};

const MIB: usize = 1024 * 1024;

fn media(part: &str, bytes: Vec<u8>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(part), content_type: Arc::from("image/png"), bytes: Arc::from(bytes) })
}

/// A shape that shows `picture` and names the relationship `rId1` of its file for it.
fn showing(picture: &Arc<Media>) -> Shape {
    let foreign = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]),
        rel_id: Some(Arc::from("rId1")),
        picture: Some(Arc::clone(picture)),
        ..ForeignData::default()
    };
    Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::new(5) }
}

/// The master `id` called `name`, without a GUID, whose one shape is `shape`.
fn holding(id: u32, name: &str, shape: Shape) -> Master {
    let mut m = master(id, name, None, None);
    m.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    m
}

fn file_of(masters: Vec<Master>) -> Document {
    super::doc_with(masters)
}

/// The picture the first shape of the master `id` of `doc` shows.
fn shown_by(doc: &Document, id: u32) -> Arc<Media> {
    let shape = Arc::clone(doc.master(id).unwrap().shapes.get(0).unwrap());
    Arc::clone(shape.foreign.as_ref().unwrap().picture.as_ref().unwrap())
}

/// A drawing whose masters show `mib` pictures of 1 MiB. They share their bytes, so that the test holds 1 MiB of them, and the drawing counts each.
fn drawing_with(mib: u32) -> Document {
    let bytes: Arc<[u8]> = Arc::from(vec![7; MIB]);
    let shapes = (0..mib)
        .map(|n| {
            let part = Arc::from(format!("media/held{n}.png").as_str());
            let mut shape = showing(&Arc::new(Media { part, content_type: Arc::from("image/png"), bytes: Arc::clone(&bytes) }));
            shape.id = n + 1;
            Arc::new(shape)
        })
        .collect();
    let mut m = master(1, "Held", None, None);
    m.shapes = ShapeList::from_vec(shapes);
    file_of(vec![m])
}

#[test]
fn a_picture_of_many_masters_is_held_once_and_read_once() {
    const MASTERS: u32 = 500;
    let picture = media("/m/image1.png", vec![3; 40_000]);
    let from = file_of((1..=MASTERS).map(|n| holding(n, &format!("Photo {n}"), showing(&picture))).collect());
    // The drawing holds a picture of as many bytes, so that the hashes are asked for.
    let mut doc = file_of(vec![holding(1, "Mine", showing(&media("media/image1.png", vec![4; 40_000])))]);
    crate::tally::draw::reset();
    let mut copying = Copying::of_masters();
    let ids: Vec<u32> = (0..from.masters.len()).map(|at| copying.bring(&mut doc, &from, at, Identity::within(&from, at)).unwrap().id).collect();
    assert_eq!(ids.len(), MASTERS as usize);
    assert!(crate::tally::draw::pictures_hashed() <= 2, "{} hashes of two pictures", crate::tally::draw::pictures_hashed());
    let held = distinct(&doc).unwrap();
    assert_eq!(held.len(), 2, "the drawing's own picture and the one brought");
    let own = shown_by(&doc, ids[0]);
    assert!(ids.iter().all(|id| Arc::ptr_eq(&shown_by(&doc, *id), &own)), "one picture for all of them");
    assert!(Arc::ptr_eq(&own.bytes, &picture.bytes), "its bytes are shared with the stencil's, not copied");
    assert!(own.part.starts_with("media/image2."), "a name no picture of the drawing has: {}", own.part);
    let shape = Arc::clone(doc.master(ids[0]).unwrap().shapes.get(0).unwrap());
    assert_eq!(shape.foreign.as_ref().unwrap().rel_id, None, "the relationship was the stencil's");
}

#[test]
fn two_parts_of_the_same_bytes_and_a_picture_the_drawing_has_are_one() {
    let red = || vec![9; 300];
    let from = file_of(vec![
        holding(1, "One", showing(&media("/m/image1.png", red()))),
        holding(2, "Two", showing(&media("/m/image2.png", red()))),
        holding(3, "Three", showing(&media("/m/image3.png", vec![8; 300]))),
    ]);
    let mut doc = file_of(vec![holding(1, "Mine", showing(&media("media/image1.png", red())))]);
    let mine = shown_by(&doc, 1);
    // One command each, so nothing is remembered between them.
    let ids: Vec<u32> = (0..3).map(|at| bring_master(&mut doc, &from, at, Identity::within(&from, at)).unwrap().id).collect();
    assert!(Arc::ptr_eq(&shown_by(&doc, ids[0]), &mine) && Arc::ptr_eq(&shown_by(&doc, ids[1]), &mine));
    assert_eq!(distinct(&doc).unwrap().len(), 2, "the third has other bytes");
}

#[test]
fn masters_alike_but_for_their_picture_are_two_and_the_same_picture_twice_is_one() {
    let from = file_of(vec![
        holding(1, "Photo", showing(&media("/m/image1.png", vec![1; 64]))),
        holding(2, "Photo", showing(&media("/m/image2.png", vec![2; 64]))),
        holding(3, "Photo", showing(&media("/m/image3.png", vec![1; 64]))),
    ]);
    for together in [true, false] {
        let mut doc = Document::new_blank();
        let mut copying = Copying::of_masters();
        let brought: Vec<_> = (0..3)
            .map(|at| {
                let identity = Identity::within(&from, at);
                let brought = if together { copying.bring(&mut doc, &from, at, identity) } else { bring_master(&mut doc, &from, at, identity) };
                brought.unwrap()
            })
            .collect();
        assert_eq!(brought.iter().map(|b| b.added).collect::<Vec<_>>(), [true, true, false], "in one copy: {together}");
        assert_ne!(brought[0].id, brought[1].id);
        assert_eq!(brought[0].id, brought[2].id);
        assert_eq!(doc.masters.len(), 2);
    }
}

/// A drawing saved and opened names a part and a relationship for the picture, and says how a bitmap is compressed: the master is the same one.
#[test]
fn the_master_of_a_drawing_that_was_saved_is_found_again() {
    let from = file_of(vec![holding(1, "Photo", showing(&media("/m/image1.png", vec![1; 64])))]);
    let mut read = showing(&media("/m/media/image4.png", vec![1; 64]));
    read.foreign = Some(Arc::new(ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap"), ("CompressionType", "PNG")]),
        rel_id: Some(Arc::from("rId9")),
        ..(**read.foreign.as_ref().unwrap()).clone()
    }));
    let mut doc = file_of(vec![holding(12, "Photo", read)]);
    let brought = bring_master(&mut doc, &from, 0, Identity::within(&from, 0)).unwrap();
    assert_eq!((brought.id, brought.added), (12, false));
}

#[test]
fn a_picture_past_what_a_drawing_may_hold_changes_nothing_and_says_so() {
    let limit = u32::try_from(MAX_DRAWING_MEDIA_BYTES / MIB as u64).unwrap();
    let mut doc = drawing_with(limit - 1);
    let before = doc.clone();
    let from = file_of(vec![holding(1, "Photo", showing(&media("/m/image1.png", vec![1; MIB + 1])))]);
    let refused = bring_master(&mut doc, &from, 0, Identity::within(&from, 0)).unwrap_err();
    let Refusal::Picture(words) = refused else { panic!("{refused:?}") };
    assert!(words.contains(&format!("{limit} MiB")), "{words}");
    // Not `assert_eq!`: a failure would print 512 MiB of bytes.
    assert!(doc == before, "the drawing is as it was");
    // One byte less than the room there is, shown by many masters, is charged once and fits.
    let picture = media("/m/image1.png", vec![1; MIB - 1]);
    let from = file_of((1..=500).map(|n| holding(n, &format!("Photo {n}"), showing(&picture))).collect());
    let mut copying = Copying::of_masters();
    for at in 0..from.masters.len() {
        copying.bring(&mut doc, &from, at, Identity::within(&from, at)).unwrap();
    }
    assert_eq!(doc.masters.len(), 501);
}

#[test]
fn a_master_with_a_picture_and_an_object_is_refused_for_the_object() {
    let picture = media("/m/image1.png", vec![1; 64]);
    let mut object = showing(&picture);
    object.id = 6;
    let attrs = RawAttrs::from_pairs([("ForeignType", "Object"), ("ObjectType", "33280")]);
    object.foreign = Some(Arc::new(ForeignData { attrs, ..(**object.foreign.as_ref().unwrap()).clone() }));
    let mut both = master(1, "Both", None, None);
    both.shapes = ShapeList::from_vec(vec![Arc::new(showing(&picture)), Arc::new(object)]);
    let from = file_of(vec![both]);
    let mut doc = Document::new_blank();
    assert_eq!(bring_master(&mut doc, &from, 0, Identity::within(&from, 0)), Err(Refusal::Holds(NotBrought::Object, 1)));
    assert_eq!(doc, Document::new_blank());
}

/// An SVG or a WebP picture is written with a PNG that stands for it, which the drawing draws when the picture comes in.
#[test]
fn an_svg_picture_comes_with_the_png_that_stands_for_it() {
    let svg = Arc::new(Media {
        part: Arc::from("/m/image1.svg"),
        content_type: Arc::from("image/svg+xml"),
        bytes: Arc::from(diacraft_testkit::picture::SVG_RED),
    });
    let from = file_of(vec![holding(1, "Badge", crate::stencil::picture_shape(5, (0.5, 0.5), (1.0, 1.0), "Bitmap", Arc::clone(&svg)))]);
    let mut doc = Document::new_blank();
    let brought = bring_master(&mut doc, &from, 0, Identity::within(&from, 0)).unwrap();
    let own = shown_by(&doc, brought.id);
    assert_eq!(own.bytes, svg.bytes);
    assert!(doc.stand_ins.png(&own).is_some_and(|png| png.bytes.starts_with(b"\x89PNG")), "the drawing has a PNG for it");
}
