//! The drawing as DiaCraft draws it after the first edit of what stands on a flow. A drawing saved while the flows kept their masters' points has ends and envelopes at the
//! point beside the line, and the file says what is drawn once they are on it. The drawing that the file is written of is not changed.

use std::borrow::Cow;

use diacraft_doc::Document;

use crate::draw::flow_point::beside_their_lines;
use crate::draw::settle;

/// `doc` with the own points of its flows on their lines where something stands on them, and the connectors on them routed to those points: `doc` itself where nothing is beside a line.
pub(super) fn drawing(doc: &Document) -> Cow<'_, Document> {
    let mut drawn = Cow::Borrowed(doc);
    for page in doc.pages.iter() {
        // A page whose shapes cannot be found, or that cannot be worked out, is written as it is: the export tells nothing of it.
        let Ok(standing) = beside_their_lines(doc, page) else { continue };
        if standing.is_empty() {
            continue;
        }
        let mut next = drawn.as_ref().clone();
        if settle(&mut next, &drawn, page.id, &standing, &[]).is_ok() {
            drawn = Cow::Owned(next);
        }
    }
    drawn
}
