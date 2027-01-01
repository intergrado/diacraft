//! The phases of `read_item`: the shape's frame and outline, its connector line, its picture and an open line.

mod fills;

use diacraft_engine::doc::{CellAddr, MemberMark, Resolver, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_engine::draw::protect::SizeLocks;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::draw::{Pose, holds_formula, reads_as_connector};

use super::curve::Curve;
use super::look::Look;
use super::paths::paths_of;
use super::{Dress, Fill, Ink, Kind, Place, Reading, Resizing, inches, is_set, look_number, number, picture_box, section_flag, text_block_of, words};
use crate::edit::geom::P;

/// The transparency from which a line or a fill is not seen.
const WHOLLY_CLEAR: f64 = 0.995;

/// What `read_item` reads before its outline, connector, picture and open-line phases.
pub(super) struct ShapeParts {
    pub(super) corners: [P; 4],
    pub(super) frame: (P, P),
    pub(super) kind: Kind,
    /// Whether the shape's own `Type` is Group.
    pub(super) is_group: bool,
    /// Whether the shape is a group or holds members: what holds them where they are, and offers them to snap and glue.
    pub(super) of_members: bool,
    pub(super) ends: Option<(P, P)>,
    pub(super) own_block: Option<[P; 4]>,
    pub(super) picture: Option<[P; 4]>,
    pub(super) hidden: bool,
    pub(super) inks: Vec<Ink>,
    pub(super) dress: Dress,
    pub(super) outline: Vec<Vec<P>>,
    pub(super) painted: Vec<bool>,
    pub(super) filled: Vec<Fill>,
    pub(super) curves: Vec<Curve>,
    pub(super) pin: P,
}

/// The kind, the box, the outline with its inks, and the pin of one shape, on the page, with a connector's straight line and a picture's box among the outline.
pub(super) fn read_shape_parts(reading: &Reading<'_>, place: &Place<'_>, shape: &Shape, pose: &Pose, at: &ShapeRef, sheet: &SheetRef) -> ShapeParts {
    let (res, worked, per_inch) = (reading.res, reading.worked, reading.per_inch);
    let n = |name: &str| number(res, worked, sheet, name);
    let lift = |p: P| place.groups.iter().fold(p, |q, group| group.up(q));
    let (width, height) = (n("Width"), n("Height"));
    let up = |p: P| inches(lift(pose.up(p)), per_inch);
    let corners = [up((0.0, 0.0)), up((width, 0.0)), up((width, height)), up((0.0, height))];
    let low = inches(lift((pose.pin.0 - pose.loc.0, pose.pin.1 - pose.loc.1)), per_inch);
    let frame = (low, (low.0 + width / per_inch, low.1 + height / per_inch));
    let one_d = ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| is_set(res, sheet, name));
    let kind = if one_d {
        Kind::Connector
    } else if shape.kind == ShapeType::Group {
        Kind::Group
    } else {
        Kind::Shape
    };
    let ends = one_d.then(|| (inches(lift((n("BeginX"), n("BeginY"))), per_inch), inches(lift((n("EndX"), n("EndY"))), per_inch)));
    let dress = if reading.all_members { Dress::read(reading.doc, res, worked, sheet) } else { Dress::UNREAD };
    // A line or a fill that is wholly clear shows nothing. A pattern shows its background too, and a gradient has stops of its own. **These are read as saved**: a cell with a formula
    // and no saved value is taken for opaque, since working it out would keep the shape from being carried into the next scene, and a copy of a shape holds such cells.
    let clear = |name: &str| as_saved(res, sheet, name) >= WHOLLY_CLEAR;
    let pattern = look_number(res, worked, sheet, "FillPattern", 0.0);
    let look = Look {
        line: look_number(res, worked, sheet, "LinePattern", 0.0) != 0.0 && !clear("LineColorTrans"),
        fill_none: pattern == 0.0,
        fill_clear: pattern == 1.0 && clear("FillForegndTrans") && as_saved(res, sheet, "FillGradientEnabled") == 0.0,
        shown: look_number(res, worked, sheet, "DisplayMode", 2.0) >= 0.5,
        colour: dress.shows,
        rounding: if reading.all_members { 0.0 } else { look_number(res, worked, sheet, "Rounding", 0.0).max(0.0) },
    };
    let geometry = paths_of(res, worked, sheet, (width, height), look, reading.shared);
    // A member's words that are blank or hidden are none: nothing of them is seen.
    let own_block =
        text_block_of(reading, at, shape, pose, place.groups).filter(|_| place.parent.is_none() || !words::shows_no_words(reading, at, shape, sheet));
    let picture = if kind == Kind::Connector { None } else { picture_box(res, worked, sheet, at, shape, (width, height)) };
    let geometry_hidden = geometry.all_hidden;
    let hidden = kind == Kind::Shape && geometry_hidden && own_block.is_none() && picture.is_none();
    let mut curves: Vec<Curve> = geometry.curves.iter().filter_map(|section| Curve::on_page(section, up)).collect();
    let inks: Vec<Ink> = geometry.runs.iter().map(|run| run.ink).collect();
    let mut filled: Vec<Fill> = geometry.runs.iter().map(|run| run.fill).collect();
    let (outline, painted): (Vec<Vec<P>>, Vec<bool>) =
        geometry.runs.into_iter().map(|run| (run.points.into_iter().map(up).collect(), run.painted)).unzip();
    // A connector's line is met along its path, whatever its fill cells say.
    if one_d && reads_as_connector(res, worked, sheet) {
        filled.fill(Fill::Open);
        curves.iter_mut().for_each(Curve::unfill);
    } else if one_d {
        curves.iter_mut().for_each(Curve::only_bodies);
    }
    // A picture and a foreign object are met whole, whatever their geometry's fill says, and so is each cell of a table: a click anywhere in the table takes it.
    let cell = || shape.ext.get().is_some_and(|data| matches!(MemberMark::of(&data.odf), Some(MemberMark::Cell(_))));
    if shape.kind == ShapeType::Foreign || shape.foreign.is_some() || cell() {
        filled.iter_mut().zip(&outline).filter(|(_, path)| path.len() >= 3).for_each(|(fill, _)| *fill = Fill::Inside);
        curves.iter_mut().for_each(Curve::fill_whole);
    }
    let is_group = shape.kind == ShapeType::Group;
    let of_members = is_group || !shape.children.is_empty();
    let mut parts = ShapeParts {
        is_group,
        of_members,
        corners,
        frame,
        kind,
        ends,
        own_block,
        picture,
        hidden,
        inks,
        dress,
        outline,
        painted,
        filled,
        curves,
        pin: inches(lift(pose.pin), per_inch),
    };
    // A tile draws what the page draws, and the page draws no line for a group with none of its own: its members are the figure.
    let stands_for_members = reading.all_members && is_group;
    add_straight_connector(&mut parts, !geometry_hidden && !stands_for_members);
    add_picture(reading, place, pose, &mut parts);
    parts
}

/// The size locks of an item of `kind` whose cells `n` reads, as a stretch of a set reads them: a line with a locked end is stretched by nothing, as one whose width is locked.
pub(super) fn size_locks(kind: Kind, n: &dyn Fn(&str) -> f64) -> SizeLocks {
    let on = |name: &str| n(name) != 0.0;
    let held_end = kind == Kind::Connector && (on("LockBegin") || on("LockEnd"));
    SizeLocks { width: on("LockWidth") || held_end, height: on("LockHeight"), aspect: on("LockAspect") }
}

/// The ends of an item of `kind` whose cells `n` reads that a lock holds: `LockBegin` and `LockEnd`, and `LockWidth`, which keeps a line's length and direction and so holds
/// both ends, begin first. A shape that is no connector holds neither.
pub(super) fn end_locks(kind: Kind, n: &dyn Fn(&str) -> f64) -> [bool; 2] {
    if kind != Kind::Connector {
        return [false, false];
    }
    let on = |name: &str| n(name) != 0.0;
    let width = on("LockWidth");
    [width || on("LockBegin"), width || on("LockEnd")]
}

/// Whether a lock keeps an item of `kind` whose cells `n` reads from a turn: `LockRotate`, and on a line also `LockWidth`, `LockBegin` and `LockEnd`.
pub(super) fn turn_locked(kind: Kind, n: &dyn Fn(&str) -> f64) -> bool {
    let on = |name: &str| n(name) != 0.0;
    on("LockRotate") || (kind == Kind::Connector && (on("LockWidth") || on("LockBegin") || on("LockEnd")))
}

/// The number the cell `name` of the shape holds as saved, found by inheritance: 0 where it holds none, or the marker of a theme. Nothing is worked out.
fn as_saved(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> f64 {
    let found = res.resolve(sheet, &CellAddr::direct(name));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number)).unwrap_or(0.0)
}

/// The pose of the shape at `sheet`.
pub(super) fn read_pose(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> Pose {
    let n = |name: &str| number(res, worked, sheet, name);
    Pose { pin: (n("PinX"), n("PinY")), loc: (n("LocPinX"), n("LocPinY")), angle: n("Angle"), flip_x: n("FlipX") != 0.0, flip_y: n("FlipY") != 0.0 }
}

/// What a stretch of its group reads of the shape at `sheet`, whose numbers `n` reads: nothing is read unless it is `asked`, for a member of a group.
pub(super) fn resizing(res: &Resolver<'_>, sheet: &SheetRef, n: &dyn Fn(&str) -> f64, asked: bool) -> Resizing {
    if !asked {
        return Resizing::default();
    }
    Resizing { mode: n("ResizeMode"), formula: (holds_formula(res, sheet, "Width"), holds_formula(res, sheet, "Height")) }
}

/// A connector that has no geometry shown is a straight line from its begin to its end. `painted` is whether a picture of the shape draws that line: not where its geometry is there and hidden.
fn add_straight_connector(read: &mut ShapeParts, painted: bool) {
    if let (Some((begin, end)), true) = (read.ends, read.outline.is_empty()) {
        read.outline.push(vec![begin, end]);
        read.painted.push(painted);
        read.filled.push(Fill::Open);
        read.inks.push(Ink::LINE);
    }
}

/// The picture is met where it is drawn, as a closed outline the page paints.
fn add_picture(reading: &Reading<'_>, place: &Place<'_>, pose: &Pose, read: &mut ShapeParts) {
    if let Some([a, b, c, d]) = read.picture {
        let up = |p: P| inches(place.groups.iter().fold(pose.up(p), |q, group| group.up(q)), reading.per_inch);
        read.outline.push([a, b, c, d, a].into_iter().map(up).collect());
        read.painted.push(true);
        read.filled.push(Fill::Inside);
        // A picture shows whatever is under it, and what is drawn over it shows against it.
        read.inks.push(Ink { line: true, colour: true });
    }
}

/// A line the Line tool drew: no members, one open path, and a first section with no fill (the engine's own test, `connector_glue::takes_places`, less the closed outlines it would take too).
pub(super) fn is_open_line(reading: &Reading<'_>, shape: &Shape, read: &ShapeParts, sheet: &SheetRef) -> bool {
    read.kind == Kind::Shape
        && shape.children.is_empty()
        && section_flag(reading.res, reading.worked, sheet, &SectionKey::new("Geometry", Some(0)), "NoFill")
        && matches!(read.outline.as_slice(), [path] if path.len() >= 2 && path.first() != path.last())
}
