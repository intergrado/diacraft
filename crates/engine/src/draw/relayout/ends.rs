//! Where the routes of a layout start: the ends of the connectors between shapes that the layout leaves where they are.

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Document, SheetRef};

use super::scope::Wire;
use crate::draw::connectors::Which;
use crate::draw::glue::place_new_ends;
use crate::draw::read::Reader;
use crate::draw::{Problem, scan};

/// Puts the ends of the connectors `wires` that are glued to the whole of a shape where their glue puts them, for the connectors DiaCraft routes that no shape of
/// `touched`, the shapes the layout moved, holds. A way past other shapes may have moved such an end to another side of its shape (item 5), and a layout that is made already
/// then routed the connector from there, by another way. The settling places the ends on the shapes that moved, and a connector of a file keeps its ends where the file put them.
pub(super) fn put_back(doc: &mut Document, page: u32, wires: &[Wire], touched: &[u32]) -> Result<(), Problem> {
    let moved: HashSet<u32> = touched.iter().copied().collect();
    let still: HashSet<u32> = wires.iter().filter(|wire| !wire.raw.iter().flatten().any(|id| moved.contains(id))).map(|wire| wire.id).collect();
    if still.is_empty() {
        return Ok(());
    }
    let found = scan::scan(doc, page, &still)?.found;
    let ours: BTreeSet<u32> = {
        let reader = Reader::new(doc);
        found.iter().filter(|(_, at)| reader.is_routed(&SheetRef::Shape((*at).clone()))).map(|(id, _)| *id).collect()
    };
    if !ours.is_empty() {
        place_new_ends(doc, page, &ours.into_iter().collect::<Vec<u32>>(), &[Which::Begin, Which::End])?;
    }
    Ok(())
}
