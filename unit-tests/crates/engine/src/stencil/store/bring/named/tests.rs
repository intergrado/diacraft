//! The masters that a walk over `USE()` names reaches, from the styles of each master it reads.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Master, Shape, ShapeList, Sheet, Style, Value};
use diacraft_vsdx::MasterNames;

use super::{MAX_PATTERNS, StyleSheets, masters_called};

const CHAIN: u32 = 100;
const MASTERS: u32 = 50;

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

/// A shape of `id` that names the last of the chain of styles, and `use_name` when it is given.
fn shaped(id: u32, use_name: Option<&str>) -> Arc<Shape> {
    let mut sheet = Sheet { links: Links { line: Some(CHAIN), fill: Some(CHAIN), text: Some(CHAIN) }, ..Sheet::default() };
    if let Some(name) = use_name {
        sheet.cells.insert(CellName::new("FillPattern"), Cell::with_formula(&format!("USE(\"{name}\")"), Some(Value::from_text("254"))));
    }
    let mut shape = Shape::new(id);
    shape.sheet = Arc::new(sheet);
    Arc::new(shape)
}

#[test]
fn masters_called_looks_at_the_chain_of_styles_once_for_all_its_masters() {
    let mut from = chained(None);
    for id in 1..=MASTERS {
        let name = format!("M{id}");
        let next = (id < MASTERS).then(|| format!("M{}", id + 1));
        let mut master = Master { id, name: Some(Arc::from(name.as_str())), name_u: Some(Arc::from(name.as_str())), ..Master::default() };
        master.shapes = ShapeList::from_vec(vec![shaped(id, next.as_deref())]);
        from.add_master(master).unwrap();
    }
    let styles = StyleSheets::of(&from);
    let called = MasterNames::of(from.masters.iter());
    let places: HashMap<u32, usize> = from.masters.iter().enumerate().map(|(at, master)| (master.id, at)).collect();
    crate::tally::stencil::reset();
    let found = masters_called(
        BTreeSet::from(["M1".to_owned()]),
        Vec::new(),
        MAX_PATTERNS,
        &styles,
        |name| called.find(name).and_then(|master| places.get(&master.id).copied()),
        |place| from.masters.get(place).cloned(),
    )
    .unwrap();
    let visits = crate::tally::stencil::styles_visited();
    assert_eq!(found.len(), MASTERS as usize, "every master of the row is read");
    assert!(visits <= 3 * CHAIN as usize, "{visits} styles visited for {MASTERS} masters");
}
