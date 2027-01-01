//! What a chain of groups costs the flattening of a save: each shape is walked once, however deep.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape, Value};

use super::super::flatten::Flattened;
use super::drawings::{drawing_of, rectangles};
use super::{flat_of, opened_with};

/// Each shape is visited once whatever its depth: a chain of groups of the file holding a shape whose colour is `RGB(r,g,b)` is one step for the visit of the group and one for each shape in it,
/// **one more for each of them in the walk that looks for the figures groups draw themselves** (`flatten::group_figures`: a step for each shape of the page, at every depth), one more in the
/// look at the outlines of a shape that changed, and two for each group in the look at its name, in the drawing and in the file. **A group whose own sheet is the file's costs no more**, whatever
/// changed inside it: it holds no data that the file lacks, so none of its cells are compared. Two depths show a walk that grows with the square of the depth.
#[test]
fn a_chain_of_groups_is_walked_once() {
    for depth in [150, 75] {
        walks_a_chain_once(depth);
    }
}

/// The chain of `depth` groups of [`a_chain_of_groups_is_walked_once`].
fn walks_a_chain_once(depth: usize) {
    let xml = format!("{}{}{}", "<draw:g>".repeat(depth), rectangles(1), "</draw:g>".repeat(depth));
    let (mut s, dir) = opened_with(&drawing_of(&xml));
    // The colour of the shape at the bottom is chosen by a person: `RGB(0,255,0)` with the value `#00ff00`.
    s.edit("Test edit", |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut leaf: &mut Shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        for _ in 0..depth {
            leaf = Arc::make_mut(leaf.children.get_mut(0).unwrap());
        }
        Arc::make_mut(&mut leaf.sheet)
            .cells
            .insert(CellName::new("FillForegnd"), Cell::with_formula("RGB(0,255,0)", Some(Value::from_text("#00ff00"))));
        Ok(())
    })
    .unwrap();
    let (flat, steps) = flat_of(&s, &Flattened::default());
    let flat = flat.unwrap();
    let copy = flat.doc.expect("the colour is made a constant in a copy");
    let (shapes, groups) = (depth as u64 + 1, depth as u64);
    assert_eq!(
        (flat.visited, steps),
        (1, 1 + 3 * shapes + 2 * groups),
        "{depth} deep: one visit of the group, one step for each shape in the chain, one for each in the walk for the groups' figures, one in the look at the outlines, and two for each group in the look at the names"
    );
    let leaf_of = |doc: &Document| {
        let mut shape = doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
        while let Some(child) = shape.children.get(0).cloned() {
            shape = child;
        }
        shape
    };
    let fill = leaf_of(&copy).sheet.cell("FillForegnd").unwrap().clone();
    assert!(
        fill.formula.text().is_none() && fill.value.as_ref().map(Value::text) == Some("#00ff00"),
        "the formula is gone and the colour is kept: {fill:?}"
    );
    assert_eq!(
        leaf_of(s.document().unwrap()).sheet.cell("FillForegnd").unwrap().formula.text(),
        Some("RGB(0,255,0)"),
        "the model's own shape is as it was"
    );
    let _ = std::fs::remove_dir_all(dir);
}
