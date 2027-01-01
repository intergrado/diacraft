use diacraft_doc::{Lookup, ShapeList, Sheet};

use super::*;

/// The figure of an event before it is finished: a group of six members.
fn figure() -> Shape {
    let mut shape = Shape::new(5);
    shape.children = ShapeList::from_vec((6..12).map(|id| Arc::new(Shape::new(id))).collect());
    shape
}

fn formula_of(shape: &Shape, addr: &CellAddr) -> Option<String> {
    let Lookup::Found(cell) = shape.sheet.lookup(addr) else { return None };
    cell.formula.text().map(str::to_owned)
}

#[test]
fn an_event_has_a_text_handle_under_it_at_which_its_name_hangs() {
    for id in EVENTS {
        let mut shape = figure();
        finish(id, &mut shape);
        assert_eq!(formula_of(&shape, &handle::addr("X")).as_deref(), Some("Width*0.5"), "{id}");
        assert_eq!(formula_of(&shape, &handle::addr("Y")).as_deref(), Some("Height*-0.302"), "{id}");
        assert_eq!(formula_of(&shape, &handle::addr("XDyn")).as_deref(), Some("Controls.Row_1"), "{id}");
        assert_eq!(
            formula_of(&shape, &CellAddr::direct("TxtPinX")).as_deref(),
            Some("SETATREF(Controls.Row_1)"),
            "{id}: a moved block moves the handle"
        );
        assert_eq!(formula_of(&shape, &CellAddr::direct("TxtPinY")).as_deref(), Some("SETATREF(Controls.Row_1.Y)"), "{id}");
        let label = shape.children.get(LABEL).unwrap();
        assert_eq!(
            formula_of(label, &CellAddr::direct("TxtPinY")).as_deref(),
            Some("SETATREF(Sheet.5!Controls.Row_1.Y)"),
            "{id}: the member with the name"
        );
        let mut others = shape.children.iter().take(LABEL);
        assert!(others.all(|member| *member.sheet == Sheet::default()), "{id}: no other member is written");
    }
}

#[test]
fn a_figure_that_is_no_event_has_no_text_handle() {
    for id in ["bpmn.task", "bpmn.gateway", "bpmn.data-object"] {
        let mut shape = figure();
        finish(id, &mut shape);
        assert_eq!(formula_of(&shape, &handle::addr("X")), None, "{id}");
    }
}

#[test]
fn the_name_hangs_at_the_handle_with_its_top_on_the_lower_edge_of_the_figure() {
    let mut shape = figure();
    finish("bpmn.start-event", &mut shape);
    let height = Some("TxtHeight+Height*-0.302");
    assert_eq!(formula_of(&shape, &CellAddr::direct("TxtLocPinY")).as_deref(), height);
    let label = shape.children.get(LABEL).unwrap();
    assert_eq!(formula_of(label, &CellAddr::direct("TxtLocPinY")).as_deref(), height);
}
