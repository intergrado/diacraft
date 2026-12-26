//! **Two indexes compared shape for shape**: what the reads that made them noted of each shape's element, and of each page.

use std::collections::BTreeSet;

use crate::index::ShapeIndex;
use crate::{Limits, WriteError, WriteWork};

/// One thing that an entry of an index says: its name, and what it says in lines.
pub(crate) type Fact = (&'static str, Vec<String>);

/// What an entry says of a page or of one shape.
pub(crate) type Facts = Vec<Fact>;

/// `Ok` when two indexes say the same of every page and of every shape. Else the first difference: the page by its place, the shape by its `ID`, and the fact.
///
/// The cost of the read, the parts the index goes with, the connections DiaCraft's data keeps and the pages it holds are not compared: they say how the index was made, and
/// not what the file's elements are.
pub fn same(one: &ShapeIndex, other: &ShapeIndex) -> Result<(), String> {
    if one.pages() != other.pages() {
        return Err(format!("{} pages against {}", one.pages(), other.pages()));
    }
    for at in 0..one.pages() {
        let (Some(a), Some(b)) = (one.page(at), other.page(at)) else { continue };
        let ((page, shapes), (other_page, other_shapes)) = (a.facts(), b.facts());
        differ(&format!("page {at}"), &page, &other_page)?;
        let ids: BTreeSet<u32> = shapes.keys().chain(other_shapes.keys()).copied().collect();
        for id in ids {
            let none = Facts::new();
            differ(&format!("shape {id} of page {at}"), shapes.get(&id).unwrap_or(&none), other_shapes.get(&id).unwrap_or(&none))?;
        }
    }
    Ok(())
}

/// The index of one file as if it had been made for another, whose bytes are `bytes`: a save is given it for them and does not refuse it as the index of another file. What it says of the file it was
/// made for stays, its cost among it.
pub fn as_if_made_for(index: &ShapeIndex, bytes: &[u8]) -> Result<ShapeIndex, WriteError> {
    let made = crate::write::fingerprint_of_made(bytes, &Limits::default(), &mut WriteWork::default())?;
    Ok(index.clone().with_fingerprint(made))
}

/// The first fact of `whose` that is in one of the two lists and not in the other.
fn differ(whose: &str, one: &[Fact], other: &[Fact]) -> Result<(), String> {
    let missing = |from: &[Fact], held: &[Fact]| from.iter().find(|fact| !held.contains(fact)).map(|(name, lines)| (*name, lines.join(" ")));
    match (missing(one, other), missing(other, one)) {
        (None, None) => Ok(()),
        (a, b) => {
            let name = a.as_ref().or(b.as_ref()).map_or("", |(name, _)| *name);
            let said = |fact: Option<(&str, String)>| fact.map_or_else(|| "nothing".to_owned(), |(name, text)| format!("{name} {text}"));
            Err(format!("{whose}, {name}: {} against {}", said(a), said(b)))
        }
    }
}
