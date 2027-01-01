//! AutoConnect: `connector.autoconnect` drops a connected copy of a shape, or a chosen master, beside it in one command. The rules are
//! in `draw/connect/autoconnect.rs`; the drop is `shape.drop`'s and the copy is `shape.duplicate`'s.
//!
//! **AutoConnect** adds the two ways an arrow joins a shape that is on the page already: `existing` (a click on an arrow: the nearest
//! neighbour in its direction, a copy when there is none) and `to` (a drag from an arrow onto a shape), and `connector.neighbour`, which says what a click would join.
//!
//! The connector it makes holds what the Connector tool's does: its text and the layer Connector.
//!
//! Lengths are paper inches, as for `shape.*`.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

use super::connector::bpmn_check;
use super::params::{optional_bool, optional_whole, page_for, units_per_inch};
use super::report::optional_point;
use super::{CommandSpec, has_document, optional_text, required_u32};
use crate::Session;
use crate::draw::container::Zone;
use crate::draw::route::Dir;
use crate::draw::{self, Problem};
use crate::error::{Result, bad, shown};
use crate::solutions::process::flow_gate::{self, NewFlow};
use crate::solutions::process::may_join::FlowKind;
use crate::solutions::process::new_flow::dress_flow;
use crate::stencil;
use crate::undo_label;

/// What the new shape is made from.
enum Making {
    /// A copy of the source.
    Copy,
    /// A master of a built-in stencil.
    Builtin(&'static stencil::MasterSpec),
    /// A master of a stencil opened from a file: the stencil and the master in it.
    File(std::sync::Arc<stencil::OpenedStencil>, stencil::MasterEntry),
}

/// What the answer of `connector.autoconnect` tells besides the parameters and the drop.
struct Answer {
    page: u32,
    k: f64,
    created: bool,
    made: draw::AutoConnected,
    said: Said,
}

/// What the connector says of itself.
#[derive(Default)]
struct Said {
    /// Words for a layer it was not put on, and for its kind.
    notes: Vec<String>,
    /// The kind of flow it is on a BPMN page; `None` for a plain connector.
    flow: Option<FlowKind>,
}

/// What `connector.autoconnect` is asked for, checked.
struct Params {
    from: u32,
    dir: Dir,
    existing: bool,
    to: Option<u32>,
    to_point: Option<u32>,
    at: Option<(f64, f64)>,
    /// Whether a flow that BPMN forbids is refused.
    check: bool,
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "connector.autoconnect",
            "AutoConnect",
            [],
            None,
            "from: whole number, the shape whose arrow is taken; direction: text, right, left, up or down, the side of the shape the \
             added one goes; master: text or whole number, optional. The id or the name of a master to drop beside the shape, as \
             shape.drop takes it. A copy of the shape, without its text, is made when this is left out; stencil: text, optional, the \
             stencil of the master, as shape.drop takes it; existing: true or false, optional. A click on the arrow: join the nearest \
             neighbour of the shape in that direction (see connector.neighbour) and make no shape, or make a copy when there is none \
             (not with master or to); to: whole number, optional. A drag from the arrow onto a shape: join that shape wherever it is \
             and make no shape (not with master or existing); to_point: whole number, optional. The connection point of the shape to \
             to glue to. A shape with no point: the whole shape, as the shape from always is; at: array of two numbers [x, y], optional, paper inches. Where the drag was let \
             go on the shape to: a drawn line is joined by a loose end at the place of its path nearest it (default: nearest the \
             arrow, and not with to_point), and any other shape is glued to the edge at the place nearest it, as connector.add takes {id, x, y}, \
             refused on a shape that draws no edge; page: whole number, optional. The id of the page (default: the first page with the shape); bpmn_check: boolean, optional. Whether a flow that BPMN \
             forbids is refused, and no shape made (default: true). With false it is made as a sequence flow, and notes holds the words of what it breaks",
            has_document,
            autoconnect
        ),
        cmd!(
            query "autoconnect.settings",
            "AutoConnect Settings",
            ["View", "Visual Aids"],
            None,
            "none",
            has_document,
            settings
        ),
        cmd!(
            "autoconnect.set",
            "AutoConnect",
            ["View", "Visual Aids"],
            None,
            "on: boolean, true or false, the AutoConnect box of the drawing (View, Visual Aids, AutoConnect): on shows the arrows on a shape the pointer is over",
            has_document,
            set_setting
        ),
        cmd!(
            query "connector.neighbour",
            "AutoConnect Neighbour",
            [],
            None,
            "from: whole number, the shape whose arrow is taken; direction: text, right, left, up or down, the side of the shape; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            neighbour
        ),
    ]
}

/// → `{on, held}`: whether AutoConnect is on for the drawing (it is, for one that holds nothing), and what the drawing holds (`null` for nothing).
fn settings(s: &mut Session, _: &Value) -> Result<Value> {
    super::view_setting(s, "autoconnect.settings", crate::view::autoconnect_on, crate::view::autoconnect_held)
}

/// Turns the AutoConnect box of the drawing -> the settings as `autoconnect.settings` has them. The drawing is changed (unsaved) and **no undo step is made** (the box is
/// a View setting, which is "unsaved, not undo"; undo and redo leave it as it is turned); nothing changes when the box is as asked.
fn set_setting(s: &mut Session, p: &Value) -> Result<Value> {
    super::set_view_setting(s, p, "autoconnect.set", crate::view::autoconnect_on, crate::view::autoconnect_held, crate::view::set_autoconnect)
}

/// -> `{page, from, direction, neighbour}`: the shape a click on the arrow would join (`null` when it would make a copy). Writes nothing.
fn neighbour(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.neighbour";
    let from = required_u32(p, "from", ID)?;
    let dir = direction_of(p, ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = page_for(doc, named, &[from], ID)?;
    draw::require_shape(doc, page, from).map_err(|e| e.into_engine(ID))?;
    let from = draw::glue_shape(doc, page, from);
    Ok(json!({ "page": page, "from": from, "direction": dir.word(), "neighbour": draw::neighbour(doc, page, from, dir) }))
}

/// The direction a command names.
fn direction_of(p: &Value, cmd: &str) -> Result<Dir> {
    match optional_text(p, "direction", cmd)?.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
        Some("right") => Ok(Dir::Right),
        Some("left") => Ok(Dir::Left),
        Some("up") => Ok(Dir::Up),
        Some("down") => Ok(Dir::Down),
        Some(other) => Err(bad(cmd, format!("`direction` must be right, left, up or down, not `{}`", shown(other)))),
        None => Err(bad(cmd, "missing `direction`")),
    }
}

/// Finds what `master` and `stencil` name, as `shape.drop` does.
fn making_of(s: &mut Session, p: &Value) -> Result<Making> {
    const ID: &str = "connector.autoconnect";
    if p.get("master").is_none_or(Value::is_null) {
        if optional_text(p, "stencil", ID)?.is_some() {
            return Err(bad(ID, "`stencil` names the stencil of a `master`; leave it out to make a copy"));
        }
        return Ok(Making::Copy);
    }
    let key = super::stencils::master_key(p, ID)?;
    match optional_text(p, "stencil", ID)? {
        Some(id) if stencil::named_stencil(id).is_none() => {
            let opened = super::stencils::stencil_for_use(s, id, ID)?
                // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
                .ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list; stencil.open opens a file)", shown(id))))?;
            let entry = opened
                .find(&key)
                .cloned()
                // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
                .ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(&key), opened.id())))?;
            Ok(Making::File(opened, entry))
        }
        Some(id) => stencil::named_stencil(id)
            .and_then(|st| stencil::find_master_in(st, &key))
            .map(Making::Builtin)
            // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
            .ok_or_else(|| bad(ID, format!("no master `{}` in the built-in stencil `{id}` (see stencil.list)", shown(&key)))),
        None => stencil::find_master(&key)
            .map(Making::Builtin)
            // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
            .ok_or_else(|| bad(ID, format!("no master `{}` in the built-in stencils (see stencil.list)", shown(&key)))),
    }
}

/// A master that is a part of a structure is refused in words (`stencil/catalogue/quick.rs`): a Swimlane or a Separator is put in a list of lanes or phases by `shape.drop`,
/// and a stencil file's master whose shape is typed `Container` or `List` is a container or a list; none is a shape to join with a connector, and the strip does not offer one.
fn refuse_part(making: &Making) -> Result<()> {
    const ID: &str = "connector.autoconnect";
    let words = |name: &str, what: &str| {
        bad(ID, format!("master `{}` is a part of a structure ({what}), and AutoConnect joins no part: drop it with shape.drop", shown(name)))
    };
    match making {
        Making::Builtin(spec) if spec.is_part() => Err(words(spec.name, "a Swimlane is inserted in a list of lanes, a Separator splits a phase")),
        Making::File(_, entry) if entry.part => Err(words(&entry.name, "its shape is typed `Container` or `List` by its `User.msvStructureType`")),
        _ => Ok(()),
    }
}

/// Reads and checks the parameters of `connector.autoconnect`.
fn params_of(p: &Value, cmd: &str) -> Result<Params> {
    let from = required_u32(p, "from", cmd)?;
    let dir = direction_of(p, cmd)?;
    let existing = optional_bool(p, "existing", cmd)?.unwrap_or(false);
    let to = optional_whole(p, "to", cmd)?;
    let to_point = optional_whole(p, "to_point", cmd)?;
    if existing && to.is_some() {
        return Err(bad(cmd, "`existing` joins the nearest neighbour and `to` names the shape to join: give one of them"));
    }
    if to_point.is_some() && to.is_none() {
        return Err(bad(cmd, "`to_point` is a connection point of the shape `to`: give `to` as well"));
    }
    let at = optional_point(p, "at", cmd)?;
    if at.is_some() && (to.is_none() || to_point.is_some()) {
        return Err(bad(cmd, "`at` is the place a drag was let go on the shape `to` and goes with `to` alone: give `to`, and no `to_point`"));
    }
    let makes_a_shape = !p.get("master").is_none_or(Value::is_null) || !p.get("stencil").is_none_or(Value::is_null);
    if makes_a_shape && (existing || to.is_some()) {
        return Err(bad(cmd, "`master` makes a new shape, and `existing` and `to` join one that is there: give one or the other"));
    }
    Ok(Params { from, dir, existing, to, to_point, at, check: bpmn_check(p, cmd)? })
}

/// `params` with the class in place of a row of it, as the shape the connector begins at and, with no `to_point`, as the one it joins.
fn on_classes(doc: &diacraft_doc::Document, page: u32, params: Params) -> Params {
    let class_of = |id: u32| draw::glue_shape(doc, page, id);
    let to = if params.to_point.is_some() { params.to } else { params.to.map(class_of) };
    Params { from: class_of(params.from), to, ..params }
}

/// The shape to join: the one named, or the nearest neighbour of a click; none makes a shape.
fn join_target(
    doc: &diacraft_doc::Document,
    page: u32,
    from: u32,
    dir: Dir,
    to: Option<u32>,
    existing: bool,
    to_point: Option<u32>,
) -> Option<(u32, Option<u32>)> {
    match (to, existing) {
        (Some(shape), _) => Some((shape, to_point)),
        (None, true) => draw::neighbour(doc, page, from, dir).map(|shape| (shape, None)),
        (None, false) => None,
    }
}

/// A drawn line is joined by a loose end, and the step is named for the drop it is, as a master let go on an arrow is.
/// A shape made with no layers of its own joins the active layers: when none of them allows glue, the connector could not be glued to it.
fn glue_refusal(doc: &diacraft_doc::Document, page: u32, from: u32, making: &Making, join: Option<(u32, Option<u32>)>, cmd: &str) -> Result<bool> {
    let joins_a_line = join.is_some_and(|(shape, point)| point.is_none() && crate::draw::pen::is_drawn_line(doc, page, shape));
    if join.is_none() {
        let own_list = matches!(making, Making::Copy)
            && doc
                .find_shape(diacraft_doc::Owner::Page(page), from)
                .and_then(|at| doc.shape(&at))
                .is_some_and(|shape| shape.sheet.cell("LayerMember").is_some());
        if let Some(layer) = crate::draw::layers::new_shape_glue_barred(doc, page).filter(|_| !own_list) {
            return Err(bad(
                cmd,
                format!(
                    "the new shape would join the active layer {} (\"{}\"), whose Glue box is off, and a connector is not glued to a shape whose layers allow no glue: tick Glue for the layer, or make it inactive",
                    layer.ix,
                    shown(&layer.name)
                ),
            ));
        }
    }
    Ok(joins_a_line)
}

/// Makes the new shape at `centre`, and keeps what its drop made in `dropped`.
fn make_shape(
    doc: &mut diacraft_doc::Document,
    page: u32,
    from: u32,
    above: u32,
    making: &Making,
    centre: (f64, f64),
    dropped: &mut Option<(draw::DropInfo, stencil::Brought)>,
) -> std::result::Result<(u32, bool), Problem> {
    match making {
        Making::Copy => {
            let pasted = draw::duplicate_shapes(doc, page, &[from], (0.0, 0.0), above)?;
            let id = pasted.ids.first().copied().ok_or_else(|| Problem::failed("the copy has no shape"))?;
            // A new shape is made to be written in: the copy has the source's look and size and not its words.
            let (has_text, is_group) = doc
                .find_shape(diacraft_doc::Owner::Page(page), id)
                .and_then(|at| doc.shape(&at))
                .map_or((false, false), |shape| (shape.text.is_some(), !shape.children.is_empty()));
            if has_text && !is_group {
                draw::set_text(doc, page, id, "")?;
            }
            Ok((id, false))
        }
        Making::Builtin(spec) => {
            let info = draw::drop_picked(doc, page, spec, centre, above, draw::Follow::Page, None)?;
            let made = (info.id, info.page_sized);
            *dropped = Some((info, stencil::Brought::default()));
            Ok(made)
        }
        Making::File(opened, entry) => {
            let done = stencil::drop_opened(doc, page, opened, entry, centre.0, centre.1, above)?;
            let made = (done.info.id, done.info.page_sized);
            *dropped = Some((done.info, done.brought));
            Ok(made)
        }
    }
}

/// What the connector `id` that AutoConnect made takes inside its edit, in this order: the page's theme (`theme/apply.rs`, unless `follow`, Apply Theme to New Shapes, is off), the
/// text and the layer of the Connector tool's connector, the active layers, which it joins only when it took none of its own, and last what the flow `flow` has on a BPMN page.
fn finish_connector(doc: &mut diacraft_doc::Document, page: u32, id: u32, flow: NewFlow, follow: bool) -> Result<Said> {
    const ID: &str = "connector.autoconnect";
    crate::theme::new_shapes(doc, page, &[id], follow).map_err(|e| e.into_engine(ID))?;
    let mut notes = super::connector::dress_dynamic(doc, page, id, ID)?;
    crate::draw::layers::join_active(doc, page, id).map_err(|e| e.into_engine(ID))?;
    if let Some(kind) = flow.kind {
        dress_flow(doc, page, id, kind).map_err(|e| e.into_engine(ID))?;
    }
    notes.extend(flow.notes);
    Ok(Said { notes, flow: flow.kind })
}

/// Puts the new shape `made`, which has its connector already, into the containers it stands in: the pool and the sub-process of an element are what BPMN asks of a flow.
/// As for a paste, a classifier takes it by its box alone, for it stands beside the shape the arrow is of, not under it as an item. → the words for a container that a layer locks, and
/// whether a container grew, which may have moved the shape.
fn stand_in_containers(doc: &mut diacraft_doc::Document, page: u32, made: u32) -> std::result::Result<(Vec<String>, bool), Problem> {
    let (fitted, passed) = draw::container::arrive_made_with_zone(doc, page, &[made], &HashSet::new(), Zone::BoxOnly, &HashMap::new())?;
    Ok((passed, !fitted.resized.is_empty() || !fitted.moved.is_empty()))
}

/// Makes the new shape and its connector inside the edit of the command, whose `ID` floor is `above`. A flow that BPMN forbids is an error, which leaves nothing of the edit.
fn add_beside(
    doc: &mut diacraft_doc::Document,
    page: u32,
    above: u32,
    params: &Params,
    making: &Making,
    follow: bool,
    dropped: &mut Option<(draw::DropInfo, stencil::Brought)>,
) -> Result<(draw::AutoConnected, Said)> {
    const ID: &str = "connector.autoconnect";
    let made = draw::autoconnect(doc, page, params.from, params.dir, above, |doc, centre| {
        make_shape(doc, page, params.from, above, making, centre, dropped)
    })
    .map_err(|e| e.into_engine(ID))?;
    // A UML classifier picked from the quick shapes makes its items where it now stands, as a drop of it does (a drop by a person or a program).
    let items = match making {
        Making::Builtin(spec) => {
            let top = above.max(made.shape).max(made.connector.id);
            stencil::hooks::uml_items(doc, page, made.shape, spec.id, top).map_err(|e| e.into_engine(ID))?
        }
        Making::Copy | Making::File(..) => Vec::new(),
    };
    let (mut notes, grew) = stand_in_containers(doc, page, made.shape).map_err(|e| e.into_engine(ID))?;
    let flow = flow_gate::flow_to_new_shape(doc, page, params.from, made.shape, params.check).map_err(|e| e.into_engine(ID))?;
    // A page that has a theme gives it to the new shape, its items and its connector (`theme/apply.rs`). With Apply Theme to New Shapes off they keep their own look, and a
    // copy keeps the look of the shape it copies.
    if follow || !matches!(making, Making::Copy) {
        crate::theme::new_shapes(doc, page, &[made.shape], follow).map_err(|e| e.into_engine(ID))?;
    }
    crate::draw::layers::join_active(doc, page, made.shape).map_err(|e| e.into_engine(ID))?;
    let of_connector = finish_connector(doc, page, made.connector.id, flow, follow)?;
    for id in items {
        crate::theme::new_shapes(doc, page, &[id], follow).map_err(|e| e.into_engine(ID))?;
        crate::draw::layers::join_active(doc, page, id).map_err(|e| e.into_engine(ID))?;
    }
    notes.extend(of_connector.notes);
    let said = Said { notes, ..of_connector };
    // A page with Auto Size on grows to take the new shape in, in this same undo step (`draw/page/page_fit.rs`, as `shape.drop` and `shape.duplicate`
    // do). Growing on the left or the bottom moves everything on the page, the new shape and its connector with it, and a pool that grows may move what it holds, so the centre is
    // read again.
    if draw::fit_page(doc, page, &[made.shape, made.connector.id]).map_err(|e| e.into_engine(ID))? || grew || said.flow.is_some() {
        let centre = draw::shape_corners(doc, page, made.shape).map_or(made.centre, |c| {
            let (xs, ys) = (c.iter().map(|p| p.0), c.iter().map(|p| p.1));
            (
                (xs.clone().fold(f64::INFINITY, f64::min) + xs.fold(f64::NEG_INFINITY, f64::max)) / 2.0,
                (ys.clone().fold(f64::INFINITY, f64::min) + ys.fold(f64::NEG_INFINITY, f64::max)) / 2.0,
            )
        });
        return Ok((draw::AutoConnected { centre, ..made }, said));
    }
    Ok((made, said))
}

/// The answer of `connector.autoconnect` for a drop or a join just made.
fn answer_of(s: &mut Session, cmd: &str, params: &Params, answer: Answer, dropped: Option<&(draw::DropInfo, stencil::Brought)>) -> Result<Value> {
    let Answer { page, k, created, made, said } = answer;
    // Every `ID` the command gave, the members of a group master's instance included, is above the next shape's.
    let highest = s.page_stats(page).map_or(made.connector.id, |(highest, _)| highest);
    s.note_id(page, highest.max(made.connector.id).max(made.shape));
    let (width, height, name) = {
        let doc = s.document_or(cmd)?;
        let corners = draw::shape_corners(doc, page, made.shape);
        let size = corners.map(|c| {
            let xs = c.iter().map(|p| p.0);
            let ys = c.iter().map(|p| p.1);
            (
                xs.clone().fold(f64::NEG_INFINITY, f64::max) - xs.fold(f64::INFINITY, f64::min),
                ys.clone().fold(f64::NEG_INFINITY, f64::max) - ys.fold(f64::INFINITY, f64::min),
            )
        });
        let name = dropped.map(|(info, _)| info.name.clone());
        (size.map_or(0.0, |s| s.0 / k), size.map_or(0.0, |s| s.1 / k), name)
    };
    let glue = super::connector::glue_json;
    let mut out = json!({
        "page": page,
        "from": params.from,
        "direction": params.dir.word(),
        "created": created,
        "id": made.shape,
        "connector": made.connector.id,
        "begin": glue(made.connector.begin),
        "end": glue(made.connector.end),
        "flow": said.flow.map(FlowKind::word),
        "name": name,
        "width": width,
        "height": height,
        "x": made.centre.0 / k,
        "y": made.centre.1 / k,
    });
    // A master dropped beyond the range of eight of the page's drawing scale says the factor it wrote, and one whose ratio could not be used says why (`draw/page/drop_scale.rs`).
    if let Some(factor) = dropped.and_then(|(info, _)| info.drop_scale) {
        out["drop_on_page_scale"] = json!(factor);
    }
    // What the drop says (the ratio, or a layer of the master passed over), then what the connector says.
    let brought = dropped.map(|(_, brought)| brought);
    let of_copy = brought.map_or_else(Vec::new, |b| b.notes.clone());
    let notes: Vec<String> = of_copy.into_iter().chain(dropped.and_then(|(info, _)| info.note.clone())).chain(said.notes).collect();
    if !notes.is_empty() {
        out["notes"] = json!(notes);
    }
    stencil::add_brought_with(&mut out, brought.map(|b| b.with.as_slice()).unwrap_or_default());
    Ok(out)
}

/// AutoConnect → `{page, from, direction, created, id, connector, begin, end, flow, name, width, height, x, y}`: whether a shape was made (`false` for a join), the
/// `ID` of the new shape (or of the shape that was joined), the connector's `ID`, where it is glued (`{id, point}` at each end) and its kind of flow on a BPMN page, the shape's name (of the
/// master, `null` for a copy or a join) and size, and where its centre is (inches).
fn autoconnect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.autoconnect";
    let params = params_of(p, ID)?;
    let making = making_of(s, p)?;
    refuse_part(&making)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let on_page: Vec<u32> = std::iter::once(params.from).chain(params.to).collect();
    let page = page_for(doc, named, &on_page, ID)?;
    let params = on_classes(doc, page, params);
    let k = units_per_inch(doc, page);
    let above = s.id_floor(page);
    let join = join_target(doc, page, params.from, params.dir, params.to, params.existing, params.to_point);
    let joins_a_line = glue_refusal(doc, page, params.from, &making, join, ID)?;
    // A click or a program that names a master drops it, and its step is named as a drop is. A copy or a join keeps AutoConnect's own name, but a join of a drawn line is named a drop.
    let label = match making {
        Making::Copy if joins_a_line => undo_label::DROP_ON_PAGE,
        Making::Copy => undo_label::AUTOCONNECT,
        Making::Builtin(_) | Making::File(..) => undo_label::DROP_ON_PAGE,
    };
    let flow = match join {
        Some((to, _)) => flow_gate::new_flow(doc, page, [Some(params.from), Some(to)], params.check).map_err(|e| e.into_engine(ID))?,
        None => NewFlow::default(),
    };
    let mut dropped: Option<(draw::DropInfo, stencil::Brought)> = None;
    let follow = s.apply_theme_to_new_shapes();
    let (made, said) = s.edit(label, |doc| {
        let Some(target) = join else { return add_beside(doc, page, above, &params, &making, follow, &mut dropped) };
        let toward = params.at.map(|(x, y)| (x * k, y * k));
        let made = draw::autoconnect_join(doc, page, params.from, params.dir, target, toward, above).map_err(|e| e.into_engine(ID))?;
        // The connector alone is new: the shape that was there keeps its own look and its layers. A drawn line takes no glue, and is what the connector was drawn to all the same.
        let said = finish_connector(doc, page, made.connector.id, flow, follow)?;
        Ok((made, said))
    })?;
    answer_of(s, ID, &params, Answer { page, k, created: join.is_none(), made, said }, dropped.as_ref())
}
