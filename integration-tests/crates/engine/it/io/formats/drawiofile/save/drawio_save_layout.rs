//! A changed HTML label says its spaces, indents and line heights again (S-W4, vector the way
//! back): the file is opened, one letter is changed, the drawing is saved as draw.io and opened again, and the margins and the cells each paragraph is given are those it had.

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, Owner, Resolver, RowKey, SheetRef, WriteOrigin};
use diacraft_engine::draw::set_text_range;

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell, key_of, reopen, save, style_of};
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, GR1, P1};

const CELL: &str = "html=1;whiteSpace=wrap;align=left;verticalAlign=top;spacing=0;fontSize=12;";

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The drawing of one cell of 200 by 160 px with `value` as its label.
fn open(value: &str) -> Document {
    open_styled(CELL, value)
}

fn open_styled(style: &str, value: &str) -> Document {
    let xml = format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"2\" value=\"{}\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"40\" width=\"200\" height=\"160\" as=\"geometry\"/></mxCell></root></mxGraphModel></diagram></mxfile>",
        escape(value)
    );
    reopen(&xml)
}

fn first_shape(doc: &Document) -> (u32, u32) {
    let page = doc.first_foreground_page().expect("a page");
    (page.id, page.shapes.iter().next().expect("a shape").id)
}

/// The name a save gives the cell of the shape: `s` and the shape's ID, which the reader gives it, whatever the ID of the cell it was read from.
fn saved_id(doc: &Document) -> String {
    format!("s{}", first_shape(doc).1)
}

/// The row of `Paragraph` that each paragraph of the text of the shape stands in, in order.
fn paragraph_rows(doc: &Document) -> Vec<u32> {
    let (page, id) = first_shape(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let worked = diacraft_engine::draw::worked::Worked::new(doc);
    let (mut row, mut starts, mut rows) = (0, true, Vec::new());
    for part in diacraft_engine::draw::shown_parts_with(&worked, &at).iter() {
        match part {
            diacraft_doc::TextPart::Pp(ix) => row = *ix,
            diacraft_doc::TextPart::Chars(chars) => {
                for ch in chars.chars() {
                    if starts {
                        rows.push(row);
                    }
                    starts = ch == '\n';
                }
            }
            _ => {}
        }
    }
    rows
}

/// The margins of the shape, and the cells of the row each paragraph of its text stands in, in order, as text. The number of a row says nothing: a saved label may take the alignment of the
/// cell from its first paragraph, so that the cell's own row, which no paragraph of the file stood in, is another one.
fn cells(doc: &Document) -> Vec<String> {
    let (page, id) = first_shape(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let res = Resolver::new(doc);
    let number = |addr: &CellAddr| {
        let found = res.resolve(&SheetRef::Shape(at.clone()), addr)?;
        found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number)
    };
    let mut out = Vec::new();
    for name in ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin"] {
        out.push(format!("{name}={:?}", number(&CellAddr::direct(name)).map(round)));
    }
    for (nth, ix) in paragraph_rows(doc).into_iter().enumerate() {
        let cell = |name: &str| number(&CellAddr::in_row("Paragraph", None, RowKey::Ix(ix), name)).map_or(0.0, round);
        out.push(format!(
            "paragraph {nth}: align {} before {} after {} left {} right {} first {} line {}",
            cell("HorzAlign"),
            cell("SpBefore"),
            cell("SpAfter"),
            cell("IndLeft"),
            cell("IndRight"),
            cell("IndFirst"),
            cell("SpLine")
        ));
    }
    out
}

/// A length in inches to the two decimals of a px that a saved label holds (S-W4), so that the hang of a number, 0.556 of its size for each sign, is the same before and after.
fn round(v: f64) -> f64 {
    let v = (v * 1e4).round() / 1e4;
    if v == 0.0 { 0.0 } else { v }
}

/// The characters of the text of the shape. A space after a space is one with no break, as a save writes it (S-W4): HTML would fold the two into one.
fn text(doc: &Document) -> String {
    let (page, id) = first_shape(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let worked = diacraft_engine::draw::worked::Worked::new(doc);
    diacraft_engine::draw::shown_parts_with(&worked, &at)
        .iter()
        .filter_map(|p| match p {
            diacraft_doc::TextPart::Chars(c) => Some(c.to_string()),
            diacraft_doc::TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect::<String>()
        .replace('\u{a0}', " ")
}

/// Changes the last letter of the label to `Z`.
fn change(doc: &mut Document) {
    let (page, id) = first_shape(doc);
    let n = text(doc).chars().count();
    assert!(set_text_range(doc, page, id, n - 1, n, "Z").expect("the text is changed"));
}

/// Opens `value`, changes a letter, saves, and opens again: → the saved `value`, the style, and the cells before and after.
fn way_back(value: &str) -> (String, String, Vec<String>, Vec<String>) {
    let mut doc = open(value);
    change(&mut doc);
    let before = cells(&doc);
    let (xml, _) = save(&doc);
    let id = saved_id(&doc);
    let element = cell(&xml, &id);
    let saved = attr(element, "value").expect("a value");
    let style = style_of(&xml, &id);
    let again = reopen(&xml);
    assert_eq!(text(&again), text(&doc), "{value}");
    (saved, style, before, cells(&again))
}

#[test]
fn v151_a_changed_label_of_two_paragraphs_keeps_their_gaps_as_margins() {
    let (saved, style, before, after) = way_back("<p>A</p><p>B</p>");
    assert_eq!(saved, "<div style=\"margin-top:12px\">A</div><div style=\"margin-top:12px;margin-bottom:12px\">Z</div>");
    for (key, want) in [("spacing", "0"), ("spacingTop", "0"), ("spacingBottom", "0")] {
        assert_eq!(key_of_str(&style, key).as_deref(), Some(want), "{key}: {style}");
    }
    assert_eq!(after, before);
}

fn key_of_str(style: &str, key: &str) -> Option<String> {
    style.split(';').find_map(|part| part.strip_prefix(key).and_then(|rest| rest.strip_prefix('=')).map(str::to_owned))
}

#[test]
fn every_space_indent_and_line_height_of_a_changed_label_is_said_again() {
    let labels = [
        "<h1>A</h1><p>B</p>",
        "<p style=\"margin:0 0 5px\">A</p><p style=\"margin-top:9px\">B</p>",
        "<div style=\"padding-bottom:5px\">A</div><p style=\"margin:9px 0\">B</p>",
        "A<p></p>B",
        "<ul><li>A</li><li>B<ul><li>C</li></ul></li></ul>D",
        "<ol><li>A</li></ol><blockquote>B</blockquote>",
        "<div style=\"margin-left:20px\"><div style=\"padding-left:6px;text-indent:10px\">A</div></div><div style=\"margin-right:5px\">B</div>",
        "<div style=\"line-height:1.5\">A</div><div style=\"line-height:30px\">B</div><div>C</div>",
        "<div style=\"line-height:150%;font-size:20px\">A</div><div style=\"line-height:2em\">B</div>",
        "<div>x</div><div><font style=\"font-size:8px\">A<br>B</font></div>",
        "<div>x</div><div><span style=\"font-size:8px\">y</span> <span style=\"font-size:20px\">z</span></div>",
        "A<hr>B",
        "<p>A</p><hr size=\"1\"><p>B</p>",
        "<div align=\"right\">A</div><center>B</center><p align=\"justify\">C</p>",
        "<div>x</div><div><code>A</code> and <tt>B</tt></div>",
        "<div>x</div><pre>A  b</pre><div><small>y</small></div>",
    ];
    for label in labels {
        let (saved, _, before, after) = way_back(label);
        assert_eq!(after, before, "{label}: {saved}");
    }
}

#[test]
fn the_sentence_of_what_a_save_loses_no_longer_names_indents_or_spacing() {
    let mut doc = open("<p style=\"margin-left:9px\">A</p><p>B</p>");
    change(&mut doc);
    let (_, saved) = save(&doc);
    assert!(saved.written.notes.iter().all(|n| n.class != "drawio_write_text_format_dropped"), "{:?}", saved.written.notes);
}

/// Writes `cells` to the shape of `doc`.
fn write(doc: &mut Document, cells: &[(CellAddr, Cell)]) {
    let (page, id) = first_shape(doc);
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let writes = cells
        .iter()
        .map(|(addr, cell)| {
            (SheetRef::Shape(at.clone()), CellWrite { addr: addr.clone(), edit: CellEdit::Cell(cell.clone()), origin: WriteOrigin::AutomationForce })
        })
        .collect();
    doc.write_batch(writes).expect("the cells are written");
}

#[test]
fn v151_a_shape_of_two_paragraphs_with_spaces_of_its_own_is_said_with_margins_that_draw_io_takes_the_larger_of() {
    let mut doc = open("<p>A</p><p>B</p>");
    change(&mut doc);
    let px = |v: f64| Cell::inches(v / 100.0);
    let paragraph = |ix: u32, name: &str| CellAddr::in_row("Paragraph", None, RowKey::Ix(ix), name);
    write(
        &mut doc,
        &[
            (CellAddr::direct("TopMargin"), px(4.0)),
            (CellAddr::direct("BottomMargin"), px(4.0)),
            (paragraph(1, "SpBefore"), px(6.0)),
            (paragraph(1, "SpAfter"), px(3.0)),
            (paragraph(2, "SpBefore"), px(5.0)),
            (paragraph(2, "SpAfter"), px(0.0)),
        ],
    );
    let (xml, _) = save(&doc);
    let id = saved_id(&doc);
    let value = attr(cell(&xml, &id), "value").expect("a value");
    assert_eq!(value, "<div style=\"margin-top:6px\">A</div><div style=\"margin-top:8px\">Z</div>");
    assert_eq!(key_of(&xml, &id, "spacingTop").as_deref(), Some("-7"), "{xml}");
    assert_eq!(key_of(&xml, &id, "spacingBottom").as_deref(), Some("4"), "{xml}");
    let again = reopen(&xml);
    assert_eq!(cells(&again)[0], "TopMargin=Some(0.04)");
}

#[test]
fn a_paragraph_of_letters_smaller_than_its_cell_has_their_size_on_its_div() {
    let mut doc = open_styled("html=1;whiteSpace=wrap;fontSize=20;", "<div>Z</div><div><span style=\"font-size:8px\">small</span> big</div>");
    change(&mut doc);
    let (xml, _) = save(&doc);
    let value = attr(cell(&xml, &saved_id(&doc)), "value").expect("a value");
    assert!(value.contains("<div style=\"font-size:8px\">small<span style=\"font-size:20px\"> biZ</span></div>"), "{value}");
}

/// The `value` that a save as draw.io gives the rectangle of an `.odg` of another program, whose lines are measured by the font: `paragraphs`, in the paragraph `styles`.
fn saved_from_odg(styles: &str, paragraphs: &str) -> String {
    let shape = format!(r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="4cm">{paragraphs}</draw:rect>"#);
    let odg = Drawing { auto: format!("{GR1}{P1}{styles}"), ..Drawing::new() }.page(&shape).bytes();
    let dir = Dir::new();
    let session = opened(&dir.write("words.odg", &odg));
    let doc = session.document().expect("a drawing");
    let (xml, _) = save(doc);
    attr(cell(&xml, &saved_id(doc)), "value").expect("a value")
}

fn paragraph_style(name: &str, properties: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="paragraph"><style:paragraph-properties {properties}/></style:style>"#)
}

/// A line of one font is draw.io's own line of 1.2: a share of the font's line is that share of 1.2, and a single line needs no word.
#[test]
fn a_share_of_a_font_line_is_said_as_that_share_of_a_draw_io_line() {
    let value = saved_from_odg(&paragraph_style("H", r#"fo:line-height="150%""#), r#"<text:p>A</text:p><text:p text:style-name="H">B</text:p>"#);
    assert_eq!(value, "<div>A</div><div style=\"line-height:1.8\">B</div>");
}

/// A drawing measured by the font takes the larger of the two spaces between two paragraphs, 0.254 cm, and not their sum.
#[test]
fn the_larger_of_two_spaces_of_an_odg_drawing_is_the_margin_between_its_paragraphs() {
    let styles = paragraph_style("U", r#"fo:margin-bottom="0.254cm""#) + &paragraph_style("L", r#"fo:margin-top="0.127cm""#);
    let value = saved_from_odg(&styles, r#"<text:p text:style-name="U">A</text:p><text:p text:style-name="L">B</text:p>"#);
    assert_eq!(value, "<div>A</div><div style=\"margin-top:10px\">B</div>");
}
