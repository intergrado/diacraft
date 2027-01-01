//! What the trees of a read take of the items that it may hold at once.

use super::*;
use crate::limits::Limits;

/// A tree of `nodes` nodes, and what it weighs.
fn tree(nodes: u64) -> (El, u64) {
    let bytes = format!("<a b=\"1\">{}</a>", "<c/>".repeat(usize::try_from(nodes - 2).unwrap()));
    (xml::parse(bytes.as_bytes()).unwrap(), (nodes * TREE_ALONE_BYTES).div_ceil(ITEM_BYTES as u64))
}

/// The tree of a part goes when the next is read, and that of the document file stays.
#[test]
fn the_trees_take_their_room_from_what_may_be_held_at_once() {
    let limits = Limits { max_held_items: 1_000, ..Limits::default() };
    let mut r = Reader::new(&limits);
    let own = XmlLimits::default();
    assert!(r.document_file_tree(b"<d><e/></d>", &own).unwrap().is_some());
    let file = r.trees_held();
    assert_eq!(file, (2 * TREE_ALONE_BYTES).div_ceil(ITEM_BYTES as u64));
    for nodes in [100, 40] {
        let left = r.next_part_nodes() as u64;
        assert_eq!(left, (1_000 - file) * ITEM_BYTES as u64 / TREE_ALONE_BYTES);
        let (part, weight) = tree(nodes);
        r.holds_part(&part);
        assert_eq!(r.trees_held(), file + weight);
    }
    let left = usize::try_from(1_000 - r.trees_held()).unwrap();
    assert!(r.take_items(left + 1).is_err(), "the items have what the trees leave");
    r.take_items(left).unwrap();
    assert_eq!(r.report.work.items, left as u64, "a tree is no item that was taken");
    assert_eq!(r.next_part_nodes() as u64, tree(40).1 * ITEM_BYTES as u64 / TREE_ALONE_BYTES, "and a tree has what the items leave");
}

/// A document file that is refused for want of room ends the read. One that is past the limits of every read, or no XML, is left unread as ever.
#[test]
fn a_document_file_that_has_no_room_is_not_left_out_in_silence() {
    let bytes = b"<d><e/><e/><e/></d>";
    let short = Limits { max_held_items: 10, ..Limits::default() };
    let refused = Reader::new(&short).document_file_tree(bytes, &XmlLimits::default());
    assert!(matches!(refused, Err(OdgError::Xml { error: XmlError::TooManyNodes { .. }, .. })), "{refused:?}");
    let few = XmlLimits { max_nodes: 3, ..XmlLimits::default() };
    for (limits, own, bytes) in [(&Limits::default(), &few, &bytes[..]), (&short, &few, bytes), (&short, &XmlLimits::default(), b"<d>")] {
        assert!(Reader::new(limits).document_file_tree(bytes, own).unwrap().is_none());
    }
}

#[test]
fn a_read_that_may_hold_any_number_of_items_weighs_no_tree() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    r.holds_part(&tree(1_000).0);
    assert_eq!((r.trees_held(), r.next_part_nodes()), (0, limits.max_read_xml_nodes));
}

/// **The data of one shape's style is weighed beside the trees of the parts while it is decoded**, and counted until the next data is parsed. One that has no room ends the read; one that is no XML, or
/// past the caps of every read, is told to the caller as ever.
#[test]
fn the_data_of_a_shape_takes_its_room_from_what_may_be_held_at_once() {
    let own = XmlLimits::default();
    let limits = Limits { max_held_items: 1_000, ..Limits::default() };
    let mut r = Reader::new(&limits);
    r.holds_part(&tree(100).0);
    let part = r.trees_held();
    let text = |nodes: usize| format!("<a>{}</a>", "<c/>".repeat(nodes - 1));
    assert!(r.data_tree(&text(50), &own).unwrap().is_ok());
    let data = (50 * TREE_ALONE_BYTES).div_ceil(ITEM_BYTES as u64);
    assert_eq!(r.trees_held(), part + data);
    assert!(r.data_tree(&text(150), &own).unwrap().is_ok(), "the data before it has been let go of");
    let refused = r.data_tree(&text(300), &own);
    assert!(matches!(refused, Err(OdgError::Xml { error: XmlError::TooManyNodes { .. }, .. })), "{refused:?}");
    assert!(r.data_tree("<a>", &own).unwrap().is_err());
    let few = XmlLimits { max_nodes: 3, ..XmlLimits::default() };
    assert_eq!(r.data_tree(&text(4), &few).unwrap(), Err(XmlError::TooManyNodes { limit: 3 }));
    assert_eq!(r.trees_held(), part);
    r.next_part_nodes();
    assert_eq!(r.trees_held(), 0);
}

/// **A read says the most nodes that it held at once**, whatever it may hold: the document file's, those of the part being read and those of one shape's data. A child of a page says those that were held
/// while it was read, and so the next one nothing of its data.
#[test]
fn the_most_nodes_held_at_once_are_counted_and_not_all_that_were_parsed() {
    for limits in [Limits::default(), Limits { max_held_items: 100_000, ..Limits::default() }] {
        let own = XmlLimits::default();
        let mut r = Reader::new(&limits);
        r.small_part_tree("meta.xml", b"<m><n/></m>").unwrap();
        assert_eq!(r.report.work.tree_nodes, 2);
        r.document_file_tree(b"<d><e/><e/><e/></d>", &own).unwrap();
        assert_eq!(r.report.work.tree_nodes, 4, "the small part has been let go of");
        r.next_part_nodes();
        r.holds_part(&tree(100).0);
        let mut page = Vec::new();
        for data in ["<a><b/></a>", "", "<a><b/><c/></a>"] {
            let start = r.child_start();
            if !data.is_empty() {
                r.data_tree(data, &own).unwrap().unwrap();
            }
            page.push(r.child_done(start).tree_nodes);
        }
        assert_eq!(page, [106, 104, 107]);
        r.next_part_nodes();
        r.holds_part(&tree(90).0);
        let start = r.child_start();
        assert_eq!(r.child_done(start).tree_nodes, 94, "the data of the part before is not this one's");
        assert_eq!(r.report.work.cost().tree_nodes, 107);
    }
}
