//! A row of a catalog of the window, of the Help or of the website: its English is judged as the text it translates, and its translation may hold a program's name that the English holds.

use xtask::release::brands::{DENY, PRODUCT_USES, scan};

use crate::TempDir;

const CATALOG: &str = "i18n/app/locales/da/diacraft.tsv";

/// The name of the reference product, which no file of this test holds whole.
fn name() -> &'static str {
    DENY.iter().copied().find(|name| name.starts_with('v')).unwrap()
}

/// The names that `cargo xtask brands` finds in the catalog at `path` of one row, `row`, of a tree whose list of words is `list`.
fn found_at(path: &str, list: &str, row: &str) -> Vec<(usize, &'static str)> {
    let dir = TempDir::new("brands-catalog");
    dir.write("i18n/app/source.tsv", list);
    dir.write(path, row);
    scan(dir.path(), &[path.to_owned()]).unwrap().into_iter().map(|hit| (hit.line, hit.term)).collect()
}

/// [`found_at`] the window's catalog.
fn found(list: &str, row: &str) -> Vec<(usize, &'static str)> {
    found_at(CATALOG, list, row)
}

/// A topic of the Help and a use of a name in it, by `PRODUCT_USES`.
fn topic_use() -> (&'static str, &'static str) {
    let in_topic = |(file, _): &&(&str, &str)| file.starts_with("help/topics/shapes/");
    let (file, text) = PRODUCT_USES.iter().find(in_topic).unwrap();
    let topic = file.rsplit('/').next().and_then(|name| name.strip_suffix(".md")).unwrap();
    (topic, text)
}

#[test]
fn a_name_in_the_english_of_a_row_the_list_holds_is_no_finding() {
    let name = name();
    let list = format!("cli\tA {name} file\tapps/x.rs\t\n");
    assert_eq!(found(&list, &format!("cli\tA {name} file\ten fil\n")), []);
}

#[test]
fn a_name_the_english_holds_may_stand_in_the_translation() {
    let name = name();
    let list = format!("cli\tA {name} file\tapps/x.rs\t\n");
    assert_eq!(found(&list, &format!("cli\tA {name} file\ten {name}-fil\n")), []);
}

#[test]
fn a_name_in_a_translation_whose_english_has_none_is_a_finding() {
    let name = name();
    assert_eq!(found("cli\tA file\tapps/x.rs\t\n", &format!("cli\tA file\ten {name}-fil\n")), [(1, name)]);
    // A name the English holds lets no other name through.
    let other = DENY.iter().copied().find(|name| name.starts_with("lucidc")).unwrap();
    let list = format!("cli\tA {name} file\tapps/x.rs\t\n");
    let hits = found(&list, &format!("cli\tA {name} file\ten {other}-fil\n"));
    assert!(hits.contains(&(1, other)), "{hits:?}");
}

#[test]
fn an_english_column_that_the_list_does_not_hold_is_a_finding() {
    let name = name();
    let list = format!("cli\tA {name} file\tapps/x.rs\t\n");
    // Other words, the same words in another context, and a tree with no list.
    assert_eq!(found(&list, &format!("cli\tAn old {name} file\ten fil\n")), [(1, name)]);
    assert_eq!(found(&list, &format!("tip\tA {name} file\ten fil\n")), [(1, name)]);
    assert_eq!(found("", &format!("cli\tA {name} file\ten fil\n")), [(1, name)]);
}

#[test]
fn a_row_of_a_topic_may_hold_what_its_topic_may_hold() {
    let (topic, text) = topic_use();
    let path = format!("i18n/help/fr/{topic}.tsv");
    assert_eq!(found_at(&path, "", &format!("para\t{text}\t{text}\n")), []);
    // The same words are no use in another topic.
    assert!(!found_at("i18n/help/fr/add-pages.tsv", "", &format!("para\t{text}\t{text}\n")).is_empty());
}

#[test]
fn a_row_of_a_topic_holds_no_name_that_its_topic_or_english_does_not() {
    let (topic, _) = topic_use();
    let path = format!("i18n/help/fr/{topic}.tsv");
    let name = name();
    assert_eq!(found_at(&path, "", &format!("para\tA {name} file\tun fichier\n")), [(1, name)]);
    assert_eq!(found_at(&path, "", &format!("para\tA file\tun fichier {name}\n")), [(1, name)]);
}
