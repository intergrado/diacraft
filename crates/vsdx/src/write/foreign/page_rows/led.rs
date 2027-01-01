//! Where the relationship a shape names leads. **The drawing is asked first** ([`Leads::held_row`]): it holds the row under the part that the shape's ids belong to, and what it holds is what the
//! person has, whatever the file calls a page's part and whatever ids it gave. For a shape of which the drawing holds no row it is found from the parts of the pages the shape may have come from. **A
//! shape for which two of them lead to different places is given neither** ([`Led::Unclear`]): a wrong object in the file is worse than a picture alone, which the save says
//! ([`Carried::words`](super::Carried::words)).

use std::sync::Arc;

use diacraft_doc::{ForeignData, Placed};

use super::carried::Without;
use super::sources::Origin;
use super::{Lead, Leads, R, Source};

/// Where the relationship a shape names leads.
#[derive(Clone, Debug)]
pub(in crate::write) enum Led {
    /// To nothing that is found.
    Nowhere,
    To(Lead),
    /// To two places or more that differ, and nothing says which is the shape's.
    Unclear,
}

/// How a writer is asked for the row of an id in a part of its file.
type RowOf<L> = fn(&mut L, &str, &str) -> R<Option<Lead>>;

impl Led {
    /// With one more place it may lead to.
    pub(super) fn or(self, lead: Lead) -> Led {
        match self {
            Led::Nowhere => Led::To(lead),
            Led::To(there) if there.key() == lead.key() => Led::To(there),
            Led::To(_) | Led::Unclear => Led::Unclear,
        }
    }
}

/// Where the shape's `Rel` leads: where [`of_foreign`] says, else to its picture. And what the shape is written without, when what its relationship leads to is not known or not found: a
/// shape that is a picture loses nothing by a row to it.
pub(super) fn lead_of(foreign: &Arc<ForeignData>, said: Option<&str>, leads: &mut impl Leads) -> R<(Option<Lead>, Option<Without>)> {
    let led = of_foreign(leads, foreign, said)?;
    let without = match led {
        _ if is_whole_picture(foreign) => None,
        Led::Unclear => Some(Without::Unclear),
        Led::Nowhere if foreign.rel_id.is_some() => Some(Without::NotFound),
        _ => None,
    };
    let lead = match (led, &foreign.picture) {
        (Led::To(lead), _) => Some(lead),
        (_, Some(media)) => leads.picture(media)?,
        (_, None) => None,
    };
    Ok((lead, without))
}

/// Where the `Rel` of a `ForeignData` leads. `said` is the part the shape says its ids belong to ([`diacraft_doc::Shape::rel_source`]). A shape that says none that is there, known by its looks
/// alone, may have come from a page taken out too, so those are looked at beside the pages there are ([`Leads::gone`]).
pub(super) fn of_foreign<L: Leads>(leads: &mut L, foreign: &Arc<ForeignData>, said: Option<&str>) -> R<Led> {
    let Some(id) = foreign.rel_id.as_deref() else { return Ok(Led::Nowhere) };
    // (The row that led to a picture held whole is no lead of the drawing: one of its `Id` there is another shape's.)
    if !is_whole_picture(foreign)
        && let Some(led) = in_the_drawing(leads, said, id)?
    {
        return Ok(led);
    }
    let origin = leads.sources().of(foreign);
    if let Some(led) = known(leads, origin.as_ref(), (said, id), L::row)? {
        return Ok(led);
    }
    let led = match origin {
        Some(Origin::Alike(at)) => alike(leads, at, id, L::row)?,
        _ => Led::Nowhere,
    };
    let Some(shown) = foreign.picture.as_ref().filter(|_| !foreign.is_picture()) else { return Ok(led) };
    Ok(match (leads.gone(id, shown), led) {
        (Led::Nowhere, led) => led,
        (Led::To(lead), led) => led.or(lead),
        (Led::Unclear, _) => Led::Unclear,
    })
}

/// Where a relationship id of a shape's kept markup leads (`kept.rs`): `list` is the kept nodes the shape holds, `at` the place among them of the node with the id, and `said` the part the shape says
/// its ids belong to. For a shape that says none, a page taken out before the save is not searched: with no picture read, the rows that led to it cannot be told apart.
pub(super) fn of_kept<L: Leads>(leads: &mut L, list: &Arc<Vec<Placed>>, at: usize, id: &str, said: Option<&str>) -> R<Led> {
    if let Some(led) = in_the_drawing(leads, said, id)? {
        return Ok(led);
    }
    let origin = leads.sources().of_kept(list, at, id);
    if let Some(led) = known(leads, origin.as_ref(), (said, id), L::kept_row)? {
        return Ok(led);
    }
    match origin {
        Some(Origin::Alike(at)) => alike(leads, at, id, L::kept_row),
        _ => Ok(Led::Nowhere),
    }
}

/// Whether the drawing holds all that the shape shows: a picture that was read. It needs no row of a file.
fn is_whole_picture(foreign: &ForeignData) -> bool {
    foreign.is_picture() && foreign.picture.is_some()
}

/// Where `id` leads by the row that the drawing holds of the part `said`. `None` when it holds none.
fn in_the_drawing<L: Leads>(leads: &mut L, said: Option<&str>, id: &str) -> R<Option<Led>> {
    let Some(part) = said else { return Ok(None) };
    Ok(leads.held_row(part, id)?.map(Led::To))
}

/// Where `id` leads for a shape whose ids are known to belong to one part: by the row of the page the shape shares what it shows with, else by that of the part `said`, when the file has it. `None`
/// when no such part is there.
fn known<L: Leads>(leads: &mut L, origin: Option<&Origin>, (said, id): (Option<&str>, &str), row: RowOf<L>) -> R<Option<Led>> {
    let part = match (origin, said.map(|part| (part, leads.source(part)))) {
        (Some(Origin::Page(part)), _) => &**part,
        (_, Some((part, Some(Source::File)))) => part,
        // The part is gone, and its rows that are held were asked: nothing that looks like the shape says more of it.
        (_, Some((_, Some(Source::Drawing)))) => return Ok(Some(Led::Nowhere)),
        _ => return Ok(None),
    };
    Ok(Some(row(leads, part, id)?.map_or(Led::Nowhere, Led::To)))
}

/// Where `id` leads in the parts of the pages that hold what looks like the shape, group `at` of the sources. Answered once for each group, however many shapes ask, and no part is looked at
/// after a second place is found.
fn alike<L: Leads>(leads: &mut L, at: usize, id: &str, row: RowOf<L>) -> R<Led> {
    if let Some(led) = leads.sources().led(at) {
        return Ok(led);
    }
    let mut led = Led::Nowhere;
    let mut next = 0usize;
    while let Some(part) = leads.sources().part(at, next) {
        next = next.saturating_add(1);
        if let Some(lead) = row(leads, &part, id)? {
            led = led.or(lead);
        }
        if matches!(led, Led::Unclear) {
            break;
        }
    }
    leads.sources().settle(at, led.clone());
    Ok(led)
}
