//! A line break put into a link of a drawing's text (`text:a`): each paragraph that has a character of the link holds it, with its address and the other attributes of its tag, and the save says
//! nothing of a link (item 7).
//!
//! Each edit is made twice: as the engine leaves it, with where each link stands settled in the text's data ([`links_after`]), and as a text that holds no such list.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList, Text, TextPart};
use diacraft_odg::table::edit::{CellEdit, TableEdit};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, Written, links_after, links_of, read, write_with};

use crate::package::flat::Flat;
use crate::package::flat_write;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part};
use crate::write::text::write_runs::{chars, chars_of, shape};

/// The start tag of the first link, with every attribute it has, and of the second.
const TAG: &str = r#"<text:a xlink:type="simple" xlink:href="https://example.org/page" office:target-frame-name="_blank" xlink:show="new">"#;

const OTHER: &str = r#"<text:a xlink:type="simple" xlink:href="https://example.org/site">"#;

const END: &str = "</text:a>";

const STYLES: &str = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;

/// The words of the first file, with "the page" (4 to 12) a link.
const WORDS: &str = "See the page";

const PAGE_URL: &str = "https://example.org/page";

const SITE_URL: &str = "https://example.org/site";

/// Where a link stands in the text: its paragraph, and the characters from which and before which it does.
type Stands = (usize, usize, usize);

fn link(tag: &str, words: &str) -> String {
    format!("{tag}{words}{END}")
}

fn p(inner: &str) -> String {
    format!("<text:p>{inner}</text:p>")
}

/// The paragraph of the first file.
fn page_line() -> String {
    p(&format!("See {}", link(TAG, "the page")))
}

/// The drawing whose shape `x` holds `inner` as its text.
fn drawing(inner: &str) -> Drawing {
    Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner))
}

fn opened(d: &Drawing, flat: bool) -> Open {
    if flat { open_bytes(Flat::of(d).bytes()) } else { open(d) }
}

/// The parts of a text with a line break put in at each of the character places `at`, which are in order and inside a part.
fn broken(parts: &[TextPart], at: &[usize]) -> Vec<TextPart> {
    let mut start = 0usize;
    let mut rest = at;
    parts
        .iter()
        .map(|part| {
            let TextPart::Chars(words) = part else { return part.clone() };
            let words: Vec<char> = words.chars().collect();
            let mut out = String::new();
            for (place, c) in words.iter().enumerate() {
                if rest.first() == Some(&start.saturating_add(place)) {
                    out.push('\n');
                    rest = &rest[1..];
                }
                out.push(*c);
            }
            start = start.saturating_add(words.len());
            chars(&out)
        })
        .collect()
}

/// Makes `now` the text of `shape`: `followed` as the engine does, else with no list of its links.
fn retype(shape: &mut Shape, now: Vec<TextPart>, followed: bool) {
    let was = Arc::clone(shape.text.as_ref().unwrap());
    let mut next = Text { parts: now, ext: if followed { was.ext.clone() } else { Default::default() } };
    if followed {
        let links = links_after(&was, &next, &mut 0);
        next.ext.make_mut().odf.links = links;
    }
    shape.text = Some(Arc::new(next));
}

fn parts_of(shape: &Shape) -> Vec<TextPart> {
    shape.text.as_ref().unwrap().parts.to_vec()
}

/// Calls `change` for the shape named `x`, in `list` or in a group of it.
fn change_x(list: &mut ShapeList, change: &mut dyn FnMut(&mut Shape)) -> bool {
    for at in 0..list.len() {
        let shape = Arc::make_mut(list.get_mut(at).unwrap());
        if shape.name.as_deref() == Some("x") {
            change(shape);
            return true;
        }
        if change_x(&mut shape.children, change) {
            return true;
        }
    }
    false
}

fn find_x(list: &ShapeList) -> Option<&Shape> {
    list.iter().find_map(|shape| if shape.name.as_deref() == Some("x") { Some(&**shape) } else { find_x(&shape.children) })
}

fn x(doc: &Document) -> &Shape {
    find_x(&doc.pages.get(0).unwrap().shapes).expect("no shape x")
}

fn change_text(o: &mut Open, followed: bool, at: &[usize]) {
    // `followed`, each break is a step of its own, as each Enter is, with where the links stand settled after it.
    let steps: Vec<Vec<usize>> =
        if followed { at.iter().enumerate().map(|(k, place)| vec![place.saturating_add(k)]).collect() } else { vec![at.to_vec()] };
    for step in steps {
        let now = broken(&parts_of(x(&o.doc)), &step);
        let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
        assert!(change_x(&mut page.shapes, &mut |shape| retype(shape, now.clone(), followed)), "no shape x");
    }
}

fn write(o: &Open, options: &WriteOptions) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), options).unwrap_or_else(|e| panic!("the save is refused: {e}"))
}

/// The markup of the text: the part of a package that holds it, or the whole of a flat file.
fn markup(bytes: &[u8], flat: bool) -> String {
    if flat { flat_write::text_of(bytes) } else { part(bytes, "content.xml") }
}

/// Where the links of the text of `shape` stand, each with its address.
fn standing(shape: &Shape) -> Vec<(Stands, String)> {
    let links = links_of(shape.text.as_deref().unwrap(), &mut 0);
    links
        .into_iter()
        .map(|found| {
            let href = found.element.attrs.get("xlink:href").unwrap_or_default().to_owned();
            ((found.at.paragraph, found.at.from, found.at.to), href)
        })
        .collect()
}

/// A save that tells of no link, whose file reads as the model's characters, and which a second save finds no edit.
fn saved(o: &Open) -> Written {
    let w = write(o, &WriteOptions::default());
    let classes: Vec<&str> = w.notes.iter().map(|note| note.class()).collect();
    assert!(classes.is_empty(), "{classes:?}");
    let back = open_bytes(w.bytes.clone());
    assert_eq!(chars_of(x(&back.doc)), chars_of(x(&o.doc)), "the file reads as the model's characters");
    let again = write(&Open { bytes: w.bytes.clone(), doc: o.doc.clone(), index: w.index.clone() }, &WriteOptions::default());
    assert!(!again.edited && again.bytes == w.bytes, "a second save is no edit");
    w
}

/// The words of a line, the spaces the file says as `text:s` among them.
fn said(words: &str) -> String {
    match words.strip_prefix(' ') {
        Some(rest) => format!("<text:s/>{rest}"),
        None => words.to_owned(),
    }
}

/// Puts a break at each of `at` in the text of the drawing `d`, saved every way, and holds the paragraphs written and the places the links of the file read again have.
fn every_way(d: &Drawing, at: &[usize], written: &str, stands: &[(Stands, &str)]) {
    in_ways(&[true, false], d, at, written, stands);
}

/// [`every_way`], with the links settled as the engine does (`true`), or with no list of them (`false`), as `ways` names.
fn in_ways(ways: &[bool], d: &Drawing, at: &[usize], written: &str, stands: &[(Stands, &str)]) {
    for followed in ways.iter().copied() {
        for flat in [false, true] {
            let mut o = opened(d, flat);
            change_text(&mut o, followed, at);
            let w = saved(&o);
            let what = format!("breaks {at:?}, followed {followed}, flat {flat}");
            let content = markup(&w.bytes, flat);
            assert!(content.contains(written), "{what}: {content}");
            let back = open_bytes(w.bytes);
            let expected: Vec<(Stands, String)> = stands.iter().map(|(at, href)| (*at, (*href).to_owned())).collect();
            assert_eq!(standing(x(&back.doc)), expected, "{what}: {content}");
        }
    }
}

/// The vector of the fault: the link on 4 to 12 of `See the page`, a break put in inside a word of it.
#[test]
fn a_break_inside_a_word_of_a_link_puts_the_link_on_both_lines() {
    let d = drawing(&page_line());
    for at in [5, 6, 7, 9, 11] {
        let (first, second) = WORDS.split_at(at);
        let (inside, rest) = (&first[4..], second);
        let written = format!("{}{}", p(&format!("See {}", link(TAG, inside))), p(&link(TAG, &said(rest))));
        every_way(&d, &[at], &written, &[((0, 4, at), PAGE_URL), ((1, 0, 12 - at), PAGE_URL)]);
    }
}

#[test]
fn two_breaks_inside_one_link_put_it_on_three_lines() {
    let written = format!("{}{}{}", p(&format!("See {}", link(TAG, "t"))), p(&link(TAG, "he p")), p(&link(TAG, "age")));
    let stands = [((0, 4, 5), PAGE_URL), ((1, 0, 4), PAGE_URL), ((2, 0, 3), PAGE_URL)];
    every_way(&drawing(&page_line()), &[5, 9], &written, &stands);
}

#[test]
fn a_break_in_a_link_whose_words_have_two_looks_keeps_both_looks() {
    let span = |words: &str| format!(r#"<text:span text:style-name="T1">{words}</text:span>"#);
    let inner = format!("See {}", link(TAG, &format!("the {}", span("page"))));
    let d = drawing(&p(&inner));
    // In the bold word, and before it.
    let written = format!("{}{}", p(&format!("See {}", link(TAG, &format!("the {}", span("pa"))))), p(&link(TAG, &span("ge"))));
    every_way(&d, &[10], &written, &[((0, 4, 10), PAGE_URL), ((1, 0, 2), PAGE_URL)]);
    let written = format!("{}{}", p(&format!("See {}", link(TAG, "t"))), p(&link(TAG, &format!("he {}", span("page")))));
    every_way(&d, &[5], &written, &[((0, 4, 5), PAGE_URL), ((1, 0, 7), PAGE_URL)]);
}

#[test]
fn two_links_of_one_line_with_a_break_in_each_stand_on_every_line() {
    // (With no list of them, two breaks of one step are placed by one look at the whole stretch, which keeps what stands at its ends.)
    let line = format!("See {} and {}", link(TAG, "the page"), link(OTHER, "the site"));
    let written = format!(
        "{}{}{}",
        p(&format!("See {}", link(TAG, "the p"))),
        p(&format!("{}<text:s/>and {}", link(TAG, "age"), link(OTHER, "the s"))),
        p(&link(OTHER, "ite"))
    );
    let stands = [((0, 4, 9), PAGE_URL), ((1, 0, 3), PAGE_URL), ((1, 8, 13), SITE_URL), ((2, 0, 3), SITE_URL)];
    in_ways(&[true], &drawing(&p(&line)), &[9, 22], &written, &stands);
}

#[test]
fn two_links_of_one_line_with_a_break_in_each_save_with_no_list_of_links() {
    let line = format!("See {} and {}", link(TAG, "the page"), link(OTHER, "the site"));
    let written = format!(
        "{}{}{}",
        p(&format!("See {}", link(TAG, "the p"))),
        p(&format!("{}<text:s/>and {}", link(TAG, "age"), link(OTHER, "the s"))),
        p(&link(OTHER, "ite"))
    );
    let stands = [((0, 4, 9), PAGE_URL), ((1, 0, 3), PAGE_URL), ((1, 8, 13), SITE_URL), ((2, 0, 3), SITE_URL)];
    in_ways(&[false], &drawing(&p(&line)), &[9, 22], &written, &stands);
}

/// A break, a save, and a break in the other link: that one changes only the text of its link, which ends the line.
#[test]
fn a_break_after_a_save_in_the_other_link_of_a_line_puts_it_on_both_lines() {
    let line = format!("See {} and {}", link(TAG, "the page"), link(OTHER, "the site"));
    for flat in [false, true] {
        let mut o = opened(&drawing(&p(&line)), flat);
        change_text(&mut o, true, &[9]);
        let first = saved(&o);
        let mut o = Open { bytes: first.bytes, doc: o.doc, index: first.index };
        change_text(&mut o, true, &[23]);
        let w = saved(&o);
        let content = markup(&w.bytes, flat);
        let written = format!("{}{}", p(&format!("{}<text:s/>and {}", link(TAG, "age"), link(OTHER, "the s"))), p(&link(OTHER, "ite")));
        assert!(content.contains(&written), "flat {flat}: {content}");
        let back = open_bytes(w.bytes);
        let stands: Vec<Stands> = standing(x(&back.doc)).into_iter().map(|(at, _)| at).collect();
        assert_eq!(stands, [(0, 4, 9), (1, 0, 3), (1, 8, 13), (2, 0, 3)], "flat {flat}: {content}");
    }
}

#[test]
fn a_break_in_a_link_inside_a_group_puts_the_link_on_both_lines() {
    let d = Drawing::a4().page(&format!("<draw:g>{}</draw:g>", shape("x", "1cm", &page_line())));
    let written = format!("{}{}", p(&format!("See {}", link(TAG, "t"))), p(&link(TAG, "he page")));
    every_way(&d, &[5], &written, &[((0, 4, 5), PAGE_URL), ((1, 0, 7), PAGE_URL)]);
}

/// The words of the cell of the only table of the file, as the reader reads them: the shape a table's group has for it.
fn cell_of(bytes: &[u8]) -> Shape {
    let (_, report) = read(bytes, &Limits::default()).unwrap();
    let words = &report.tables[0].grid.cells[0].words;
    let mut cell = Shape::new(1_000);
    cell.text.clone_from(&words.text);
    cell.sheet = Arc::new(words.sheet.clone());
    cell
}

/// The cell of a table: the writer is told what changed, and the words are written as a shape's are.
#[test]
fn a_break_in_a_link_inside_a_table_cell_puts_the_link_on_both_lines() {
    let table = format!(
        "<table:table><table:table-column/><table:table-row><table:table-cell>{}</table:table-cell></table:table-row></table:table>",
        page_line()
    );
    let frame = format!("<draw:frame draw:name=\"T\" svg:width=\"6cm\" svg:height=\"3cm\" svg:x=\"2cm\" svg:y=\"9cm\">{table}</draw:frame>");
    let d = Drawing::a4().page(&frame);
    for followed in [true, false] {
        for flat in [false, true] {
            let what = format!("followed {followed}, flat {flat}");
            let o = opened(&d, flat);
            let page = o.doc.pages.get(0).unwrap();
            let object = page.shapes.iter().find(|shape| shape.name_u.as_deref() == Some("T")).expect("the table");
            let cell = Arc::new(cell_of(&o.bytes));
            let mut new = Shape::clone(&cell);
            retype(&mut new, broken(&parts_of(&cell), &[5]), followed);
            let edit = CellEdit { row: 0, column: 0, spans: (1, 1), old: Some(Arc::clone(&cell)), new: Arc::new(new), differs: true };
            let edit = TableEdit { cells: vec![edit], ..TableEdit::default() };
            let options = WriteOptions { tables: Arc::new(HashMap::from([((page.id, object.id), edit)])), ..WriteOptions::default() };
            let w = write(&o, &options);
            let classes: Vec<&str> = w.notes.iter().map(|note| note.class()).collect();
            assert!(classes.is_empty(), "{what}: {classes:?}");
            let content = markup(&w.bytes, flat);
            let written = format!("{}{}", p(&format!("See {}", link(TAG, "t"))), p(&link(TAG, "he page")));
            assert!(content.contains(&written), "{what}: {content}");
            assert_eq!(standing(&cell_of(&w.bytes)), [((0, 4, 5), PAGE_URL.to_owned()), ((1, 0, 7), PAGE_URL.to_owned())], "{what}");
            let back = open_bytes(w.bytes.clone());
            let again = write(&back, &WriteOptions::default());
            assert!(!again.edited && again.bytes == w.bytes, "{what}: a second save is no edit");
        }
    }
}

/// A paragraph with a link that no edit touched keeps its bytes, and a paragraph whose link a line break does not divide is edited where it stands. (A `text:s` for one space is what a paragraph
/// written again loses.)
#[test]
fn a_line_break_that_divides_no_link_leaves_a_paragraph_with_a_link_as_it_is_written() {
    let first = format!("See {} and<text:s/>more", link(TAG, "the page"));
    let second = p(&format!("&#x54;ry {}", link(OTHER, "it")));
    let d = drawing(&format!("{}{second}", p(&first)));
    for followed in [true, false] {
        for at in [19, 5] {
            let mut o = open(&d);
            change_text(&mut o, followed, &[at]);
            let content = markup(&saved(&o).bytes, false);
            let what = format!("followed {followed}, break at {at}: {content}");
            assert!(content.contains(&second), "the paragraph nobody touched keeps its bytes, {what}");
            // Only a paragraph whose link is divided is written again, and the link is then in both.
            assert_eq!(content.contains("and<text:s/>"), at == 19, "{what}");
            assert_eq!(content.matches(TAG).count(), if at == 19 { 1 } else { 2 }, "{what}");
        }
    }
}

/// Taking the break out again before a save leaves the file as it was, and joining the two lines of a saved file leaves the link on its words.
#[test]
fn a_break_taken_out_again_leaves_the_link_on_its_words() {
    for followed in [true, false] {
        let original = open(&drawing(&page_line()));
        let was = parts_of(x(&original.doc));
        let mut o = open(&drawing(&page_line()));
        change_text(&mut o, followed, &[5]);
        let first = saved(&o);
        let mut back = Open { bytes: original.bytes.clone(), doc: o.doc.clone(), index: original.index.clone() };
        let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
        change_x(&mut page.shapes, &mut |shape| retype(shape, was.clone(), followed));
        let undone = write(&back, &WriteOptions::default());
        assert!(!undone.edited && undone.bytes == original.bytes, "followed {followed}: the break taken out before a save is no edit");

        let mut after = Open { bytes: first.bytes.clone(), doc: o.doc.clone(), index: first.index.clone() };
        let page = Arc::make_mut(after.doc.pages.get_mut(0).unwrap());
        change_x(&mut page.shapes, &mut |shape| retype(shape, was.clone(), followed));
        let joined = saved(&after);
        let content = markup(&joined.bytes, false);
        let back = open_bytes(joined.bytes);
        let words: Vec<Stands> = standing(x(&back.doc)).into_iter().map(|(at, _)| at).collect();
        assert_eq!(words.first().map(|(_, from, _)| *from), Some(4), "followed {followed}: {content}");
        assert_eq!(words.last().map(|(_, _, to)| *to), Some(12), "followed {followed}: {content}");
    }
}
