use diacraft_doc::{OdfListLevel, OdfTextStyle, RawNode, Row, stamp_text_row};

use super::*;

const FIRST: (Option<&str>, Option<&str>) = (Some("text:list"), Some("text:list-item"));
const NEXT: (Option<&str>, Option<&str>) = (None, Some("text:list-item"));
const GOES_ON: (Option<&str>, Option<&str>) = (None, None);

fn stamp() -> Stamp {
    stamp_text_row(&Row::default())
}

fn shell(name: &str, attrs: &[(&str, &str)]) -> Arc<RawElement> {
    Arc::new(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() })
}

/// A paragraph of a file that opens, at each depth, the list and the item that are named.
fn paragraph(levels: &[(Option<&str>, Option<&str>)]) -> OdfParagraph {
    let open = |name: &Option<&str>| name.map(|name| shell(name, &[]));
    OdfParagraph {
        style: OdfTextStyle { stamp: Some(stamp()), ..OdfTextStyle::default() },
        levels: levels.iter().map(|(list, item)| OdfListLevel { list: open(list), item: open(item) }).collect(),
        ..OdfParagraph::default()
    }
}

/// The lists of `held` for a text whose lines are the paragraphs of the file `lines`, `None` for one put in.
fn lists<'h>(held: &'h [OdfParagraph], lines: &[Option<usize>]) -> ListsRound<'h> {
    let matched: Vec<Option<Held<'_>>> = lines.iter().map(|at| at.map(|at| Held { para: &held[at], as_read: true, row_holds: true, at })).collect();
    ListsRound::of(held, &matched, lines.iter().map(|_| stamp()), &mut WriteWork::default()).unwrap()
}

#[test]
fn a_list_is_the_one_of_the_paragraph_that_opened_it() {
    let held = [paragraph(&[FIRST]), paragraph(&[NEXT]), paragraph(&[GOES_ON]), paragraph(&[FIRST])];
    let lists = lists(&held, &[Some(0), Some(1), Some(2), Some(3)]);
    let round = |at: usize| lists.wanted(at).unwrap();
    assert_eq!(round(0)[0].0, round(1)[0].0, "the second item is of the list of the first");
    assert_ne!(round(0)[0].1, round(1)[0].1);
    assert_eq!(round(1), round(2), "two paragraphs of one item");
    assert_ne!(round(2)[0].0, round(3)[0].0, "a list after it");
}

#[test]
fn a_list_inside_an_item_is_another_in_the_next_item() {
    let held = [paragraph(&[FIRST, FIRST]), paragraph(&[GOES_ON, NEXT]), paragraph(&[NEXT, GOES_ON])];
    let lists = lists(&held, &[Some(0), Some(1), Some(2)]);
    let round = |at: usize| lists.wanted(at).unwrap();
    assert_eq!(round(0)[1].0, round(1)[1].0);
    assert_eq!(round(1)[0].0, round(2)[0].0);
    assert_ne!(round(1)[1].0, round(2)[1].0, "a list that nothing opened in the new item is one of its own");
}

#[test]
fn a_line_put_in_is_told_by_the_paragraph_after_it_where_none_is_before_it() {
    let held = [paragraph(&[FIRST]), paragraph(&[])];
    let lists = lists(&held, &[None, Some(0), None]);
    assert_eq!(lists.wanted(0).unwrap(), [(lists.wanted(1).unwrap()[0].0, Round::PutIn(0))]);
    assert_eq!(lists.wanted(2), None, "no line was written before it, and none is after it");
}

#[test]
fn what_goes_on_of_a_list_repeats_no_name_and_no_start() {
    let list = shell("text:list", &[("xml:id", "l"), ("text:style-name", "L2"), ("text:continue-list", "k")]);
    let item = shell("text:list-item", &[("xml:id", "i"), ("text:start-value", "4"), ("text:style-override", "L3")]);
    let attrs = |element: &RawElement| element.attrs.iter().map(|(name, value)| format!("{name}={value}")).collect::<Vec<_>>();
    assert_eq!(attrs(&going_on(&list, true, "text")), ["text:style-name=L2", "text:continue-numbering=true"]);
    assert_eq!(attrs(&going_on(&list, false, "text")), ["text:style-name=L2"], "a bulleted list has no number to go on with");
    assert_eq!(attrs(&going_on(&item, true, "text")), ["text:style-override=L3"]);
}

#[test]
fn what_stands_beside_the_paragraphs_of_a_list_that_is_not_written_is_counted() {
    let mut held = [paragraph(&[FIRST])];
    let mut list = (**held[0].levels[0].list.as_ref().unwrap()).clone();
    list.children = vec![RawNode::Element(RawElement { name: Arc::from("text:soft-page-break"), attrs: RawAttrs::new(), children: Vec::new() })];
    held[0].levels[0].list = Some(Arc::new(list));
    assert_eq!(lists(&held, &[None]).left_out(), 1);
}
