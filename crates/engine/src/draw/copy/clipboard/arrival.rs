//! What the copies of a paste arrive among: the classifier lists and containers they were put in, and the tag numbers of the components.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::{Contents, CopyOf, Made, PasteRoute, transfer};
use crate::draw::Problem;
use crate::draw::container::Zone;

/// Settles what the copies of a paste arrive among. A transfer takes the comments along; only the one a person drops on a tab joins the containers and lists, and no transfer takes a number here
/// (`transfer.rs` gives it once the originals are gone).
pub(super) fn arrive_copies(
    doc: &mut Document,
    page: u32,
    c: &Contents,
    copy: &CopyOf<'_>,
    made: &Made,
    notes: &mut Vec<String>,
) -> Result<(), Problem> {
    // A call of a theme holds the colour of the page that the shape was copied from: on a page with another theme it is worked out again. A master keeps what was copied.
    if copy.route != PasteRoute::Master {
        crate::theme::work_out_pasted(doc, page, &made.top_ids)?;
    }
    // A paste joins a classifier list by its box alone; a duplicate of a shape that is no list's item by the band below it too, and one of a list's item joins that list
    // right after its source, wherever its step put it.
    let (zone, sources): (_, HashMap<u32, u32>) = match copy.route {
        PasteRoute::Paste | PasteRoute::PasteAsHeld | PasteRoute::Master => (Zone::BoxOnly, HashMap::new()),
        PasteRoute::Duplicate if c.foreign.is_none() && page == c.page => {
            let sources = made.top_ids.iter().copied().zip(copy.entries.iter().cycle().map(|entry| entry.shape.id)).collect();
            (Zone::BoxAndBand { zoom: copy.zoom }, sources)
        }
        PasteRoute::Duplicate => (Zone::BoxAndBand { zoom: copy.zoom }, HashMap::new()),
        PasteRoute::Transfer { move_comments, arrives } => {
            if let Some(ids) = made.ids.first() {
                transfer::bring_comments(doc, page, c, ids, move_comments);
            }
            if !arrives {
                return Ok(());
            }
            (Zone::BoxOnly, HashMap::new())
        }
    };
    let fitted = crate::draw::container::arrive_with_zone(doc, page, &made.top_ids, &HashSet::new(), zone, &sources)?;
    // A copy of a component takes a tag number no other shape holds, and a copy of a UML kind its page's next number, but not as a master's shapes.
    if !copy.route.transfers() {
        crate::draw::arrival_numbers::arrive(doc, page, &made.top_ids, copy.route != PasteRoute::Master)?;
    }
    // A container on a locked layer the copies were put in is passed over, and noted.
    notes.extend(crate::draw::container::locked_notes(doc, page, &fitted.locked)?);
    Ok(())
}
