//! What the shapes of a master show: the pictures a copy brings, and the objects and other parts of the stencil's file that refuse it.
//!
//! Nothing outside the file is opened: a picture kept at an address is told by its relationship alone.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media};

use crate::draw::pictures::refuse_oversize;

use super::refusal::{NotBrought, Refusal};
use super::rows::{LeadsTo, Rows};

/// The pictures that `foreigns`, the foreign data of a master's shapes, show, each once. `part` is the name of the master's part in the stencil's file, whose relationships `rows`
/// holds, and `others` is how many other references to parts of that file the master keeps.
///
/// # Errors
/// What a copy cannot bring, objects first, with how many of the kind there are; and a picture larger than a picture may be.
pub(super) fn pictures_shown(rows: &Rows, part: Option<&str>, foreigns: &[Arc<ForeignData>], others: usize) -> Result<Vec<Arc<Media>>, Refusal> {
    let mut shown: Vec<Arc<Media>> = Vec::new();
    let mut seen: HashSet<usize> = HashSet::new();
    let mut refused: BTreeMap<NotBrought, usize> = BTreeMap::new();
    if others > 0 {
        refused.insert(NotBrought::Other, others);
    }
    for foreign in foreigns {
        match picture_of(rows, part, foreign) {
            Ok(Some(media)) if seen.insert(Arc::as_ptr(media).addr()) => shown.push(Arc::clone(media)),
            Ok(_) => {}
            Err(what) => {
                let count = refused.entry(what).or_default();
                *count = count.saturating_add(1);
            }
        }
    }
    if let Some((what, count)) = refused.first_key_value() {
        return Err(Refusal::Holds(*what, *count));
    }
    for media in &shown {
        refuse_oversize(&media.bytes).map_err(|why| Refusal::Picture(why.message))?;
    }
    Ok(shown)
}

/// The picture `foreign` shows, `None` for foreign data that shows nothing and names nothing, and what it holds instead where that is no picture a copy can bring.
fn picture_of<'a>(rows: &Rows, part: Option<&str>, foreign: &'a ForeignData) -> Result<Option<&'a Arc<Media>>, NotBrought> {
    if foreign.rel_id.is_none() && foreign.picture.is_none() {
        return Ok(None);
    }
    let leads = part.zip(foreign.rel_id.as_deref()).and_then(|(part, id)| rows.find(part, id));
    // An object shows a picture too, the one that stands for it, so what is shown does not tell.
    if foreign.is_object() || matches!(leads, Some(LeadsTo::Object | LeadsTo::Control)) {
        return Err(if leads == Some(LeadsTo::Control) || foreign.is_control() { NotBrought::Control } else { NotBrought::Object });
    }
    match (leads, &foreign.picture) {
        (Some(LeadsTo::Other), _) => Err(NotBrought::Other),
        (Some(LeadsTo::Outside), _) => Err(NotBrought::Outside),
        (_, Some(media)) => Ok(Some(media)),
        (_, None) => Err(NotBrought::Unreadable),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/shown/tests.rs"]
mod tests;
