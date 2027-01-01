use super::*;

fn name_of(c: u32) -> Option<&'static str> {
    block_of(c).map(|b| b.name)
}

#[test]
fn the_table_is_sorted_without_overlap_and_each_block_starts_a_column() {
    assert_eq!(BLOCKS.len(), 353);
    assert!(BLOCKS.windows(2).all(|w| w[0].last < w[1].first));
    assert!(BLOCKS.iter().all(|b| b.first % 16 == 0 && b.first < b.last && !b.name.is_empty()));
}

#[test]
fn a_code_point_has_the_block_that_holds_it() {
    assert_eq!(name_of(0), Some("Basic Latin"));
    assert_eq!(name_of(0x00AD), Some("Latin-1 Supplement"));
    assert_eq!(name_of(0x2153), Some("Number Forms"));
    assert_eq!(name_of(0x4E00), Some("CJK Unified Ideographs"));
    assert_eq!(name_of(0xE000), Some("Private Use Area"));
    assert_eq!(name_of(0x1F600), Some("Emoticons"));
    assert_eq!(name_of(0x10_FFFF), Some("Supplementary Private Use Area-B"));
    assert_eq!(block_of('A').map(|b| (b.first, b.last)), Some((0, 0x7F)));
}

#[test]
fn a_code_point_in_a_gap_or_past_the_code_space_has_no_block() {
    assert_eq!(name_of(0x2FE0), None);
    assert_eq!(name_of(0x11_0000), None);
    assert_eq!(name_of(u32::MAX), None);
}
