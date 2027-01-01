//! **A row style or a row of a table in the default namespace** (`<style xmlns="…:style:1.0">`): the height of a row that a save writes is said under a prefix that a declaration binds, since an attribute
//! never takes the default namespace.

use super::odg_keptns::{found_in, named_in};
use super::odg_table_join::{SAME, picture, set_text};
use super::odg_table_words::{one_table, open_table, plain_table, saved_twice};
use crate::io::check::save_check_misses::parse;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in};

const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";

/// The row style `row1` of the drawings of a table, as they state it.
const ROW_STYLE: &str =
    "<style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style>";

/// The table whose row style is in the default namespace and holds `inside`.
fn styled(inside: &str) -> Drawing {
    let mut drawing = one_table(&plain_table());
    assert!(drawing.auto.contains(ROW_STYLE));
    let style = format!("<style style:name=\"row1\" style:family=\"table-row\" xmlns=\"{STYLE}\">{inside}</style>");
    drawing.auto = drawing.auto.replace(ROW_STYLE, &style);
    drawing
}

/// Types three lines into a cell of the table of `drawing`, saves, checks that each name of the part is bound and that the rows come back as high as they were drawn. → how many row styles of the
/// part say a height.
#[track_caller]
fn grown(drawing: &Drawing, what: &str) -> usize {
    let dir = Dir::new();
    let mut s = open_table(&dir, drawing);
    set_text(&mut s, "T", (0, 0), "a\nb\nc");
    let drawn = picture(&s, "T");
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    let found = found_in(&parse(&content));
    assert!(found.iter().all(|element| element.attrs.iter().all(|(ns, ..)| !ns.starts_with('?'))), "{what}: a prefix that nothing binds: {content}");
    let rows = named_in(&found, TABLE, "table-row");
    assert_eq!(rows.len(), 2, "{what}: {content}");
    let again = open_bytes_in(&Dir::new(), "again.odg", &bytes);
    let back = picture(&again, "T");
    assert!((drawn.0[0] - back.0[0]).abs() < SAME, "{what}: {drawn:?} came back as {back:?}: {content}");
    for (was, now) in drawn.1.iter().zip(&back.1) {
        assert!((was.1[3] - now.1[3]).abs() < SAME, "{what}: {drawn:?} came back as {back:?}: {content}");
    }
    named_in(&found, STYLE, "table-row-properties")
        .iter()
        .filter(|p| p.attrs.iter().any(|(ns, local, _)| ns == STYLE && local == "row-height"))
        .count()
}

#[test]
fn a_row_style_in_the_default_namespace_gets_a_height_that_reads() {
    for inside in ["<table-row-properties fo:background-color=\"#ffffff\"/>", "<table-row-properties style:row-height=\"1cm\"/>", ""] {
        assert!(grown(&styled(inside), inside) > 0, "{inside}");
    }
}

#[test]
fn a_row_in_the_default_namespace_gets_a_style_name_that_reads() {
    let element = plain_table()
        .replace("<table:table-row table:style-name=\"row1\">", &format!("<table-row xmlns=\"{TABLE}\">"))
        .replace("</table:table-row>", "</table-row>");
    assert!(element.contains("<table-row xmlns="), "{element}");
    assert!(grown(&one_table(&element), "a row in the default namespace") > 0);
}
