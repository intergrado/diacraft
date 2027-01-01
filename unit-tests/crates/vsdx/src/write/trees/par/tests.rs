use std::sync::Arc;

use diacraft_doc::Shape;

use super::*;

fn parts() -> (Vec<u8>, Vec<u8>) {
    let ns = crate::ns::NS_2012;
    (format!("<PageContents xmlns=\"{ns}\"/>").into_bytes(), format!("<PageContents xmlns=\"{ns}\"><!-- two --></PageContents>").into_bytes())
}

fn job<'r>(root: &'static str, shapes: &'r ShapeList, connects: &'r Connects) -> Rewrite<'r> {
    Rewrite {
        part: "/visio/pages/page1.xml".to_owned(),
        root,
        shapes: (shapes, shapes),
        connects: (connects, connects),
        kept: (None, None),
        rels_made: false,
        anew: false,
    }
}

#[test]
fn a_worker_that_panics_is_an_error_of_the_save_in_words_and_the_parts_before_it_do_not_matter() {
    let (shapes, connects) = (ShapeList::default(), Connects::default());
    let ok = job("PageContents", &shapes, &connects);
    let bad = job("Panics", &shapes, &connects);
    let (empty, _) = parts();
    for threads in [2, 7, 31] {
        let work = [(&ok, empty.as_slice()), (&bad, empty.as_slice()), (&ok, empty.as_slice())];
        let error = patch_together(threads, &work).err();
        assert!(matches!(error, Some(WriteError::Worker(what)) if what.contains("patched a page")), "{threads} threads: {error:?}");
        let words = error.map(|e| e.to_string()).unwrap_or_default();
        assert!(words.contains("a worker thread of the save stopped"), "{words}");
    }
}

#[test]
fn parts_patched_together_come_back_in_the_order_they_were_given() {
    let (shapes, connects) = (ShapeList::default(), Connects::default());
    let ok = job("PageContents", &shapes, &connects);
    let (empty, noted) = parts();
    let (a, b) = (empty.as_slice(), noted.as_slice());
    let work = [(&ok, a), (&ok, b), (&ok, a), (&ok, b), (&ok, a)];
    let one = patch_together(1, &work).expect("patched");
    let many = patch_together(31, &work).expect("patched");
    assert_eq!(one, many);
    assert_eq!(one.len(), 5);
    assert_ne!(one.first(), one.get(1), "the two parts are not the same bytes");
}

/// The shapes of the ids `ids`, each one item of a part.
fn bare(ids: std::ops::RangeInclusive<u32>) -> ShapeList {
    ids.map(|id| Arc::new(Shape::new(id))).collect()
}

/// A page part whose `Shapes` holds `shapes`.
fn page(shapes: &str) -> Vec<u8> {
    format!("<PageContents xmlns=\"{}\"><Shapes>{shapes}</Shapes></PageContents>", crate::ns::NS_2012).into_bytes()
}

#[test]
fn a_part_is_charged_its_text_and_the_tree_of_its_largest_piece() {
    let connects = Connects::default();
    let shape = format!("<Shape ID=\"1\">{}</Shape>", "<a/>".repeat(250));
    let (many, part) = (bare(1..=1_000), page(&shape.repeat(1_000)));
    assert_eq!(job("PageContents", &many, &connects).charge(&part), part.len() + 10 * shape.len(), "one shape of a thousand");

    // What no model shows is a tree all the same.
    let unknown = format!("<x:y xmlns:x=\"urn:x\">{}</x:y>", "<x:z/>".repeat(100_000));
    let hostile = page(&format!("{}{unknown}", "<Shape ID=\"1\"/>".repeat(1_000)));
    assert_eq!(job("PageContents", &many, &connects).charge(&hostile), hostile.len() + 10 * unknown.len());
}

#[test]
fn a_part_is_charged_the_shapes_that_are_new_to_it() {
    let (few, more, connects) = (bare(1..=10), bare(1..=30), Connects::default());
    let part = page(&"<Shape ID=\"1\"/>".repeat(10));
    let same = job("PageContents", &few, &connects);
    let each = part.len() / 10;
    let grown = Rewrite { shapes: (&few, &more), ..job("PageContents", &few, &connects) };
    assert_eq!(grown.charge(&part) - same.charge(&part), 20 * each + 10 * each, "the text of twenty and the tree of one");

    let none = ShapeList::default();
    let first = Rewrite { shapes: (&none, &more), ..job("PageContents", &none, &connects) };
    assert!(first.charge(&page("")) > job("PageContents", &none, &connects).charge(&page("")), "shapes on a page that had none");
}

#[test]
fn a_part_in_utf_16_is_charged_the_tree_of_all_of_it() {
    let (many, connects) = (bare(1..=100), Connects::default());
    let text = String::from_utf8(page(&"<Shape ID=\"1\"/>".repeat(100))).unwrap();
    let part: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(job("PageContents", &many, &connects).charge(&part), 10 * part.len());
}
