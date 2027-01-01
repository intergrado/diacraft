use craft_pdf::write::backend as krilla;
use diacraft_report::{Block, Report, Table};
use krilla::tagging::{ContentTag, Identifier, Node, TagKind};

use super::*;

/// `count` marked sequences of a page, which a tree can hold.
fn leaves(count: usize) -> Vec<Identifier> {
    let mut document = krilla::Document::new();
    let mut page = document.start_page();
    let mut surface = page.surface();
    let found = (0..count)
        .map(|_| {
            let leaf = surface.start_tagged(ContentTag::Other);
            surface.end_tagged();
            leaf
        })
        .collect();
    surface.finish();
    found
}

/// The tree as one line: an element's role and what it holds.
fn line(node: &Node) -> String {
    let Node::Group(group) = node else { return ".".to_owned() };
    let role = match &group.tag {
        TagKind::P(_) => "P",
        TagKind::L(_) => "L",
        TagKind::LI(_) => "LI",
        TagKind::Lbl(_) => "Lbl",
        TagKind::LBody(_) => "LBody",
        TagKind::Table(_) => "Table",
        TagKind::TR(_) => "TR",
        TagKind::TH(_) => "TH",
        TagKind::TD(_) => "TD",
        TagKind::TOC(_) => "TOC",
        TagKind::TOCI(_) => "TOCI",
        TagKind::Figure(_) => "Figure",
        TagKind::Caption(_) => "Caption",
        TagKind::Link(_) => "Link",
        _ => "?",
    };
    format!("{role}[{}]", group.children.iter().map(line).collect::<Vec<_>>().join(" "))
}

fn lines(tags: Tags<'_>) -> String {
    tags.tree(None).children.iter().map(line).collect::<Vec<_>>().join(" ")
}

fn mark(block: usize, level: u8, number: Option<u32>) -> Said {
    Said { block, part: Part::ItemMark { level, number } }
}

fn body(block: usize, level: u8) -> Said {
    Said { block, part: Part::ItemBody { level } }
}

#[test]
fn a_list_in_a_list_item_stands_in_that_items_body() {
    let report = Report::default();
    let mut tags = Tags::new(&report);
    let mut next = leaves(8).into_iter();
    for said in [mark(0, 0, Some(1)), body(0, 0), mark(1, 1, None), body(1, 1), mark(2, 0, Some(2)), body(2, 0)] {
        tags.content(said, "words", next.next().unwrap());
    }
    assert_eq!(lines(tags), "L[LI[Lbl[.] LBody[P[.] L[LI[Lbl[.] LBody[P[.]]]]]] LI[Lbl[.] LBody[P[.]]]]");
}

#[test]
fn a_further_paragraph_of_an_item_goes_to_its_body_and_numbers_that_begin_again_begin_a_list() {
    let report = Report::default();
    let mut tags = Tags::new(&report);
    let mut next = leaves(8).into_iter();
    for said in [mark(0, 0, Some(1)), body(0, 0), body(1, 0), mark(2, 0, Some(1)), body(2, 0)] {
        tags.content(said, "words", next.next().unwrap());
    }
    assert_eq!(lines(tags), "L[LI[Lbl[.] LBody[P[.] P[.]]]] L[LI[Lbl[.] LBody[P[.]]]]");
}

#[test]
fn content_of_one_cell_on_two_sheets_is_one_element_and_heads_have_their_scope() {
    let mut report = Report::default();
    let cell = |words: &str| diacraft_report::Cell { runs: vec![diacraft_report::Run::plain(words)] };
    let table =
        Table { columns: vec![diacraft_report::Column::default(); 2], header: vec![cell("Name"), cell("Value")], rows: Vec::new(), row_heads: true };
    report.push(Block::Table(table)).unwrap();
    let mut tags = Tags::new(&report);
    let mut next = leaves(8).into_iter();
    let head = |row, column| Said { block: 0, part: Part::Head { row, column } };
    let data = |row, column| Said { block: 0, part: Part::Cell { row, column } };
    for said in [head(0, 0), head(0, 1), head(1, 0), data(1, 1), data(1, 1)] {
        tags.content(said, "words", next.next().unwrap());
    }
    let tree = tags.tree(None);
    assert_eq!(tree.children.iter().map(line).collect::<Vec<_>>().join(" "), "Table[TR[TH[.] TH[.]] TR[TH[.] TD[. .]]]");
    let Node::Group(table) = &tree.children[0] else { panic!("a table") };
    let scopes: Vec<String> = table
        .children
        .iter()
        .flat_map(|row| {
            let Node::Group(row) = row else { return Vec::new() };
            row.children
                .iter()
                .filter_map(|cell| match cell {
                    Node::Group(cell) => match &cell.tag {
                        TagKind::TH(head) => Some(format!("{:?}", head.scope())),
                        _ => None,
                    },
                    Node::Leaf(_) => None,
                })
                .collect()
        })
        .collect();
    assert_eq!(scopes, ["Column", "Column", "Row"]);
}

#[test]
fn an_entry_of_the_contents_is_a_link_with_its_words_and_the_link_of_a_sentence_stands_alone() {
    let report = Report::default();
    let mut tags = Tags::new(&report);
    let found = leaves(6);
    let entry = tags.content(Said { block: 1, part: Part::ContentsEntry }, "1  Orders", found[0]);
    tags.content(Said { block: 1, part: Part::ContentsEntry }, "2", found[1]);
    tags.link(entry, found[2]);
    let sentence = tags.content(Said { block: 2, part: Part::Paragraph }, "see the rules", found[3]);
    tags.link(sentence, found[4]);
    assert_eq!(lines(tags), "TOC[TOCI[Link[. . .]]] P[. Link[.]]");
}

#[test]
fn a_caption_is_not_part_of_the_figure_whose_number_it_has() {
    let report = Report::default();
    let mut tags = Tags::new(&report);
    let found = leaves(2);
    tags.content(Said { block: 4, part: Part::Figure }, "", found[0]);
    tags.content(Said { block: 4, part: Part::Caption }, "Diagram", found[1]);
    assert_eq!(lines(tags), "Figure[.] Caption[.]");
}

#[test]
fn a_further_paragraph_of_an_item_puts_the_next_nested_item_after_its_words() {
    let report = Report::default();
    let mut tags = Tags::new(&report);
    let mut next = leaves(7).into_iter();
    for said in [mark(0, 0, Some(1)), body(0, 0), mark(1, 1, None), body(1, 1), body(2, 0), mark(3, 1, None), body(3, 1)] {
        tags.content(said, "words", next.next().unwrap());
    }
    assert_eq!(lines(tags), "L[LI[Lbl[.] LBody[P[.] L[LI[Lbl[.] LBody[P[.]]]] P[.] L[LI[Lbl[.] LBody[P[.]]]]]]]");
}
