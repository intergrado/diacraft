use super::*;
use crate::anchor::Anchor;
use crate::link::Link;
use crate::picture::Picture;
use crate::run::{Run, Style};
use crate::table::{Align, Cell, Column, Table};
use crate::text_kind::TextKind;

fn text(kind: TextKind, runs: Vec<Run>) -> Block {
    Block::Text { kind, runs }
}

fn paragraph(content: &str) -> Block {
    text(TextKind::Paragraph, vec![Run::plain(content)])
}

fn fragment(blocks: &[Block], headings: Headings) -> String {
    let mut out = String::new();
    write_blocks(&mut out, blocks, headings, usize::MAX).unwrap();
    out
}

fn heading(level: u8, anchor: Option<Anchor>) -> Block {
    text(TextKind::Heading { level, anchor, listed: false }, vec![Run::plain("T")])
}

#[test]
fn a_heading_is_one_level_below_its_own_and_never_below_the_sixth() {
    let blocks = [heading(1, Some(Anchor::new("r", &[1]))), heading(5, None), heading(6, None), heading(9, None)];
    assert_eq!(fragment(&blocks, Headings::Kept), "<h2 id=\"r-1\">T</h2>\n<h6>T</h6>\n<h6>T</h6>\n<h6>T</h6>\n");
}

#[test]
fn a_bold_heading_is_a_bold_paragraph() {
    let blocks = [heading(1, Some(Anchor::new("r", &[1])))];
    assert_eq!(fragment(&blocks, Headings::Bold), "<p><strong>T</strong></p>\n");
}

#[test]
fn styles_nest_and_a_line_feed_is_a_break() {
    let style = Style { bold: true, italic: true, strike: true, code: true };
    let runs = vec![Run { text: "a\nb".to_owned(), style, link: None }];
    assert_eq!(fragment(&[text(TextKind::Paragraph, runs)], Headings::Kept), "<p><strong><em><s><code>a<br>b</code></s></em></strong></p>\n");
}

#[test]
fn runs_beside_each_other_with_one_link_are_one_anchor_element() {
    let link = Link::address("https://a.b/?x=1&y=2").unwrap();
    let other = Link::address("https://c.d").unwrap();
    let linked = |content: &str, link: &Link| Run { text: content.to_owned(), style: Style::default(), link: Some(link.clone()) };
    let runs = vec![linked("a", &link), linked("", &link), linked("b", &link), linked("c", &other), Run::plain("d"), linked("", &other)];
    assert_eq!(
        fragment(&[text(TextKind::Paragraph, runs)], Headings::Kept),
        "<p><a href=\"https://a.b/?x=1&amp;y=2\" rel=\"noopener noreferrer\">ab</a><a href=\"https://c.d\" rel=\"noopener noreferrer\">c</a>d</p>\n"
    );
}

#[test]
fn a_quote_and_code_keep_their_own_elements_and_code_keeps_its_line_feeds() {
    let blocks = [text(TextKind::Quote, vec![Run::plain("q")]), text(TextKind::Code, vec![Run::plain("\nx\n  y")]), Block::Rule];
    assert_eq!(fragment(&blocks, Headings::Kept), "<blockquote><p>q</p></blockquote>\n<pre><code>\nx\n  y</code></pre>\n<hr>\n");
}

#[test]
fn a_further_paragraph_stands_inside_the_item_above() {
    let blocks = [
        text(TextKind::ListItem { level: 0, number: None }, vec![Run::plain("a")]),
        text(TextKind::ListItem { level: 1, number: None }, vec![Run::plain("b")]),
        text(TextKind::ListMore { level: 0 }, vec![Run::plain("more")]),
        paragraph("after"),
    ];
    assert_eq!(fragment(&blocks, Headings::Kept), "<ul>\n<li>a\n<ul>\n<li>b</li>\n</ul>\n<p>more</p>\n</li>\n</ul>\n<p>after</p>\n");
}

#[test]
fn a_further_paragraph_with_no_item_above_is_a_paragraph() {
    let blocks = [text(TextKind::ListMore { level: 2 }, vec![Run::plain("more")])];
    assert_eq!(fragment(&blocks, Headings::Kept), "<p>more</p>\n");
}

#[test]
fn a_picture_in_a_fragment_shows_its_alternative_text() {
    let picture = Picture { slot: 7, alt: "The <flow>".to_owned(), caption: vec![Run::plain("Figure 1")], width: 1.0, height: 1.0, wide: false };
    assert_eq!(
        fragment(&[Block::Picture(picture)], Headings::Kept),
        "<figure>\n<p>The &lt;flow&gt;</p>\n<figcaption>Figure 1</figcaption>\n</figure>\n"
    );
}

#[test]
fn a_fragment_past_its_cap_fails_and_leaves_the_text_as_it_was() {
    let blocks = [paragraph("abcdef"), paragraph("g")];
    let full = fragment(&blocks, Headings::Kept);
    let mut out = "<td>".to_owned();
    assert_eq!(write_blocks(&mut out, &blocks, Headings::Kept, 4 + full.len() - 1), Err(Error::TooLarge));
    assert_eq!(out, "<td>");
    write_blocks(&mut out, &blocks, Headings::Kept, 4 + full.len()).unwrap();
    assert_eq!(out, format!("<td>{full}"));
}

#[test]
fn levels_and_rows_no_report_would_take_are_written_safely() {
    let cell = |content: &str| Cell { runs: vec![Run::plain(content)] };
    let table = Table {
        columns: vec![Column { share: 0, align: Align::Center }],
        header: Vec::new(),
        rows: vec![vec![cell("a"), cell("extra")], Vec::new()],
        row_heads: true,
    };
    let blocks = [heading(0, None), heading(200, None), text(TextKind::ListItem { level: 200, number: None }, Vec::new()), Block::Table(table)];
    let written = fragment(&blocks, Headings::Kept);
    assert!(written.starts_with("<h2>T</h2>\n<h6>T</h6>\n<ul>\n"), "{written}");
    assert_eq!(written.matches("<ul>").count(), 9);
    assert!(written.ends_with(
        "<table>\n<tbody>\n<tr><th scope=\"row\" style=\"text-align:center\">a</th></tr>\n<tr><th scope=\"row\" style=\"text-align:center\"></th></tr>\n</tbody>\n</table>\n"
    ), "{written}");
    assert!(!written.contains("extra"));
}

#[test]
fn a_column_share_of_0_leaves_every_width_to_the_reader() {
    let column = |share: u16| Column { share, align: Align::Left };
    let written = |columns: Vec<Column>| {
        let table = Table { header: vec![Cell::default(); columns.len()], columns, rows: Vec::new(), row_heads: false };
        fragment(&[Block::Table(table)], Headings::Kept)
    };
    assert!(!written(vec![column(1), column(0)]).contains("<colgroup>"));
    assert!(written(vec![column(1), column(2)]).contains("<col style=\"width:33.3%\"><col style=\"width:66.6%\">"));
    assert!(written(vec![column(u16::MAX), column(u16::MAX)]).contains("<col style=\"width:50%\"><col style=\"width:50%\">"));
}

#[test]
fn a_table_with_no_column_is_not_written() {
    assert_eq!(fragment(&[Block::Table(Table::default())], Headings::Kept), "");
}
