//! The rows of a part's lists of connections that glue nothing, set apart once the model is whole (`diacraft_doc::formula_glue::silent_rows`): a row of an end that no formula places
//! is no connection. It goes, as the element a writer makes of it, among what its list keeps, at its place among the rows, and the writer gives it back
//! there.

use std::sync::Arc;

use diacraft_doc::formula_glue::{CONNECTS_KEY, ListAt, silent_rows};
use diacraft_doc::{Connects, Document, Ext, Kept};

use crate::VsdxError;
use crate::read::reader::Reader;
use crate::write::connect_el;

impl Reader<'_> {
    /// Sets apart the rows that glue nothing of the lists of `doc`'s pages and masters.
    pub(crate) fn set_apart_silent_rows(&mut self, doc: &mut Document) -> Result<(), VsdxError> {
        for (at, places) in silent_rows(doc) {
            match at {
                ListAt::Page(at) => {
                    let Some(page) = doc.pages.get_mut(at) else { continue };
                    let page = Arc::make_mut(page);
                    self.set_apart(&mut page.connects, &mut page.ext, &places)?;
                }
                ListAt::Master(at) => {
                    let Some(master) = doc.masters.get_mut(at) else { continue };
                    let master = Arc::make_mut(master);
                    self.set_apart(&mut master.connects, &mut master.ext, &places)?;
                }
            }
        }
        Ok(())
    }

    /// Moves the rows of `connects` at `places`, in order, to what the list keeps in `ext`, among the nodes it keeps already.
    fn set_apart<T: Default + Clone + PartialEq>(&mut self, connects: &mut Connects, ext: &mut Ext<T>, places: &[usize]) -> Result<(), VsdxError> {
        let rest = &mut ext.make_mut().vsdx.0;
        let at = rest.iter().position(|(key, _)| &**key == CONNECTS_KEY).unwrap_or_else(|| {
            rest.push((Arc::from(CONNECTS_KEY), Kept::default()));
            rest.len().saturating_sub(1)
        });
        let Some((_, held)) = rest.get_mut(at) else { return Ok(()) };
        let before = std::mem::take(&mut held.kept);
        let mut nodes = before.iter().peekable();
        let mut silent = places.iter().copied().peekable();
        let mut stay = Vec::new();
        for (place, row) in connects.iter().enumerate() {
            while let Some(node) = nodes.next_if(|node| node.after as usize <= place) {
                held.kept.push(u32::try_from(stay.len()).unwrap_or(u32::MAX), node.node.clone());
            }
            if silent.next_if_eq(&place).is_some() {
                self.pass_element(&mut held.kept, stay.len(), &connect_el(row))?;
            } else {
                stay.push(row.clone());
            }
        }
        for node in nodes {
            held.kept.push(u32::try_from(stay.len()).unwrap_or(u32::MAX), node.node.clone());
        }
        *connects = Connects::from_vec(stay);
        Ok(())
    }
}
