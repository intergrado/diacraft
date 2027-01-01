//! The spaces, indents and line heights of an HTML label as cells of its paragraphs (S-R62, vector V151):
//! one row of a table for each element and property, held to the cells the read gives. Lengths are px, a hundredth of the number a cell holds in inches.

use std::collections::BTreeMap;

use diacraft_doc::Shape;
use diacraft_mxfile::Read;

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells};
use crate::model::text_vectors::{C, P, ix_rows, labelled, parts};

/// The cell: 200 by 160 px, aligned at its top left, with no spacing of its own.
const CELL: &str = "html=1;whiteSpace=wrap;align=left;verticalAlign=top;spacing=0;fontSize=12;";

/// What the table says of one paragraph: its text and its cells, the lengths in px.
#[derive(Clone, Debug, PartialEq)]
struct Par {
    text: String,
    before: f64,
    after: f64,
    left: f64,
    right: f64,
    first: f64,
    line: f64,
    align: f64,
    font: String,
    size: f64,
}

/// A paragraph with nothing of its own, in the cell's own format.
fn par(text: &str) -> Par {
    Par {
        text: text.to_owned(),
        before: 0.0,
        after: 0.0,
        left: 0.0,
        right: 0.0,
        first: 0.0,
        line: -1.2,
        align: 0.0,
        font: "Helvetica".to_owned(),
        size: 12.0,
    }
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The read of the cell with `value` as its label.
fn read_label(value: &str) -> Read {
    read_cells(&labelled("2", CELL, &escape(value), 0.0, 0.0, 200.0, 160.0))
}

fn number(row: Option<&BTreeMap<String, C>>, name: &str, default: f64) -> f64 {
    row.and_then(|row| row.get(name)).and_then(|c| c.num).unwrap_or(default)
}

/// A length cell of `row` in px, to four places.
fn px(row: Option<&BTreeMap<String, C>>, name: &str) -> f64 {
    round4(number(row, name, 0.0) * 100.0)
}

fn round4(v: f64) -> f64 {
    let v = (v * 1e4).round() / 1e4;
    // A negative zero is a zero.
    if v == 0.0 { 0.0 } else { v }
}

/// The paragraphs of the shape: its text cut at each line feed, with the rows in force at each paragraph's first character.
fn paragraphs(shape: &Shape) -> Vec<Par> {
    let paragraph_rows = ix_rows(&shape.sheet, "Paragraph");
    let character_rows = ix_rows(&shape.sheet, "Character");
    let (mut cp, mut pp) = (0, 0);
    let mut text = String::new();
    let mut first: Option<(u32, u32)> = None;
    let mut out = Vec::new();
    let finish = |text: &mut String, first: &mut Option<(u32, u32)>, out: &mut Vec<Par>, now: (u32, u32)| {
        let (cp, pp) = first.take().unwrap_or(now);
        let row = paragraph_rows.get(&pp);
        let character = character_rows.get(&cp);
        out.push(Par {
            text: std::mem::take(text),
            before: px(row, "SpBefore"),
            after: px(row, "SpAfter"),
            left: px(row, "IndLeft"),
            right: px(row, "IndRight"),
            first: px(row, "IndFirst"),
            line: round4(number(row, "SpLine", -1.2)),
            align: number(row, "HorzAlign", 0.0),
            font: character.and_then(|c| c.get("Font")).map(|c| c.text.clone()).unwrap_or_default(),
            size: px(character, "Size"),
        });
    };
    for part in parts(shape) {
        match part {
            P::Cp(n) => cp = n,
            P::Pp(n) => pp = n,
            P::Chars(s) | P::Fld(_, s) => {
                for (n, piece) in s.split('\n').enumerate() {
                    if n > 0 {
                        finish(&mut text, &mut first, &mut out, (cp, pp));
                    }
                    if !piece.is_empty() {
                        first.get_or_insert((cp, pp));
                        text.push_str(piece);
                    }
                }
            }
        }
    }
    finish(&mut text, &mut first, &mut out, (cp, pp));
    out
}

/// `TopMargin` and `BottomMargin` in px, and the paragraphs.
fn cells_of(value: &str) -> (f64, f64, Vec<Par>) {
    let read = read_label(value);
    let shape = only(&read);
    let block = S(&shape);
    (round4(block.n("TopMargin") * 100.0), round4(block.n("BottomMargin") * 100.0), paragraphs(&shape))
}

/// Each row: a value, `TopMargin`, `BottomMargin` and the paragraphs.
fn check(rows: &[(&str, f64, f64, Vec<Par>)]) {
    for (value, top, bottom, want) in rows {
        let (got_top, got_bottom, got) = cells_of(value);
        assert_eq!((got_top, got_bottom), (*top, *bottom), "TopMargin and BottomMargin of {value}");
        assert_eq!(&got, want, "the paragraphs of {value}");
    }
}

#[test]
fn v151_the_cells_of_each_label_of_v37() {
    let before = |text: &str, before: f64| Par { before, ..par(text) };
    let both = |text: &str, before: f64, after: f64| Par { before, after, ..par(text) };
    let li = |text: &str, before: f64, left: f64| Par { before, left, first: -7.56, ..par(text) };
    check(&[
        ("<p>A</p><p>B</p>", 17.0, 12.0, vec![before("A", 12.0), both("B", 12.0, 12.0)]),
        ("<p style=\"margin:0 0 5px\">A</p><p style=\"margin-top:9px\">B</p>", 5.0, 12.0, vec![par("A"), both("B", 9.0, 12.0)]),
        ("<div style=\"padding-bottom:5px\">A</div><p style=\"margin:9px 0\">B</p>", 5.0, 9.0, vec![par("A"), both("B", 14.0, 9.0)]),
        ("A<p></p>B", 5.0, 0.0, vec![par("A"), before("B", 12.0)]),
        (
            "<ul><li>A</li><li>B<ul><li>C</li></ul></li></ul>D",
            17.0,
            0.0,
            vec![li("\u{2022} A", 12.0, 40.0), li("\u{2022} B", 0.0, 40.0), li("\u{2022} C", 0.0, 80.0), before("D", 12.0)],
        ),
        (
            "<ul style=\"margin:3px 0;padding-left:15px\"><li>A</li></ul>",
            8.0,
            3.0,
            vec![Par { before: 3.0, after: 3.0, left: 15.0, first: -7.56, ..par("\u{2022} A") }],
        ),
        ("<blockquote>A</blockquote>B", 17.0, 0.0, vec![Par { before: 12.0, left: 40.0, right: 40.0, ..par("A") }, before("B", 12.0)]),
        (
            "<div style=\"margin-left:20px\"><div style=\"padding-left:6px;text-indent:10px\">A</div></div>",
            5.0,
            0.0,
            vec![Par { left: 26.0, first: 10.0, ..par("A") }],
        ),
        (
            "<div style=\"line-height:1.5\">A</div><div style=\"line-height:30px\">B</div><div>C</div>",
            5.0,
            0.0,
            vec![Par { line: -1.5, ..par("A") }, Par { line: -2.5, ..par("B") }, par("C")],
        ),
        ("<div style=\"line-height:150%;font-size:20px\">A</div>B", 5.0, 0.0, vec![Par { line: -1.5, size: 20.0, ..par("A") }, par("B")]),
        ("A<hr>B", 5.0, 0.0, vec![par("A"), before("B", 14.0)]),
        ("<p>A</p><hr size=\"1\"><p>B</p>", 17.0, 12.0, vec![before("A", 12.0), both("B", 25.0, 12.0)]),
        (
            "<p style=\"margin:1e9px;line-height:0\">A</p>",
            10000.0,
            10000.0,
            vec![Par { before: 10000.0, after: 10000.0, left: 10000.0, right: 10000.0, line: -0.01, ..par("A") }],
        ),
        ("<p style=\"margin:-4px 0;line-height:-2\">A</p>", 5.0, 0.0, vec![par("A")]),
    ]);
}

#[test]
fn v151_a_heading_a_font_size_a_font_face_and_an_alignment() {
    check(&[
        ("<h1>A</h1><p>B</p>", 21.08, 12.0, vec![Par { before: 16.08, size: 24.0, ..par("A") }, Par { before: 16.08, after: 12.0, ..par("B") }]),
        ("<font style=\"font-size:8px\">A<br>B</font>", 5.0, 0.0, vec![Par { line: -1.8, size: 8.0, ..par("A\u{2028}B") }]),
        ("<code>A</code>", 5.0, 0.0, vec![Par { font: "Courier New".to_owned(), ..par("A") }]),
        (
            "<div align=\"right\" style=\"text-align:center\">A</div><center>B</center><p align=\"Right\">C</p>",
            5.0,
            12.0,
            vec![Par { align: 1.0, ..par("A") }, Par { align: 1.0, ..par("B") }, Par { before: 12.0, after: 12.0, align: 2.0, ..par("C") }],
        ),
    ]);
}

#[test]
fn s_r62_each_heading_has_its_size_and_the_space_of_that_size() {
    // h1 to h6: 2, 1.5, 1.17, 1, 0.83 and 0.67 times the size round them, and 0.67, 0.83, 1, 1.33, 1.67 and 2.33 times their own size above and below.
    let rows = [(1, 24.0, 16.08), (2, 18.0, 14.94), (3, 14.04, 14.04), (4, 12.0, 15.96), (5, 9.96, 16.6332), (6, 8.04, 18.7332)];
    for (n, size, space) in rows {
        let (top, bottom, got) = cells_of(&format!("<h{n}>A</h{n}>"));
        assert_eq!((top, bottom), (round4(space + 5.0), space), "h{n}");
        assert_eq!(got, [Par { before: space, after: space, size, ..par("A") }], "h{n}");
    }
    // A heading with a `font-size` of its own has that size, and its space goes by it.
    let (top, _, got) = cells_of("<h1 style=\"font-size:10px\">A</h1>");
    assert_eq!((top, got[0].size), (11.7, 10.0));
}

#[test]
fn s_r62_each_element_gives_its_size_face_and_indent() {
    let sized = |size: f64, line: f64| Par { size, line, ..par("A") };
    let coded = || Par { font: "Courier New".to_owned(), ..par("A") };
    check(&[
        ("<small>A</small>", 5.0, 0.0, vec![sized(10.0, -1.44)]),
        ("<big>A</big>", 5.0, 0.0, vec![sized(14.4, -1.2)]),
        ("<tt>A</tt>", 5.0, 0.0, vec![coded()]),
        ("<samp>A</samp>", 5.0, 0.0, vec![coded()]),
        ("<kbd>A</kbd>", 5.0, 0.0, vec![coded()]),
        ("<pre>A</pre>", 17.0, 12.0, vec![Par { before: 12.0, after: 12.0, ..coded() }]),
        ("<code style=\"font-family:Verdana\">A</code>", 5.0, 0.0, vec![Par { font: "Verdana".to_owned(), ..par("A") }]),
        ("<span style=\"font-family: monospace, serif\">A</span>", 5.0, 0.0, vec![coded()]),
        ("<figure>A</figure>", 17.0, 12.0, vec![Par { before: 12.0, after: 12.0, left: 40.0, right: 40.0, ..par("A") }]),
        (
            "<dl><dt>A</dt><dd>B<dl><dt>C</dt></dl></dd></dl>D",
            17.0,
            0.0,
            vec![Par { before: 12.0, ..par("A") }, Par { left: 40.0, ..par("B") }, Par { left: 40.0, ..par("C") }, Par { before: 12.0, ..par("D") }],
        ),
        ("<menu><li>A</li></menu>", 17.0, 12.0, vec![Par { before: 12.0, after: 12.0, left: 40.0, first: -7.56, ..par("\u{2022} A") }]),
        ("<dir><li>A</li></dir>", 17.0, 12.0, vec![Par { before: 12.0, after: 12.0, left: 40.0, first: -7.56, ..par("\u{2022} A") }]),
        ("<ol><li>A</li></ol>", 17.0, 12.0, vec![Par { before: 12.0, after: 12.0, left: 40.0, first: -13.344, ..par("1. A") }]),
        (
            "<ul style=\"list-style-position:inside\"><li>A</li></ul>",
            17.0,
            12.0,
            vec![Par { before: 12.0, after: 12.0, left: 40.0, ..par("\u{2022} A") }],
        ),
        (
            "<ul style=\"margin-left:10px\"><li>A</li></ul>",
            17.0,
            12.0,
            vec![Par { before: 12.0, after: 12.0, left: 50.0, first: -7.56, ..par("\u{2022} A") }],
        ),
    ]);
}

#[test]
fn s_r62_a_number_of_two_digits_hangs_by_its_width() {
    let items: String = (0..10).map(|_| "<li>A</li>").collect();
    let (_, _, got) = cells_of(&format!("<ol>{items}</ol>"));
    assert_eq!(got[9].text, "10. A");
    assert_eq!(got[9].first, -20.016, "0.556 times three times 12");
}

#[test]
fn s_r62_margins_paddings_and_indents_by_each_side_and_unit() {
    let block = |style: &str| format!("<div style=\"{style}\">A</div>");
    let cases: [(&str, [f64; 5]); 9] = [
        ("margin:1px 2px 3px 4px", [1.0, 3.0, 4.0, 2.0, 0.0]),
        ("margin:5px 6px 7px", [5.0, 7.0, 6.0, 6.0, 0.0]),
        ("padding:5px 0 0 7px", [5.0, 0.0, 7.0, 0.0, 0.0]),
        ("margin:20px;margin-top:3px", [3.0, 20.0, 20.0, 20.0, 0.0]),
        ("margin-top:3px;margin:20px", [20.0, 20.0, 20.0, 20.0, 0.0]),
        ("margin-left:9pt;margin-right:1pc;padding-left:2em", [0.0, 0.0, 36.0, 16.0, 0.0]),
        ("margin-left:1rem;text-indent:-4px", [0.0, 0.0, 16.0, 0.0, -4.0]),
        ("margin-left:50%;margin-top:auto;padding-left:-9px;text-indent:8%", [0.0, 0.0, 0.0, 0.0, 0.0]),
        ("margin-left:1in;margin-right:2.54cm;margin-top:25.4mm", [96.012, 0.0, 96.0, 96.012, 0.0]),
    ];
    for (style, [before, after, left, right, first]) in cases {
        let (top, bottom, got) = cells_of(&block(style));
        assert_eq!((top, bottom), (before + 5.0, after), "{style}");
        assert_eq!(got, [Par { before, after, left, right, first, ..par("A") }], "{style}");
    }
}

#[test]
fn s_r62_a_font_size_is_a_length_a_percentage_or_a_keyword_counted_from_the_size_round_it() {
    let size = |style: &str| cells_of(&format!("<span style=\"font-size:{style}\">A</span>")).2[0].size;
    for (style, want) in [
        ("150%", 18.0),
        ("1.5em", 18.0),
        ("2rem", 32.0),
        ("x-small", 10.0),
        ("small", 13.0),
        ("medium", 16.0),
        ("large", 18.0),
        ("x-large", 24.0),
        ("xx-large", 32.0),
        ("smaller", 10.0),
        ("larger", 14.4),
    ] {
        assert_eq!(size(style), want, "{style}");
    }
    let (_, _, got) = cells_of("<div style=\"font-size:20px\"><span style=\"font-size:1.5em\">A</span></div>");
    assert_eq!(got[0].size, 30.0, "an em of a font-size is the size round the element");
    let (_, _, got) = cells_of("<div style=\"font-size:2em\"><span style=\"font-size:0.5em\">A</span></div>");
    assert_eq!(got[0].size, 12.0);
    for (n, want) in [(1, 10.0), (2, 13.0), (3, 16.0), (4, 18.0), (5, 24.0), (6, 32.0), (7, 48.0)] {
        assert_eq!(cells_of(&format!("<font size=\"{n}\">A</font>")).2[0].size, want, "size {n}");
    }
}

#[test]
fn s_r62_a_line_height_is_a_share_a_length_or_normal_and_a_line_is_never_lower_than_its_blocks() {
    let line = |value: &str| cells_of(value).2[0].line;
    assert_eq!(line("<div style=\"line-height:normal\">A</div>"), -1.15);
    assert_eq!(line("<div style=\"line-height:2em\">A</div>"), -2.0);
    assert_eq!(line("<div style=\"line-height:200%\">A</div>"), -2.0);
    assert_eq!(line("<div style=\"line-height:24px\"><span style=\"font-size:6px\">A</span></div>"), -4.0, "an inherited length");
    assert_eq!(line("<div style=\"line-height:2\"><span style=\"font-size:24px\">A</span></div>"), -2.0, "an inherited number");
    assert_eq!(line("<span style=\"line-height:3\">A</span>"), -3.0, "an inline line-height can make a line higher");
    assert_eq!(line("<span style=\"line-height:0.1\">A</span>"), -1.2, "and never lower than the block's");
}

#[test]
fn s_r62_the_larger_of_two_spaces_counts_and_a_negative_one_is_added() {
    let before = |value: &str| cells_of(value).2[1].before;
    assert_eq!(before("<p style=\"margin-bottom:20px\">A</p><p style=\"margin-top:8px\">B</p>"), 20.0);
    assert_eq!(before("<p style=\"margin-bottom:8px\">A</p><p style=\"margin-top:20px\">B</p>"), 20.0);
    assert_eq!(before("<p style=\"margin-bottom:-4px\">A</p><p style=\"margin-top:10px\">B</p>"), 6.0);
    assert_eq!(before("<p style=\"margin-bottom:-14px\">A</p><p style=\"margin-top:10px\">B</p>"), 0.0, "a gap below 0 is 0");
    assert_eq!(before("<p>A</p><div><p>B</p></div>"), 12.0, "one space, not two");
    assert_eq!(before("A<table><tr><td><p>B</p></td></tr></table>"), 12.0);
}

#[test]
fn s_r62_nested_lists_indent_40_px_for_each_level_and_have_no_space_of_their_own() {
    let (_, _, got) = cells_of("<ul><li>A<ul><li>B<ol><li>C</li></ol></li></ul></li></ul>");
    let got: Vec<(f64, f64, &str)> = got.iter().map(|p| (p.left, p.before, p.text.as_str())).collect();
    assert_eq!(got, [(40.0, 12.0, "\u{2022} A"), (80.0, 0.0, "\u{2022} B"), (120.0, 0.0, "1. C")]);
}

#[test]
fn s_r62_the_text_align_of_the_same_element_wins_over_align_and_the_innermost_element_wins() {
    let aligns = |value: &str| cells_of(value).2.iter().map(|p| p.align).collect::<Vec<_>>();
    assert_eq!(aligns("<div align=\"middle\">A</div><div align=\"justify\">B</div><div style=\"text-align:justify\">C</div>"), [1.0, 3.0, 3.0]);
    assert_eq!(aligns("<center><div align=\"right\">A</div>B</center>"), [2.0, 1.0]);
    assert_eq!(aligns("<table><tr align=\"right\"><td>A</td></tr><tr><td align=\"center\">B</td></tr></table>"), [2.0, 1.0]);
    assert_eq!(aligns("<h2 align=\"center\">A</h2>"), [1.0]);
    assert_eq!(aligns("<span align=\"center\">A</span>"), [0.0], "an inline element has no paragraph to align");
}

#[test]
fn s_r62_the_text_of_the_label_stays_what_it_was() {
    let (_, _, got) = cells_of("<h1>A</h1><ul><li>B</li></ul><pre>C  D</pre><dl><dd>E</dd></dl><center>F</center>");
    let text: Vec<String> = got.iter().map(|p| p.text.clone()).collect();
    assert_eq!(text, ["A", "\u{2022} B", "C  D", "E", "F"]);
}

#[test]
fn a_hostile_label_of_10000_nested_lists_and_of_huge_lengths_stays_within_the_limits() {
    let deep = format!("{}A", "<ul style=\"margin:1e300px;padding-left:1e300px\"><li>".repeat(10_000));
    let (top, bottom, got) = cells_of(&deep);
    assert!(top <= 10000.0 && bottom <= 10000.0, "{top} {bottom}");
    assert!(got.iter().all(|p| p.left.abs() <= 10000.0 && p.before <= 10000.0 && p.line <= -0.01), "{:?}", &got[..got.len().min(3)]);
    let (_, _, got) = cells_of("<div style=\"margin:NaNpx;line-height:1e999;text-indent:-1e999px\">A</div>");
    assert_eq!((got[0].left, got[0].first, got[0].line), (0.0, 0.0, -1.2), "a number that is not finite is as if it were not there");
}

#[test]
fn a_plain_label_has_no_space_and_one_row_of_paragraph() {
    let read = read_cells(&labelled("2", "fontSize=12;", "A&#xa;B", 0.0, 0.0, 100.0, 40.0));
    let shape = only(&read);
    assert_eq!(ix_rows(&shape.sheet, "Paragraph").len(), 1);
}

/// Letters as small as a style may say have the plain line height, and not one of 0, as the share of their line past the largest number was written.
#[test]
fn letters_of_next_to_no_size_have_the_plain_line_height_in_their_cell() {
    let (_, _, got) = cells_of("<font style=\"font-size:1e-303px\">A</font>");
    assert_eq!((got[0].text.as_str(), got[0].line), ("A", -1.2));
}
