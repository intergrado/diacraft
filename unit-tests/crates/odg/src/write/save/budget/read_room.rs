//! What the read of a file that a save made is held to, and what a refusal of it says.

use diacraft_container::XmlError;

use super::*;

/// **The drawing has all that the trees leave, and the trees all that the drawing leaves**: a read is made wherever what it holds fits the room together, with a sixteenth to spare, however little of it
/// is its tree.
#[test]
fn a_read_is_made_wherever_all_that_it_holds_fits_the_room() {
    let doc = drawing(&[(1..=4).map(|id| framed(id, f64::from(id) * 0.5, 300)).collect()]);
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let (_, report) = read(&bytes, &Limits::default()).unwrap();
    let cost = report.index.read_cost();
    let (model, tree) = (cost.items * index::ITEM_BYTES, cost.tree_nodes * index::TREE_ALONE_BYTES);
    assert!(model > 2 * tree, "a drawing of {model} bytes and trees of {tree}: more than half of the room is the drawing's");
    let all = model + tree + cost.inflated_bytes;
    let mut work = WriteWork { memory_room: bytes.len() as u64 + all + all / 16, ..WriteWork::default() };
    assert_eq!(
        items_of_a_read(&bytes, &Limits::default(), &mut work),
        Some(cost.items),
        "{all} bytes hold {model}, {tree} and {}",
        cost.inflated_bytes
    );
}

/// **What a read may hold at once is all that is left of the room**, its trees among it, and no cap of the caller's is raised.
#[test]
fn a_read_may_hold_at_once_what_is_left_of_the_room() {
    let limits = Limits::default();
    let given = read_limits(1_000, 1_000 + 64 * 5_000 + 63, &limits).unwrap();
    assert_eq!((given.max_held_items, given.max_items), (5_000, 5_000));
    let given = read_limits(0, 64 * 30_000_000, &limits).unwrap();
    assert_eq!((given.max_held_items, given.max_items), (30_000_000, limits.max_items), "the trees have room beside a drawing of the most items");
    let few = Limits { max_held_items: 10, max_items: 20, ..Limits::default() };
    assert_eq!(read_limits(0, 1 << 30, &few), Some(few));
    assert!(read_limits(1_001, 1_000, &limits).is_none());
}

/// **A refusal at the caller's own cap is the file's, however little room was left**: a tree past the most nodes that any read takes, and a drawing past the most items.
#[test]
fn a_refusal_at_the_callers_own_cap_is_the_files() {
    let limits = Limits::default();
    let nodes = |limit: usize| OdgError::Xml { part: "content.xml".to_owned(), error: XmlError::TooManyNodes { limit } };
    let items = |max: usize| OdgError::Limit { kind: LimitKind::Items, max: max as u64 };
    let own = limits.max_read_xml_nodes.min(limits.container.xml.max_nodes);
    // There is room for every item that a read may take, and more.
    let wide = read_limits(0, 64 * 30_000_000, &limits).unwrap();
    for (e, lowered) in [(nodes(own), false), (nodes(own - 1), true), (items(limits.max_items), false), (items(30_000_000), true)] {
        assert_eq!(is_a_lowered_cap(&e, &wide, &limits), lowered, "{e:?}");
    }
    let narrow = read_limits(0, 64 * 1_000, &limits).unwrap();
    for e in [nodes(300), items(1_000)] {
        assert!(is_a_lowered_cap(&e, &narrow, &limits), "{e:?}");
        assert!(!is_a_lowered_cap(&e, &limits, &limits), "nothing was lowered: {e:?}");
    }
}
