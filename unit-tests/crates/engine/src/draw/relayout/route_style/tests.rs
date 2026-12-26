use super::*;

/// A connector whose ends are glued to the shapes `raw`, with `ends` the shapes of the scope they belong to.
fn wire(id: u32, ends: [Option<usize>; 2], raw: [Option<u32>; 2]) -> Wire {
    Wire { id, ends, raw }
}

#[test]
fn a_connector_is_of_a_selection_only_when_it_is_named() {
    let named: HashSet<u32> = [1, 2, 9].into_iter().collect();
    assert!(of_selection(&wire(9, [None, None], [Some(7), Some(8)]), &named), "named itself");
    assert!(!of_selection(&wire(4, [Some(0), Some(1)], [Some(1), Some(2)]), &named), "between two shapes laid out, not named");
    assert!(!of_selection(&wire(4, [None, None], [Some(1), Some(2)]), &named), "between two shapes named, not named");
    assert!(!of_selection(&wire(4, [Some(0), None], [Some(1), Some(3)]), &named), "one end at a shape of the selection");
    assert!(!of_selection(&wire(4, [None, None], [None, None]), &named), "glued to nothing");
}

#[test]
fn the_cells_of_the_connectors_follow_the_box() {
    let wires = [wire(4, [Some(0), Some(1)], [Some(1), Some(2)]), wire(5, [Some(1), None], [Some(2), Some(3)])];
    assert!(connector_cells(Routing::Keep, None, &wires).is_empty());
    assert!(connector_cells(Routing::Apply(2.0, 1.0), None, &wires).is_empty(), "the page takes it and a connector's own cells stay");
    assert!(connector_cells(Routing::Apply(2.0, 1.0), Some(&[1, 2]), &wires).is_empty(), "shapes alone: no connector is selected");
    assert_eq!(connector_cells(Routing::Apply(2.0, 1.0), Some(&[1, 2, 4]), &wires), [(4, (2.0, 1.0))].into_iter().collect());
    let all = [(4, (2.0, 1.0)), (5, (2.0, 1.0))].into_iter().collect();
    assert_eq!(connector_cells(Routing::Everywhere(2.0, 1.0), Some(&[1, 2]), &wires), all);
}
