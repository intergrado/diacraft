use diacraft_doc::{Cell, OdfLinkPlace, OdfLinks, OdfParagraph, OdfRun, RawAttrs, RawElement, ShapeList, Value, stamp_characters};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;
use crate::tally;

/// The text `characters` with a link round those from `from` to before `to`, as an edit left it.
fn linked(characters: &str, (from, to): (u32, u32)) -> Text {
    let attrs = RawAttrs::from_pairs([("xlink:href", "https://example.org/")]);
    let link = RawElement { name: Arc::from("text:a"), attrs, children: Vec::new() };
    let run = OdfRun { from: 0, to: 4, element: Some(Arc::new(link)), ..OdfRun::default() };
    let mut text = Text { parts: vec![TextPart::Chars(Arc::from(characters))], ..Text::default() };
    let places = vec![OdfLinkPlace { paragraph: 0, run: 0, at: 0, from, to }];
    let list = OdfLinks { characters: stamp_characters(&text), lost: 0, places };
    text.ext.make_mut().odf =
        OdfText { paragraphs: vec![OdfParagraph { runs: vec![run], ..OdfParagraph::default() }], links: Some(Arc::new(list)), ..OdfText::default() };
    text
}

fn with_text(id: u32, text: Text) -> Shape {
    Shape { text: Some(Arc::new(text)), ..Shape::new(id) }
}

fn page_of(shapes: Vec<Shape>) -> Document {
    let mut doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

/// Puts `characters` in the place of those of the shape at `at`, with nothing said of its links.
fn retyped(doc: &mut Document, at: &[u32], characters: &str) {
    let text = shape_mut(doc, 1, at).unwrap().text.as_mut().unwrap();
    Arc::make_mut(text).parts = vec![TextPart::Chars(Arc::from(characters))];
}

/// Where the links of the shape at `at` stand, by the list its text holds, when that is of the characters it has.
fn places(doc: &mut Document, at: &[u32]) -> Vec<(u32, u32)> {
    let text = shape_mut(doc, 1, at).unwrap().text.clone().unwrap();
    let list = text.ext.get().unwrap().odf.links.clone().unwrap();
    assert_eq!(list.characters, stamp_characters(&text));
    list.places.iter().map(|place| (place.from, place.to)).collect()
}

/// A drawing of 10,000 linked shapes that all move: no text is read, and none is another allocation than before.
#[test]
fn no_text_of_a_shape_that_only_moved_is_read() {
    let before = page_of((1..=10_000).map(|id| with_text(id, linked("see here", (4, 8)))).collect());
    let mut doc = before.clone();
    for at in 0..10_000 {
        let shape = shape_mut(&mut doc, 1, &[at]).unwrap();
        Arc::make_mut(&mut shape.sheet).cells.insert("PinX".into(), Cell::constant(Value::from_text("7")));
    }
    tally::draw::reset();
    follow(&before, &mut doc);
    assert_eq!(tally::draw::linked_texts_read(), 0);
    let texts = |doc: &Document| -> Vec<Arc<Text>> { doc.page(1).unwrap().shapes.iter().map(|shape| shape.text.clone().unwrap()).collect() };
    assert!(texts(&before).iter().zip(texts(&doc)).all(|(was, is)| Arc::ptr_eq(was, &is)));
}

/// The texts an edit changed say where their links stand, that of a member of a group too; a text with no link is not read.
#[test]
fn the_links_of_each_changed_text_are_settled() {
    let member = with_text(3, linked("see here", (4, 8)));
    let group = Shape { children: ShapeList::from_vec(vec![Arc::new(member)]), ..Shape::new(2) };
    let plain = with_text(4, Text { parts: vec![TextPart::Chars(Arc::from("plain"))], ..Text::default() });
    let before = page_of(vec![with_text(1, linked("see here", (4, 8))), group, plain]);
    let mut doc = before.clone();
    retyped(&mut doc, &[0], "now see here");
    retyped(&mut doc, &[1, 0], "see right here");
    retyped(&mut doc, &[2], "other");
    tally::draw::reset();
    follow(&before, &mut doc);
    assert_eq!(tally::draw::linked_texts_read(), 2);
    assert_eq!((places(&mut doc, &[0]), places(&mut doc, &[1, 0])), (vec![(8, 12)], vec![(10, 14)]));
    // A text that says it already is left as it is.
    let settled = doc.clone();
    follow(&before, &mut doc);
    assert!(settled == doc);
}

/// Of several places changed at once each is followed by itself: the words round the link and the link's own all go to others, and it is still where it was, which the two texts alone do not tell.
#[test]
fn each_range_of_a_change_is_followed_by_itself() {
    let text = linked("one here two", (4, 8));
    let parts = |characters: &str| vec![TextPart::Chars(Arc::from(characters))];
    let mut data = text.ext.clone();
    let mut was = text.parts.clone();
    for now in ["one here ten", "one this ten", "six this ten"].map(parts) {
        data = after_a_range(&was, &now, data);
        was = now;
    }
    let list = |data: &Ext<OdfText>| data.get().unwrap().odf.links.clone().unwrap();
    assert_eq!(list(&data).places, [OdfLinkPlace { paragraph: 0, run: 0, at: 0, from: 4, to: 8 }]);
    let at_once = list(&after_a_range(&text.parts, &parts("six this ten"), text.ext.clone()));
    assert_eq!((at_once.places.len(), at_once.lost), (0, 1));
}
