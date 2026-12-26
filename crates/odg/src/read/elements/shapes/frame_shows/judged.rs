//! The judgement of what a shape's own style carries: the fingerprints of the outputs its markup has now, and the items that went stale.

use diacraft_container::xml::El;
use diacraft_doc::{Shape, Sheet};

use super::outline_kind;
use crate::error::OdgError;
use crate::ext::fingerprint::OutlineFp;
use crate::ext::names::Gone;
use crate::read::styling::props::Out;
use crate::read::values::names::Names;
use crate::read::{Kindof, Reader, kept};

/// What tier 3 found of a shape: the keys of the stale items, the link to a master that went with them, and the natives it made (kept for the writer).
pub(super) type Judged = (Vec<crate::ext::fingerprint::Key>, Option<crate::index::MasterLink>, Option<crate::ext::tier3::Natives>);

/// Tier 3 for one shape (`ext::tier3`): the fingerprints of the outputs its markup has now, the judgement of the fingerprints the tier 2 carries, and the items that
/// were stale taken out. `outline` is the fingerprint of the outline where the shape's reading has made it already. Gives the keys that were stale and the link to a master that went with them. The work is charged: an item for each fingerprint that the
/// data carries and for each to make, and the bytes of the outline and the text that are hashed. A cell that the data carries was charged more than a look at it, for this shape alone, as it was read.
pub(super) fn judge_tier2<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    el: &'t El,
    (kind, outline): (Kindof, Option<Option<OutlineFp>>),
    (shape, sheet, local): (&Shape, &Sheet, &Out),
    tier2: &mut crate::ext::payload::Tier2,
) -> Result<Judged, OdgError> {
    use crate::ext::tier3;
    // A carried frame is judged by the markup's frame, and a carried fingerprint by the markup's outputs: a tier 2 that holds neither, and no item that rests on an
    // output (which the writer will stamp a fingerprint for), has nothing to judge. One that says the pin has no place says where the pin is.
    let mut needs = tier3::needs(tier2);
    let connector = kind == Kindof::Connector && tier2.gone.iter().any(|gone| matches!(gone, Gone::Cell(name) if name == "ShapeRouteStyle"));
    if tier2.fps.is_empty() && tier2.cells.is_empty() && needs.count() == 0 && !tier3::lacks_a_place(tier2) && !connector {
        return Ok((Vec::new(), None, None));
    }
    r.take_items(tier2.fps.len().saturating_add(needs.count()))?;
    // A carried segment's geometry is gone over once more, for the box and the points it draws (`tier3::judge`): its rows are charged again.
    if tier3::carries_segment(tier2) {
        let rows = tier2.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.rows.len()).fold(0, usize::saturating_add);
        r.take_items(rows)?;
    }
    // An outline whose fingerprint was made before it was read is not hashed again.
    needs.outline &= outline.is_none();
    let mut natives = kept::outputs::natives(r, names, el, outline_kind(kind), (shape, sheet, local), &needs)?;
    natives.connector = connector;
    if let Some(outline) = outline {
        natives.outline = outline;
    }
    let verdict = tier3::judge(tier2, &natives, sheet);
    if verdict.unreadable > 0 {
        r.warn_counted("diacraft_fingerprint_unreadable", verdict.unreadable as u64, || {
            "a fingerprint of DiaCraft's data on a shape is not 16 lowercase hexadecimal digits; the data it was for is read as it is".to_owned()
        });
    }
    if !verdict.stale.is_empty() {
        r.warn_counted("diacraft_stale", verdict.stale.len() as u64, || {
            "DiaCraft's data on a shape is left out where what it was written for changed in another program (its path, text, name, shadow or a line end); the file's own version is read".to_owned()
        });
    }
    Ok((verdict.stale, verdict.master_link, Some(natives)))
}
