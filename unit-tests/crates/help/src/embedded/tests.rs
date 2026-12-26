use std::io::Write as _;

use super::*;
use crate::from_parts;

/// A text packed the way `build.rs` packs a table.
fn packed(text: &[u8]) -> Vec<u8> {
    let mut out = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
    out.write_all(text).unwrap();
    out.finish().unwrap()
}

/// The three tables of the repository, as they are read back from the program.
#[test]
fn the_packed_tables_read_back_to_the_letter() {
    assert_eq!(unpacked(TIPS), include_str!("../../../../../help/tips.tsv"), "tips.tsv");
    assert_eq!(unpacked(MAP), include_str!("../../../../../help/map.tsv"), "map.tsv");
    assert_eq!(unpacked(SECTIONS), include_str!("../../../../../help/sections.tsv"), "sections.tsv");
    let tables = [TIPS, MAP, SECTIONS].map(<[u8]>::len).iter().sum::<usize>();
    let text = [TIPS, MAP, SECTIONS].map(|pack| unpacked(pack).len()).iter().sum::<usize>();
    assert!(tables * 2 < text, "the three take {tables} bytes packed and {text} as text");
}

/// A pack that is cut, or is no deflate stream at all, is an empty table, and the tree reads with no table of it: nothing panics.
#[test]
fn a_pack_that_is_cut_gives_empty_tables() {
    let cut = &TIPS[..TIPS.len() / 2];
    assert_eq!(unpacked(cut), "", "a cut pack");
    assert_eq!(unpacked(&[]), "", "no bytes");
    assert_eq!(unpacked(b"this is not a deflate stream at all, only words"), "", "other bytes");
    let [tips, map, sections] = [cut, &MAP[..MAP.len() / 2], &SECTIONS[..SECTIONS.len() / 2]].map(unpacked);
    let bundle = from_parts(&crate::Parts { tips: &tips, map: &map, sections: &sections, ..crate::Parts::default() });
    assert!(bundle.map().rows().is_empty(), "the map is empty");
    assert!(bundle.sections().sections().is_empty(), "the sections are empty");
}

/// A text of the limit is read whole; one byte more is an empty table, and no more than the limit is kept in the doing.
#[test]
fn a_table_past_the_limit_is_an_empty_table() {
    let at = vec![b'a'; MAX_TABLE_BYTES];
    assert_eq!(unpacked(&packed(&at)).len(), MAX_TABLE_BYTES);
    let over = vec![b'a'; MAX_TABLE_BYTES + 1];
    assert_eq!(unpacked(&packed(&over)), "");
    let far = vec![b'a'; MAX_TABLE_BYTES * 8];
    assert_eq!(unpacked(&packed(&far)), "", "a bomb");
}

/// The tree is read, and so the tables inflated, once: however often it is asked for.
#[test]
fn the_embedded_tree_inflates_its_tables_once() {
    for _ in 0..3 {
        let bundle = embedded();
        assert!(!bundle.map().rows().is_empty(), "the tree is read");
    }
    assert_eq!(tally::tree_reads(), 1);
}
