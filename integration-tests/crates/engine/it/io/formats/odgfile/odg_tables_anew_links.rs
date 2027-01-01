//! **A link in a table cell stays when the table is written anew** (a Save As from a flat `.fodg` or from a `.diacraft` file, a duplicate, a table that Undo brings back after a save): the words of a changed
//! cell are written with their links, as a save into the file writes them, and a link that cannot be written is told.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_keptns::{found_in, named_in};
use super::odg_links_kept::{Edit, bold, make, markup, shown_under, typed};
use super::odg_table_join::cell_id;
use super::odg_table_words::{STYLES, TABLE, cell, id_anywhere, paragraph, table};
use crate::io::check::save_check_misses::parse;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, package};

const URL: &str = "https://example.org/page";
const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const XLINK: &str = "http://www.w3.org/1999/xlink";

/// The frame `T` with `element` in it, on a page of a drawing with the styles of a table.
fn framed(element: &str) -> Drawing {
    let frame = format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"T\" svg:width=\"6cm\" svg:height=\"2cm\" svg:x=\"2cm\" svg:y=\"9cm\">{element}</draw:frame>"
    );
    let mut drawing = Drawing::new().page(&frame);
    drawing.auto.push_str(STYLES);
    drawing
}

/// A table of two columns and two rows whose first cell says `first`, `[words]` of it a link to a page; the other cells say `b1`, `a2` and `b2`.
fn drawing(first: &str) -> Drawing {
    let cells = [paragraph(&markup(first)), paragraph("b1"), paragraph("a2"), paragraph("b2")];
    framed(&table([&cells[0], &cells[1], &cells[2], &cells[3]]))
}

/// The session of `drawing` opened as a flat file, whose Save As writes the table anew.
fn flat(dir: &Dir, drawing: &Drawing) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    open_bytes_in(dir, "t.fodg", &drawing.flat_bytes())
}

fn packaged(dir: &Dir, bytes: &[u8]) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    open_bytes_in(dir, "t.odg", bytes)
}

/// What the cells of the file `bytes` say when it is opened, each link in brackets, its address under the attribute `href`.
fn cells_under(bytes: &[u8], href: &str) -> Vec<String> {
    let dir = Dir::new();
    let s = packaged(&dir, bytes);
    let shapes = s.document().unwrap().pages.iter().flat_map(|page| page.shapes.walk());
    let said = shapes.filter_map(|(shape, _)| shape.text.as_deref().map(|text| shown_under(text, href).trim_end_matches('\n').to_owned()));
    said.filter(|text| !text.is_empty()).collect()
}

fn cells_of(bytes: &[u8]) -> Vec<String> {
    cells_under(bytes, "xlink:href")
}

/// Makes `edit` on the first cell.
fn on_first_cell(s: &mut Session, edit: &Edit) {
    let id = cell_id(s, "T", (0, 0));
    make(s, id, edit);
}

/// The warnings of a save that name a link.
fn link_words(said: &Value) -> Vec<String> {
    let warnings = said["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str);
    warnings.filter(|words| words.contains("link")).map(str::to_owned).collect()
}

/// Every attribute of `content` is in a namespace a declaration binds, and each link has the address. → how many links there are.
#[track_caller]
fn links_in(content: &str) -> usize {
    let found = found_in(&parse(content));
    assert!(found.iter().all(|element| element.attrs.iter().all(|(ns, ..)| !ns.starts_with('?'))), "a prefix that nothing binds: {content}");
    let links = named_in(&found, TEXT, "a");
    let has_address = |attrs: &[(String, String, String)]| attrs.iter().any(|(ns, local, value)| ns == XLINK && local == "href" && value == URL);
    assert!(links.iter().all(|link| has_address(&link.attrs)), "{content}");
    links.len()
}

/// Saves the drawing of `s` as a new `.odg` that names no link, whose cells say `cells`. The file is opened and saved again after its table is moved: the links are where they were. → its `content.xml`.
#[track_caller]
fn saved_anew(s: &mut Session, dir: &Dir, cells: &[&str], what: &str) -> String {
    saved_anew_under(s, dir, cells, (what, "xlink:href"))
}

/// [`saved_anew`] for a file whose links say their address under the attribute `href`.
#[track_caller]
fn saved_anew_under(s: &mut Session, dir: &Dir, cells: &[&str], (what, href): (&str, &str)) -> String {
    let said = run(s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    assert_eq!(link_words(&said), Vec::<String>::new(), "{what}: {said}");
    let bytes = dir.read("new.odg");
    let content = content_of(&bytes);
    assert_eq!(cells_under(&bytes, href), cells, "{what}: {content}");
    let again = Dir::new();
    let mut s = packaged(&again, &bytes);
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.move", json!({ "ids": [table], "dx": 0.5, "dy": 0.0 }));
    run(&mut s, "file.save", json!({}));
    let second = again.read("t.odg");
    assert_eq!(cells_under(&second, href), cells, "{what}, saved again: {}", content_of(&second));
    content
}

#[test]
fn a_changed_cell_of_a_table_written_anew_keeps_its_links() {
    let cases = [
        ("its last word changed", "see [alpha] now", typed(10, 13, "then"), "see [alpha] then"),
        ("its first word changed", "see [alpha] now", typed(0, 3, "read"), "read [alpha] now"),
        ("a word made bold", "see [alpha] now", bold(0, 3), "see [alpha] now"),
        ("two links", "see [alpha] and [beta] now", typed(19, 22, "then"), "see [alpha] and [beta] then"),
        ("a link over the whole cell", "[alpha now]", bold(0, 5), "[alpha now]"),
    ];
    for (what, first, edit, now) in cases {
        let dir = Dir::new();
        let mut s = flat(&dir, &drawing(first));
        on_first_cell(&mut s, &edit);
        let content = saved_anew(&mut s, &dir, &[now, "b1", "a2", "b2"], what);
        assert_eq!(links_in(&content), now.matches('[').count(), "{what}: {content}");
    }
}

#[test]
fn a_cell_over_two_columns_keeps_its_link_when_written_anew() {
    let spanned = format!(
        "<table:table-cell table:style-name=\"cell\" table:number-columns-spanned=\"2\">{}</table:table-cell><table:covered-table-cell/>",
        paragraph(&markup("see [alpha] now"))
    );
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let row = |cells: &str| format!("<table:table-row table:style-name=\"row1\">{cells}</table:table-row>");
    let below = format!("{}{}", cell(&paragraph("a2")), cell(&paragraph("b2")));
    let element = format!("{TABLE}{column}{column}{}{}</table:table>", row(&spanned), row(&below));
    let dir = Dir::new();
    let mut s = flat(&dir, &framed(&element));
    on_first_cell(&mut s, &typed(10, 13, "then"));
    let content = saved_anew(&mut s, &dir, &["see [alpha] then", "a2", "b2"], "over two columns");
    assert_eq!(links_in(&content), 1, "{content}");
}

#[test]
fn a_duplicate_an_undone_table_and_a_diacraft_file_keep_the_links() {
    for how in ["a duplicate", "a table that Undo brought back", "by way of a .diacraft file"] {
        let dir = Dir::new();
        let mut s = packaged(&dir, &drawing("see [alpha] now").bytes());
        on_first_cell(&mut s, &typed(10, 13, "then"));
        let table = id_anywhere(s.document().unwrap(), "T");
        let tables = match how {
            "a duplicate" => {
                run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
                2
            }
            "a table that Undo brought back" => {
                run(&mut s, "shape.delete", json!({ "ids": [table] }));
                run(&mut s, "file.save", json!({}));
                run(&mut s, "edit.undo", json!({}));
                1
            }
            _ => {
                run(&mut s, "file.save_as", json!({ "path": dir.path("t.diacraft") }));
                s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": dir.path("t.diacraft") }));
                1
            }
        };
        let cells: Vec<&str> = ["see [alpha] then", "b1", "a2", "b2"].into_iter().cycle().take(4 * tables).collect();
        if !how.ends_with(".diacraft file") {
            let said = run(&mut s, "file.save", json!({}));
            assert_eq!(link_words(&said), Vec::<String>::new(), "{how}, into the file: {said}");
            assert_eq!(cells_of(&dir.read("t.odg")), cells, "{how}, into the file: {}", content_of(&dir.read("t.odg")));
        }
        let content = saved_anew(&mut s, &dir, &cells, how);
        assert_eq!(links_in(&content), tables, "{how}: {content}");
    }
}

#[test]
fn a_link_whose_words_are_typed_over_is_saved_into_the_file_and_as_a_new_one_alike() {
    let whole = |words: &str| -> Edit { ("shape.set_text", json!({ "text": words })) };
    let cases = [
        ("see [alpha] now", typed(4, 9, "beta"), "see [beta] now", None),
        ("see [alpha] now", whole("gone"), "gone", Some("1 link of the text of shape 1 on page 1 is not in the file")),
        ("see [alpha] and [beta]", whole("gone"), "gone", Some("2 links of the text of shape 1 on page 1 are not in the file")),
    ];
    for (first, edit, now, told) in cases {
        let dir = Dir::new();
        let mut s = packaged(&dir, &drawing(first).bytes());
        on_first_cell(&mut s, &edit);
        let into_the_file = run(&mut s, "file.save", json!({}));
        let other = Dir::new();
        let mut s = flat(&other, &drawing(first));
        on_first_cell(&mut s, &edit);
        let as_a_new_one = run(&mut s, "file.save_as", json!({ "path": other.path("new.odg") }));
        assert_eq!(link_words(&as_a_new_one), link_words(&into_the_file), "{first} to {now}: {as_a_new_one}");
        assert_eq!(link_words(&into_the_file).len(), usize::from(told.is_some()), "{into_the_file}");
        assert!(told.is_none_or(|told| link_words(&into_the_file).first().is_some_and(|words| words.starts_with(told))), "{into_the_file}");
        for bytes in [dir.read("t.odg"), other.read("new.odg")] {
            assert_eq!(cells_of(&bytes), [now, "b1", "a2", "b2"], "{first} to {now}: {}", content_of(&bytes));
        }
    }
}

#[test]
fn a_link_that_cannot_be_written_is_told() {
    // A prefix on the link's own tag that nothing binds: a new file cannot say it, so the link stays out.
    let source = String::from_utf8(drawing("see [alpha] now").flat_bytes()).unwrap().replace("<text:a ", "<text:a zz:note=\"1\" ");
    let dir = Dir::new();
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = open_bytes_in(&dir, "t.fodg", source.as_bytes());
    on_first_cell(&mut s, &typed(10, 13, "then"));
    let table = id_anywhere(s.document().unwrap(), "T");
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    let told = format!(
        "1 link of the text of shape {table} on page 1 is not in the file: the text round it was replaced, and the save did not find the words it was on in the new text"
    );
    assert_eq!(link_words(&said), [told], "{said}");
    let bytes = dir.read("new.odg");
    assert_eq!(cells_of(&bytes), ["see alpha then", "b1", "a2", "b2"]);
    assert_eq!(links_in(&content_of(&bytes)), 0);
}

/// `xml` with its text elements under `t:` and its links' attributes under `x:`, as a file of another program can have them.
fn other_prefixes(xml: &str) -> String {
    let names =
        [("xmlns:text=", "xmlns:t="), ("xmlns:xlink=", "xmlns:x="), ("<text:", "<t:"), ("</text:", "</t:"), (" text:", " t:"), (" xlink:", " x:")];
    names.iter().fold(xml.to_owned(), |xml, (from, to)| xml.replace(from, to))
}

/// `drawing` as a package with the other prefixes.
fn other_package(drawing: &Drawing) -> Vec<u8> {
    let part = |name: &str, xml: String| (name.to_owned(), xml.into_bytes());
    let parts = vec![
        part("content.xml", other_prefixes(&drawing.content_xml())),
        part("styles.xml", other_prefixes(&drawing.styles_xml())),
        part("meta.xml", drawing.meta_xml()),
    ];
    package("application/vnd.oasis.opendocument.graphics", parts)
}

#[test]
fn a_file_with_other_prefixes_keeps_its_links() {
    let drawing = drawing("see [alpha] now");
    let flat = other_prefixes(&String::from_utf8(drawing.flat_bytes()).unwrap()).into_bytes();
    let cases = [("t.fodg", "Save As"), ("t.fodg", "by way of a .diacraft file"), ("t.odg", "a duplicate"), ("t.odg", "by way of a .diacraft file")];
    for (name, how) in cases {
        let dir = Dir::new();
        diacraft_engine::measure::use_bundled_fonts();
        let source = if name == "t.fodg" { flat.clone() } else { other_package(&drawing) };
        let mut s = open_bytes_in(&dir, name, &source);
        on_first_cell(&mut s, &typed(10, 13, "then"));
        if how == "by way of a .diacraft file" {
            run(&mut s, "file.save_as", json!({ "path": dir.path("t.diacraft") }));
            s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": dir.path("t.diacraft") }));
        }
        let mut tables = 1;
        if how == "a duplicate" {
            let table = id_anywhere(s.document().unwrap(), "T");
            run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
            tables = 2;
        }
        let what = format!("{how} of {name}");
        let cells: Vec<&str> = ["see [alpha] then", "b1", "a2", "b2"].into_iter().cycle().take(4 * tables).collect();
        let content = saved_anew_under(&mut s, &dir, &cells, (&what, "x:href"));
        assert_eq!(links_in(&content), tables, "{what}: {content}");
    }
}

#[test]
fn many_cells_with_long_addresses_are_saved_with_all_of_them() {
    let address = format!("https://example.org/{}", "a".repeat(10_000));
    let linked = paragraph(&format!("see <text:a xlink:type=\"simple\" xlink:href=\"{address}\">alpha</text:a>"));
    let columns = "<table:table-column table:style-name=\"col3\"/>".repeat(8);
    let row = format!("<table:table-row table:style-name=\"row1\">{}</table:table-row>", cell(&linked).repeat(8));
    let element = format!("{TABLE}{columns}{}</table:table>", row.repeat(5));
    let dir = Dir::new();
    let mut s = flat(&dir, &framed(&element));
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "text.format", json!({ "ids": [table], "bold": true }));
    let said = run(&mut s, "file.save_as", json!({ "path": dir.path("new.odg") }));
    assert_eq!(link_words(&said), Vec::<String>::new(), "{said}");
    assert_eq!(content_of(&dir.read("new.odg")).matches(&address).count(), 40);
}
