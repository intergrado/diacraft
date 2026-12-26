//! The numbers of the UML Deployment and Component kinds. A Node, an Artifact, a
//! Deployment Spec or a Component of either stencil that arrives on a page by a drop, a paste or a duplicate takes the number the page holds for its
//! kind into its own `User.Label`, and the page's count goes up by one. A count is a `User` row of the page's sheet: each page counts apart, a page
//! with no count starts at 1, deleting a shape never gives its number back, and an undo puts the count back with the rest of the step.

use std::collections::BTreeMap;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef, Value};

use super::component_tags::walk;
use crate::draw::{Problem, require_shape_indexed, write_cells};
use crate::stencil::builtin_of_master;

/// The kind masters and the page row that counts each. An instance of a kind takes no number.
const KINDS: [(&str, &str); 5] = [
    ("uml-deployment.node", "NodeCount"),
    ("uml-deployment.artifact", "ArtiCount"),
    ("uml-deployment.deployment-spec", "DeploymentSpecCount"),
    ("uml-deployment.component", "CompCount"),
    ("uml-component.component", "CompCount"),
];
/// The shape's row that holds its number.
const LABEL: &str = "Label";
/// The highest number a page counts to. The count stays there.
const MAX_NUMBER: u32 = 999_999_999;
/// The most shapes one arrival reads: a drawing is a person's, and no walk goes past it.
const MAX_SHAPES: usize = 200_000;

/// A shape of a counted kind that arrived, and the page row that counts its kind.
struct Arrived {
    at: ShapeRef,
    row: &'static str,
}

/// A page's count as one arrival uses it.
struct Count {
    /// The number the next shape takes.
    next: u32,
    /// Whether a formula holds the count: it is read and left.
    formula: bool,
}

/// The writes of a batch of cells.
type Writes = Vec<(SheetRef, CellAddr, CellEdit)>;

/// The shapes `ids` of page `page` have just arrived, by a drop or as copies: each shape of a counted kind among them and their members takes the
/// number of its page. Part of the edit that brought them.
pub(crate) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    let came = arriving(doc, page, ids)?;
    if came.is_empty() {
        return Ok(());
    }
    let (writes, shapes) = numbered(doc, page, came);
    if writes.is_empty() {
        return Ok(());
    }
    let cells: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    crate::draw::settle::settle_cells(doc, page, cells)?;
    // The edit's own refresh passes over the shapes the edit made, so the names are brought up to date here.
    crate::draw::fields::refresh_shapes(doc, page, &shapes);
    Ok(())
}

/// The shapes of a counted kind among the shapes `ids` of page `page` and their members, in the order given.
fn arriving(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Arrived>, Problem> {
    let mut came = Vec::new();
    let mut left = MAX_SHAPES;
    for id in ids {
        let at = require_shape_indexed(doc, page, *id)?;
        let Some(top) = doc.shape(&at) else { continue };
        if let Some(row) = row_of(doc, top) {
            came.push(Arrived { at: at.clone(), row });
        }
        walk(page, &top.children, &mut left, |inner, shape| {
            if let Some(row) = row_of(doc, shape) {
                let mut path = at.path.clone();
                path.extend_from_slice(&inner.path);
                came.push(Arrived { at: ShapeRef { owner: Owner::Page(page), path }, row });
            }
        });
    }
    Ok(came)
}

/// The page row that counts the kind of `shape`; `None` for a shape of no counted kind.
fn row_of(doc: &Document, shape: &Shape) -> Option<&'static str> {
    let spec = builtin_of_master(doc.master(shape.master?)?)?;
    KINDS.iter().find(|(id, _)| *id == spec.id).map(|(_, row)| *row)
}

/// The writes that number `came`: the `User.Label` of each shape that does not show its number yet (a shape that shows its master's takes no row of
/// its own), then the count of each page row the arrival used; and the shapes written.
fn numbered(doc: &Document, page: u32, came: Vec<Arrived>) -> (Writes, Vec<ShapeRef>) {
    let res = Resolver::new(doc);
    let mut counts: BTreeMap<&'static str, Count> = BTreeMap::new();
    let mut writes = Writes::new();
    let mut shapes = Vec::new();
    for Arrived { at, row } in came {
        let sheet = SheetRef::Shape(at.clone());
        let (label, formula) = held(&res, &sheet, LABEL);
        // A label that is a formula is a person's or a file's own: it is left, and takes no number.
        if formula {
            continue;
        }
        let count = counts.entry(row).or_insert_with(|| count_of(&res, page, row));
        if label != Some(f64::from(count.next)) {
            writes.push((sheet, user(LABEL), number(count.next)));
            shapes.push(at);
        }
        count.next = raised(count.next);
    }
    for (row, count) in counts {
        if !count.formula {
            writes.push((SheetRef::Page(page), user(row), number(count.next)));
        }
    }
    (writes, shapes)
}

/// The number the `User` row `row` of `sheet` holds, its own or its master's, and whether a formula holds the cell.
fn held(res: &Resolver<'_>, sheet: &SheetRef, row: &str) -> (Option<f64>, bool) {
    let Some(found) = res.resolve(sheet, &user(row)) else { return (None, false) };
    let formula = found.formula.cell.is_some_and(|c| c.formula.text().is_some());
    let value = found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.text().trim().parse().ok());
    (value, formula)
}

/// The count the page `page` holds in its row `row`.
fn count_of(res: &Resolver<'_>, page: u32, row: &str) -> Count {
    let (value, formula) = held(res, &SheetRef::Page(page), row);
    Count { next: next_number(value), formula }
}

/// The number a page gives next, from the count as it is held: a count that is missing, no number or below 1 starts at 1.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is at least 1 and below MAX_NUMBER here")]
fn next_number(held: Option<f64>) -> u32 {
    let Some(n) = held.filter(|n| n.is_finite() && *n >= 1.0) else { return 1 };
    if n >= f64::from(MAX_NUMBER) { MAX_NUMBER } else { n as u32 }
}

/// The count after `n`.
fn raised(n: u32) -> u32 {
    n.saturating_add(1).min(MAX_NUMBER)
}

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}

fn number(n: u32) -> CellEdit {
    CellEdit::Cell(Cell::constant(Value::from_text(&n.to_string())))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/uml_numbers/tests.rs"]
mod tests;
