use diacraft_doc::{ExtData, OdfLinkPlace, OdfParagraph, OdfRun, RawAttrs, RawElement, Text, TextPart, stamp_characters};

use super::super::super::zero::Target;
use super::super::super::zero::links::{Bound, LinkEnd};
use super::super::in_place_edit::shared_span;
use super::*;
use crate::write::paragraphs::runs::View;
use crate::write::runs_model::{characters_stamp, model_paragraphs};

const PAGE: &str = "See this page first";

/// A place of a list: the paragraph and the run that name the link, the paragraph it stands in, and the characters from and before which it does.
type Place = (u32, u32, u32, u32, u32);

fn words(now: &str) -> Vec<TextPart> {
    vec![TextPart::Chars(Arc::from(now))]
}

/// A shape whose text was read as the paragraphs `read`, each with its characters and where its links are among them.
fn shape(read: &[(&str, &[(u32, u32)])]) -> Shape {
    let link = || RawElement { name: Arc::from("text:a"), attrs: RawAttrs::from_pairs([("xlink:href", "u")]), children: Vec::new() };
    let paragraph = |(characters, links): &(&str, &[(u32, u32)])| {
        let as_read = Text { parts: words(characters), ..Text::default() };
        let model = model_paragraphs(&as_read, &mut 0).unwrap();
        let runs = links.iter().map(|(from, to)| OdfRun { from: *from, to: *to, element: Some(Arc::new(link())), ..OdfRun::default() });
        OdfParagraph { characters: Some(characters_stamp(&model.paras[0], links.iter().copied())), runs: runs.collect(), ..OdfParagraph::default() }
    };
    let paragraphs = read.iter().map(paragraph).collect();
    let all: Vec<&str> = read.iter().map(|(characters, _)| *characters).collect();
    let mut text = Text { parts: words(&all.join("\n")), ..Text::default() };
    *text.ext.make_mut() = ExtData { odf: OdfText { paragraphs, ..OdfText::default() }, ..ExtData::default() };
    let mut shape = Shape::new(1);
    shape.text = Some(Arc::new(text));
    shape
}

/// `shape` with the characters `now`, and no list of its links.
fn unlisted(shape: &Shape, now: &str) -> Shape {
    let mut shape = shape.clone();
    let text = Arc::make_mut(shape.text.as_mut().unwrap());
    text.parts = words(now);
    text.ext.make_mut().odf.links = None;
    shape
}

/// `shape` with the characters `now` and its links at `places`, `lost` of them nowhere.
fn listed_at(shape: &Shape, now: &str, lost: u32, places: &[Place]) -> Shape {
    let mut shape = unlisted(shape, now);
    let text = Arc::make_mut(shape.text.as_mut().unwrap());
    let places = places.iter().map(|(paragraph, run, at, from, to)| OdfLinkPlace { paragraph: *paragraph, run: *run, at: *at, from: *from, to: *to });
    let links = OdfLinks { characters: stamp_characters(text), lost, places: places.collect() };
    text.ext.make_mut().odf.links = Some(Arc::new(links));
    shape
}

fn at(paragraph: usize, from: usize, to: usize) -> LinkPlace {
    LinkPlace { paragraph, from, to }
}

/// The two tags of a link that stood on the characters from `from` to before `to`: the `seq`th element of the text and the one after it.
fn tags(from: usize, to: usize, seq: usize) -> Vec<Zero> {
    let tag = |closes: bool, at: usize, seq: usize, link: usize| Zero {
        bytes: (seq * 10, seq * 10 + 5),
        at,
        len: 0,
        field: None,
        scope: 0,
        seq,
        between: false,
        shown: None,
        link: Some(LinkEnd { link, closes, again: false, bound: Bound::Anywhere }),
        back: None,
    };
    vec![tag(false, from, seq, seq), tag(true, to, seq + 1, seq)]
}

/// What landed: the paragraph, the place in it, whether it is an end tag, whether another part of the link stands before it, and which element of the file it is.
fn landed(links: &FollowedLinks, written: &[Step], anchors: &HashMap<usize, Vec<Zero>>) -> Vec<(Target, usize, bool, bool, usize)> {
    let mut out = Vec::new();
    links.land(written.iter().copied(), anchors, &mut 0, &mut out).unwrap();
    out.iter().map(|l| (l.target, l.zero.at, l.zero.link.unwrap().closes, l.zero.link.unwrap().again, l.zero.seq)).collect()
}

/// The places are those of the last save and those of now. Text with no link, and one whose links no list tells of, is not followed, and a text with none costs nothing.
#[test]
fn the_links_are_followed_where_the_drawing_tells_of_each() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let now = listed_at(&read, "Now see this page first", 0, &[(0, 0, 0, 8, 17)]);
    let links = FollowedLinks::between(&read, &now, &mut 0).unwrap();
    assert_eq!((links.was.as_slice(), links.now.as_slice(), links.lost), (&[((0, 0), at(0, 4, 13))][..], &[((0, 0), at(0, 8, 17))][..], 0));
    assert_eq!(FollowedLinks::between(&read, &unlisted(&read, "See that page first"), &mut 0), None, "no list tells of it");
    let bare = shape(&[(PAGE, &[])]);
    let mut steps = 0;
    assert_eq!(FollowedLinks::between(&bare, &unlisted(&bare, "Now"), &mut steps), None);
    assert_eq!(steps, 0);
    let mut empty = read.clone();
    empty.text = None;
    assert_eq!(FollowedLinks::between(&read, &empty, &mut 0), None);
    assert_eq!(FollowedLinks::between(&empty, &read, &mut 0), None);
    assert_eq!(FollowedLinks::between(&read, &shape(&[(PAGE, &[(4, 13)])]), &mut 0), None, "a link of another file");
}

/// A link that is lost is counted at the save that loses it, and one that the file has no more is not asked back.
#[test]
fn a_link_is_lost_once_and_one_the_file_has_no_more_is_not_followed() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let replaced = listed_at(&read, "Nothing of it", 1, &[]);
    assert_eq!(FollowedLinks::between(&read, &replaced, &mut 0).unwrap().lost, 1);
    let typed_on = listed_at(&read, "Nothing of it.", 1, &[]);
    assert_eq!(FollowedLinks::between(&replaced, &typed_on, &mut 0).unwrap().lost, 0);
    let back = FollowedLinks::between(&replaced, &read, &mut 0).unwrap();
    assert_eq!((back.was, back.now, back.lost), (vec![], vec![], 0));
}

/// A paragraph whose characters and rows are the same is written again when another link stands on them.
#[test]
fn a_paragraph_that_is_kept_is_written_again_where_its_link_is_another() {
    let read = shape(&[("here", &[(0, 4)]), ("here", &[(0, 4)])]);
    let plan = [Step::Keep { old: 0, new: 0 }, Step::Remove { old: 1 }];
    let steps = |new: &Shape| {
        let mut steps = plan;
        FollowedLinks::of((&read, new), &mut steps, &mut 0).unwrap();
        steps
    };
    assert_eq!(steps(&listed_at(&read, "here", 0, &[(0, 0, 0, 0, 4)])), plan);
    assert_eq!(steps(&listed_at(&read, "here", 0, &[(1, 0, 0, 0, 4)])), [Step::Edit { old: 0, new: 0 }, plan[1]]);
}

/// Words taken out and typed again have no link, and the file is told so; a text whose lists say the same is no edit.
#[test]
fn the_same_words_with_another_link_are_an_edit() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    assert!(FollowedLinks::moved(&read, &listed_at(&read, PAGE, 0, &[]), &mut 0));
    assert!(!FollowedLinks::moved(&read, &listed_at(&read, PAGE, 0, &[(0, 0, 0, 4, 13)]), &mut 0));
    let mut steps = 0;
    assert!(!FollowedLinks::moved(&read, &read.clone(), &mut steps));
    assert_eq!(steps, 0);
}

/// The characters of one text are edited where they stand when that leaves each link of the paragraph where the drawing has it.
#[test]
fn an_edit_in_place_is_one_that_leaves_each_link_where_the_drawing_has_it() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let view = |chars: &str| View { chars: chars.to_owned(), ..View::default() };
    let round = Some((4, 13));
    for (now, link, round, stays) in [
        ("See this web page first", (4, 17), round, true),
        ("See this pages first", (4, 13), round, false),
        ("See this pages first", (4, 14), round, true),
        ("See tthis page first", (5, 14), round, false),
        ("See this page now", (4, 13), None, true),
        ("Read this page first", (5, 14), None, true),
        ("Read this page first", (4, 14), None, false),
        ("See that page first", (4, 13), Some((3, 13)), false),
    ] {
        let new = listed_at(&read, now, 0, &[(0, 0, 0, link.0, link.1)]);
        let links = FollowedLinks::between(&read, &new, &mut 0).unwrap();
        let span = shared_span(&view(PAGE), &view(now));
        assert_eq!(links.stay_in_place((0, 0), round, &span), stays, "{now} {link:?}");
    }
    let gone = listed_at(&read, "See this web page first", 0, &[]);
    let links = FollowedLinks::between(&read, &gone, &mut 0).unwrap();
    assert!(!links.stay_in_place((0, 0), round, &shared_span(&view(PAGE), &view("See this web page first"))));
}

/// Each link goes where the drawing has it: divided in two paragraphs, made one again of two parts, in a paragraph that was put in; and one that was taken out goes nowhere.
#[test]
fn the_tags_go_where_the_drawing_has_the_link() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let divided = listed_at(&read, "See this\npage first", 0, &[(0, 0, 0, 4, 8), (0, 0, 1, 0, 4)]);
    let links = FollowedLinks::between(&read, &divided, &mut 0).unwrap();
    let anchors = HashMap::from([(0, tags(4, 13, 0))]);
    assert!(links.know(&anchors));
    let (first, second) = (Target::New(0), Target::New(1));
    let two = vec![(first, 4, false, false, 0), (first, 8, true, false, 1), (second, 0, false, true, 0), (second, 4, true, true, 1)];
    let steps = [Step::Edit { old: 0, new: 0 }, Step::Insert { new: 1 }];
    assert_eq!(landed(&links, &steps, &anchors), two);
    // One of the paragraphs keeps its bytes, and with them its part of the link.
    assert_eq!(landed(&links, &[Step::Edit { old: 0, new: 1 }], &anchors), two[2..]);

    let links = FollowedLinks::between(&divided, &read, &mut 0).unwrap();
    let anchors = HashMap::from([(0, tags(4, 8, 0)), (1, tags(0, 4, 2))]);
    assert!(links.know(&anchors));
    let steps = [Step::Edit { old: 0, new: 0 }, Step::Remove { old: 1 }];
    assert_eq!(landed(&links, &steps, &anchors), [(first, 4, false, false, 0), (first, 13, true, false, 1)]);

    let gone = listed_at(&read, "See first", 0, &[]);
    let links = FollowedLinks::between(&read, &gone, &mut 0).unwrap();
    assert_eq!(landed(&links, &[Step::Edit { old: 0, new: 0 }], &HashMap::from([(0, tags(4, 13, 0))])), []);
}

/// A tag that stands where the text at the last save has no link is not known. A link round no character is none.
#[test]
fn a_tag_where_the_drawing_has_no_link_is_not_known() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let links = FollowedLinks::between(&read, &listed_at(&read, "See it", 0, &[]), &mut 0).unwrap();
    for (paragraph, from, to, known) in [(0, 4, 13, true), (0, 4, 12, false), (0, 5, 13, false), (1, 4, 13, false), (0, 2, 2, true)] {
        assert_eq!(links.know(&HashMap::from([(paragraph, tags(from, to, 0))])), known, "{paragraph}: {from} to {to}");
    }
}

/// A link that a break divides needs the tags of the paragraph that holds it: that one is written whole, one the plan keeps among them, and one that is taken out gives them without it.
#[test]
fn a_paragraph_whose_tags_another_needs_is_written_whole() {
    let read = shape(&[("See this page", &[(4, 13)])]);
    let divided = listed_at(&read, "See this\npage", 0, &[(0, 0, 0, 4, 8), (0, 0, 1, 0, 4)]);
    let of = |new: &Shape, plan: &mut [Step]| FollowedLinks::of((&read, new), plan, &mut 0).unwrap();
    let view = |chars: &str| View { chars: chars.to_owned(), ..View::default() };
    let span = shared_span(&view("See this page"), &view("See this"));
    let links = of(&divided, &mut [Step::Edit { old: 0, new: 0 }, Step::Insert { new: 1 }]);
    assert_eq!(links.give, HashSet::from([0]));
    assert!(!links.stay_in_place((0, 0), Some((4, 13)), &span));
    assert!(FollowedLinks::between(&read, &divided, &mut 0).unwrap().stay_in_place((0, 0), Some((4, 13)), &span));
    // A paragraph kept that another needs is written again.
    let mut plan = [Step::Keep { old: 0, new: 0 }, Step::Insert { new: 1 }];
    of(&listed_at(&read, "See this page\nx", 0, &[(0, 0, 0, 4, 13), (0, 0, 1, 0, 1)]), &mut plan);
    assert_eq!(plan, [Step::Edit { old: 0, new: 0 }, Step::Insert { new: 1 }]);
    // One taken out gives them, and no other is written for it.
    let links = of(&divided, &mut [Step::Remove { old: 0 }, Step::Insert { new: 0 }, Step::Insert { new: 1 }]);
    assert_eq!(links.give, HashSet::new());
}

/// Of the paragraphs that hold a link, the one that is edited gives its tags, and the one that is kept keeps its bytes.
#[test]
fn the_edited_part_of_a_divided_link_gives_the_tags_and_the_kept_one_stays() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let two = listed_at(&read, "See this\npage first", 0, &[(0, 0, 0, 4, 8), (0, 0, 1, 0, 4)]);
    let three = listed_at(&read, "See this\npa\nge first", 0, &[(0, 0, 0, 4, 8), (0, 0, 1, 0, 2), (0, 0, 2, 0, 2)]);
    let mut plan = [Step::Keep { old: 0, new: 0 }, Step::Edit { old: 1, new: 1 }, Step::Insert { new: 2 }];
    let links = FollowedLinks::of((&two, &three), &mut plan, &mut 0).unwrap();
    assert_eq!((links.give, plan[0]), (HashSet::from([1]), Step::Keep { old: 0, new: 0 }));
}

/// A link that has a place in a paragraph that is written, and no paragraph with its tags, is counted: the save says it.
#[test]
fn a_link_with_a_place_and_no_tags_is_counted() {
    let read = shape(&[(PAGE, &[(4, 13)])]);
    let divided = listed_at(&read, "See this\npage first", 0, &[(0, 0, 0, 4, 8), (0, 0, 1, 0, 4)]);
    let links = FollowedLinks::between(&read, &divided, &mut 0).unwrap();
    let mut out = Vec::new();
    let without = links.land([Step::Insert { new: 1 }].into_iter(), &HashMap::new(), &mut 0, &mut out);
    assert_eq!((without, out.len()), (Ok(1), 0));
    let both = [Step::Edit { old: 0, new: 0 }, Step::Insert { new: 1 }];
    assert_eq!(links.land(both.into_iter(), &HashMap::from([(0, tags(4, 13, 0))]), &mut 0, &mut out), Ok(0));
}
