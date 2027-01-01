//! The phases of `shape.drop`: the masters a rule drops instead, the work inside the edit and the answer.

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::drop_attach::DropAttach;
use super::{Held, add_snap, add_split, drop_master, hold, split_landed};
use crate::Session;
use crate::cmd::required_u32;
use crate::cmd::snap_params::{self, Ask};
use crate::draw::inside::Inside;
use crate::draw::{self, Problem};
use crate::error::{Result, failed};
use crate::history::Selected;
use crate::local_time::Now;
use crate::snap::{Rect, Subject, Use};
use crate::stencil::hooks::{Arrived, Fitted, Look};
use crate::stencil::{self, MasterSpec, PartKind, Way};

/// Why a lane or a phase of a flowchart is not dropped inside a group.
const LANE_IN_A_GROUP: &str =
    crate::said!("A lane or a phase goes into a flowchart that stands on a page, and a group holds none: drop it on the page.");

/// What the drop knows before its edit: the page, the master, the place and the session's settings.
#[derive(Clone, Copy)]
pub(super) struct DropPlace<'a> {
    pub(super) page: u32,
    pub(super) spec: &'static MasterSpec,
    /// Whether a person picked the master.
    pub(super) way: Way,
    pub(super) from: Option<&'a str>,
    pub(super) at: (f64, f64),
    pub(super) above: u32,
    pub(super) ask: Option<Ask>,
    pub(super) read: Option<&'a snap_params::Settled>,
    pub(super) follow: bool,
    pub(super) today: jiff::civil::Date,
    pub(super) now: &'a Option<Now>,
    pub(super) into_group: Option<u32>,
    /// Whether the page grows for the shape (a batch of drops grows it once, after the last).
    pub(super) fit: bool,
    /// The screen's points to a paper inch at the drop.
    pub(super) zoom: f64,
}

/// What the edit of a drop of a stencil's master does with the instance that was made: the page, the place and the session's settings.
#[derive(Clone, Copy)]
pub(super) struct Landing<'a> {
    pub(super) page: u32,
    pub(super) at: (f64, f64),
    pub(super) above: u32,
    pub(super) ask: Option<Ask>,
    pub(super) read: Option<&'a snap_params::Settled>,
    pub(super) follow: bool,
    pub(super) into_group: Option<u32>,
    /// Whether the page grows for the shape.
    pub(super) fit: bool,
    /// The screen's points to a paper inch at the drop.
    pub(super) zoom: f64,
}

/// The drop of a stencil's master after [`land`]: what was made, the snap, what was passed over, the connector split and the group joined.
pub(super) struct Landed {
    pub(super) done: stencil::OpenedDrop,
    pub(super) snapped: Option<Held>,
    pub(super) locked: Vec<String>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) joined: draw::group_drop::Joined,
    /// The ends of a drain part that joined others.
    pub(super) fitted: Vec<Fitted>,
}

/// What the edit of a drop made.
pub(super) struct DropMade {
    pub(super) info: draw::DropInfo,
    pub(super) k: f64,
    pub(super) snapped: Option<Held>,
    pub(super) notes: Vec<String>,
    pub(super) linked: Option<draw::relayout::org::Dropped>,
    pub(super) split: Option<(u32, u32)>,
    pub(super) family: Option<Look>,
    pub(super) joined: draw::group_drop::Joined,
    /// The ends of a drain part that joined others.
    pub(super) fitted: Vec<Fitted>,
}

/// What a drop of a connector's master takes, for `connector.add`: the page, the place in paper inches and the session's settings. Its ends are put after, so it is not snapped, the page
/// does not grow for it and it joins no group.
#[derive(Clone, Copy)]
pub(in crate::cmd) struct Bare<'a> {
    pub(in crate::cmd) page: u32,
    pub(in crate::cmd) at: (f64, f64),
    pub(in crate::cmd) above: u32,
    pub(in crate::cmd) follow: bool,
    pub(in crate::cmd) now: &'a Option<Now>,
    /// The screen's points to a paper inch.
    pub(in crate::cmd) zoom: f64,
}

/// `shape.drop` ([`drop_master`]). Its step keeps that nothing was selected before it, whatever was: an Undo of a drop leaves nothing selected. A drop in a batch makes no step of
/// its own, and the batch's keeps nothing of it.
pub(super) fn drop_command(s: &mut Session, p: &Value) -> Result<Value> {
    let before = s.step_mark();
    let answer = match DropAttach::read(p)? {
        None => drop_master(s, p)?,
        Some(attach) => {
            let page = required_u32(p, "page", "shape.drop")?;
            let drop = |s: &mut Session| -> Result<Value> {
                let mut answer = drop_master(s, p)?;
                attach.run(s, page, &mut answer)?;
                Ok(answer)
            };
            if s.in_group() { drop(s)? } else { s.grouped(crate::undo_label::DROP_ON_PAGE, drop)? }
        }
    };
    if let (Some(before), Some(now)) = (before, s.step_mark()) {
        let nothing = Selected::of(required_u32(p, "page", "shape.drop")?, &[]);
        for step in now.since(&before) {
            s.note_selection(step, Some(nothing.clone()), None);
        }
    }
    Ok(answer)
}

/// Runs the masters whose drop is done by a rule instead of a shape: a report, a built group, a lane or phase, a pool or a lane. Such a drop uses neither `snap` nor
/// `into_group` (`asked`: whether each was given), and its answer says so in `notes`, as a shape that does not join the group named does.
/// `None` where the drawing has a master of its own that is taken by its name: that one is dropped as any other.
pub(super) fn dispatch_special(
    s: &mut Session,
    spec: &'static MasterSpec,
    page: u32,
    x: f64,
    y: f64,
    (snap, into_group): (bool, Option<u32>),
) -> Result<Option<Value>> {
    if s.document().and_then(|doc| stencil::own_named(doc, spec)).is_some() {
        return Ok(None);
    }
    let Some(mut done) = run_special(s, spec, page, x, y)? else { return Ok(None) };
    let mut notes = Vec::new();
    if let Some(group) = into_group {
        notes.push(format!("`into_group` is not used by this master, which places what it makes by its own rule: nothing joined group {group}"));
    }
    if snap {
        notes.push("`snap` is not used by this master, which places what it makes by its own rule: nothing was snapped".to_owned());
    }
    super::add_notes(&mut done, notes);
    Ok(Some(done))
}

/// The rule of [`dispatch_special`] that drops `spec`, if one does.
fn run_special(s: &mut Session, spec: &'static MasterSpec, page: u32, x: f64, y: f64) -> Result<Option<Value>> {
    let on_the_page = Inside::group_on(page).is_none();
    // A report master runs its report and places its table at the drop point, and no shape of its own (`cmd/file/report.rs`).
    if let Some(report) = spec.report() {
        return crate::cmd::report::run_dropped(s, report, page, (x, y)).map(Some);
    }
    // A master whose drop places a group a rule builds places that group and no shape of its own (`cmd/stencils.rs`).
    if let Some(group) = spec.built_group() {
        return crate::cmd::stencils::drop_built(s, group, page, (x, y)).map(Some);
    }
    // The Swimlane and the Separator of the Cross-Functional Flowchart stencil are inserted in the lanes and the phases, not dropped as shapes of their own.
    if stencil::hooks::lays_lanes(spec) {
        if !on_the_page {
            return Err(failed("shape.drop", LANE_IN_A_GROUP));
        }
        return crate::cmd::swimlane::drop_part(s, spec, page, x, y).map(Some);
    }
    // BPMN's Pool makes a structure of swimlanes, and its Lane is put into the pool under it (`cmd/containers/swimlane.rs`); a lane dropped anywhere else is the shape its master draws.
    match spec.part_kind() {
        Some(PartKind::Pool) => {
            // The Pool is made by code and not by an instance of its master, so the range of eight of the page's scale (`draw/page/drop_scale.rs`) is taken here, as the window's
            // preview takes it (`snap::drop_preview`): a built-in master is drawn at 1:1, and beyond the range of eight the pool keeps its size on paper (the master's times the ratio, which is `k`);
            // within it, its drawing size.
            let k = draw::drop_scale::drop_units(s.document_or("shape.drop")?, page);
            // The size and the drawing units that one inch of it is in: the least of a lane is held to the size in its own unit.
            let (size, inch) = draw::drop_scale::built_in_fit(spec.width, spec.height, k);
            return crate::cmd::swimlane::drop_pool(s, page, (x, y), size, inch).map(Some);
        }
        Some(PartKind::Lane) if on_the_page => {
            if let Some(done) = crate::cmd::swimlane::drop_lane(s, page, x, y)? {
                return Ok(Some(done));
            }
        }
        _ => {}
    }
    Ok(None)
}

/// The work a drop does inside its edit. A master of the person's own that is ticked to be matched by the name of the one dropped is dropped in its place, as from the Document Stencil.
pub(super) fn place_dropped(doc: &mut Document, k: f64, place: &DropPlace<'_>) -> std::result::Result<DropMade, Problem> {
    let own = if place.way == Way::Dropped { stencil::own_named(doc, place.spec) } else { None };
    let Some(own) = own else { return place_built_in(doc, k, place) };
    let DropPlace { page, at: (x, y), above, ask, read, follow, into_group, fit, zoom, .. } = *place;
    let done = stencil::drop_own(doc, page, own, (x * k, y * k), above, draw::Follow::Page)?;
    let landed = land(doc, k, done, &Landing { page, at: (x, y), above, ask, read, follow, into_group, fit, zoom })?;
    let Landed { done, snapped, locked, split, joined, fitted } = landed;
    Ok(DropMade { info: done.info, k, snapped, notes: locked, linked: None, split, family: None, joined, fitted })
}

/// The place of the shape `id` on `page`, found through the page's index.
fn shape_place(doc: &Document, page: u32, id: u32) -> Option<(f64, f64)> {
    let at = crate::draw::page_index::find_shape(doc, page, id)?;
    let frame = crate::draw::Reader::new(doc).frame(&at);
    Some((frame.x, frame.y))
}

/// Fits the page for the shape `id` when `fit` is on, and gives `at` in drawing units carried by the shape's move.
fn fit_and_carry_place(doc: &mut Document, page: u32, id: u32, at: (f64, f64), fit: bool) -> std::result::Result<(f64, f64), Problem> {
    if !fit {
        return Ok(at);
    }
    let before = shape_place(doc, page, id);
    draw::fit_page(doc, page, &[id])?;
    let after = shape_place(doc, page, id);
    let Some((before, after)) = before.zip(after) else {
        return Ok(at);
    };
    Ok((at.0 + after.0 - before.0, at.1 + after.1 - before.1))
}

/// [`place_dropped`] for the built-in master, from its rule to the split of a connector under the shape.
fn place_built_in(doc: &mut Document, k: f64, place: &DropPlace<'_>) -> std::result::Result<DropMade, Problem> {
    let DropPlace { page, spec, way, from, at: (x, y), above, ask, read, follow, today, now, into_group, fit, zoom } = *place;
    // A position of the ten org chart families is dropped as the master of the same kind in the chart's family, in this same edit; one dropped in its
    // place is its own stencil's master, so the stencil asked for no longer names it.
    let dropping = draw::relayout::org_family::drop_master(doc, page, spec);
    let (spec, from) = (dropping.spec, if dropping.family.is_some() { None } else { from });
    // The new shape joins the layers the master names in the stencil it is dropped from.
    // The stencil is named to the drop by its id, whichever of its titles the caller wrote.
    let held = from.and_then(stencil::named_stencil).map(|stencil| stencil.id);
    let before = doc.page(page).map_or(0, |p| p.shapes.len());
    let mut info = draw::drop_asked(doc, page, (spec, held), (x * k, y * k), above, draw::Follow::Page, way)?;
    // A drop from a stencil that lists another's master, where something differs, writes it on the instance.
    if let Some(stencil) = from.and_then(stencil::named_stencil)
        && let Some((width, height)) = draw::apply_membership(doc, page, info.id, stencil.id, spec)?
    {
        (info.width, info.height) = (width, height);
    }
    crate::draw::layers::join_active(doc, page, info.id)?;
    // The shape is snapped where it fell, in the same undo step.
    let snapped = snap_dropped(doc, read, page, k, (x, y), &info, ask)?;
    // A page with Auto Size on grows to take the shape in (`draw/page/page_fit.rs`), in the same undo step; the pointer goes with the shape.
    let at = fit_and_carry_place(doc, page, info.id, (x * k, y * k), fit)?;
    // Pulled to a guide, it is held to it.
    let snapped = snapped.map(|sn| hold(doc, page, &[info.id], sn)).transpose()?;
    // A shape let go over a group that accepts drops joins it, and a container leaves it to the group.
    let joined = super::group_drop::join_dropped(doc, page, into_group, &[info.id])?;
    // A shape dropped inside a container joins it; one on a locked layer is passed over, and noted.
    // Inside a group the shape meets nothing of the page: the container, the duct, the pipe, the position and the connector under it stay as they are.
    let on_the_page = Inside::group_on(page).is_none();
    let joins = joined.ids.is_empty() && on_the_page;
    let mut notes = if joins { draw::container::arrive_made(doc, page, &[info.id], zoom)?.1 } else { Vec::new() };
    // A duct dropped with its point on another duct's turns into place, takes its size and glues to it, in the same undo step.
    if on_the_page {
        crate::stencil::hooks::ducts_arrive(doc, page, &[info.id])?;
    }
    // A drain part dropped on or beside a free end goes there and takes its size.
    let fitting = fit_dropped(doc, page, &mut info, at, fit)?;
    // A position of an org chart dropped inside another becomes its report, and the chart is laid out again, in this same edit.
    let (linked, left) = if on_the_page {
        draw::relayout::org::on_drop_with(doc, page, info.id, at, above.max(info.id), dropping.positions.as_deref())
    } else {
        (None, None)
    };
    notes.extend(fitting.notes.into_iter().chain(left));
    // The containers on a locked layer the layout passed over are noted too.
    if let Some(done) = &linked {
        notes.extend(draw::container::locked_notes(doc, page, &done.laid.done.passed)?);
    }
    // A calendar, a Gantt Chart frame or a timeline builds itself with its defaults, and a milestone or an event takes its dates from where it lands, in this same edit.
    notes.extend(crate::schedule::on_drop(doc, page, info.id, spec.id, at, today, above.max(info.id))?);
    // A wireframe bar or list fills itself with its items, in this same edit.
    notes.extend(stencil::hooks::wireframe_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A UML classifier makes its items, in this same edit, and is as tall as they are: the answer says its size as it now stands.
    if !stencil::hooks::uml_items(doc, page, info.id, spec.id, above.max(info.id))?.is_empty()
        && let Some(frame) = draw::shape_frame(doc, page, info.id)
    {
        (info.width, info.height) = (frame.width, frame.height);
    }
    // A task list fills itself with its tasks, in this same edit.
    notes.extend(stencil::hooks::task_items(doc, page, info.id, spec.id, above.max(info.id))?);
    // A page that has a theme gives it to the new shape (`theme/apply.rs`), in the same undo step, once the builders above have made what the drop makes: the items a
    // list fills itself with, and every other top-level shape (a Gantt chart's rows and columns, a timeline's parts: the last ones of the page's list), in one pass, so that they
    // follow it through their masters too.
    let made = dropped_tops(doc, page, before, info.id);
    crate::theme::new_shapes(doc, page, &made, follow)?;
    // A valve dropped on a pipeline splits it, in this same edit; a split that fails leaves the valve where it fell, and says so.
    let pipeline = if on_the_page { stencil::hooks::split_pipeline(doc, page, info.id, spec, at, above.max(info.id)) } else { Ok(None) };
    let split = match pipeline {
        Ok(split) => split.map(|done| (done.cut, done.added)),
        Err(problem) => {
            notes.push(format!(crate::said!("the pipeline under the valve was not split: {why}"), why = problem.message));
            None
        }
    };
    // A drain part dropped on a pipe is cut into it, unless it joined an end.
    let top = above.max(info.id);
    let split = match split {
        None if fitting.fitted.is_empty() => cut_fitting(doc, page, &mut info, at, top, &mut notes),
        split => split,
    };
    // A dimension, a Room measure or a title block shows what its fields work out to where it lands.
    stencil::hooks::show_fields(doc, page, info.id, spec, now.as_ref());
    // A shape dropped on a connector splits it, in this same edit. It comes last, so that it reads the shape where the hooks
    // above left it and as they built it; a valve that split a pipeline, a position that became a report and a drain part that joined another split nothing more.
    let split = match (split, &linked) {
        (Some(done), _) => Some(done),
        (None, Some(_)) => None,
        (None, None) if joins && fitting.fitted.is_empty() => split_landed(doc, page, (info.id, true), above.max(info.id), &mut notes),
        (None, None) => None,
    };
    Ok(DropMade { info, k, snapped, notes, linked, split, family: dropping.family, joined, fitted: fitting.fitted })
}

/// The join of a drain part that was just dropped with the pointer at `at`: its size in the answer is what it is then.
fn fit_dropped(doc: &mut Document, page: u32, info: &mut draw::DropInfo, at: (f64, f64), fit: bool) -> std::result::Result<Arrived, Problem> {
    if Inside::group_on(page).is_some() {
        return Ok(Arrived::default());
    }
    let fitting = stencil::hooks::fitting_dropped(doc, page, info.id, at, fit)?;
    // The join is asked first: the search for the shape walks the page, and most drops are of no drain part.
    if !fitting.fitted.is_empty()
        && let Some(frame) = draw::shape_frame(doc, page, info.id)
    {
        (info.width, info.height) = (frame.width, frame.height);
    }
    Ok(fitting)
}

/// The cut of a drain part into the pipe it was dropped on, in the drop's own edit: the two pipes, and the part's size in the answer as it now stands. A note says
/// why nothing was cut.
fn cut_fitting(doc: &mut Document, page: u32, info: &mut draw::DropInfo, at: (f64, f64), above: u32, notes: &mut Vec<String>) -> Option<(u32, u32)> {
    if Inside::group_on(page).is_some() {
        return None;
    }
    match stencil::hooks::cut_pipe(doc, page, info.id, at, above) {
        Ok(Some(done)) => {
            if let Some(frame) = draw::shape_frame(doc, page, info.id) {
                (info.width, info.height) = (frame.width, frame.height);
            }
            Some((done.cut, done.added))
        }
        Ok(None) => None,
        Err(problem) => {
            notes.push(problem.message);
            None
        }
    }
}

/// What every drop of a stencil's master does after the instance is made (`done`), in the drop's own edit; `k` is the page's drawing units to a paper inch.
pub(super) fn land(doc: &mut Document, k: f64, mut done: stencil::OpenedDrop, landing: &Landing<'_>) -> std::result::Result<Landed, Problem> {
    let Landing { page, at: (x, y), above, ask, read, follow, into_group, fit, zoom } = *landing;
    // The instance and its members follow the page's theme where the master gives them no style, or keep their own look.
    crate::theme::new_shapes(doc, page, &[done.info.id], follow)?;
    crate::draw::layers::join_active(doc, page, done.info.id)?;
    let snapped = snap_dropped(doc, read, page, k, (x, y), &done.info, ask)?;
    let at = fit_and_carry_place(doc, page, done.info.id, (x * k, y * k), fit)?;
    let snapped = snapped.map(|sn| hold(doc, page, &[done.info.id], sn)).transpose()?;
    // A shape let go over a group that accepts drops joins it, and a container leaves it to the group.
    let joined = super::group_drop::join_dropped(doc, page, into_group, &[done.info.id])?;
    let joins = joined.ids.is_empty() && Inside::group_on(page).is_none();
    let mut locked = if joins { draw::container::arrive_made(doc, page, &[done.info.id], zoom)?.1 } else { Vec::new() };
    // A drain part joins as one of the built-in stencil does, and else is cut into the pipe under it: the rules read the part's own cells.
    let fitting = fit_dropped(doc, page, &mut done.info, at, fit)?;
    locked.extend(fitting.notes);
    let above = above.max(done.highest_id);
    let cut = if fitting.fitted.is_empty() { cut_fitting(doc, page, &mut done.info, at, above, &mut locked) } else { None };
    // A shape dropped on a connector splits it, in this same edit, after the hooks above as for a built-in master.
    let split = match cut {
        None if joins && fitting.fitted.is_empty() => split_landed(doc, page, (done.info.id, true), above, &mut locked),
        cut => cut,
    };
    Ok(Landed { done, snapped, locked, split, joined, fitted: fitting.fitted })
}

/// Adds to a drop's answer the pipes or connectors its `split` names, and the join of a drain part.
pub(super) fn note_split(out: &mut Value, split: Option<(u32, u32)>, fitted: &[Fitted]) {
    add_split(out, split);
    super::fitted::note_dropped(out, fitted);
}

/// The answer of `shape.drop`: the shape's place and size, notes, scale factor, split, family, join and snap.
pub(super) fn drop_answer(doc: Option<&Document>, page: u32, made: DropMade) -> Value {
    let DropMade { mut info, k, snapped, mut notes, linked, split, family, joined, fitted } = made;
    // A door, a window or an opening that landed in a wall was seated in it by the walls' step, after the drop, and took the wall's thickness: `doc` is the drawing after that step.
    if let Some(doc) = doc
        && draw::floorplan::is_opening_master(doc, info.master)
        && let Ok(at) = draw::require_shape_indexed(doc, page, info.id)
    {
        let frame = draw::Reader::new(doc).frame(&at);
        (info.width, info.height) = (frame.width, frame.height);
    }
    let mut out =
        json!({ "id": info.id, "master": info.master, "name": info.name, "page": page, "width": info.width / k, "height": info.height / k });
    // A drop beyond the range of eight of the page's drawing scale says the factor it wrote (`draw/page/drop_scale.rs`), and one whose ratio could not be used says why.
    notes.extend(info.note.clone());
    if let Some(factor) = info.drop_scale {
        out["drop_on_page_scale"] = json!(factor);
    }
    if !notes.is_empty() {
        out["notes"] = json!(notes);
    }
    super::group_drop::note_joined(&mut out, &joined);
    if let Some(done) = &linked {
        out["reports_to"] = json!(done.manager);
        out["connector"] = json!(done.linked.connector);
    }
    note_split(&mut out, split, &fitted);
    // The chart's family, when the master dropped is not the one asked for.
    if let Some(look) = family {
        out["family"] = json!(look.word());
    }
    add_snap(&mut out, snapped.as_ref());
    out
}

/// The snap of the shape `made`, just dropped: its box (its size, centred at (`x`, `y`) paper inches) against the page's targets, the shape itself never one. When it
/// moves the shape, the move is part of the drop. A page-sized frame stands on the page's middle and is not pulled off it: a caller that asked is told it moved nothing.
/// `None` when the caller did not ask.
fn snap_dropped(
    doc: &mut diacraft_doc::Document,
    read: Option<&snap_params::Settled>,
    page: u32,
    k: f64,
    (x, y): (f64, f64),
    made: &draw::DropInfo,
    ask: Option<Ask>,
) -> std::result::Result<Option<crate::snap::Snapped>, Problem> {
    let Some(ask) = ask else { return Ok(None) };
    if made.page_sized {
        return Ok(Some(crate::snap::Snapped::default()));
    }
    let ask = Ask { drop: true, ..ask };
    let (id, w, h) = (made.id, made.width / k, made.height / k);
    let rect = Rect { x0: x - w / 2.0, y0: y - h / 2.0, x1: x + w / 2.0, y1: y + h / 2.0 };
    // The dropped shape's own connection points are pulled with its box.
    let own = snap_params::own_points(doc, page, &[id], (0.0, 0.0));
    let snapped = snap_params::run_with(doc, read.map(snap_params::Settled::page), Subject::Box(rect), Use::Place, &[id], &own, ask);
    if snapped.dx != 0.0 || snapped.dy != 0.0 {
        draw::move_shapes(doc, page, &[id], snapped.dx * k, snapped.dy * k)?;
    }
    Ok(Some(snapped))
}

/// The top-level shapes a drop made on `page`, whose list held `before` shapes: the shape dropped, `id`, and, when the list grew by more than one, the others the drop's edit made, which
/// are the last ones of the list (a Gantt chart's rows and columns). Read from the end of the list, never by a walk of the page.
fn dropped_tops(doc: &diacraft_doc::Document, page: u32, before: usize, id: u32) -> Vec<u32> {
    let Some(shapes) = doc.page(page).map(|p| &p.shapes) else { return vec![id] };
    let grown = shapes.len().saturating_sub(before);
    if grown <= 1 {
        return vec![id];
    }
    let mut made = vec![id];
    made.extend(
        (shapes.len() - grown..shapes.len()).filter_map(|at| shapes.get(at)).map(|shape| shape.id).filter(|made_id| *made_id != id).take(grown - 1),
    );
    made
}

/// The drop of the built-in stencil `stencil`'s master `spec` as [`Bare`] asks, in the edit of the caller; `k` is the page's drawing units to a paper inch. → the instance and the drop's notes.
pub(in crate::cmd) fn bare_built_in(
    doc: &mut Document,
    k: f64,
    bare: &Bare<'_>,
    spec: &'static MasterSpec,
    stencil: &str,
) -> std::result::Result<(u32, Vec<String>), Problem> {
    let Bare { page, at, above, follow, now, zoom } = *bare;
    let today = crate::schedule::dates::today(now.as_ref()).unwrap_or(jiff::civil::Date::constant(2000, 1, 1));
    let from = Some(stencil);
    let place =
        DropPlace { page, spec, way: Way::Dropped, from, at, above, ask: None, read: None, follow, today, now, into_group: None, fit: false, zoom };
    let DropMade { info, mut notes, .. } = place_dropped(doc, k, &place)?;
    notes.extend(info.note);
    Ok((info.id, notes))
}

/// What [`bare_built_in`] does, for a master of a stencil file or of the drawing, whose instance `done` is made.
pub(in crate::cmd) fn bare_opened(
    doc: &mut Document,
    k: f64,
    bare: &Bare<'_>,
    done: stencil::OpenedDrop,
) -> std::result::Result<(u32, Vec<String>), Problem> {
    let Bare { page, at, above, follow, zoom, .. } = *bare;
    let landing = Landing { page, at, above, ask: None, read: None, follow, into_group: None, fit: false, zoom };
    let Landed { done, locked, .. } = land(doc, k, done, &landing)?;
    let notes = done.brought.notes.iter().chain(&locked).chain(&done.info.note).cloned().collect();
    Ok((done.info.id, notes))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/shape/dropping/tests.rs"]
mod tests;
