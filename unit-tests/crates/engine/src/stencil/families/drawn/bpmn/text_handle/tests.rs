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
        assert_eq!(formula_of(&shape, &CellAddr::direct("TxtPinX")).as_deref(), Some("Controls.Row_1"), "{id}");
        assert_eq!(formula_of(&shape, &CellAddr::direct("TxtPinY")).as_deref(), Some("Controls.Row_1.Y"), "{id}");
        let label = shape.children.get(LABEL).unwrap();
        assert_eq!(formula_of(label, &CellAddr::direct("TxtPinY")).as_deref(), Some("Sheet.5!Controls.Row_1.Y"), "{id}: the member with the name");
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
fn the_name_hangs_at_the_handle_where_it_stood_without_it() {
    let share = (handle::AT.1 - EVENT_TEXT.y) / EVENT_TEXT.h;
    assert!((handle::AT.1 - share * EVENT_TEXT.h - EVENT_TEXT.y).abs() < 1e-12, "the foot of the block");
    assert!((handle::AT.0 - EVENT_TEXT.w / 2.0 - EVENT_TEXT.x).abs() < 1e-12, "its left end, for the block turns about its middle");
}
