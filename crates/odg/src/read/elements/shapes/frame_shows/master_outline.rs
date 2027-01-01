//! A shape whose data says that its geometry is its master's: whether it is still so, found **before the outline of the markup is
//! read**, so that the path of a shape that takes the master's sections is made into no rows.
//!
//! [`decide`] judges the item by the outline's fingerprint and the stamp of the master's shape, and [`settle`] ends it with the rest of the shape's data. A segment written as an outline is judged by what it draws, once the outline is read (`ext::tier3`), and takes the sections then.

use std::sync::Arc;

use diacraft_doc::{Section, Sheet};

use super::shape_state::ShapeRead;
use super::{Kindof, outline_kind};
use crate::error::OdgError;
use crate::ext::as_master;
use crate::ext::fingerprint::{Fp, Key, OutlineFp};
use crate::ext::names;
use crate::ext::payload::{self, Tier2};
use crate::ext::tier3::{FRAME_TOLERANCE, carries_segment};
use crate::paper::of_paper;
use crate::read::Reader;
use crate::read::kept::master_geometry::Found;
use crate::read::kept::outputs;

/// The sections of an outline.
const GEOMETRY: &str = "Geometry";

/// What came of the item of a shape before its outline was read.
pub(super) struct OfMaster {
    /// The shape's data, decoded for it.
    tier2: Tier2,
    /// The fingerprint of the outline now, where the element has one that was asked for.
    outline: Option<Option<OutlineFp>>,
    /// What the item comes to; `None` for an outline that changed, whose item goes with the link to the master.
    found: Option<Found>,
    /// The shape is a segment written as an outline.
    segment: bool,
}

/// What is to be done with the item once the rest of the shape's data has been judged.
#[derive(Default)]
pub(super) struct Unsettled {
    found: Option<Found>,
    segment: bool,
}

impl OfMaster {
    /// The sections that stand in the place of the outline of the markup; none for a segment, whose outline is read to judge it.
    pub(super) fn sections(&self) -> Option<&[Arc<Section>]> {
        match &self.found {
            Some(Found::Sections(sections)) if !self.segment => Some(sections),
            _ => None,
        }
    }

    /// The shape's data, taken out, with the fingerprint of the outline and what is left to settle.
    pub(super) fn into_parts(self) -> (Tier2, Option<Option<OutlineFp>>, Unsettled) {
        (self.tier2, self.outline, Unsettled { found: self.found, segment: self.segment })
    }
}

/// Decodes the data of a shape that has an item for its master's geometry, and finds what the item comes to. Nothing for a shape that has none, for a copy and for a group, which is read
/// without its style's data.
#[inline(never)]
pub(super) fn decide(r: &mut Reader, state: &mut ShapeRead<'_, '_, '_, '_>) -> Result<Option<OfMaster>, OdgError> {
    if state.copy || state.kind == Kindof::Group {
        return Ok(None);
    }
    let set = state.cx.set;
    let Some(style) = state.graphic.and_then(|g| set.get(g)).filter(|style| !style.common) else { return Ok(None) };
    let pairs = &style.dia.tier2;
    let Some((_, text)) = pairs.iter().find(|(local, _)| local == names::AS_MASTER) else { return Ok(None) };
    let tier2 = payload::decode(r, pairs)?;
    let segment = carries_segment(&tier2);
    let mut outline = None;
    if let Some(kind) = outline_kind(state.kind).filter(|_| !segment) {
        outline = Some(outputs::outline_of(r, state.names, state.el, kind)?);
    }
    let found = match &tier2.as_master {
        // The warning of the value has been given.
        None => Some(Found::Unreadable),
        Some(_) if !segment && changed(&tier2, outline.flatten()) => None,
        Some(_) if !segment && !stamped(state.kind, &tier2, outline.flatten()) => Some(Found::Another),
        Some(item) => {
            let fits = segment || fits(item.size, (state.work.w, state.work.h), state.work.one_d);
            Some(state.cx.shared.master_geometry.find(r, (tier2.master, tier2.master_shape), (item, text), fits)?)
        }
    };
    Ok(Some(OfMaster { tier2, outline, found, segment }))
}

/// Whether the outline is another than the one the item, or the link to the master it goes with, was written for.
fn changed(tier2: &Tier2, outline: Option<OutlineFp>) -> bool {
    let stale = |key: Key| written(tier2, &key).is_some_and(|fp| outline.is_none_or(|now| now.whole != fp));
    let linked = tier2.master.is_some() || tier2.master_shape.is_some();
    stale(Key::AsMaster) || linked && stale(Key::Master)
}

/// Whether the item says which outline it was written for. An element with no outline of its own (a line, a rectangle) has none to say; a connector's is its route, which is never a master's.
fn stamped(kind: Kindof, tier2: &Tier2, outline: Option<OutlineFp>) -> bool {
    kind != Kindof::Connector && (outline.is_none() || written(tier2, &Key::AsMaster).is_some())
}

/// The fingerprint the data has for `key`; none for one that does not read.
fn written(tier2: &Tier2, key: &Key) -> Option<Fp> {
    let name = key.attr();
    tier2.fps.iter().find(|(local, _)| **local == name).and_then(|(_, text)| Fp::parse(text))
}

/// Whether the markup's size is the one the item's values belong to, by the tolerance of the frame's cells. The markup of a line says its length alone.
fn fits((w, h): (f64, f64), now: (f64, f64), one_d: bool) -> bool {
    let near = |was: f64, is: f64| (was.abs() - is.abs()).abs() <= of_paper(FRAME_TOLERANCE);
    near(w, now.0) && (one_d || near(h, now.1))
}

/// Gives the data of a segment the sections that are its master's, for the judgement of what the segment draws. One it carries itself stands.
pub(super) fn segment_sections(r: &mut Reader, unsettled: &Unsettled, tier2: &mut Tier2) -> Result<(), OdgError> {
    let Some(Found::Sections(sections)) = unsettled.found.as_ref().filter(|_| unsettled.segment) else { return Ok(()) };
    r.take_items(tier2.sections.len())?;
    let own: std::collections::HashSet<Option<u32>> = tier2.sections.iter().filter(|s| s.name.as_str() == GEOMETRY).map(|s| s.ix).collect();
    tier2.sections.extend(sections.iter().filter(|section| !own.contains(&section.ix)).cloned());
    Ok(())
}

/// Ends the item once the shape's data is judged: the master's sections take the place of the outline where they do not stand in it yet, or the item is noted as one that is not to be
/// written again, among the `stale` ones. Gives whether the geometry of the sheet is the master's.
pub(super) fn settle(r: &mut Reader, unsettled: Unsettled, (sheet, tier2, stale): (&mut Sheet, &mut Tier2, &mut Vec<Key>)) -> Result<bool, OdgError> {
    let Some(found) = unsettled.found else { return Ok(false) };
    match found {
        Found::Sections(sections) => {
            // A segment another program changed has lost the item with its frame.
            let stands = tier2.as_master.is_some();
            if stands && unsettled.segment {
                r.take_items(sheet.sections.len())?;
                put_in_place(sheet, &sections);
            }
            return Ok(stands);
        }
        Found::Another if tier2.as_master.is_some() => {
            r.warn_counted("diacraft_stale", 1, || {
                "a shape's DiaCraft data says that its geometry is its master's, and the master's is not in the file as it was then: the file's own outline is read".to_owned()
            });
        }
        Found::Resized if tier2.as_master.is_some() => {
            r.warn_counted("diacraft_stale", 1, || {
                "a shape whose DiaCraft data says that its geometry is its master's has another size than the data was written for: the file's own outline is read".to_owned()
            });
        }
        Found::Another | Found::Resized => return Ok(false),
        Found::Unreadable if tier2.as_master.is_some() => as_master::unreadable(r),
        Found::Unreadable => {}
    }
    tier2.as_master = None;
    stale.push(Key::AsMaster);
    Ok(false)
}

/// Puts the master's sections where the outline of the markup stands in a sheet, and takes that out.
pub(super) fn put_in_place(sheet: &mut Sheet, sections: &[Arc<Section>]) {
    let at = sheet.sections.iter().position(|section| section.name.as_str() == GEOMETRY).unwrap_or(sheet.sections.len());
    sheet.sections.retain(|section| section.name.as_str() != GEOMETRY);
    sheet.sections.splice(at..at, sections.iter().cloned());
}
