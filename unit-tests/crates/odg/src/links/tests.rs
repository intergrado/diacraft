use diacraft_doc::{ExtData, OdfLinks, RawAttrs, TextPart};

use super::*;
use crate::write::runs_model::characters_stamp;

/// A paragraph as it was read: its characters, and where its links are among them.
type ReadParagraph<'a> = (&'a str, &'a [(u32, u32)]);

/// The text `now`, whose markup was read of the paragraphs `read`: each its characters, and where its links are among them. A link is named by its paragraph and its number in it: `0.1`.
pub(super) fn text(read: &[ReadParagraph<'_>], now: &str) -> Text {
    let link = |name: String| RawElement { name: Arc::from("text:a"), attrs: RawAttrs::from_pairs([("xlink:href", name)]), children: Vec::new() };
    let paragraph = |(number, (characters, links)): (usize, &ReadParagraph<'_>)| {
        let as_read = Text { parts: vec![TextPart::Chars(Arc::from(*characters))], ..Text::default() };
        let model = model_paragraphs(&as_read, &mut 0).unwrap();
        let runs = links.iter().enumerate().map(|(run, (from, to))| {
            let element = Some(Arc::new(link(format!("{number}.{run}"))));
            OdfRun { from: *from, to: *to, element, ..OdfRun::default() }
        });
        let characters = Some(characters_stamp(&model.paras[0], links.iter().copied()));
        OdfParagraph { characters, runs: runs.collect(), ..OdfParagraph::default() }
    };
    let paragraphs = read.iter().enumerate().map(paragraph).collect();
    let mut text = Text { parts: vec![TextPart::Chars(Arc::from(now))], ..Text::default() };
    *text.ext.make_mut() = ExtData { odf: OdfText { paragraphs, ..OdfText::default() }, ..ExtData::default() };
    text
}

/// `text` with the list of the places `places`, made for its characters.
pub(super) fn listing(mut text: Text, lost: u32, places: &[(u32, u32, u32, u32, u32)]) -> Text {
    let places = places.iter().map(|(paragraph, run, at, from, to)| OdfLinkPlace { paragraph: *paragraph, run: *run, at: *at, from: *from, to: *to });
    let links = OdfLinks { characters: stamp_characters(&text), lost, places: places.collect() };
    text.ext.make_mut().odf.links = Some(Arc::new(links));
    text
}

/// Each link of `text`: its name, and where it stands.
pub(super) fn found(text: &Text) -> Vec<(String, usize, usize, usize)> {
    let name = |link: &TextLink| link.element.attrs.get("xlink:href").unwrap().to_owned();
    links_of(text, &mut 0).iter().map(|link| (name(link), link.at.paragraph, link.at.from, link.at.to)).collect()
}

fn named(links: &[(&str, usize, usize, usize)]) -> Vec<(String, usize, usize, usize)> {
    links.iter().map(|(name, paragraph, from, to)| ((*name).to_owned(), *paragraph, *from, *to)).collect()
}

/// A text that holds no list has the links of the paragraphs that it has still.
#[test]
fn without_a_list_the_paragraphs_say() {
    let read: [(&str, &[(u32, u32)]); 2] = [("see one", &[(4, 7)]), ("two now", &[(0, 3)])];
    assert_eq!(found(&text(&read, "see one\ntwo now")), named(&[("0.0", 0, 4, 7), ("1.0", 1, 0, 3)]));
    assert_eq!(found(&text(&read, "see one\ntwo then")), named(&[("0.0", 0, 4, 7)]));
    assert_eq!(found(&Text::default()), []);
}

/// The list says where each link stands, whatever the paragraphs say, and one made for other characters says nothing.
#[test]
fn a_list_of_the_characters_of_the_text_says_where_each_link_is() {
    let read: [(&str, &[(u32, u32)]); 2] = [("here", &[(0, 4)]), ("here", &[(0, 4)])];
    let listed = listing(text(&read, "here"), 0, &[(1, 0, 0, 0, 4)]);
    assert_eq!(found(&listed), named(&[("1.0", 0, 0, 4)]));
    let mut typed = listed.clone();
    typed.parts = vec![TextPart::Chars(Arc::from("here\nhere"))];
    assert_eq!(found(&typed), named(&[("0.0", 0, 0, 4), ("1.0", 1, 0, 4)]));
}

/// An entry that names no link of the file's, or characters the text has not, or that lies over another, is no link.
#[test]
fn a_place_that_no_text_has_is_left_out() {
    let read: [(&str, &[(u32, u32)]); 1] = [("one and two", &[(0, 3), (8, 11)])];
    let of = |places: &[(u32, u32, u32, u32, u32)]| found(&listing(text(&read, "one or two"), 0, places));
    assert_eq!(of(&[(0, 0, 0, 0, 3), (0, 1, 0, 7, 10)]), named(&[("0.0", 0, 0, 3), ("0.1", 0, 7, 10)]));
    assert_eq!(of(&[(0, 1, 0, 7, 10), (0, 0, 0, 0, 3)]).len(), 2, "in any order");
    for hostile in [
        (1, 0, 0, 0, 3),
        (u32::MAX, 0, 0, 0, 3),
        (0, 2, 0, 0, 3),
        (0, 0, 1, 0, 3),
        (0, 0, u32::MAX, 0, 3),
        (0, 0, 0, 3, 3),
        (0, 0, 0, 3, 0),
        (0, 0, 0, 0, 11),
        (0, 0, 0, 0, u32::MAX),
    ] {
        assert_eq!(of(&[hostile]), [], "{hostile:?}");
    }
    assert_eq!(of(&[(0, 0, 0, 0, 5), (0, 1, 0, 4, 10)]), named(&[("0.0", 0, 0, 5)]));
}

/// A list of a million places that are none costs a step for each.
#[test]
fn a_million_places_that_are_none_make_no_link() {
    let listed = listing(text(&[("one", &[(0, 3)])], "one two"), 0, &vec![(0, 0, 0, 0, 0); 1_000_000]);
    let mut steps = 0;
    assert_eq!(links_of(&listed, &mut steps), []);
    assert!(steps < 1_100_000, "{steps} steps");
}

/// What is known of the links that stand nowhere: a list tells how many are lost, and never more than the file has.
#[test]
fn a_list_tells_which_links_are_lost() {
    let read: [(&str, &[(u32, u32)]); 1] = [("one and two", &[(0, 3), (8, 11)])];
    let of = |text: &Text| {
        let Links { standing, lost, told } = known_links(text, &mut 0);
        (standing.len(), lost, told)
    };
    assert_eq!(of(&text(&read, "one and two")), (2, 0, true));
    assert_eq!(of(&text(&read, "one or two")), (0, 2, false));
    assert_eq!(of(&listing(text(&read, "one or two"), 0, &[(0, 0, 0, 0, 3)])), (1, 0, true));
    assert_eq!(of(&listing(text(&read, "one or two"), u32::MAX, &[])), (0, 2, true));
    assert_eq!(of(&text(&[("one", &[])], "two")), (0, 0, false));
}
