use super::*;

/// The window's panes are read from their words, which stay plain: the marks on their titles take none of them away.
#[test]
fn the_reader_finds_all_fifteen_panes() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let panes = arms_between(&read_source(&root, PANES).unwrap(), "const fn word(self)", "const fn title(self)");
    assert_eq!(panes.len(), 15, "{panes:?}");
    assert!(panes.contains("size_position") && panes.contains("refresh_conflicts") && panes.contains("simulation"), "{panes:?}");
}
