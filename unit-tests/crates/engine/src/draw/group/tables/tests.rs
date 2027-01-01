use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Passthrough, Placed, RawNode, Shape, Value};

use super::on_its_layers;

/// A member on layer 0, with the cells a file gave in the order `PinX`, `LayerMember`, `Width`, and an unknown node right after its `LayerMember` cell.
fn member_on_a_layer() -> Shape {
    let mut member = Shape::new(2);
    let sheet = Arc::make_mut(&mut member.sheet);
    for (name, text) in [("PinX", "1"), ("LayerMember", "0"), ("Width", "2")] {
        sheet.cells.insert_read(CellName::new(name), Cell::constant(Value::from_text(text)));
    }
    sheet.passthrough = Passthrough::from_nodes(vec![Placed { after: 2, node: RawNode::Comment(Arc::from("kept")) }]);
    member
}

#[test]
fn a_member_that_leaves_its_layers_keeps_an_unknown_node_after_the_cell_before() {
    let mut group = Shape::new(1);
    group.children.push(Arc::new(member_on_a_layer()));
    let layered = on_its_layers(&group).expect("the member leaves layer 0");
    let sheet = &layered.children.get(0).unwrap().sheet;
    assert!(sheet.cell("LayerMember").is_none());
    assert_eq!(sheet.passthrough.iter().map(|placed| placed.after).collect::<Vec<_>>(), [1]);
}
