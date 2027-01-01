//! The styles a copy follows from the `USE()` calls of the shapes copied.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Links, Master, Style, Value};

use super::*;

const CHAIN: u32 = 100;

/// Styles 1 to `CHAIN`, each based on the one before it, with a `USE()` in the last when `use_name` is given.
fn chained(use_name: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    for id in 1..=CHAIN {
        let parent = if id == 1 { 0 } else { id - 1 };
        let mut sheet = Sheet { links: Links { line: Some(parent), fill: Some(parent), text: Some(parent) }, ..Sheet::default() };
        if id == CHAIN
            && let Some(name) = use_name
        {
            sheet.cells.insert(CellName::new("FillPattern"), Cell::with_formula(&format!("USE(\"{name}\")"), Some(Value::from_text("254"))));
        }
        doc.add_style(Style {
            id,
            name: Some(Arc::from(format!("Style {id}"))),
            name_u: Some(Arc::from(format!("Style {id}"))),
            sheet: Arc::new(sheet),
            ..Style::default()
        })
        .unwrap();
    }
    doc
}

/// A shape of `id` that names the last of the chain of styles.
fn shaped(id: u32) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(Sheet { links: Links { line: Some(CHAIN), fill: Some(CHAIN), text: Some(CHAIN) }, ..Sheet::default() });
    Arc::new(shape)
}

#[test]
fn a_copy_of_many_shapes_looks_at_each_style_once() {
    let from = chained(None);
    let shapes: Vec<Arc<Shape>> = (1..=CHAIN).map(shaped).collect();
    crate::tally::stencil::reset();
    let masters = masters_of(&from, &shapes).unwrap();
    let visits = crate::tally::stencil::styles_visited();
    assert!(masters.is_empty());
    assert!(visits <= 3 * CHAIN as usize, "{visits} styles visited by a copy of {CHAIN} shapes");
}

#[test]
fn a_copy_finds_a_use_in_the_top_style_from_every_shape() {
    let mut from = chained(Some("Pattern"));
    from.add_master(Master { id: 7, name: Some(Arc::from("Pattern")), name_u: Some(Arc::from("Pattern")), ..Master::default() }).unwrap();
    for id in 1..=CHAIN {
        let shape = shaped(id);
        let masters = masters_of(&from, std::slice::from_ref(&shape)).unwrap();
        assert_eq!(masters.iter().map(|master| master.id).collect::<Vec<_>>(), [7], "shape {id}");
    }
}
