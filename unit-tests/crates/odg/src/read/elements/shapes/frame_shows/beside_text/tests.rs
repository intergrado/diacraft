use super::*;
use diacraft_doc::{RawAttrs, Text, TextPart, read_here};
use std::sync::Arc;

fn element(name: &str, children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::default(), children }
}

fn leaf(name: &str) -> RawNode {
    RawNode::Element(element(name, Vec::new()))
}

/// The nodes of `kept`, each as its place and its element's name.
fn places(kept: &Kept) -> Vec<(u32, String)> {
    let name = |node: &RawNode| if let RawNode::Element(el) = node { el.name.to_string() } else { panic!("no element: {node:?}") };
    kept.kept.iter().map(|placed| (placed.after, name(&placed.node))).collect()
}

fn named(list: &[(u32, &str)]) -> Vec<(u32, String)> {
    list.iter().map(|(after, name)| (*after, (*name).to_owned())).collect()
}

/// A box that begins with a count is the text's. One that has its attributes alone, or that a shape kept whole, is the shape's, with every other element.
#[test]
fn the_box_of_a_text_is_told_from_the_box_a_frame_held() {
    let carried = |boxes: Vec<RawElement>| {
        let mut markup = Kept::default();
        markup.raw.push("svg:rx", "1cm");
        markup.kept.push(1, leaf("text:section"));
        boxes.into_iter().for_each(|el| markup.kept.push(0, RawNode::Element(el)));
        let mut tier2 = Tier2 { markup: Some(markup), ..Tier2::default() };
        let mut kept = Kept::default();
        let found = put_back_markup(&mut tier2, &mut kept);
        assert!(tier2.markup.is_none());
        assert_eq!(kept.raw.get("svg:rx"), Some("1cm"));
        (found, places(&kept))
    };
    let of_a_text = || element("draw:text-box", vec![read_here(0), leaf("text:section")]);
    assert_eq!(carried(vec![of_a_text()]), (Some(of_a_text()), named(&[(1, "text:section")])));
    for held in
        [element("draw:text-box", Vec::new()), element("draw:text-box", vec![leaf("text:p"), read_here(1)]), element("ex:box", vec![read_here(0)])]
    {
        let name = held.name.to_string();
        assert_eq!(carried(vec![held]), (None, named(&[(1, "text:section"), (0, name.as_str())])));
    }
    // The second of two is no box of the text's.
    assert_eq!(carried(vec![of_a_text(), of_a_text()]).1, named(&[(1, "text:section"), (0, "draw:text-box")]));
}

/// The box `carried`, with an attribute, put on a shape with the text `words`, whose element holds a mark after its first paragraph: what the text keeps and what the shape keeps.
fn put(words: Option<&str>) -> (Kept, Kept) {
    let mut carried = element("draw:text-box", vec![read_here(1), leaf("text:section"), read_here(usize::MAX), leaf("text:soft-page-break")]);
    carried.attrs.push("fo:min-height", "2cm");
    let mut shape =
        Shape { text: words.map(|words| Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() })), ..Shape::default() };
    let mut beside = Kept::default();
    if words.is_some() {
        beside.kept.push(1, leaf("ex:mark"));
        beside.kept.push(2, leaf("ex:last"));
    }
    put_on_text(&mut shape, beside, Some(carried));
    let text = shape.text.as_deref().and_then(|text| text.ext.get()).map(|data| data.odf.kept.clone()).unwrap_or_default();
    (text, shape.ext.get().map(|data| data.odf.kept.clone()).unwrap_or_default())
}

/// A count past every number of paragraphs puts a child after the last of them.
#[test]
fn what_the_box_holds_goes_to_its_places_among_what_the_markup_has() {
    let (text, shape) = put(Some("Berth\nCrane"));
    assert_eq!(places(&text), named(&[(1, "text:section"), (1, "ex:mark"), (2, "ex:last"), (u32::MAX, "text:soft-page-break")]));
    assert_eq!(text.raw.get("fo:min-height"), Some("2cm"));
    assert_eq!(shape, Kept::default());
}

#[test]
fn a_shape_with_no_text_keeps_what_the_box_held() {
    let (text, shape) = put(None);
    assert_eq!(text, Kept::default());
    assert_eq!(places(&shape), named(&[(0, "draw:text-box"), (1, "text:section"), (u32::MAX, "text:soft-page-break")]));
    let RawNode::Element(first) = &shape.kept.iter().next().unwrap().node else { panic!("an element") };
    assert_eq!((first.attrs.get("fo:min-height"), first.children.len()), (Some("2cm"), 0));
}
