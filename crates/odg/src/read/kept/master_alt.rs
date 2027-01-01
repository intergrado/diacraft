//! The title and the description a shape takes from its master, and the words a group takes from it.
//!
//! An `.odg` has no masters, so a shape is written with the title and the description it shows, its master's where it has none of its own. A shape whose `User` section rides in
//! DiaCraft's data is read with that section and is given a row for each text of its element that the section lacks (`Alt::reconcile`): the text may be one that another program added.
//! **A row that says what the master says is taken out again**, once the masters are read: the shape shows the same text without it, and it is the shape that was saved. A text that
//! another program changed is not the master's, and its row stays.
//!
//! **A group whose words DiaCraft's data calls the master's has none of its own**, once the master is found to have those very words. The words stay the group's own where the master is gone or says
//! others, and where another program put a link or a bookmark in them.
//!
//! **Work**: one walk of each page that has such a shape, and what [`links`](super::links) charges for the masters.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::alt_text::SECTION;
use diacraft_doc::{Document, Master, SectionKey, Shape, ShapeList, SharedVec, TextPart};

use super::links::{ShapeMaps, find, shape_at};
use crate::error::OdgError;
use crate::index::{GivenAlt, ShapeIndex};
use crate::links::known_links;
use crate::read::Reader;
use crate::write::splice::shapes::alt::own;

/// Takes the rows of alternative text and the words that say what the shape's master says out of the shapes the read gave them to (see the module documentation).
pub(in crate::read) fn leave_to_master(r: &mut Reader, doc: &mut Document, index: &mut ShapeIndex) -> Result<(), OdgError> {
    let Document { masters, pages, .. } = doc;
    let mut by_id: Option<HashMap<u32, usize>> = None;
    for at in 0..index.pages() {
        let noted = index.take_given_alt(at);
        let Some(page) = pages.get_mut(at).filter(|_| !noted.is_empty()) else { continue };
        r.take_items(noted.len())?;
        if by_id.is_none() {
            r.take_items(masters.len())?;
            by_id = Some(masters.iter().enumerate().map(|(i, m)| (m.id, i)).collect());
        }
        let Some(by_id) = by_id.as_ref() else { continue };
        leave_on(r, &mut Arc::make_mut(page).shapes, &noted, (masters, by_id))?;
    }
    Ok(())
}

/// Takes those rows and words out of the shapes of `shapes` that `noted` names, whose masters are among `masters`, with their places by `ID` beside them.
pub(in crate::read) fn leave_on(
    r: &mut Reader,
    shapes: &mut ShapeList,
    noted: &[GivenAlt],
    (masters, by_id): (&SharedVec<Arc<Master>>, &HashMap<u32, usize>),
) -> Result<(), OdgError> {
    let links = noted.iter().map(|given| (given.id, given.link)).collect();
    let given_to: HashMap<u32, &GivenAlt> = noted.iter().map(|given| (given.id, given)).collect();
    let hits = find(r, shapes, &links)?;
    let mut maps = ShapeMaps::new();
    for hit in hits {
        let Some(master) = hit.master.and_then(|id| by_id.get(&id)).and_then(|i| masters.get(*i)) else { continue };
        let Some(source) = hit.source(r, master, &mut maps)? else { continue };
        let Some(shape) = shape_at(shapes, &hit.path) else { continue };
        let Some(given) = given_to.get(&shape.id) else { continue };
        if given.words && has_the_words_of(r, shape, source)? {
            shape.text = None;
        }
        let same: Vec<&str> = given.rows.iter().copied().filter(|name| own(&source.sheet, name) == own(&shape.sheet, name)).collect();
        if same.is_empty() {
            continue;
        }
        let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new(SECTION, None)).map_err(OdgError::Model)?;
        r.take_items(section.rows.len())?;
        section.retain_rows(|row| !row.name.as_deref().is_some_and(|name| same.contains(&name)));
    }
    Ok(())
}

/// Whether the text of `shape` is that of `source`, the shape of its master: the same characters and markers, and a field where that has one, whatever each shows. A text with links is not.
fn has_the_words_of(r: &mut Reader, shape: &Shape, source: &Shape) -> Result<bool, OdgError> {
    let (Some(own), Some(given)) = (&shape.text, &source.text) else { return Ok(false) };
    r.take_items(own.parts.len())?;
    let same = |(own, given): (&TextPart, &TextPart)| match (own, given) {
        (TextPart::Fld { ix, .. }, TextPart::Fld { ix: of_master, .. }) => ix == of_master,
        _ => own == given,
    };
    if own.parts.len() != given.parts.len() || !own.parts.iter().zip(&given.parts).all(same) {
        return Ok(false);
    }
    let mut steps = 0;
    let links = known_links(own, &mut steps);
    r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    Ok(links.standing.is_empty() && links.lost == 0)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/master_alt/tests.rs"]
mod tests;
