//! The pictures of a frame that holds more than one, when an undo brings the frame back after a save took it out of the file, and in a copy of it:
//! each has its element and its entry, at its place before or after the one that is shown.

use std::sync::Arc;

use diacraft_doc::{Document, RawNode, Shape};
use diacraft_odg::SaveNote;

use crate::package::flat::Flat;
use crate::read::shapes::shown_picture::{flat, gif, lettered, packaged, png};
use crate::write::package::write_picture::{entry_names, manifest_rows, picture, save};
use crate::write::plan::deleted_entries::{drawing, frame, image, without};
use crate::write::plan::write_core::{Open, PNG, open, open_bytes, part, part_bytes, shape_mut};

fn jpeg() -> Vec<u8> {
    vec![0xFF, 0xD8, 0xFF, 0xE0, 0, 16, b'J', b'F', b'I', b'F', 0]
}

fn svg() -> Vec<u8> {
    br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#.to_vec()
}

/// The start tags of the images of `content`, in order.
fn images(content: &str) -> Vec<&str> {
    content.split("<draw:image").skip(1).filter_map(|rest| rest.split('>').next()).collect()
}

/// The bytes that the images of the package `bytes` lead to, in order.
fn pictures(bytes: &[u8]) -> Vec<Vec<u8>> {
    let content = part(bytes, "content.xml");
    images(&content)
        .into_iter()
        .map(|tag| part_bytes(bytes, tag.split("xlink:href=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap()))
        .collect()
}

/// The file of `o` after a save of it as `doc`, and how many elements of the new shapes the note counts.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> (Open, usize) {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    let left = done.notes.iter().map(|note| if let SaveNote::NewShapeUnwritten { elements, .. } = note { *elements } else { 0 }).sum();
    (Open { bytes: done.bytes, doc: doc.clone(), index: done.index }, left)
}

/// The drawing of `o` without its shapes.
fn emptied(o: &Open) -> Document {
    let mut doc = o.doc.clone();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = Default::default();
    doc
}

/// `o` saved without its shapes, and then saved as it was read, with how many elements the note of that save counts. Another save is no edit.
#[track_caller]
fn there_and_back_with_note(o: &Open) -> (Open, usize) {
    let (gone, _) = saved(&emptied(o), o);
    assert_eq!(images(&part(&gone.bytes, "content.xml")).len(), 0);
    let (back, left) = saved(&o.doc, &gone);
    assert!(!save(&o.doc, &back.bytes, &back.index).unwrap().edited, "a second save is no edit");
    (back, left)
}

/// [`there_and_back_with_note`] of a frame that the save writes whole.
#[track_caller]
fn there_and_back(o: &Open) -> Open {
    let (back, left) = there_and_back_with_note(o);
    assert_eq!(left, 0);
    back
}

/// The drawing of `o` with a copy of its first shape beside it.
fn with_a_copy(o: &Open) -> Document {
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let copy = Shape { id: 90, name: Some("copy".into()), name_u: Some("copy".into()), ..Shape::clone(page.shapes.get(0).unwrap()) };
    page.shapes.push(Arc::new(copy));
    doc
}

#[test]
fn every_picture_of_a_frame_comes_back_with_its_element_and_its_entry() {
    let another = [png(), vec![9]].concat();
    // (Of the last, the second is shown: the letters of the first are in a font that no computer has.)
    for held in [vec![png(), another.clone()], vec![png(), jpeg()], vec![gif(), png(), jpeg()], vec![png(), svg()], vec![lettered(), png(), another]]
    {
        let o = open(&packaged(&held));
        let back = there_and_back(&o);
        assert_eq!(pictures(&back.bytes), held, "{}", part(&back.bytes, "content.xml"));
        let entries = |names: Vec<String>| names.into_iter().filter(|name| name.contains("Pictures/")).count();
        assert_eq!((entries(entry_names(&back.bytes)), entries(manifest_rows(&back.bytes))), (held.len(), held.len()));
        // Taken away again, they go as they went.
        let (gone, _) = saved(&emptied(&o), &back);
        assert!(!entry_names(&gone.bytes).iter().any(|name| name.starts_with("Pictures/")));
    }
}

/// The PNG that stands for an SVG picture is written beside it, once: the save writes an element of its own for it, and the note counts the one that the frame had.
#[test]
fn an_svg_picture_comes_back_with_the_one_png_that_stands_for_it() {
    for held in [vec![svg(), png()], vec![svg(), png(), jpeg()]] {
        let (back, left) = there_and_back_with_note(&open(&packaged(&held)));
        assert_eq!((left, pictures(&back.bytes)), (1, held), "{}", part(&back.bytes, "content.xml"));
    }
}

/// An image has the attributes it had, and what it holds.
#[test]
fn a_second_image_keeps_what_it_says() {
    let second = r#"<draw:image xlink:href="./Pictures/b.png" draw:mime-type="image/png" xml:id="i1"><text:p>under it</text:p></draw:image>"#;
    let files = [("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &[&PNG[..], &[1]].concat()[..])];
    let o = open(&drawing(&[frame("a", 2, &(image("Pictures/a.png") + second))], &files));
    let content = part(&there_and_back(&o).bytes, "content.xml");
    assert!(content.contains(second), "{content}");
}

/// The entry has its old name while nothing in the file has that.
#[test]
fn a_second_picture_whose_name_is_taken_has_another() {
    let second = [&PNG[..], &[1]].concat();
    let files = [("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &second[..])];
    let two = image("Pictures/a.png") + &image("Pictures/b.png");
    let o = open(&drawing(&[frame("a", 2, &two), frame("b", 6, &image("Pictures/b.png"))], &files));
    let (gone, _) = saved(&without(&o.doc, &["a"]), &o);
    let (back, left) = saved(&o.doc, &gone);
    assert_eq!((left, pictures(&back.bytes)), (0, vec![PNG.to_vec(), second.clone(), second]));
    assert!(!save(&o.doc, &back.bytes, &back.index).unwrap().edited);
}

/// A copy says no less than its original, and has no id of it. Two copies share their entries.
#[test]
fn a_copy_of_a_frame_has_its_other_pictures_too() {
    let second = [&PNG[..], &[1]].concat();
    let files = [("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &second[..])];
    let inside = image("Pictures/a.png") + r#"<draw:image xlink:href="Pictures/b.png" xml:id="i1"/>"#;
    let o = open(&drawing(&[frame("a", 2, &inside)], &files));
    let pair = [PNG.to_vec(), second];
    let mut doc = with_a_copy(&o);
    let (one, left) = saved(&doc, &o);
    assert_eq!((left, pictures(&one.bytes)), (0, [&pair[..]; 2].concat()));
    assert_eq!(part(&one.bytes, "content.xml").matches("xml:id=\"i1\"").count(), 1);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let third = Shape { id: 91, name: Some("third".into()), name_u: Some("third".into()), ..Shape::clone(page.shapes.get(1).unwrap()) };
    page.shapes.push(Arc::new(third));
    let (two, left) = saved(&doc, &o);
    assert_eq!((left, pictures(&two.bytes)), (0, [&pair[..]; 3].concat()));
    assert_eq!(entry_names(&two.bytes).len(), entry_names(&one.bytes).len());
}

/// The pictures of a flat drawing are in its markup, whatever their size.
#[test]
fn the_pictures_of_a_frame_of_a_flat_drawing_come_back() {
    for size in [1, 900_000] {
        let held = [png(), [png(), vec![7; size]].concat()];
        let file: Flat = flat(&held);
        let o = open_bytes(file.bytes());
        let (gone, _) = saved(&emptied(&o), &o);
        let (back, left) = saved(&o.doc, &gone);
        let kept =
            |bytes: &[u8]| open_bytes(bytes.to_vec()).doc.pages.get(0).unwrap().shapes.get(0).unwrap().ext.get().unwrap().odf.kept.kept.clone();
        assert_eq!((left, String::from_utf8_lossy(&back.bytes).matches("<office:binary-data").count()), (0, 2));
        assert!(kept(&back.bytes) == kept(&o.bytes));
    }
}

/// An image that leads out of the package has no entry, and one whose picture the drawing no longer holds is counted.
#[test]
fn an_image_that_the_drawing_holds_no_picture_of_is_linked_or_counted() {
    for link in ["../plan.svg", "https://example.org/plan.svg"] {
        let o = open(&drawing(&[frame("a", 2, &(image("Pictures/a.png") + &image(link)))], &[("Pictures/a.png", &PNG[..])]));
        let content = part(&there_and_back(&o).bytes, "content.xml");
        assert!(content.contains(&image(link)), "{content}");
    }
    // The picture that the frame `a` showed went with it.
    let second = [&PNG[..], &[1]].concat();
    let files = [("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &second[..])];
    let two = image("Pictures/b.png") + &image("Pictures/a.png");
    let o = open(&drawing(&[frame("a", 2, &image("Pictures/a.png")), frame("b", 6, &two)], &files));
    let (gone, _) = saved(&emptied(&o), &o);
    let (back, left) = saved(&without(&o.doc, &["a"]), &gone);
    assert_eq!((left, pictures(&back.bytes)), (1, vec![second]));
}

/// A frame that was given another picture shows that one alone: what stood beside the first is no picture of the same thing.
#[test]
fn a_frame_with_a_picture_of_its_own_choice_has_none_of_the_others() {
    let o = open(&packaged(&[svg(), png()]));
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let mut doc = o.doc.clone();
    shape_mut(&mut doc, 0, id).foreign = picture(id, "", (2.0, 2.0, 3.0, 2.0), &jpeg()).foreign;
    let (changed, _) = saved(&doc, &o);
    assert_eq!(pictures(&changed.bytes), [jpeg()]);
    let (back, left) = saved(&o.doc, &changed);
    assert_eq!((left, pictures(&back.bytes)), (1, vec![svg(), png()]));
}

/// A file with a broken link of its own takes no picture that is new to it, and takes those back that it had. One that hardly has anything but zeros is as large in the file as it is.
#[test]
fn a_second_picture_goes_back_into_a_file_that_takes_no_other() {
    let second = [&PNG[..], &vec![0; 3 << 20][..]].concat();
    let files = [("Pictures/a.png", &PNG[..]), ("Pictures/b.png", &second[..])];
    let two = image("Pictures/a.png") + &image("Pictures/b.png");
    let o = open(&drawing(&[frame("a", 2, &two), frame("c", 6, &image("Pictures/gone.png"))], &files));
    let (gone, _) = saved(&without(&o.doc, &["a"]), &o);
    let (back, left) = saved(&o.doc, &gone);
    assert_eq!((left, part_bytes(&back.bytes, "Pictures/a.png")), (0, PNG.to_vec()));
    assert!(part_bytes(&back.bytes, "Pictures/b.png") == second);
}

/// The drawing holds each picture that a frame does not show once, and the frame shows the one that it showed.
#[test]
fn a_frame_that_came_back_reads_as_it_did() {
    let o = open(&packaged(&[lettered(), png(), jpeg()]));
    let read = open_bytes(there_and_back(&o).bytes);
    let of = |doc: &Document| {
        let shape = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        let after: Vec<(u32, bool)> =
            shape.ext.get().unwrap().odf.kept.kept.iter().map(|placed| (placed.after, matches!(&placed.node, RawNode::Element(_)))).collect();
        (shape.foreign.as_ref().unwrap().picture.as_ref().map(|media| Arc::clone(&media.bytes)), after, doc.parts.iter().count())
    };
    assert_eq!(of(&read.doc), of(&o.doc));
}
