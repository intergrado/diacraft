//! The root elements that a diagram seldom shows: each is read once, before anything that may name it.

use diacraft_container::xml::El;

use super::super::Reader;
use super::own_id;
use crate::error::Error;
use crate::kept::{Once, Unless};
use crate::names::Space;
use crate::schema::element;

impl<'a> Reader<'a> {
    /// Reads the root elements under `root`, whose declarations are in scope. None leads to a kind of its own row or of a later one, so what a reference leads to is read before it.
    pub(in crate::read) fn root_elements(&mut self, root: &'a El) -> Result<(), Error> {
        let Some(definitions) = element("definitions").filter(|_| self.raw.kept.has_details()) else { return Ok(()) };
        let mut found: Vec<(u8, usize, &'a El)> = Vec::new();
        self.children(root, |_, space, child| {
            if let Some(rank) = rank(child.local()).filter(|_| space == Space::Model) {
                found.push((rank, found.len(), child));
            }
            Ok(())
        })?;
        self.raw.kept.roots.expect(found.len());
        // The order of the file is kept within a row, and in the places.
        found.sort_by_key(|(rank, place, _)| (*rank, *place));
        for (_, at, el) in found {
            let Some((_, place)) = definitions.child(el.local()) else { continue };
            self.names.enter(el);
            let id = own_id(el).unwrap_or_default();
            let unless = if self.is_empty(el) { Unless::Unnamed(id) } else { Unless::Nothing };
            let mut detail = self.child_detail(el, place, id, unless);
            self.names.leave(el);
            if let Ok(detail) = &mut detail
                && el.local() == "linkEventDefinition"
            {
                // Two links name each other, and no root element leads to one of its own kind.
                detail.names = Once::default();
            }
            let operations = el.elements().filter(|child| child.local() == "operation").filter_map(own_id);
            let ids: Vec<&'a str> = own_id(el).into_iter().chain(operations).collect();
            self.raw.kept.roots.put(at, id, detail?, &ids);
        }
        Ok(())
    }
}

/// The row of the table of root elements that the root element called `local` is in. `None` for one that the drawing has a home for, and for what is no root element.
pub(super) fn rank(local: &str) -> Option<u8> {
    Some(match local {
        "itemDefinition" => 0,
        "endPoint" | "error" | "escalation" | "message" | "signal" => 1,
        "correlationProperty" | "interface" => 2,
        "partnerEntity" | "partnerRole" => 4,
        _ => return super::super::roots::trigger(local).map(|_| 3),
    })
}
