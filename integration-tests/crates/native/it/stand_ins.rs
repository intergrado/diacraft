//! The stand-in of a picture in a package: the PNG that a file held beside a picture that a program may not be able to draw. It goes with the picture; a
//! stand-in that was drawn from the picture is a cache and does not.

use std::sync::Arc;

use diacraft_doc::standin::StandIns;
use diacraft_doc::{Document, Media, Page, ShapeList};
use diacraft_native::ReadNote;

use crate::util::{drawing_of, entries, entry, open_ok, package, png, rebuilt, refused, typed_picture, write_doc};

/// An SVG with a feature that DiaCraft does not draw (a picture inside it).
const SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="4" height="4"><image width="4" height="4" href="x.png"/></svg>"#;

const OTHER_SVG: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="8" height="8"><image width="8" height="8" href="x.png"/></svg>"#;

const STAND_IN_PART: &str = "media/image2.png";

/// The picture of the shape `at` of the first page.
fn picture_at(doc: &Document, at: usize) -> Arc<Media> {
    let page = doc.pages.get(0).expect("a page");
    let shape = page.shapes.get(at).expect("a shape");
    Arc::clone(shape.foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture"))
}

/// A drawing of one page that shows each of `pictures` as an SVG, with `stand_in` standing for each.
fn drawing(pictures: &[&[u8]], stand_in: &Arc<[u8]>, from_file: bool) -> Document {
    let mut page = Page::new(1, "Page-1");
    page.shapes = ShapeList::from_vec(
        pictures
            .iter()
            .enumerate()
            .map(|(i, bytes)| Arc::new(typed_picture(u32::try_from(i).expect("few") + 1, "image/svg+xml", &Arc::from(*bytes))))
            .collect(),
    );
    let mut doc = drawing_of(vec![page]);
    let media = Arc::new(Media { part: Arc::from(STAND_IN_PART), content_type: Arc::from("image/png"), bytes: Arc::clone(stand_in) });
    for at in 0..pictures.len() {
        let original = picture_at(&doc, at);
        doc.stand_ins.insert(original, Arc::clone(&media), from_file);
    }
    doc
}

/// The page part of `bytes` with `from` replaced by `to`: the text must be there once, so that a change of the writer cannot make a test pass by changing nothing.
fn page_changed(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    package(&rebuilt(bytes, |name, content| {
        if name != "pages/page1.xml" {
            return Some(content);
        }
        let text = String::from_utf8(content).expect("the page part is text");
        assert_eq!(text.matches(from).count(), 1, "the page part holds {from} once: {text}");
        Some(text.replacen(from, to, 1).into_bytes())
    }))
}

/// The package of one SVG picture with its stand-in, as written now.
fn written() -> Vec<u8> {
    write_doc(&drawing(&[SVG], &png(9, 40), true))
}

fn stand_in_element() -> String {
    format!("<diacraft:stand-in part=\"{STAND_IN_PART}\" blob=\"1\"/>")
}

#[test]
fn a_stand_in_that_a_file_held_comes_back_as_one_that_a_file_held() {
    let shown = png(9, 40);
    let bytes = write_doc(&drawing(&[SVG], &shown, true));
    let (back, opened) = open_ok(&bytes);
    let original = picture_at(&back, 0);
    let stand_in = back.stand_ins.png(&original).expect("the stand-in comes back");
    assert_eq!((&*stand_in.part, &*stand_in.content_type), (STAND_IN_PART, "image/png"));
    assert_eq!(stand_in.bytes, shown);
    assert!(back.stand_ins.from_file(&original), "and is one that a file held");
    assert_eq!(*original.bytes, *SVG, "the picture is as it was");
    assert_eq!(opened.notes, Vec::<ReadNote>::new());
    assert_eq!(opened.format, (1, 3));
    assert_eq!(entry(&write_doc(&back), "pages/page1.xml"), entry(&bytes, "pages/page1.xml"), "and a save of it writes the same page");
}

#[test]
fn a_stand_in_that_was_drawn_from_the_picture_is_not_written() {
    let drawn = write_doc(&drawing(&[SVG], &png(9, 40), false));
    let mut plain = drawing(&[SVG], &png(9, 40), false);
    plain.stand_ins = StandIns::default();
    assert_eq!(drawn, write_doc(&plain));
    assert!(open_ok(&drawn).0.stand_ins.is_empty());
}

#[test]
fn one_png_that_stands_for_two_pictures_is_stored_once() {
    let shown = png(9, 40);
    let bytes = write_doc(&drawing(&[SVG, OTHER_SVG], &shown, true));
    let held = entries(&bytes).iter().filter(|(_, content)| **content == *shown).count();
    assert_eq!(held, 1);
    let (back, _) = open_ok(&bytes);
    for at in 0..2 {
        let original = picture_at(&back, at);
        assert_eq!(back.stand_ins.png(&original).map(|m| Arc::clone(&m.bytes)), Some(Arc::clone(&shown)), "picture {at}");
    }
}

#[test]
fn a_second_stand_in_of_a_picture_is_not_read() {
    let second = stand_in_element().replace(STAND_IN_PART, "media/other.png");
    let element = stand_in_element();
    let bytes = page_changed(&written(), &element, &format!("{element}{second}"));
    let (back, opened) = open_ok(&bytes);
    let original = picture_at(&back, 0);
    assert_eq!(back.stand_ins.png(&original).map(|m| m.part.to_string()), Some(STAND_IN_PART.to_owned()));
    assert_eq!(opened.notes, [ReadNote::Unknown { count: 1 }]);
}

#[test]
fn a_stand_in_with_no_picture_to_stand_for_is_not_read() {
    let picture = r#"<diacraft:picture part="media/x" type="image/svg+xml" blob="0"/>"#;
    let (back, opened) = open_ok(&page_changed(&written(), picture, ""));
    assert!(back.stand_ins.is_empty());
    assert!(opened.notes.contains(&ReadNote::Unknown { count: 1 }), "{:?}", opened.notes);
}

#[test]
fn a_stand_in_that_is_no_png_is_not_read() {
    let element = stand_in_element();
    let bytes = page_changed(&written(), &element, &element.replace("blob=\"1\"", "blob=\"0\""));
    let (back, opened) = open_ok(&bytes);
    assert!(back.stand_ins.is_empty());
    assert!(opened.notes.contains(&ReadNote::Unknown { count: 1 }), "{:?}", opened.notes);
}

#[test]
fn a_stand_in_whose_bytes_are_lost_is_noted_and_the_picture_stays() {
    let bytes = package(&rebuilt(&written(), |name, content| (name != "blobs/1.png").then_some(content)));
    let (back, opened) = open_ok(&bytes);
    assert_eq!(*picture_at(&back, 0).bytes, *SVG);
    assert!(back.stand_ins.is_empty());
    assert_eq!(opened.notes, [ReadNote::PictureLost { count: 1 }]);
}

#[test]
fn a_stand_in_that_names_no_blob_refuses_the_file_as_a_picture_that_names_none_does() {
    let element = stand_in_element();
    let bytes = page_changed(&written(), &element, &element.replace(" blob=\"1\"", ""));
    refused(&bytes);
}
