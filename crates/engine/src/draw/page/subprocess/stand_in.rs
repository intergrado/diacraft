//! The shape Create from Selection leaves on the overview: its master, the shape itself, and what holds it.

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, Master, Owner, RowKey, ShapeRef, SheetRef};

use super::activity::is_bpmn;
use super::link::link_to_page;
use super::move_plan::MovePlan;
use super::places::StandInPlace;
use super::takes::{Standing, Taken};
use crate::draw::container::{self, Holders};
use crate::draw::route::P;
use crate::draw::{
    Follow, Problem, Reader, drop_shape_from, layers, move_shapes, require_shape_indexed, set_text, shape_corners, text_edit_refusal, typing_target,
};
use crate::stencil::{self, MasterSpec};
use crate::text::shown;

/// The master of the shape left where the process is no BPMN one.
const SUBPROCESS: &str = "predefined_process";
/// BPMN's collapsed Sub-Process.
const BPMN_SUB_PROCESS: &str = "bpmn.sub-process";
/// The row of the document's sheet that names the master to use.
const MASTER_ROW: &str = "msvSubprocessMaster";
/// The most characters of a master's name that words show.
const MAX_NAME_SHOWN: usize = 64;
/// Two places closer than this, in drawing units, are one.
const SAME: f64 = 1.0e-9;

/// The master the shape left is made from.
#[derive(Clone, Copy)]
pub(super) enum StandInMaster {
    /// One of the built-in stencils.
    BuiltIn(&'static MasterSpec),
    /// The drawing's own with this `ID`.
    Own(u32),
}

/// Whether a drop of the built-in master makes one two-dimensional shape: no connector, no pattern, no part of a structure of swimlanes, and nothing that a rule builds in its place.
fn makes_one_shape(spec: &MasterSpec) -> bool {
    let built = spec.report().is_some() || spec.built_group().is_some() || spec.part_kind().is_some() || stencil::hooks::lays_lanes(spec);
    !built && !spec.is_connector() && !spec.is_hidden()
}

/// The drawing's own master whose name or universal name is `name`, in any letter case, when it makes one two-dimensional shape.
fn own_master(doc: &Document, name: &str) -> Option<u32> {
    let wanted = name.trim().to_lowercase();
    let reader = Reader::new(doc);
    let is_named = |master: &Master| {
        let names = [master.name.as_deref(), master.name_u.as_deref()];
        !wanted.is_empty() && names.into_iter().flatten().any(|name| name.trim().to_lowercase() == wanted)
    };
    let one_shape = |master: &Master| {
        let mut held = master.shapes.iter().enumerate().filter(|(_, shape)| !shape.del);
        let (Some((at, _)), None) = (held.next(), held.next()) else { return false };
        u32::try_from(at).is_ok_and(|at| !reader.is_one_d(&SheetRef::Shape(ShapeRef::top(Owner::Master(master.id), at))))
    };
    doc.masters.iter().find(|master| is_named(master) && one_shape(master)).map(|master| master.id)
}

/// The text of the document's own row that names the master to use; `None` when it has none.
fn named_by_document(doc: &Document) -> Option<String> {
    let reader = Reader::new(doc);
    let addr = CellAddr::in_row("User", None, RowKey::name(MASTER_ROW), "Value");
    let found = reader.resolver().resolve(&SheetRef::Document, &addr)?;
    reader.worked().text_of(&SheetRef::Document, &addr, &found).filter(|name| !name.trim().is_empty())
}

/// The master of the shape left: the one a program names (`given`), a built-in one or the drawing's own; then the drawing's own that its sheet names; then BPMN's collapsed
/// Sub-Process when a shape that goes is BPMN's; then Subprocess. A name in the sheet that fits no master is passed over, and `notes` says so.
pub(super) fn master_for(doc: &Document, plan: &MovePlan, given: Option<&str>, notes: &mut Vec<String>) -> Result<StandInMaster, Problem> {
    if let Some(key) = given {
        let name = shown(key, MAX_NAME_SHOWN);
        return match (stencil::find_master(key), own_master(doc, key)) {
            (Some(spec), _) if makes_one_shape(spec) => Ok(StandInMaster::BuiltIn(spec)),
            (_, Some(own)) => Ok(StandInMaster::Own(own)),
            (Some(_), None) => {
                Err(Problem::bad(format!("master `{name}` does not make one two-dimensional shape, so it cannot stand for the shapes that move")))
            }
            (None, None) => Err(Problem::bad(format!("no master `{name}` in the built-in stencils or in the drawing (see stencil.list)"))),
        };
    }
    if let Some(name) = named_by_document(doc) {
        if let Some(own) = own_master(doc, &name) {
            return Ok(StandInMaster::Own(own));
        }
        notes.push(format!(
            "The drawing names the master \"{}\" for the shape of a sub-process, but holds no master of that name that makes one shape, so another was used.",
            shown(&name, MAX_NAME_SHOWN)
        ));
    }
    let reader = Reader::new(doc);
    let key = if plan.shapes.iter().any(|(_, at)| is_bpmn(&reader, at)) { BPMN_SUB_PROCESS } else { SUBPROCESS };
    stencil::find_master(key).map(StandInMaster::BuiltIn).ok_or_else(|| Problem::failed(format!("the built-in master `{key}` is missing")))
}

/// The containers that hold the shape left when it takes the place of the shape `of`: those that hold `of` and stay, a lane and a phase among them; when each of those goes, those
/// that hold them, and so on outwards.
pub(super) fn holders_of(doc: &Document, page: u32, plan: &MovePlan, of: u32) -> Result<Vec<u32>, Problem> {
    let holders = Holders::read(doc, page)?;
    let mut seen = HashSet::from([of]);
    let mut inner = vec![of];
    while !inner.is_empty() {
        let mut next = Vec::new();
        for shape in inner {
            next.extend(holders.containers_of(shape)?.into_iter().filter(|holder| seen.insert(*holder)));
        }
        let staying: Vec<u32> = next.iter().copied().filter(|holder| !plan.going.contains(holder)).collect();
        if !staying.is_empty() {
            return Ok(staying);
        }
        inner = next;
    }
    Ok(Vec::new())
}

/// Makes the shape on page `page` with an `ID` above `above`, as `shape.drop` makes one, with its middle at `at`, on the active layers and in the page's theme when `follow` says so. → its `ID`.
pub(super) fn make(doc: &mut Document, page: u32, master: StandInMaster, at: P, above: u32, follow: bool) -> Result<u32, Problem> {
    let id = match master {
        StandInMaster::BuiltIn(spec) => drop_shape_from(doc, page, spec, at, above, Follow::Page, None)?.id,
        StandInMaster::Own(own) => stencil::drop_own(doc, page, own, at, above, Follow::Page)?.info.id,
    };
    layers::join_active(doc, page, id)?;
    crate::theme::new_shapes(doc, page, &[id], follow)?;
    // A master is dropped by its pin, which need not be its middle.
    let corners = shape_corners(doc, page, id).ok_or_else(|| Problem::failed("the shape left has no box"))?;
    let (xs, ys) = (corners.map(|corner| corner.0), corners.map(|corner| corner.1));
    let middle = |values: [f64; 4]| values.into_iter().fold(f64::INFINITY, f64::min).midpoint(values.into_iter().fold(f64::NEG_INFINITY, f64::max));
    let (dx, dy) = (at.0 - middle(xs), at.1 - middle(ys));
    if dx.abs() > SAME || dy.abs() > SAME {
        move_shapes(doc, page, &[id], dx, dy)?;
    }
    Ok(id)
}

/// Puts the shape `id` into what holds it: the containers `holders` when it takes the place of a shape, and what lies under it when it takes none. → the words for a container on
/// a locked layer that took no member.
pub(super) fn join(doc: &mut Document, page: u32, id: u32, place: &StandInPlace, holders: &[u32]) -> Result<Vec<String>, Problem> {
    if place.of.is_none() {
        let fitted = container::arrive(doc, page, &[id])?;
        return container::locked_notes(doc, page, &fitted.locked);
    }
    let (mut taking, mut locked) = (Vec::new(), Vec::new());
    {
        let read = Holders::read(doc, page)?;
        for holder in holders {
            if read.on_locked_layer(*holder)? { locked.push(*holder) } else { taking.push(*holder) }
        }
    }
    let ties: Vec<(u32, u32)> = taking.iter().map(|holder| (*holder, id)).collect();
    container::tie_members(doc, page, &ties)?;
    let fitted = container::fit_after(doc, page, &taking)?.passed(locked);
    container::locked_notes(doc, page, &fitted.locked)
}

/// Gives the shape `id` of page `page` the name of the page `target` as plain text, and the link that leads there. A shape whose text may not be changed keeps its own.
pub(super) fn name_and_link(doc: &mut Document, page: u32, id: u32, target: u32, name: &str) -> Result<(), Problem> {
    let holder = typing_target(doc, page, id);
    if text_edit_refusal(doc, page, holder).is_none() {
        set_text(doc, page, holder, name)?;
    }
    let at = require_shape_indexed(doc, page, id)?;
    link_to_page(doc, page, &Taken { shapes: vec![Standing { id, at, locked: None }], lines: Vec::new() }, target)?;
    Ok(())
}
