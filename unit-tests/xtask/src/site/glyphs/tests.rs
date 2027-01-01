use super::{Face, check_with};
use crate::site::app::tests::Dir;

const ASCII: &[(u32, u32)] = &[(0x20, 0x7E)];
const FACES: [Face; 1] = [Face { name: "serif", hash: "0123456789ab", ranges: ASCII }];
const ARROW: [(u32, u32); 1] = [(0x2192, 0x2192)];
const FILE: &str = "assets/hashed/serif.0123456789ab.woff2";

fn page(body: &str) -> String {
    format!("<!DOCTYPE html>\n<html lang=\"en\">\n<head><title>T</title></head>\n<body>{body}</body>\n</html>\n")
}

/// A site of one page with the subset of the table.
fn site(body: &str) -> (Dir, Vec<String>) {
    let dir = Dir::new("glyphs");
    dir.write("index.html", page(body));
    dir.write(FILE, "font");
    (dir, vec![FILE.to_owned(), "index.html".to_owned()])
}

fn checked(body: &str) -> Result<(), String> {
    let (dir, names) = site(body);
    check_with(&FACES, &ARROW, dir.path(), names.iter())
}

#[test]
fn a_character_of_a_page_that_no_subset_draws_is_refused_with_the_page_and_the_subset() {
    let error = checked("<p>Un nœud</p>").unwrap_err();
    for wanted in ["index.html", "U+0153", "serif"] {
        assert!(error.contains(wanted), "{wanted}: {error}");
    }
    assert!(checked("<p>nö</p>").is_err());
}

#[test]
fn a_character_of_the_list_and_what_a_browser_does_not_draw_are_let_through() {
    checked("<p>a \u{2192} b\u{a0}c\n</p>").unwrap();
    checked("<p>x</p><script>const s = \"œ\";</script><style>p::after { content: \"œ\"; }</style><!-- œ -->").unwrap();
    // A title is the browser's own words.
    let (dir, names) = site("<p>x</p>");
    dir.write("index.html", page("<p>x</p>").replace("<title>T</title>", "<title>nœud</title>"));
    check_with(&FACES, &ARROW, dir.path(), names.iter()).unwrap();
}

#[test]
fn a_subset_that_the_table_does_not_list_is_refused_and_a_site_with_none_is_not_checked() {
    let (dir, _) = site("<p>nœud</p>");
    let other = ["assets/hashed/serif.ffffffffffff.woff2".to_owned(), "index.html".to_owned()];
    let error = check_with(&FACES, &ARROW, dir.path(), other.iter()).unwrap_err();
    assert!(error.contains("serif.ffffffffffff.woff2") && error.contains("0123456789ab"), "{error}");
    let none = ["index.html".to_owned()];
    check_with(&FACES, &ARROW, dir.path(), none.iter()).unwrap();
}
