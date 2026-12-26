use super::*;

/// The figures of the children of a page are added up, and the largest child is the largest one of them. Their trees are not held together: the most nodes are those of one of them.
#[test]
fn the_children_of_a_page_are_added_up_and_the_largest_is_told() {
    let mut page = PageRead::default();
    for (items, let_go, tree_nodes) in [(10, 8, 300), (40, 30, 500), (7, 7, 200)] {
        page.add(PageRead { items, let_go, largest: let_go, tree_nodes, ..PageRead::default() });
    }
    assert_eq!((page.items, page.let_go, page.largest, page.tree_nodes, page.beside_changed), (57, 45, 30, 500, false));
    page.add(PageRead { items: u64::MAX, let_go: u64::MAX, largest: 1, ..PageRead::default() });
    assert_eq!((page.items, page.let_go, page.largest), (u64::MAX, u64::MAX, 30), "a sum past the largest number stays there");
}

/// Two indexes are equal when they say the same of the file, whatever the reads that made them cost.
#[test]
fn what_a_read_cost_is_no_part_of_a_comparison_of_two_indexes() {
    assert_eq!(PageRead { items: 1, let_go: 1, largest: 1, beside_changed: true, ..PageRead::default() }, PageRead::default());
}
