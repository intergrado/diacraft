//! Ungroup of a picture that holds shapes: each becomes the group Convert to Group makes of it, which Ungroup then takes apart in the same step.
//! An SVG, EMF, WMF or StarView picture holds shapes. A bitmap holds none and is refused in the words Convert to Group has. An object of another program is taken apart by the picture it shows, and
//! goes with it. Ink of one is refused in words that name Convert to Group: Ungroup would lose it with no question.

use std::collections::BTreeSet;

use diacraft_calc::Changes;
use diacraft_doc::{Connect, Connects, Document, Shape, ShapeRef};

use super::{INK, Kind, MAX_PICTURES, Outcome, Wanted, form_of, kinds_of, mark_parts, object_of, parts_of, phases};
use crate::draw::group::from_master::TakeApart;
use crate::draw::group::unglued_cells;
use crate::draw::pictures::shown_foreign;
use crate::draw::read::Reader;
use crate::draw::scan::Named;
use crate::draw::settle::commit;
use crate::draw::shapes::unglue_connectors;
use crate::draw::{Problem, page_mut, protect, require_page};

/// The conversion that Ungroup makes before it takes the groups apart.
pub(crate) struct ForUngroup {
    pub outcome: Outcome,
    /// The refusal to give when nothing is taken apart: that of the first picture left as it is.
    pub refusal: Option<Problem>,
}

/// Whether the shape at `at` is a picture Ungroup looks at: it shows one, its own or its master's, and holds no shapes (a picture with a data graphic has them, and Ungroup takes the graphic as any
/// other's).
fn is_picture(reader: &Reader<'_>, shape: &Shape, at: &ShapeRef) -> bool {
    shape.children.is_empty() && shown_foreign(reader.resolver(), at, shape).is_some_and(|data| data.picture.is_some())
}

/// Whether Ungroup takes the picture at `at` apart: an SVG, EMF, WMF or StarView picture, or an object that shows one, but no ink.
fn holds_shapes(reader: &Reader<'_>, shape: &Shape, at: &ShapeRef) -> bool {
    shape.children.is_empty()
        && shown_foreign(reader.resolver(), at, shape)
            .is_some_and(|data| object_of(shape, data) != Some(INK) && data.picture.as_ref().is_some_and(|media| form_of(media).is_some()))
}

/// The `ID`s among `ids` of the pictures of any format on `page`, each once: those Ungroup takes apart or refuses in words.
pub(crate) fn pictures_among(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let ids = crate::draw::scan::distinct(ids);
    let named = Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    Ok(ids.into_iter().filter(|id| named.get(*id).is_some_and(|at| doc.shape(at).is_some_and(|shape| is_picture(&reader, shape, at)))).collect())
}

/// Whether Ungroup takes apart one of the shapes `ids` of `page` as a picture, which the window asks to know whether its row is live.
pub fn ungroup_takes_a_picture(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let Ok(named) = Named::of(doc, page, ids.iter().copied()) else { return false };
    let reader = Reader::new(doc);
    ids.iter().any(|id| named.get(*id).is_some_and(|at| doc.shape(at).is_some_and(|shape| holds_shapes(&reader, shape, at))))
}

/// Whether Ungroup of the shapes `ids` of `page` would break a picture from its master, which the window asks the person about first.
pub fn ungroup_breaks_a_master(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let Ok(pictures) = pictures_among(doc, page, ids) else { return false };
    pictures.len() <= MAX_PICTURES
        && kinds_of(doc, page, &pictures).is_ok_and(|kinds| {
            kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Picture(picture) if picture.of_master.is_some() && picture.object != Some(INK)))
        })
}

/// Whether the picture `name` is converted, or the words it is left in.
fn taken(picture: &Wanted, name: &str, break_master: bool) -> Result<(), String> {
    if picture.object == Some(INK) {
        return Err(format!(
            crate::said!("the ink in {name} would be lost, so Ungroup leaves it: Convert to Group turns its picture into shapes"),
            name = name
        ));
    }
    match &picture.of_master {
        Some(master) if !break_master => Err(TakeApart::Ungroup.refusal(master)),
        _ => Ok(()),
    }
}

/// Converts the pictures `ids` (which [`pictures_among`] gave) of `page` into groups for Ungroup to take apart, the new shapes above `above`. A picture that does not convert is listed in `skipped`, in
/// the words of Convert to Group, and one of a master is converted with `break_master` alone. Nothing is written until every picture has been read.
pub(crate) fn convert_for_ungroup(doc: &mut Document, page: u32, ids: &[u32], above: u32, break_master: bool) -> Result<ForUngroup, Problem> {
    require_page(doc, page)?;
    if ids.len() > MAX_PICTURES {
        return Err(Problem::bad(format!("`ids` names {} pictures, and at most {MAX_PICTURES} are taken apart at once", ids.len())));
    }
    let kinds = kinds_of(doc, page, ids)?;
    let parts = parts_of(doc, page, &kinds);
    let mut outcome = Outcome::default();
    let mut refusal = None;
    let mut wanted = Vec::with_capacity(kinds.len());
    for (id, at, kind) in kinds {
        let (says, by_protection) = match kind {
            Kind::Picture(picture) => match taken(&picture, &protect::name_of(doc, &at, id), break_master) {
                Ok(()) => {
                    wanted.push((id, at, picture));
                    continue;
                }
                Err(says) => (says, false),
            },
            Kind::Skip(skip) => (skip.says, skip.by_protection),
            // Every shape named here shows a picture, so none is plain.
            Kind::Plain(_) | Kind::Instance(_) => continue,
        };
        refusal.get_or_insert_with(|| {
            if by_protection { Problem::failed(format!("{says}{}", protect::CLEAR_LOCK)) } else { Problem::bad(says.clone()) }
        });
        outcome.skipped.push((id, says));
    }
    if !wanted.is_empty() {
        release_glue(doc, page, &wanted.iter().map(|(id, ..)| *id).collect())?;
        phases::convert_pictures(doc, page, wanted, above, &mut outcome)?;
    }
    mark_parts(doc, page, &parts)?;
    Ok(ForUngroup { outcome, refusal })
}

/// Leaves each connector glued to one of `pictures` with that end a plain point where it is, before they become groups: Ungroup releases the glue of what it takes apart, and an end
/// that went to a group would be moved to the group's parts first.
fn release_glue(doc: &mut Document, page: u32, pictures: &BTreeSet<u32>) -> Result<(), Problem> {
    let unglued = unglue_connectors(doc, page, pictures)?;
    if let Some(held) = page_mut(doc, page) {
        let kept: Vec<Connect> = held.connects.iter().filter(|row| !pictures.contains(&row.to_sheet)).cloned().collect();
        held.connects = Connects::from_vec(kept);
    }
    let cells = unglued_cells(doc, page, &unglued)?;
    if !cells.is_empty() {
        commit(doc, page, &Changes { cells, ..Changes::default() })?;
    }
    Ok(())
}
