//! What the masters of a drawing take from the ones DiaCraft makes now.

use diacraft_doc::{ShapeList, Value};

use super::*;
use crate::stencil::{ensure_master, find_any};

/// The shape with the colours of its calls alone.
fn older(shape: &Shape) -> Shape {
    let mut shape = shape.clone();
    let words = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    for addr in ["LineColor", "FillForegnd"].map(CellAddr::direct).into_iter().chain([words]) {
        let mut sheet = shape.counted_sheet();
        let Lookup::Found(cell) = sheet.sheet.lookup(&addr) else { continue };
        if let Some(own) = own_colour(cell) {
            let plain = Cell::with_formula(&own.formula(), Some(Value::from_text(&own.hex())));
            sheet.set_cell(&addr, plain).unwrap();
        }
    }
    let members: Vec<_> = shape.children.iter().map(|member| Arc::new(older(member))).collect();
    if !members.is_empty() {
        shape.edit_members(|list| *list = ShapeList::from_vec(members));
    }
    shape
}

/// A drawing with the master `id` as an earlier version wrote it, changed by `change`.
fn with_older(id: &str, change: impl Fn(&mut Shape)) -> (Document, u32) {
    let mut doc = Document::new_blank();
    let master = ensure_master(&mut doc, find_any(id).unwrap()).unwrap();
    let at = doc.masters.iter().position(|held| held.id == master).unwrap();
    let held = Arc::make_mut(doc.masters.get_mut(at).unwrap());
    let mut shape = older(held.shapes.get(0).unwrap());
    change(&mut shape);
    held.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    (doc, master)
}

/// The colours that each part takes, by its place in the master.
fn colours(parts: &[PartCalls]) -> Vec<(Vec<u32>, usize)> {
    let mut all: Vec<_> =
        parts.iter().map(|part| (part.path.clone(), part.cells.iter().filter(|(_, cell)| own_colour(cell).is_some()).count())).collect();
    all.sort();
    all
}

#[test]
fn a_card_and_a_cloud_group_of_an_earlier_version_take_the_calls_of_their_masters_of_today() {
    let (doc, master) = with_older("orgchart.manager", |_| {});
    let taken = calls_of(&doc, master);
    assert_eq!(colours(&taken), [(vec![0], 1), (vec![0, 0], 1)], "the edge, and the rule");
    assert!(taken.iter().all(|part| part.cells.iter().any(|(addr, _)| *addr == CellAddr::direct("QuickStyleFillColor"))), "with the numbers");
    let (doc, master) = with_older("orgchart-stack.manager", |_| {});
    assert_eq!(colours(&calls_of(&doc, master)), [(vec![0], 3), (vec![0, 2], 1), (vec![0, 2, 0], 1)], "a band under the title and the name");
    let (doc, master) = with_older("cloud-groups.region", |_| {});
    assert_eq!(colours(&calls_of(&doc, master)), [(vec![0], 2)], "the edge and the band");
}

#[test]
fn a_master_of_today_one_that_a_person_recoloured_and_one_of_another_shape_take_nothing() {
    let mut doc = Document::new_blank();
    for id in ["orgchart.manager", "cloud-groups.region", "rectangle", "uml-class.class"] {
        let master = ensure_master(&mut doc, find_any(id).unwrap()).unwrap();
        assert!(calls_of(&doc, master).is_empty(), "{id}");
    }
    let red = Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000")));
    let (doc, master) = with_older("cloud-groups.region", |shape| {
        let mut sheet = shape.counted_sheet();
        sheet.set_cell(&CellAddr::direct("LineColor"), red.clone()).unwrap();
        sheet.set_cell(&CellAddr::direct("FillForegnd"), red.clone()).unwrap();
    });
    assert!(calls_of(&doc, master).is_empty(), "both colours are a person's");
    let (doc, master) = with_older("orgchart.manager", |shape| shape.edit_members(|list| *list = ShapeList::default()));
    assert!(calls_of(&doc, master).is_empty(), "a card with no members is no card of today");
    assert!(calls_of(&doc, 99).is_empty(), "no such master");
}
