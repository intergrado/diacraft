//! A catalog of the website: what it gives for a row, and what it may not hold.

use super::Catalog;

fn parse(text: &str) -> Result<Catalog, String> {
    Catalog::parse("i18n/site/xx/index.tsv", "xx", text)
}

#[test]
fn a_row_is_found_by_its_context_then_without_one_and_its_escapes_are_read() {
    let catalog = parse("# a comment\n\n\tOpen it\tXi open\nsite\tOpen it\tXi site\n\tTwo\\tcolumns \\\\ here\tXi\\tzwei \\\\ hier\n").unwrap();
    assert_eq!(catalog.get("", "Open it"), Some("Xi open"));
    assert_eq!(catalog.get("site", "Open it"), Some("Xi site"));
    assert_eq!(catalog.get("", "Two\tcolumns \\ here"), Some("Xi\tzwei \\ hier"));
    assert_eq!(catalog.get("", "Not there"), None);
}

#[test]
fn the_rows_are_listed_in_the_order_of_the_file_as_the_file_writes_them() {
    let catalog = parse("\tb\\tx\tXi\nsite\ta\tXi\n").unwrap();
    assert_eq!(catalog.rows(), [(String::new(), "b\\tx".to_owned()), ("site".to_owned(), "a".to_owned())]);
}

#[test]
fn a_row_that_breaks_the_rules_is_refused_with_the_file_and_the_line() {
    for (text, words) in [
        ("\tone\ttwo\n\tbroken\n", "line 2"),
        ("\tone\ttwo\n\tone\tthree\n", "defined twice"),
        ("\t{a1}x{/a1}\ty\n", "placeholders differ"),
        ("\tone\t\n", "empty"),
    ] {
        let error = parse(text).map(|_| ()).unwrap_err();
        assert!(error.contains("i18n/site/xx/index.tsv") && error.contains(words), "{text:?}: {error}");
    }
}

#[test]
fn a_catalog_past_the_numbers_of_a_catalog_is_refused() {
    let long = format!("\tone\t{}\n", "x".repeat(diacraft_i18n::limits::MAX_ROW_BYTES));
    assert!(parse(&long).map(|_| ()).unwrap_err().contains("line 1"));
    let many: String = (0..=diacraft_i18n::limits::MAX_ROWS).map(|n| format!("\t{n}\t{n}\n")).collect();
    assert!(parse(&many).map(|_| ()).unwrap_err().contains("rows"));
    let big = "#".repeat(diacraft_i18n::limits::MAX_CATALOG_BYTES + 1);
    assert!(parse(&big).map(|_| ()).unwrap_err().contains("bytes"));
}
