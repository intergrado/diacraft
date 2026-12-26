use super::*;

#[test]
fn a_master_is_listed_under_what_its_pattern_flags_say() {
    // The bits say what a master is: 1 a line pattern (16, 32, 48 and 64 how it covers the line), 2 a line end (256 and 1024 how it is drawn), 4 a fill pattern
    // (4096, 8192 and 16384 how it covers the fill). DiaCraft writes 4 and 16388 for its own fill patterns.
    let table: [(Branch, &[u32]); 4] = [
        (Branch::Masters, &[0, 8, 16, 64]),
        (Branch::LinePatterns, &[1, 17, 33, 49, 65, 81, 113]),
        (Branch::LineEnds, &[2, 258, 1026, 1282]),
        (Branch::FillPatterns, &[4, 4100, 8196, 16388, 20484]),
    ];
    assert_eq!(Branch::of_master(None), Branch::Masters);
    for (branch, flags) in table {
        for flags in flags {
            assert_eq!(Branch::of_master(Some(*flags)), branch, "PatternFlags {flags}");
        }
    }
}
