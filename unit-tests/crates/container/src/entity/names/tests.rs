use diacraft_testkit_base::tsv;

use super::{NAMES, named};

const VECTORS: &str = include_str!("html401.tsv");

#[test]
fn every_name_of_html_401_gives_its_character() {
    let rows = tsv::rows(VECTORS);
    assert_eq!(rows.len(), 252, "the names of the three entity sets");
    assert_eq!(NAMES.len(), rows.len(), "no name beside them");
    for row in rows {
        let code = u32::from_str_radix(row.get("code"), 16).unwrap();
        assert_eq!(named(row.get("name")).map(u32::from), Some(code), "{}", row.get("name"));
    }
}

/// A binary search needs it: byte order, with no name twice.
#[test]
fn the_table_is_in_order() {
    for pair in NAMES.windows(2) {
        assert!(pair[0].0 < pair[1].0, "{pair:?}");
    }
}
