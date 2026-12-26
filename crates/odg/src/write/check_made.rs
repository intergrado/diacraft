//! The checks of a made package: the attributes on geometry elements, the markers, the paragraphs and the styles the splice wrote are read back.

use super::markup;
use super::markup::scan::PartKind;
use super::paragraphs;
use super::save::scanned_made::{ScannedMade, ScannedPart};
use super::splice;
use super::splice::package::parts::Made;
use super::{PartOut, WriteError, WriteWork, check_styles, check_tag};
use crate::limits::Limits;

/// Reads back the attributes written on the geometry elements of custom shapes: each is on its element, once, and read by the reader.
pub(super) fn check_made_kids(
    made: &mut ScannedMade<'_>,
    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    for (kind, out) in outs.iter().filter(|(_, out)| !out.kid_edits.is_empty()) {
        let ScannedPart { bytes, scan } = made.part(*kind, "an outline was written in a part the package does not hold")?;
        let mut own = WriteWork { step_cap: work.step_cap, byte_cap: work.byte_cap, ..WriteWork::default() };
        for (page, ord, attrs) in &out.kid_edits {
            let shape = scan
                .pages
                .get(*page)
                .and_then(|p| p.shape(*ord))
                .copied()
                .ok_or_else(|| failed("a shape whose outline was written is not in the part"))?;
            let geometry = scan
                .kids
                .get(shape.kids.0 as usize..shape.kids.1 as usize)
                .unwrap_or_default()
                .iter()
                .find_map(|k| if let markup::scan::Kid::Geometry { open, scope, .. } = k { Some((*open, *scope)) } else { None });
            let (open, scope) = geometry.ok_or_else(|| failed("a shape whose outline was written has no geometry element"))?;
            check_tag(bytes, &mut scan.scopes, open, scope, attrs, limits, &mut own)?;
            work.checked_outlines = work.checked_outlines.saturating_add(1);
        }
        work.checked_tag_bytes = work.checked_tag_bytes.saturating_add(own.attribute_bytes);
        work.checked_attributes = work.checked_attributes.saturating_add(own.checked_attributes);
    }
    Ok(())
}

/// Reads back the markers the splice of `styles.xml` wrote: each is in `office:styles` once, and draws the form this save wrote.
pub(super) fn check_made_markers(
    bytes: &[u8],
    flat: bool,
    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let Some((_, out)) = outs.iter().find(|(kind, out)| *kind == PartKind::Styles && !(out.markers.is_empty() && out.markers_removed.is_empty()))
    else {
        return Ok(());
    };
    let mut made = Made::open(bytes, flat, limits, work)?;
    let part =
        made.part("styles.xml", work)?.ok_or_else(|| WriteError::SelfCheck("a marker was written in a part the package does not hold".to_owned()))?;
    splice::styles::markers::check(&part, &out.markers, &out.markers_written, &out.markers_removed, limits, work)
}

/// Reads back the paragraphs each part's splice rewrote, in the part as the package now holds it.
pub(super) fn check_made_texts(made: &mut ScannedMade<'_>, outs: &[(PartKind, PartOut)], work: &mut WriteWork) -> Result<(), WriteError> {
    for (kind, out) in outs.iter().filter(|(_, out)| !out.texts.is_empty()) {
        let part = made.part(*kind, "a text was written in a part the package does not hold")?;
        paragraphs::text::check_paragraphs(&part.bytes, &part.scan, (&out.texts, &out.inserted, &out.zero), work)?;
    }
    Ok(())
}

/// Reads back the styles each part's splice made, in the part as the package now holds it.
pub(super) fn check_made_styles(
    made: &mut ScannedMade<'_>,
    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    for (kind, out) in outs.iter().filter(|(_, out)| !(out.styles.is_empty() && out.faces.is_empty())) {
        let part = made.part(*kind, "a style was made in a part the package does not hold")?;
        check_styles(part, &out.styles, &out.faces, *kind, limits, work)?;
    }
    Ok(())
}
