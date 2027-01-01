//! Size & Position: the commands the window's fields send beyond `shape.move`, `shape.rotate` and `connector.reconnect`: the pin
//! position of shapes, one size for several shapes, a line's ends and length, and a query for what the fields show. The rules are in
//! `draw/place/pin.rs`, `draw/place/placement.rs`, `draw/place/line_ends.rs` and `docs/commands/shapes.md`,
//! and
//! `shape.place` (`draw/place.rs`): the X and Y fields, an absolute place for the pins of many shapes at once.
//!
//! Lengths are paper inches on the page, as the other editing commands have them, and angles are degrees counterclockwise; the cells hold the page's
//! drawing units and radians, and the command turns them at its edge. `units_per_inch` in the query's answer is the factor between the two.

use diacraft_units::Unit;
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::params::{
    known_keys, optional_bool, optional_number, page_scale, required_ids, required_number, required_number_of, target_page, unit_given,
    units_per_inch,
};
use crate::cmd::shape::{add_snap, bands, hold};
use crate::cmd::snap_params::{self, Ask};
use crate::cmd::{CommandSpec, has_document, required_text, required_u32};
use crate::draw::{self, FrameUnits, Length, LineEnd, PinAt, Place, ShapePlacement, Stays, Which};
use crate::error::{Result, bad, shown};
use crate::snap::{MAX_OWN_POINTS, OwnFrame, Rect, Snapped, Subject, Use};
use crate::undo_label;

/// The line or lines a line command names: `id` for one, or `ids`.
struct Lines {
    one: Option<u32>,
    ids: Vec<u32>,
}

impl Lines {
    /// Runs `change` as one step named as Size & Position names a line's, then lets Auto Size take the lines in and gives the lengths asked for the unit they were
    /// typed in.
    fn edit(
        &self,
        s: &mut Session,
        cmd: &str,
        page: u32,
        (unit, asked): (Option<Unit>, &[(Length, Option<f64>)]),
        change: impl FnOnce(&mut diacraft_doc::Document) -> std::result::Result<draw::Several, draw::Problem>,
    ) -> Result<Value> {
        s.edit_if(undo_label::SIZE_POSITION_ONE_D, |doc| {
            let done = change(doc).map_err(|problem| problem.into_engine(cmd))?;
            if done.changed > 0 {
                draw::fit_page(doc, page, &self.ids).map_err(|problem| problem.into_engine(cmd))?;
            }
            let mut out = match self.one {
                Some(id) => json!({ "page": page, "id": id, "changed": done.changed > 0 }),
                None => json!({ "page": page, "ids": self.ids, "changed": done.changed }),
            };
            add_says(&mut out, &done.passed);
            crate::cmd::protect::note_guarded(&done.guarded, &mut out);
            let named = named_unit(doc, cmd, page, &self.ids, unit, asked)?;
            Ok((out, done.changed > 0 || named))
        })
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    let mut all = vec![
        cmd!(
            "shape.place",
            "Set Position",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes whose pin goes to the place (a member of a group is placed on the page, not in its group's frame); \
             x: number, optional. Inches from the page's left edge to the pin; \
             y: number, optional, inches from the page's bottom edge to the pin (give x, y or both, and an axis left out does not move); \
             unit: text, optional, the unit of length that x and y are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; \
             page: whole number, optional. The id of the page (default: the first page holding all the shapes); \
             snap: true or {zoom, scaling, view}, optional. Snap the box of the shapes where they land by the document's Snap & Glue settings (at most 512 shapes, see shape.drop), \
             and the pull is added to the place of every shape. A place that the move locks hold to nothing fails in the words that say why. A shape that goes into or \
             out of a container joins or leaves it, in the same undo step, and a container on a locked layer is passed over and named in the answer's notes",
            has_document,
            place
        ),
        cmd!(
            "shape.pin",
            "Set Pin Position",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes whose pin moves; at: text or object, where the pin goes in the shape's own frame, before \
             its turn and flips. It is one of top-left, top-center, top-right, middle-left, center, middle-right, bottom-left, bottom-center \
             or bottom-right (held as a formula of the size, so the pin keeps its place on the box when the shape is resized). Or it is {x, \
             y} in inches from the corner at (0, 0) of the shape's own frame (held as a value). With a place PinX and PinY stay and the \
             shape moves, and with a point the shape stays where it is and PinX and PinY follow. A shape whose move locks hold the way is left \
             as it is, and a call that moves nothing for the locks fails in their words; shape_stays: true or false, optional, keeps the shape \
             where it is for a place too, as a point does; page: whole number, optional, the id of the page (default: the first page holding \
             all the shapes)",
            has_document,
            pin
        ),
        cmd!(
            "shape.size",
            "Set Size",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes that are given the size, each keeping its pin; width: number, optional, more than \
             0. Inches along each shape's own x axis; height: number, optional, more than 0, inches along each shape's own y axis \
             (give width, height or both). A line and a connector are refused, but a wide arrow and a pair of lines take a height, without \
             a width, as how wide they are. A shape with LockWidth or LockHeight keeps that length, and one with LockAspect alone takes \
             the factor of the length given on both axes. A shape the locks leave nothing to change is passed over, and the answer \
             lists under locked the shapes a lock held, with says, the words of why. A call that sizes nothing for the locks fails in \
             those words. Shapes with two ends alone, a block arrow, a wall or a pipe, take a height, without a width, each about its \
             own ends. A connector, a straight line, a height held by GUARD and one held by LockHeight are passed over with the words \
             under says, and a call that sizes none of them fails in those words; unit: text, optional, the unit of length that the width and \
             the height given are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; page: whole number, optional, the id of the page \
             (default: the first page holding all the shapes)",
            has_document,
            size
        ),
        placement_spec(),
    ];
    all.extend(line_specs());
    all
}

/// The commands of a line's ends and length, which the specs of this file take in.
fn line_specs() -> [CommandSpec; 2] {
    [
        cmd!(
            "shape.set_end",
            "Set Line End",
            ["Home", "Arrange"],
            None,
            "id: whole number, the line or connector, or ids in its place; ids: array of whole numbers, several lines whose same end \
             goes to the place, each keeping its other coordinate, in one step Size & Position 1-D: a line that is glued or locked there \
             is passed over and named under says, and a call that moves none fails in its words; end: text, begin or end; \
             x: number, optional. Inches from the page's left edge to the place the end goes; \
             y: number, optional, inches from the page's bottom edge (give x, y or both: a coordinate left out keeps its place). An end whose LockBegin or LockEnd is set, \
             and either end of a line whose LockWidth is set, is not moved: refused in words; \
             unit: text, optional, the unit of length that x and y are to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cells keep theirs; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            set_end
        ),
        cmd!(
            "shape.set_length",
            "Set Line Length",
            ["Home", "Arrange"],
            None,
            "id: whole number, the line or connector, or ids in its place; ids: array of whole numbers, several lines, each given the length about \
             its own begin, in one step Size & Position 1-D: a line that cannot take it is passed over and named under says, and a call \
             that changes none fails in its words; length: number, more than 0, inches between its ends, which keep their direction. The end that is not glued moves, \
             and is not moved when its LockBegin or LockEnd, or the line's LockWidth, is set (refused in words); \
             unit: text, optional, the unit of length that the length is to show in, by its code (IN, FT, F_I, MM, CM, PT). Left out, the cell keeps its own; \
             page: whole number, optional. The id of the page (default: the first page with the shape)",
            has_document,
            set_length
        ),
    ]
}

/// `shape.placement`, the query for what the fields show, which has a place of its own beside the commands that change it.
fn placement_spec() -> CommandSpec {
    cmd!(
        query "shape.placement",
        "Show Size and Position",
        ["Home", "Arrange"],
        None,
        "ids: array of whole numbers, the shapes to describe; page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
        has_document,
        placement
    )
}

/// Where the pin goes: a place by its name, or `{x, y}` (inches, turned into drawing units by `k`).
fn pin_at(p: &Value, cmd: &str, k: f64) -> Result<PinAt> {
    let names = Place::ALL.iter().map(|place| place.name()).collect::<Vec<_>>().join(", ");
    match p.get("at") {
        None | Some(Value::Null) => Err(bad(cmd, "missing `at`")),
        Some(Value::String(name)) => Place::parse(name)
            .map(PinAt::Place)
            .ok_or_else(|| bad(cmd, format!("`at` is `{}`, which is not a place of the box: {names}, or {{x, y}}", shown(name)))),
        Some(Value::Object(map)) => {
            known_keys(map, &["x", "y"], "`at`", "it takes x and y", cmd)?;
            Ok(PinAt::Local((required_number_of(map.get("x"), "x", cmd)? * k, required_number_of(map.get("y"), "y", cmd)? * k)))
        }
        Some(_) => Err(bad(cmd, format!("`at` must be a place of the box ({names}) or an object {{x, y}}"))),
    }
}

/// The name of a step of Size & Position on the shapes `ids`, told by their kinds (`undo_label::size_position`); shapes that cannot be read leave the plain name.
fn place_label(doc: &diacraft_doc::Document, page: u32, ids: &[u32]) -> &'static str {
    let Ok(named) = draw::Named::of(doc, page, ids.iter().copied()) else { return undo_label::SIZE_POSITION };
    let reader = draw::Reader::new(doc);
    undo_label::size_position(ids.iter().filter_map(|id| named.get(*id)).map(|at| reader.is_one_d(&diacraft_doc::SheetRef::Shape(at.clone()))))
}

/// Adds the words `more`, of shapes passed over for what they are, after the answer's `says`, where there are any.
fn add_says(out: &mut Value, more: &[String]) {
    let Some(map) = out.as_object_mut() else { return };
    let mut said: Vec<String> = map.get("says").and_then(Value::as_str).map(str::to_owned).into_iter().collect();
    said.extend_from_slice(more);
    if !more.is_empty() {
        map.insert("says".to_owned(), Value::String(said.join(". ")));
    }
}

/// Puts the pin of each shape named at `x` and/or `y` on the page → `{page, moved, unplaced}`: how many shapes moved, and how many were
/// left because they have no place to move from or to (their pin is not a finite number, or a cell would be written past the page's reach). A shape
/// that went into or out of a container joins or leaves it, in the same undo step, as a move does, and a container on a locked layer is passed over
/// and named in the answer's notes. A shape whose pin is there already, or that has nothing of its own to move, is not counted, and when none moves the
/// call is no undo step; a place the move locks hold to nothing fails. With `snap` the answer also holds `snap`, as `shape.move`'s does.
fn place(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.place";
    let ids = required_ids(p, "ids", ID)?;
    let (x, y) = (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?);
    if x.is_none() && y.is_none() {
        return Err(bad(ID, "give `x`, `y` or both"));
    }
    let unit = unit_given(p.get("unit"), ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let k = page_scale(s, page);
    let snapped = match (snap_params::parse(p, ID, snap_params::Words::PLACE)?, s.document()) {
        (Some(ask), Some(doc)) => {
            if ids.len() > snap_params::MAX_SNAPPED_SHAPES {
                return Err(bad(ID, format!("`snap` takes at most {} shapes", snap_params::MAX_SNAPPED_SHAPES)));
            }
            // The page as the session kept it, else read here, as before.
            let read = snap_params::read_for(s, page);
            snap_place(doc, read.as_deref(), page, &ids, (x, y), ask)
        }
        _ => None,
    };
    // The pull is on the axes given: an axis left out does not move, snapped or not.
    let (x, y) = snapped.as_ref().map_or((x, y), |sn| (x.map(|v| v + sn.dx), y.map(|v| v + sn.dy)));
    let label = s.document().map_or(undo_label::SIZE_POSITION, |doc| place_label(doc, page, &ids));
    let (mut out, held) = s.edit_if(label, |doc| {
        let before = doc.clone();
        // A shape is not placed on an axis its move locks hold, and is listed with words that say why.
        let placed = draw::place_shapes(doc, page, &ids, x.map(|v| v * k), y.map(|v| v * k)).map_err(|problem| problem.into_engine(ID))?;
        let passed = arrive_placed(doc, &before, page, &ids, &placed.moved).map_err(|problem| problem.into_engine(ID))?;
        // The shapes whose own edge the snap put on a guide are held to it; an axis left out does not move, and is held only where the
        // shape's edge is on the guide already. A shape its locks left where it was is not held to one.
        let free = crate::cmd::shape::moving_ids(&ids, &placed.locked);
        let mut held = snapped.map(|sn| hold(doc, page, &free, sn)).transpose().map_err(|problem| problem.into_engine(ID))?;
        // A place given as a number stands in the cells of the shapes named, and a member that went along with one goes on following its group.
        draw::tie_again_but(doc, &before, page, &ids, &["PinX", "PinY"]).map_err(|problem| problem.into_engine(ID))?;
        let changed = !placed.moved.is_empty() || held.as_ref().is_some_and(crate::cmd::shape::Held::wrote);
        crate::cmd::protect::held_whole(ID, changed, &placed.locked)?;
        if let Some(h) = held.as_mut() {
            h.changed = changed;
        }
        let mut out = json!({ "page": page, "moved": placed.moved.len(), "unplaced": placed.unplaced });
        note_placed(doc, &before, page, &ids, &passed, &mut out).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::shape::note_move_locks(&placed.locked, &mut out);
        crate::cmd::protect::note_guarded(&placed.guarded, &mut out);
        let named = named_unit(doc, ID, page, &ids, unit, &[(Length::X, x.map(|v| v * k)), (Length::Y, y.map(|v| v * k))])?;
        Ok(((out, held), changed || named))
    })?;
    add_snap(&mut out, held.as_ref());
    Ok(out)
}

/// The snap of a place: the box that holds the shapes where they would land (each shape's box carried by the distance its pin goes), pulled to the
/// page's targets as `shape.move` pulls the box it moves. **A shape's box is the one `shape.move` snaps** (`snap::bounds_each`: the box round the paths of a turned shape),
/// made for all the shapes under one budget. `None` where the shapes are not all on the page (the edit then says so), or the snap has no box.
fn snap_place(
    doc: &diacraft_doc::Document,
    read: Option<&crate::snap::SnapPage>,
    page: u32,
    ids: &[u32],
    (x, y): (Option<f64>, Option<f64>),
    ask: Ask,
) -> Option<Snapped> {
    let k = units_per_inch(doc, page);
    let here = draw::placements(doc, page, ids).ok()?;
    let shapes: Vec<u32> = here.iter().map(|shape| shape.id).collect();
    let boxes = snap_params::bounds_each(doc, page, &shapes)?;
    let mut corners = Vec::with_capacity(here.len().saturating_mul(4));
    let mut pulled: Vec<(u32, crate::snap::P)> = Vec::new();
    for (n, (shape, r)) in here.iter().zip(&boxes.rects).enumerate() {
        // Where the pin goes, in paper inches (the distance is 0 on an axis that is not asked for).
        let by = (x.map_or(0.0, |x| x - shape.pin.0 / k), y.map_or(0.0, |y| y - shape.pin.1 / k));
        corners.extend([(r.x0 + by.0, r.y0 + by.1), (r.x1 + by.0, r.y1 + by.1)]);
        if n < snap_params::MAX_OWN_SHAPES {
            pulled.push((shape.id, by));
        }
    }
    // The connection points of the first shapes, each moved by its own distance, as each shape's own call gave them (found in one walk of the page).
    let mut own = snap_params::own_points_each(doc, page, &pulled);
    own.truncate(MAX_OWN_POINTS);
    let placed: Rect = Rect::round(&corners)?;
    // One turned shape lines up by its own sides as well as by the box round its paths, as `shape.move`'s does: its frame goes where its pin goes.
    let frame = match (here.as_slice(), snap_params::frame_of_shapes(doc, page, &shapes)) {
        ([shape], Some(f)) => {
            let by = (x.map_or(0.0, |x| x - shape.pin.0 / k), y.map_or(0.0, |y| y - shape.pin.1 / k));
            Some(OwnFrame { centre: (f.centre.0 + by.0, f.centre.1 + by.1), ..f })
        }
        _ => None,
    };
    let mut snapped = snap_params::run_with(doc, read, Subject::Box(placed), Use::Place, ids, &own, Ask { frame, ..ask });
    // The shapes that kept the box round their corners where the box round their paths was meant are counted in the result, as `shape.move`'s are.
    snapped.corner_boxes = boxes.by_corners;
    Some(snapped)
}

/// The steps after a command put shapes somewhere: a page with Auto Size on grows to take in a shape that went past its edge, and a shape that went into or out
/// of a container joins or leaves it, in this same undo step. `moved` are the shapes of the call that went somewhere; a shape named that did not go anywhere
/// joins and leaves nothing. → the containers on a locked layer that were passed over, for [`crate::cmd::container::note_locked`].
pub(super) fn arrive_placed(
    doc: &mut diacraft_doc::Document,
    before: &diacraft_doc::Document,
    page: u32,
    ids: &[u32],
    moved: &[u32],
) -> std::result::Result<Vec<u32>, draw::Problem> {
    if moved.is_empty() {
        return Ok(Vec::new());
    }
    draw::fit_page(doc, page, ids)?;
    let went: std::collections::HashSet<u32> = moved.iter().copied().collect();
    let still: std::collections::HashSet<u32> = ids.iter().copied().filter(|id| !went.contains(id)).collect();
    Ok(draw::container::arrive_moved(doc, before, page, ids, &still, crate::snap::DEFAULT_ZOOM)?.locked)
}

/// The words of the containers for the answer of a command that put shapes somewhere: the ones on a locked layer that were passed over (`passed`, from
/// [`arrive_placed`]), and `kept` with its note for the shapes that left the box of a container with Lock Container on, which are its members still.
pub(super) fn note_placed(
    doc: &diacraft_doc::Document,
    before: &diacraft_doc::Document,
    page: u32,
    ids: &[u32],
    passed: &[u32],
    out: &mut Value,
) -> std::result::Result<(), draw::Problem> {
    crate::cmd::container::note_locked(doc, page, passed, out)?;
    super::moving::note_kept(doc, page, &draw::container::inside_locked(before, page, ids), out)
}

/// Puts the pin of shapes at a place or a point → `{page, pinned, locked?, says?}`: how many shapes changed. A pin that is at the
/// place already is not counted, and when none is the call is no undo step. A named place keeps `PinX` and `PinY` and moves the shape, with what
/// follows a move, as `shape.move` has it; a point, or `shape_stays`, keeps the shape where it is.
fn pin(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.pin";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let at = pin_at(p, ID, page_scale(s, page))?;
    let shape_stays = optional_bool(p, "shape_stays", ID)?.unwrap_or(false);
    let stays = if shape_stays || matches!(at, PinAt::Local(_)) { Stays::Shape } else { Stays::Pin };
    let label = if stays == Stays::Pin { undo_label::SIZE_POSITION_TWO_D } else { crate::step!("Set pin position") };
    s.edit_if(label, |doc| pin_in_doc(doc, page, &ids, at, stays))
}

/// The edit of `shape.pin`: the pins, and for the shapes that moved what a move brings with it (page growth, container membership).
fn pin_in_doc(doc: &mut diacraft_doc::Document, page: u32, ids: &[u32], at: PinAt, stays: Stays) -> Result<(Value, bool)> {
    const ID: &str = "shape.pin";
    let before = doc.clone();
    let done = draw::pin_shapes(doc, page, ids, at, stays).map_err(|problem| problem.into_engine(ID))?;
    // A page with Auto Size on grows to take in a shape that went past its edge, and a shape that went into or out of a container joins or
    // leaves it, in this same undo step. A shape that did not go anywhere joins and leaves nothing.
    let passed = arrive_placed(doc, &before, page, ids, &done.moved).map_err(|problem| problem.into_engine(ID))?;
    crate::cmd::protect::held_whole(ID, done.pinned > 0, &done.locked)?;
    // The pin of a member that stays where it is has another place in the group, and is a share of its size again.
    draw::tie_again(doc, &before, page).map_err(|problem| problem.into_engine(ID))?;
    let mut out = json!({ "page": page, "pinned": done.pinned });
    note_placed(doc, &before, page, ids, &passed, &mut out).map_err(|problem| problem.into_engine(ID))?;
    crate::cmd::shape::note_move_locks(&done.locked, &mut out);
    crate::cmd::protect::note_guarded(&done.guarded, &mut out);
    Ok((out, done.pinned > 0))
}

/// Gives shapes one size, each keeping its pin → `{page, sized}`: how many shapes changed.
fn size(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.size";
    let ids = required_ids(p, "ids", ID)?;
    let (width, height) = (optional_number(p, "width", ID)?, optional_number(p, "height", ID)?);
    let unit = unit_given(p.get("unit"), ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let k = page_scale(s, page);
    let given: Vec<&str> = [("Width", width), ("Height", height)].into_iter().filter(|(_, length)| length.is_some()).map(|(name, _)| name).collect();
    let label = s.document().map_or(undo_label::SIZE_POSITION, |doc| place_label(doc, page, &ids));
    s.edit_if(label, |doc| {
        let before = doc.clone();
        // A size lock keeps an axis or the proportions, or passes the shape over, and the answer says which.
        let done = draw::size_shapes(doc, page, &ids, width.map(|w| w * k), height.map(|h| h * k)).map_err(|problem| problem.into_engine(ID))?;
        let (mut changed, mut passed) = (done.sized > 0, Vec::new());
        if changed {
            // A page with Auto Size on grows to take in a shape that is bigger (`draw/page/page_fit.rs`), in the same undo step, and a flowchart whose lane or phase was sized is laid out
            // again.
            let followed = bands::sized(doc, &before, page, &ids).map_err(|problem| problem.into_engine(ID))?;
            (passed, changed) = (followed.passed, followed.changed);
            // A length given as a number stands in its cell, and what went along with it (the other side of a shape that keeps its proportions) goes on following the group.
            draw::tie_again_but(doc, &before, page, &ids, &given).map_err(|problem| problem.into_engine(ID))?;
        }
        let mut out = json!({ "page": page, "sized": if changed { done.sized } else { 0 } });
        crate::cmd::container::note_locked(doc, page, &passed, &mut out).map_err(|problem| problem.into_engine(ID))?;
        crate::cmd::protect::note(&done.held, "sized as asked", &mut out);
        crate::cmd::protect::note_guarded(&done.guarded, &mut out);
        add_says(&mut out, &done.notes);
        let named = named_unit(doc, ID, page, &ids, unit, &[(Length::Width, width.map(|w| w * k)), (Length::Height, height.map(|h| h * k))])?;
        Ok((out, changed || named))
    })
}

/// Puts one end of a line at a place → `{page, id, changed}`; with `ids`, that end of each line → `{page, ids, changed, says?}`.
fn set_end(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.set_end";
    let lines = lines_named(p, ID)?;
    let which = match required_text(p, "end", ID)? {
        "begin" => Which::Begin,
        "end" => Which::End,
        _ => return Err(bad(ID, "`end` must be `begin` or `end`")),
    };
    let (x, y) = (optional_number(p, "x", ID)?, optional_number(p, "y", ID)?);
    let page = target_page(s, p, &lines.ids, ID)?;
    let k = page_scale(s, page);
    let (x, y) = (x.map(|v| v * k), y.map(|v| v * k));
    let unit = unit_given(p.get("unit"), ID)?;
    let asked = if which == Which::Begin { [(Length::BeginX, x), (Length::BeginY, y)] } else { [(Length::EndX, x), (Length::EndY, y)] };
    lines.edit(s, ID, page, (unit, &asked), |doc| match lines.one {
        Some(id) => draw::set_one_end(doc, page, id, which, (x, y)),
        None => draw::set_end_of_each(doc, page, &lines.ids, which, x, y),
    })
}

/// Gives a line a length → `{page, id, changed}`; with `ids`, each line → `{page, ids, changed, says?}`.
fn set_length(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.set_length";
    let lines = lines_named(p, ID)?;
    let length = required_number(p, "length", ID)?;
    let page = target_page(s, p, &lines.ids, ID)?;
    let k = page_scale(s, page);
    let unit = unit_given(p.get("unit"), ID)?;
    lines.edit(s, ID, page, (unit, &[(Length::Between, Some(length * k))]), |doc| match lines.one {
        Some(id) => draw::set_one_length(doc, page, id, length * k),
        None => draw::set_length_of_each(doc, page, &lines.ids, length * k),
    })
}

/// Gives the lengths `asked` that were given the unit `unit`, when one was named. → whether any shows in another unit now.
fn named_unit(
    doc: &mut diacraft_doc::Document,
    cmd: &str,
    page: u32,
    ids: &[u32],
    unit: Option<Unit>,
    asked: &[(Length, Option<f64>)],
) -> Result<bool> {
    let Some(unit) = unit else { return Ok(false) };
    let asked: Vec<(Length, f64)> = asked.iter().filter_map(|(length, wanted)| Some((*length, (*wanted)?))).collect();
    draw::give_unit(doc, page, ids, &asked, unit).map_err(|problem| problem.into_engine(cmd))
}

fn lines_named(p: &Value, cmd: &str) -> Result<Lines> {
    if p.get("ids").is_some_and(|ids| !ids.is_null()) {
        if p.get("id").is_some_and(|id| !id.is_null()) {
            return Err(bad(cmd, "give `id` or `ids`, not both"));
        }
        return Ok(Lines { one: None, ids: required_ids(p, "ids", cmd)? });
    }
    let id = required_u32(p, "id", cmd)?;
    Ok(Lines { one: Some(id), ids: vec![id] })
}

/// An end of a line as the answer has it: `{x, y, glued}`, `glued` being `{id, point}` (`point` `null` for glue to the whole of the shape) or `null`.
fn end_json(end: &LineEnd, k: f64) -> Value {
    let glued = end.glued.map_or(Value::Null, |g| json!({ "id": g.id, "point": g.point }));
    json!({ "x": end.at.0 / k, "y": end.at.1 / k, "glued": glued })
}

/// The codes of the units that the lengths of `p` show in.
fn units_json(p: &ShapePlacement) -> Value {
    let FrameUnits { pin, width, height, begin, end } = p.units;
    let mut out = json!({ "x": pin.0.code(), "y": pin.1.code(), "width": width.code(), "height": height.code() });
    if let Some(map) = out.as_object_mut().filter(|_| p.line.is_some()) {
        for (name, unit) in [("begin_x", begin.0), ("begin_y", begin.1), ("end_x", end.0), ("end_y", end.1)] {
            map.insert(name.to_owned(), json!(unit.code()));
        }
    }
    out
}

fn placement_json(p: &ShapePlacement, k: f64) -> Value {
    let mut out = Map::new();
    out.insert("id".into(), json!(p.id));
    out.insert("name".into(), json!(p.name));
    out.insert("one_d".into(), json!(p.one_d));
    out.insert("group".into(), json!(p.group));
    out.insert("x".into(), json!(p.pin.0 / k));
    out.insert("y".into(), json!(p.pin.1 / k));
    out.insert("width".into(), json!(p.width / k));
    out.insert("height".into(), json!(p.height / k));
    out.insert("angle".into(), json!(p.angle));
    out.insert("pin".into(), json!({ "x": p.local_pin.0 / k, "y": p.local_pin.1 / k }));
    out.insert("pin_at".into(), if p.one_d { Value::Null } else { json!(p.place.map_or("custom", Place::name)) });
    out.insert("flip_x".into(), json!(p.flip_x));
    out.insert("flip_y".into(), json!(p.flip_y));
    if let Some(line) = &p.line {
        out.insert("begin".into(), end_json(&line.begin, k));
        out.insert("end".into(), end_json(&line.end, k));
        out.insert("length".into(), json!(line.length / k));
        if let Some(across) = line.across {
            out.insert("across".into(), json!(across / k));
        }
        out.insert("takes_height".into(), json!(line.takes_height));
    }
    out.insert("units".into(), units_json(p));
    Value::Object(out)
}

/// What the Size & Position window shows of shapes → `{page, units_per_inch, shapes: [..]}`, one entry for each shape named, in the order named: see
/// in `docs/commands/shapes.md`.
fn placement(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.placement";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let doc = s.document_or(ID)?;
    let k = units_per_inch(doc, page);
    let shapes = draw::placements(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "page": page, "units_per_inch": k, "shapes": shapes.iter().map(|shape| placement_json(shape, k)).collect::<Vec<_>>() }))
}
