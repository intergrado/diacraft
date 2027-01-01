//! Connectors: adding one glued to shapes, and moving one end.
//!
//! Lengths are paper inches, as for `shape.*`.

mod master;

use serde_json::{Value, json};

use super::params::{end_of, known_keys, optional_bool, optional_whole, page_for, required_ids, required_number_of, units_per_inch};
use super::snap_params::{self, Ask};
use super::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::Session;
use crate::draw::guard_hold::Guarded;
use crate::draw::{self, ConnectorInfo, End, EndBoxes, EndGlue, LetGo, Problem, Reversal, Which};
use crate::error::{Result, bad};
use crate::formatting::{Align, TextFormat, VAlign, format_text};
use crate::snap::hold::{EndGuides, held_ends, hold_end, place_on};
use crate::snap::{Extras, Glue, Query, SnapPage, SnapSettings, Snapped, Strength, Subject, Use, snap_ext};
use crate::solutions::process::flow_gate::{self, NewFlow, Turned};
use crate::solutions::process::may_join::{FlowKind, Refusal};
use crate::solutions::process::new_flow::dress_flow;
use crate::undo_label;

/// The contexts `connector.add` knows (the Dynamic connector): the Connector tool's, and a
/// program's for the flowchart's own drop.
const TOOL: &str = "tool";
const FLOWCHART: &str = "flowchart";

/// The span of a flowchart connector given a start and no end, across and up, in the inches the ends are given in (M5).
const FLOWCHART_SPAN: (f64, f64) = (1.0, -1.0);

/// The text of the Dynamic connector, in points (M6).
const DYNAMIC_TEXT_PT: f64 = 8.0;

/// The two ends of `connector.add` as they are read before its edit: the page, the ends, and when a snap is asked what each was pulled to.
pub(super) struct AddEnds {
    page: u32,
    from: End,
    to: End,
    snaps: Option<[Option<Snapped>; 2]>,
    /// The guides that hold each end.
    guides: [Option<EndGuides>; 2],
    /// The screen's points to a paper inch.
    zoom: f64,
}

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "connector.add",
            "Add Connector",
            ["Home", "Tools"],
            None,
            "from: object, the begin: {id, point} for a shape, {id, x, y} for a place on the edge of a shape, on a connector or on a line, or {x, y} for a free place in inches. In {id, point}, point is the \
             connection point's number from 0, optional. A shape with no point: the whole shape, whose sides the end takes as the shapes move. \
             A Raised Bed is refused, with or without a point. A connector or a line with no point is glued at the \
             nearest of its connection points, or at the point of its path nearest the other end where it has none. {id, x, y} is glued at the point of its edge, \
             or of the path of a connector or a line, nearest that place in inches, to the connection point it has there or to one added for the end. A point added to an edge goes with the last end \
             on it. A place at a corner is the whole of the shape, with no point, while glue_vertices is off in the drawing. It is refused on a shape that draws no edge, on the connector itself and where it would make a loop; \
             to: object, the end, the same way; page: whole number, optional. The id of the page (default: the first page with the shapes named, else the first page that is not a \
             background); stencil: text, optional, with master. The stencil of the connector master to draw, as shape.drop takes it; master: text or whole number, optional, with stencil. The id or \
             the name of a connector master, as shape.drop takes it. The connector is an instance of it, made as its drop makes it, with its line, ends, texts, layers and data, and its two ends are \
             then put as from and to say, in one undo step. Give stencil and master together or neither. A master that is no connector is refused, context adds nothing to it, and what a \
             stencil checks of a connector's ends is checked as for a dropped one; snap: true or {zoom, scaling, view}, optional. Snap an end given as {x, y} by the document's Snap & Glue settings: onto a connection point it is glued to, onto the edge \
             of a shape too while glue_geometry is on, or the middle handle of a side while glue_handles is, and onto a guide that then holds it (snap.settings). At a corner it is glued to a point there while glue_vertices is on, and else it takes the whole of the shape while any of the glue_ options is on; context: text, optional, tool or flowchart. It is the Dynamic connector of the flowchart notation, with 8 pt centred text on the layer Connector (made if the \
             page lacks it). The value tool is what the Connector tool sends: on a BPMN page it draws a BPMN flow. The value flowchart also takes from given as {x, y} with no to, the end \
             1 inch to the right of it and 1 inch below; bpmn_check: boolean, optional. Whether the flow that context tool draws is refused where BPMN allows none between the two shapes (default: \
             true). With false it is made as a sequence flow, and notes holds the words of what it breaks",
            has_document,
            add
        ),
        cmd!(
            "connector.reconnect",
            "Reconnect Connector",
            ["Home", "Tools"],
            None,
            "id: whole number, the connector; end: text, begin or end; target: object, where that end goes: {id, point}, {id, x, y} or {x, y}, as \
             connector.add's from, or {guides, x, y}, the place nearest {x, y} on the guide named or where the two named cross, which hold the end there without \
             a snap. A shape with no point: the whole shape. A connector or a line with no connection point named by {id} alone is glued at the point of its path nearest where this \
             end is. An end whose LockBegin or LockEnd is set, and either end of a line whose LockWidth is set, is not moved: refused in words (glue still \
             moves it with its shape); page: whole number, optional. The id of the page (default: the first page with the connector); snap: true or {zoom, \
             scaling, view, hovered}, optional. Snap a target given as {x, y}, as connector.add's does. The end of a line that is no connector takes no whole shape at a corner, whatever \
             glue_vertices says. An end is held by the guide it comes to, and the answer has {guides} for it. A guide point holds the end of a line, and that of a \
             connector lands on it and stays free. Its hovered is at most 3 places of shapes the \
             pointer came near, [{shape, x, y}] with the last one first, along whose extension lines the target is pulled while the options for them are on; bpmn_check: boolean, optional. Whether the \
             end of a BPMN flow is refused at a shape that BPMN does not let the flow join (default: true). With false it goes there, and notes holds the words of what it breaks",
            has_document,
            reconnect
        ),
        cmd!(
            "connector.reverse_ends",
            "Reverse Ends",
            ["Home", "Tools"],
            Some("Cmd+Alt+R"),
            "id: whole number, optional, the connector or line to reverse (give id or ids, not both); ids: array of whole numbers, optional, \
             the connectors and lines to reverse in one undo step. A shape that is no connector or line is left alone and \
             listed in the result's skipped. One whose begin or end is protected (LockBegin or LockEnd) is left alone and listed in the \
             result's locked; page: whole number, optional. The id of the page (default: the first page holding all the shapes named); bpmn_check: boolean, optional. Whether a BPMN flow that BPMN \
             does not allow the other way round is left alone and listed in the result's forbidden (default: true). With false it is turned, and notes holds the words of what it breaks",
            has_document,
            reverse_ends
        ),
    ]
}

/// The glue as JSON: `{id, point}` for a connection point, `{id, point: null}` for the whole of a shape, or `null` for a free end.
pub(super) fn glue_json(glue: Option<EndGlue>) -> Value {
    match glue {
        Some(EndGlue::Point { shape, index }) => json!({ "id": shape, "point": index }),
        Some(EndGlue::Whole { shape }) => json!({ "id": shape, "point": null }),
        None => Value::Null,
    }
}

/// An end given as a place of `page`, snapped as the end of a connector (the glue targets and the snap targets of the document's settings): onto a connection point it becomes the glue to that
/// shape's point, and onto a vertex, a handle or the outline of a shape the glue that the boxes under Glue to make of it there ([`EndBoxes`]). `moving` is the connector or the line whose end it
/// is, none for a new connector. Any other end is returned as it was. → the end, and the snap when there was one.
fn snapped_end(
    doc: &diacraft_doc::Document,
    (page, snap_page): (u32, Option<&SnapPage>),
    end: End,
    k: f64,
    ask: Option<Ask>,
    moving: &[u32],
) -> (End, Option<crate::snap::Snapped>) {
    let (Some(ask), Some(snap_page), End::Point { x, y }) = (ask, snap_page, end) else { return (end, None) };
    let pointer = (x / k, y / k);
    let settings = SnapSettings::of(doc);
    let boxes = EndBoxes::of(&settings, is_connector(doc, page, moving));
    let pulled = |settings: &SnapSettings| {
        let query = Query { subject: Subject::Point(pointer), using: Use::Connect, moving, zoom: ask.zoom, own_points: &[] };
        // The end of a line goes onto the path of other lines by the boxes under Snap to as well; that of a connector onto their ends and corners alone.
        snap_ext(doc, snap_page, settings, &query, Extras { line_end: !boxes.connector, ..ask.extras() })
    };
    let on_shape = |snapped: &Snapped| match snapped.glue? {
        Glue::ConnectionPoint { shape, point } => Some(End::Shape { id: shape, point: Some(point) }),
        Glue::Vertex { shape } | Glue::Handle { shape } | Glue::Outline { shape } => {
            let let_go = LetGo { pulled: snapped.apply(pointer), pointer, pixel: 1.0 / ask.zoom, strength: settings.strength.geometry };
            boxes.glue(doc, page, shape, &let_go, moving.first().copied())
        }
    };
    let snapped = pulled(&settings);
    // With Shape vertices clear a corner takes a connector's end whichever box is ticked, and only some of them pull it there. No guide pulls or holds the end for these settings.
    let at_corner = || {
        if !boxes.takes_corners() || matches!(snapped.glue, Some(Glue::ConnectionPoint { .. })) {
            return None;
        }
        let strength = Strength { points: EndBoxes::CORNER_PIXELS, ..Strength::default() };
        let snapped = pulled(&SnapSettings { glue: settings.glue, glue_vertices: true, strength, ..SnapSettings::none() });
        on_shape(&snapped).map(|end| (Some(end), snapped))
    };
    let (end, snapped) = at_corner().unwrap_or_else(|| (on_shape(&snapped), snapped));
    let free = snapped.apply(pointer);
    let end = match end.unwrap_or(End::Point { x: free.0, y: free.1 }) {
        End::Along { id, x, y } => End::Along { id, x: x * k, y: y * k },
        End::Point { x, y } => End::Point { x: x * k, y: y * k },
        shape => shape,
    };
    (end, Some(snapped))
}

/// Whether the end asked for is a connector's: of a new one, with nothing in `moving`, or of the shape there when it is no other line.
fn is_connector(doc: &diacraft_doc::Document, page: u32, moving: &[u32]) -> bool {
    !draw::line_kinds(doc, page, moving).1
}

fn snap_json(snapped: &Option<crate::snap::Snapped>) -> Value {
    snapped.as_ref().map_or(Value::Null, snap_params::snapped_json)
}

fn info_json(page: u32, info: &ConnectorInfo) -> Value {
    json!({ "page": page, "id": info.id, "begin": glue_json(info.begin), "end": glue_json(info.end) })
}

/// The two ends of `connector.add`, at `k` drawing units to an inch. In a flowchart, a start given as a place with no end takes the end [`FLOWCHART_SPAN`] from it.
fn ends_of(p: &Value, flowchart: bool, k: f64) -> Result<(End, End)> {
    const ID: &str = "connector.add";
    let from = end_of(p, "from", ID, k)?;
    let to = match from {
        End::Point { x, y } if flowchart && p.get("to").is_none_or(Value::is_null) => {
            End::Point { x: x + FLOWCHART_SPAN.0 * k, y: y + FLOWCHART_SPAN.1 * k }
        }
        _ => end_of(p, "to", ID, k)?,
    };
    Ok((from, to))
}

/// Gives the new connector `id` what the Dynamic connector holds: its text size and alignment, and the layer Connector ([`crate::draw::layers::join_named`]). The Connector tool's connector
/// takes it, and so does the one AutoConnect makes. `cmd` is the command that made it. → words for a layer passed over.
pub(super) fn dress_dynamic(doc: &mut diacraft_doc::Document, page: u32, id: u32, cmd: &str) -> Result<Vec<String>> {
    let text = TextFormat { size: Some(DYNAMIC_TEXT_PT), align: Some(Align::Center), valign: Some(VAlign::Middle), ..TextFormat::default() };
    format_text(doc, page, &[id], None, &text).map_err(|e| e.into_engine(cmd))?;
    crate::draw::layers::join_named(doc, page, id, &["Connector"]).map_err(|e| e.into_engine(cmd))
}

/// Whether the command refuses a flow that BPMN forbids: `bpmn_check`, true by default.
pub(super) fn bpmn_check(p: &Value, cmd: &str) -> Result<bool> {
    Ok(optional_bool(p, "bpmn_check", cmd)?.unwrap_or(true))
}

/// The shape an end of a connector is to be glued to; `None` for a place on the paper.
fn glued_to(end: &End) -> Option<u32> {
    match end {
        End::Shape { id, .. } | End::Along { id, .. } => Some(*id),
        End::Point { .. } => None,
    }
}

/// Reads the ends of `connector.add` against the page they are on, the one `named` or the one their shapes are on.
fn add_ends(s: &Session, p: &Value, named: Option<u32>, flowchart: bool) -> Result<AddEnds> {
    const ID: &str = "connector.add";
    let doc = s.document_or(ID)?;
    // The ends are read once the page is known, since its scale turns inches into drawing units.
    let (first, second) = ends_of(p, flowchart, 1.0)?;
    let named_ids: Vec<u32> = [first, second].iter().filter_map(glued_to).collect();
    let page = page_for(doc, named, &named_ids, ID)?;
    let k = units_per_inch(doc, page);
    let (from, to) = ends_of(p, flowchart, k)?;
    let ask = snap_params::parse(p, ID, snap_params::Words::PLACE)?;
    // The page the session kept (the window's reader made its index of the shapes and its targets there), else read here; the index is built once for both ends.
    let snap_page = ask.and_then(|_| snap_params::read_for(s, page));
    let ((from, snapped_from), (to, snapped_to)) =
        (snapped_end(doc, (page, snap_page.as_deref()), from, k, ask, &[]), snapped_end(doc, (page, snap_page.as_deref()), to, k, ask, &[]));
    let [from, to] = [from, to].map(|end| draw::connector_end(doc, page, draw::glue_end(doc, page, end), None));
    draw::one_point::new_connector(&from, &to).map_err(|e| e.into_engine(ID))?;
    let guides =
        [(&from, &snapped_from), (&to, &snapped_to)].map(|(end, snapped)| guides_of(doc, (end, snapped.as_ref()), snap_page.as_deref(), ask, true));
    let snaps = ask.is_some().then_some([snapped_from, snapped_to]);
    Ok(AddEnds { page, from, to, snaps, guides, zoom: snap_params::screen_zoom(&Value::Null, ask, ID)? })
}

/// The guides that hold the end `end`, which came to rest as `snapped` says: one that came to a guide is held by it, and one that a shape takes, at a corner too, by none. No guide
/// point holds the end of a connector (`wire`).
fn guides_of(
    doc: &diacraft_doc::Document,
    (end, snapped): (&End, Option<&Snapped>),
    on: Option<&SnapPage>,
    ask: Option<Ask>,
    wire: bool,
) -> Option<EndGuides> {
    let snapped = snapped.filter(|_| matches!(end, End::Point { .. }));
    let settings = SnapSettings::of(doc).in_a_window(ask.and_then(|ask| ask.guides_shown));
    let held = snapped.zip(on).and_then(|(end, on)| EndGuides::pulled(&end.hits, &settings, on));
    held.filter(|by| !wire || by.holds_a_connector())
}

/// Holds the ends of the new connector `id` by the guides they came to.
fn hold_new_ends(doc: &mut diacraft_doc::Document, page: u32, id: u32, guides: [Option<EndGuides>; 2]) -> std::result::Result<(), Problem> {
    for (which, by) in [Which::Begin, Which::End].into_iter().zip(guides) {
        if let Some(by) = by {
            hold_end(doc, page, id, which, by)?;
        }
    }
    Ok(())
}

/// The answer of `connector.add`: the glue of each end, the kind of flow, and when there are any the snaps and the notes.
fn added(page: u32, info: &ConnectorInfo, flow: Option<FlowKind>, ends: &AddEnds, notes: Vec<String>) -> Value {
    let mut out = info_json(page, info);
    out["flow"] = json!(flow.map(FlowKind::word));
    if let (Some(map), Some([from, to])) = (out.as_object_mut(), &ends.snaps) {
        map.insert("snap".into(), json!({ "from": snap_json(from), "to": snap_json(to) }));
    }
    if let (Some(map), false) = (out.as_object_mut(), notes.is_empty()) {
        map.insert("notes".into(), json!(notes));
    }
    out
}

/// Adds a connector → `{page, id, begin, end, flow}`, where each of `begin` and `end` is `{id, point}` of what it is glued to (`point` is `null` for the whole of a shape), or `null`, and `flow` is
/// the kind of flow it is on a BPMN page, or `null` for a plain connector. With a `master` it is an instance of that connector master ([`master`]).
fn add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.add";
    let named = optional_whole(p, "page", ID)?;
    s.document_or(ID)?;
    // Whether the connector takes the Dynamic connector's text and layer, and whether a start with no end takes its drop's diagonal.
    let (dynamic, flowchart) = match optional_text(p, "context", ID)? {
        None => (false, false),
        Some(TOOL) => (true, false),
        Some(FLOWCHART) => (true, true),
        Some(other) => return Err(bad(ID, format!("`context` must be `{TOOL}` or `{FLOWCHART}`, not `{}`", crate::error::shown(other)))),
    };
    let master = master::ConnectorMaster::asked(s, p, ID)?;
    let ends = add_ends(s, p, named, flowchart)?;
    match master {
        Some(master) => master::add(s, p, &master, &ends),
        None => add_plain(s, p, &ends, dynamic, flowchart),
    }
}

/// `connector.add` with no master: DiaCraft's own connector.
fn add_plain(s: &mut Session, p: &Value, ends: &AddEnds, dynamic: bool, flowchart: bool) -> Result<Value> {
    const ID: &str = "connector.add";
    let AddEnds { page, from, to, guides, .. } = *ends;
    // A program that asks for no context, or for the flowchart's connector, gets the plain one on every page.
    let check = bpmn_check(p, ID)?;
    let flow = if dynamic && !flowchart {
        flow_gate::new_flow(s.document_or(ID)?, page, [glued_to(&from), glued_to(&to)], check).map_err(|e| e.into_engine(ID))?
    } else {
        NewFlow::default()
    };
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let (info, notes) = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let info = draw::add_connector_above(doc, page, &from, &to, above).map_err(|e| e.into_engine(ID))?;
        // A page that has a theme gives it to the connector (`theme/apply.rs`) unless Apply Theme to New Shapes is off, in the same undo step.
        crate::theme::new_shapes(doc, page, &[info.id], follow).map_err(|e| e.into_engine(ID))?;
        // Before the active layers: a connector that takes the layer Connector has a layer of its own and joins none of them.
        let mut notes = if dynamic { dress_dynamic(doc, page, info.id, ID)? } else { Vec::new() };
        crate::draw::layers::join_active(doc, page, info.id).map_err(|e| e.into_engine(ID))?;
        if let Some(kind) = flow.kind {
            dress_flow(doc, page, info.id, kind).map_err(|e| e.into_engine(ID))?;
        }
        hold_new_ends(doc, page, info.id, guides).map_err(|e| e.into_engine(ID))?;
        notes.extend(flow.notes);
        // A page with Auto Size on takes the route in, in this same undo step.
        draw::fit_page(doc, page, &[info.id]).map_err(|e| e.into_engine(ID))?;
        Ok((info, notes))
    })?;
    s.note_id(page, info.id);
    // A curved connector on a drawing saved as an `.odg` is written as cubics.
    let mut out = added(page, &info, flow.kind, ends, notes);
    tell_guides(&mut out, s.document_or(ID)?, page, info.id);
    Ok(out)
}

/// Puts `{guides}` in the answer's `begin` and `end` for an end of the line or connector `id` that guides hold: the `ID` of the guide, or those of the upright and the level one that cross there.
fn tell_guides(out: &mut Value, doc: &diacraft_doc::Document, page: u32, id: u32) {
    let Some(map) = out.as_object_mut() else { return };
    for (key, held) in ["begin", "end"].into_iter().zip(held_ends(doc, page, id)) {
        if let Some(guides) = held {
            map.insert(key.to_owned(), json!({ "guides": guides.ids() }));
        }
    }
}

/// The place on the guides that `target` names, as an end, and the guides that hold it there; `None` for a target that names none.
fn end_on_guides(doc: &diacraft_doc::Document, page: u32, p: &Value, cmd: &str, k: f64) -> Result<Option<(End, EndGuides)>> {
    let Some(target) = p.get("target").filter(|target| target.get("guides").is_some()) else { return Ok(None) };
    let Some(map) = target.as_object() else { return Ok(None) };
    known_keys(map, &["guides", "x", "y"], "`target`", "it takes guides with x and y", cmd)?;
    let near = (required_number_of(map.get("x"), "x", cmd)?, required_number_of(map.get("y"), "y", cmd)?);
    let (guides, at) = place_on(doc, page, &required_ids(target, "guides", cmd)?, near).map_err(|e| e.into_engine(cmd))?;
    Ok(Some((End::Point { x: at.0 * k, y: at.1 * k }, guides)))
}

/// Moves one end of a connector → `{page, id, begin, end}`, as `connector.add`; an end that guides hold is `{guides}`.
fn reconnect(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.reconnect";
    let id = required_u32(p, "id", ID)?;
    let which = match required_text(p, "end", ID)? {
        "begin" => Which::Begin,
        "end" => Which::End,
        _ => return Err(bad(ID, "`end` must be `begin` or `end`")),
    };
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = page_for(doc, named, &[id], ID)?;
    let k = units_per_inch(doc, page);
    let ask = snap_params::parse(p, ID, snap_params::Words::END)?;
    let (target, snapped, guides) = if let Some((place, guides)) = end_on_guides(doc, page, p, ID, k)? {
        (place, None, Some(guides).filter(|by| !is_connector(doc, page, &[id]) || by.holds_a_connector()))
    } else {
        let snap_page = ask.and_then(|_| snap_params::read_for(s, page));
        let (target, snapped) = snapped_end(doc, (page, snap_page.as_deref()), end_of(p, "target", ID, k)?, k, ask, &[id]);
        let guides = guides_of(doc, (&target, snapped.as_ref()), snap_page.as_deref(), ask, is_connector(doc, page, &[id]));
        (target, snapped, guides)
    };
    let target = draw::glue_end(doc, page, target);
    let target = if is_connector(doc, page, &[id]) { draw::connector_end(doc, page, target, Some(id)) } else { target };
    // An end a person drags (by its handle, or onto a shape to glue it) stays where it is when its `LockBegin` or `LockEnd` is set, and so do both ends of a line whose `LockWidth`
    // is: refused in words, nothing changed. Glue that moves an end as the shape it is glued to moves is not this command, and reads no lock.
    if let Some(refusal) = draw::protect::end_refusal(doc, page, id, which == Which::Begin).map_err(|e| e.into_engine(ID))? {
        return Err(refusal.into_engine(ID));
    }
    // An end with a cell a guard holds takes no glue: its other cell goes to the place.
    if draw::end_is_kept(doc, page, id, which) {
        let at = draw::glue_place(doc, page, &target).map_err(|e| e.into_engine(ID))?;
        let mut out = reconnect_held(s, page, id, which, at)?;
        if let (Some(map), true) = (out.as_object_mut(), ask.is_some()) {
            map.insert("snap".into(), snap_json(&snapped));
        }
        return Ok(out);
    }
    draw::one_point::moved_end(doc, page, id, which, &target).map_err(|e| e.into_engine(ID))?;
    let mut notes = flow_gate::moved_end(doc, page, id, which, glued_to(&target), bpmn_check(p, ID)?).map_err(|e| e.into_engine(ID))?;
    let (info, of_pipe) = s.edit(undo_label::SIZE_OBJECT, |doc| {
        let before = doc.clone();
        // The cells of a line in a group are in the group's frame, and the place let go is the page's.
        let to = draw::end_in_frame(doc, page, id, target);
        let info = draw::reconnect_connector(doc, page, id, which, &to).map_err(|e| e.into_engine(ID))?;
        // A drain pipe takes the size of the end it is glued to.
        let of_pipe = crate::stencil::hooks::pipe_glued(doc, page, id, which).map_err(|e| e.into_engine(ID))?;
        if let Some(guides) = guides {
            hold_end(doc, page, id, which, guides).map_err(|e| e.into_engine(ID))?;
        }
        draw::fit_page(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        // An end of a member that is dragged goes on following its group.
        draw::tie_again(doc, &before, page).map_err(|e| e.into_engine(ID))?;
        Ok((info, of_pipe))
    })?;
    notes.extend(of_pipe);
    let mut out = info_json(page, &info);
    tell_guides(&mut out, s.document_or(ID)?, page, id);
    super::shape::add_notes(&mut out, notes);
    if let (Some(map), true) = (out.as_object_mut(), ask.is_some()) {
        map.insert("snap".into(), snap_json(&snapped));
    }
    Ok(out)
}

/// The reconnect of an end that a `GUARD` partly keeps, to the place `at` (drawing units on the page) → as [`reconnect`], with the cells kept.
fn reconnect_held(s: &mut Session, page: u32, id: u32, which: Which, at: (f64, f64)) -> Result<Value> {
    const ID: &str = "connector.reconnect";
    s.edit_if(undo_label::SIZE_OBJECT, |doc| {
        let before = doc.clone();
        let mut guarded = Guarded::default();
        let moved = draw::move_kept_end(doc, page, id, which, at, &mut guarded).map_err(|e| e.into_engine(ID))?;
        if moved {
            draw::fit_page(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
            draw::tie_again(doc, &before, page).map_err(|e| e.into_engine(ID))?;
        }
        let mut out = info_json(page, &draw::connector_info(doc, page, id));
        crate::cmd::protect::note_guarded(&guarded, &mut out);
        Ok((out, moved))
    })
}

/// The shapes `id` or `ids` name (one of the two).
fn named_shapes(p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let given = |key: &str| p.get(key).is_some_and(|v| !v.is_null());
    match (given("id"), given("ids")) {
        (true, true) => Err(bad(cmd, "give `id` or `ids`, not both")),
        (false, false) => Err(bad(cmd, "give `id` (one connector or line) or `ids` (several)")),
        (true, false) => Ok(vec![required_u32(p, "id", cmd)?]),
        (false, true) => required_ids(p, "ids", cmd),
    }
}

/// What Reverse Ends says of the flows that BPMN lets run one way only, after what it did: which shapes stayed, and why the first of them did.
fn forbidden_words(forbidden: &[(u32, Refusal)]) -> Option<String> {
    let (first, refusal) = forbidden.first()?;
    let why = refusal.reason.words();
    Some(match forbidden.len().saturating_sub(1) {
        0 => format!(" The BPMN flow {first} was not reversed. {why}"),
        more => format!(" The BPMN flow {first} and {more} more were not reversed. {why}"),
    })
}

/// Reverse Ends (`draw/connect/reverse.rs`) → `{page, reversed, ids, says, locked?, skipped?, forbidden?, geometry_kept?, notes?}`, and for one connector reversed also
/// `{id, begin, end}` as `connector.reconnect` answers: the glue each end has now. A call that reverses nothing is refused in words.
fn reverse_ends(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "connector.reverse_ends";
    let ids = named_shapes(p, ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = page_for(doc, named, &ids, ID)?;
    let Turned { forbidden, notes } = flow_gate::turned(doc, page, &ids, bpmn_check(p, ID)?).map_err(|e| e.into_engine(ID))?;
    let asked: Vec<u32> = ids.iter().copied().filter(|id| forbidden.iter().all(|(flow, _)| flow != id)).collect();
    s.edit_if(undo_label::SWAP_ENDS, |doc| {
        let done = if asked.is_empty() { Reversal::default() } else { draw::reverse_ends(doc, page, &asked).map_err(|e| e.into_engine(ID))? };
        if done.reversed.is_empty() {
            return Err(match forbidden.first() {
                Some((_, refusal)) => Problem::forbidden(*refusal).into_engine(ID),
                None => bad(ID, done.refusal(ids.len())),
            });
        }
        let says = done.says() + &forbidden_words(&forbidden).unwrap_or_default();
        let mut out = json!({ "page": page, "reversed": done.reversed.len(), "ids": done.reversed, "says": says });
        if let (Some(map), [only]) = (out.as_object_mut(), done.reversed.as_slice()) {
            let info = draw::connector_info(doc, page, *only);
            map.insert("id".into(), json!(only));
            map.insert("begin".into(), glue_json(info.begin));
            map.insert("end".into(), glue_json(info.end));
        }
        if let Some(map) = out.as_object_mut() {
            if !done.locked.is_empty() {
                map.insert("locked".into(), json!(done.locked));
            }
            if !done.skipped.is_empty() {
                map.insert("skipped".into(), json!(done.skipped.iter().map(|k| json!({ "id": k.id, "why": k.why })).collect::<Vec<_>>()));
            }
            if !forbidden.is_empty() {
                let flows = forbidden.iter().map(|(id, refusal)| json!({ "id": id, "reason": refusal.reason.word() }));
                map.insert("forbidden".into(), flows.collect());
            }
            if !done.geometry_kept.is_empty() {
                map.insert("geometry_kept".into(), json!(done.geometry_kept));
            }
        }
        super::shape::add_notes(&mut out, notes);
        Ok((out, true))
    })
}
