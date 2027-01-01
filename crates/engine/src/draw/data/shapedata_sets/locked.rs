//! What keeps a set's command from the shapes it was applied to: one it writes on a locked layer (a master's shape is on no page's layer), and one with
//! `LockCustProp` on.

use diacraft_doc::{Document, Owner, ShapeRef};

use super::{holds_user, is_protected, marked, protected};
use crate::draw::read::Reader;
use crate::draw::{Problem, layers};

/// The holders of the set `name` ([`marked`]), for Delete, Rename and Define: refused, in words, when one that the command writes is on a locked layer (every holder, or with
/// `rows` not empty those that hold one of those `User` rows), or when any has `LockCustProp` on.
pub(super) fn marked_unprotected(doc: &Document, name: &str, rows: &[&str]) -> Result<Vec<(ShapeRef, Vec<String>)>, Problem> {
    let holders = marked(doc, name, false)?;
    let written = holders.iter().map(|(at, _)| at).filter(|at| rows.is_empty() || rows.iter().any(|row| holds_user(doc, at, row)));
    let on_pages = written.filter_map(|at| match at.owner {
        Owner::Page(page) => doc.shape(at).map(|shape| (page, shape.id)),
        _ => None,
    });
    layers::refuse_locked_on_pages(doc, on_pages)?;
    let reader = Reader::new(doc);
    if holders.iter().any(|(shape, _)| is_protected(&reader, shape)) {
        return Err(protected());
    }
    Ok(holders)
}
