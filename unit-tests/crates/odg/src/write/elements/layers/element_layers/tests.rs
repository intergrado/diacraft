use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Held, Owner, Passthrough, RawAttrs, Row, Section, ShapeRef, Sheet, Value};

use super::*;
use crate::read::Affine;
use crate::write::changes::compare::Anchor;
use crate::write::elements::own::PageTurn;

/// The page's rows of layers: `Notes` alone.
fn rows() -> Section {
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Name"), Cell::constant(Value::from_text("Notes")));
    let mut section = Section::new("Layer", None);
    section.rows.push(Arc::new(row));
    section
}

/// The shape 7 of a file whose element names the layer `named`.
fn read(named: &str) -> Shape {
    let mut shape = Shape::new(7);
    let attrs = RawAttrs::from_pairs([("draw:layer", named)]);
    shape.ext.make_mut().odf.held.push(Held { group: HeldGroup::Frame, stamp: None, attrs, kept: Passthrough::new() });
    shape
}

/// The layer that the shape `id`, whose `LayerMember` is `member`, is written on, once the layer `named` of the element of the shape 7 is kept.
fn written(named: &str, id: u32, member: Option<&str>) -> Layer {
    let mut work = WriteWork { memory_room: u64::MAX, memory_cap: u64::MAX, ..WriteWork::default() };
    let mut page = Sheet::default();
    page.sections.push(Arc::new(rows()));
    let mut layers = PageLayers::of(Some(&rows()), &page, &[], &mut work).unwrap();
    layers.keep_of(7, &read(named), &mut work).unwrap();
    let mut shape = Shape::new(id);
    if let Some(member) = member {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text(member)));
    }
    let (outer, at) = (Affine::IDENTITY, ShapeRef::top(Owner::Page(0), 0));
    let shape = Arc::new(shape);
    layers.of_new(&NewShape { shape, after: Anchor::First, parent: None, in_group: None, outer, outer_turn: PageTurn::NONE, at, object: None })
}

fn on(name: &str, row: Option<u32>) -> Layer {
    Layer { name: name.to_owned(), row }
}

#[test]
fn a_shape_written_anew_keeps_a_layer_of_its_element_that_no_row_stands_for() {
    for name in ["controls", "measurelines", "background", "undeclared"] {
        assert_eq!(written(name, 7, None), on(name, None));
        assert_eq!(written(name, 8, None), on(DEFAULT_LAYER, None), "another shape");
        assert_eq!(written(name, 7, Some("0")), on("Notes", Some(0)), "a shape that was put on a layer since");
    }
}

/// A layer that has a row is the session's to say: a shape that was taken off it is on none. A name that no attribute can hold is none.
#[test]
fn a_layer_that_a_row_stands_for_and_a_name_that_is_none_are_not_kept() {
    for name in ["Notes", DEFAULT_LAYER, "a\u{1}b", "a\rb"] {
        assert_eq!(written(name, 7, None), on(DEFAULT_LAYER, None), "{name:?}");
    }
    assert_eq!(written("Notes", 7, Some("0")), on("Notes", Some(0)));
}
