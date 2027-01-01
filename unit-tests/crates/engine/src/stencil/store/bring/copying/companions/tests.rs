//! The masters a copy of a stencil brings by `USE()`, and the cost of looking for them.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Master, Shape, ShapeList, Sheet, Style, Value};

use super::super::Copying;
use crate::stencil::bring::{Identity, Refusal, bring_master};

const CHAIN: u32 = 100;

/// Styles 1 to `count`, each based on the one before it, with a `USE()` in the last when `use_name` is given.
fn chained(count: u32, use_name: Option<&str>) -> Document {
    let mut doc = Document::new_blank();
    for id in 1..=count {
        let parent = if id == 1 { 0 } else { id - 1 };
        let mut sheet = Sheet { links: Links { line: Some(parent), fill: Some(parent), text: Some(parent) }, ..Sheet::default() };
        if id == count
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

/// A shape of `id` that names style `style`.
fn shaped(id: u32, style: u32) -> Arc<Shape> {
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(Sheet { links: Links { line: Some(style), fill: Some(style), text: Some(style) }, ..Sheet::default() });
    Arc::new(shape)
}

#[test]
fn a_copy_of_a_master_finds_a_use_in_the_top_style_from_every_shape() {
    let mut from = chained(CHAIN, Some("Pattern"));
    let mut boxed = Master { id: 1, name: Some(Arc::from("Box")), name_u: Some(Arc::from("Box")), ..Master::default() };
    boxed.shapes = ShapeList::from_vec((1..=CHAIN).map(|id| shaped(id, CHAIN)).collect());
    from.add_master(boxed).unwrap();
    from.add_master(Master { id: 2, name: Some(Arc::from("Pattern")), name_u: Some(Arc::from("Pattern")), ..Master::default() }).unwrap();
    let mut doc = Document::new_blank();
    let brought = bring_master(&mut doc, &from, 0, Identity::within(&from, 0)).unwrap();
    assert!(brought.added);
    assert_eq!(brought.with.len(), 1);
    assert!(doc.masters.iter().any(|master| master.name_u.as_deref() == Some("Pattern")), "the pattern is brought");
}

#[test]
fn a_copy_whose_style_walk_passes_the_meter_is_refused_with_the_drawing_as_it_was() {
    const LONG: u32 = 1_000;
    let mut from = chained(LONG, None);
    for (id, name) in [(1_u32, "First"), (2, "Second")] {
        let mut master = Master { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Master::default() };
        master.sheet = Arc::new(Sheet { links: Links { line: Some(LONG), fill: Some(LONG), text: Some(LONG) }, ..Sheet::default() });
        from.add_master(master).unwrap();
    }
    let mut doc = Document::new_blank();
    let mut copying = Copying::of_masters();
    assert!(copying.bring(&mut doc, &from, 0, Identity::within(&from, 0)).unwrap().added);
    let before = doc.clone();
    let budget = copying.meter.used.saturating_add(usize::try_from(LONG / 2).unwrap());
    copying.meter.budget = budget;
    let refused = copying.bring(&mut doc, &from, 1, Identity::within(&from, 1));
    assert_eq!(refused, Err(Refusal::TooBig(budget)));
    assert_eq!(doc, before);
}
