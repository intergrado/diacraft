//! One shape of the page as the scene read it, a top-level one or a member of a group, and what a stretch of its group reads of it.

mod groups_turn;

pub use groups_turn::GroupsTurn;

use std::cell::Cell;
use std::sync::Arc;

use diacraft_engine::draw::guard_hold::FrameGuards;
use diacraft_engine::draw::protect::SizeLocks;

use super::curve::Curve;
use super::fill::closed;
use super::lanes::Backing;
use super::{Dress, Ink, Kind};
use crate::edit::geom::{Basis, Handle, P, bounds_of, inside_polygon, near_polyline, overlap, union};

/// One shape of the page as the scene read it, a top-level one or a member of a group.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub id: u32,
    pub kind: Kind,
    /// Whether the shape's own `Type` is Group, whatever its `kind`: a line with two ends is a [`Kind::Connector`] also when it is a group, and Group, Ungroup and Convert to Group
    /// go by the group.
    pub is_group: bool,
    /// The corners of the shape's box after its turn and flips, going round it from the lower left of its own frame.
    pub corners: [P; 4],
    /// The box before the turn: lower left and upper right. The size the status bar shows (a handle drag works in [`Item::basis`]).
    pub frame: (P, P),
    /// Whether the shape is turned or flipped.
    pub turned: bool,
    /// Whether a group the shape is in is turned or flipped: the handles of a selection of several shapes work on no such member, and no phase line of one is dragged.
    pub in_turned_group: bool,
    /// What the groups the shape is in do to its frame: the turn they give it on the page, and whether they mirror it (its own angle and flips are in its group's frame).
    pub groups_turn: GroupsTurn,
    /// Whether a lock keeps the shape from a turn: `LockRotate`, and on a line also `LockWidth`, `LockBegin` or `LockEnd`. The engine leaves it unturned and no rotation
    /// handle is offered for it.
    pub rotate_locked: bool,
    /// The shape's size locks: a sizing handle that they leave nothing to change takes no press.
    pub size_locks: SizeLocks,
    /// Which of its frame's cells a `GUARD` keeps: a drag shows what the release leaves, and no handle or mark changes.
    pub guards: FrameGuards,
    /// For a connector: whether `LockBegin`, `LockEnd` or `LockWidth` holds its begin and end points, begin first. A shape that is no connector holds neither.
    pub end_locks: [bool; 2],
    /// Whether the shape's `NoObjHandles` is set: no sizing handle, no rotation handle and no end handle is drawn or takes a press.
    pub no_obj_handles: bool,
    /// Whether the shape's `NoAlignBox` is set: the thin line round a selected shape is not drawn; everything else is as for any shape.
    pub no_align_box: bool,
    /// The pin, on the page: the point a turn is about.
    pub pin: P,
    /// The group the shape is a member of, if it is.
    pub parent: Option<u32>,
    /// What a click on a group picks, resolved for a group (`SelectMode`): 0 the group only (its members are not read at all, and
    /// not those of the groups inside it), 1 the group first and a second click the member, 2 the members first. A shape that is not a group
    /// reads 1. A cell that is absent reads 1 as well (the root style holds 1 in every file; MS-VSDX's own default of 0 would make
    /// every member unselectable).
    pub select_mode: u8,
    /// Whether the shape holds its members where they are: a group whose `DontMoveChildren` is on. A drag that starts on one of its members moves nothing. A shape that
    /// is no group reads `false`.
    pub holds_members: bool,
    /// Whether the members of the shape are snap and glue targets: a group whose `IsSnapTarget` reads 1, a cell nothing holds reading 1. A shape that is no group reads
    /// `true`.
    pub snap_members: bool,
    /// How far it is turned, in degrees counterclockwise.
    pub degrees: f64,
    /// Whether the shape is **a line the Line tool drew, or its kin**: a shape of two dimensions with no members, one open path, and a first `Geometry` section that has no fill
    /// (`NoFill`), as the engine takes a line that an end is glued to a place on ([`Item::takes_places`]). A box, a group and a closed outline are not.
    pub open_line: bool,
    /// The paths of the shape's geometry that its sections show: closed outlines and open lines, as points. A section that is hidden (`NoShow`) is no part of it. Empty for a shape with none.
    /// **A shape that draws a picture has the box it is drawn in as one more closed path** ([`picture_box`](crate::edit::scene::picture_box)), so the picture is met where it shows even when no geometry does.
    pub outline: Vec<Vec<P>>,
    /// For each path of [`Item::outline`], whether the page paints anything of it (the same length). **A path is painted** when its section has a line that is drawn, or a fill that
    /// is: `NoLine` and `NoFill` of the section, and the shape's `LinePattern` and `FillPattern`, as the renderer reads them (`diacraft_geom::SectionFlags::paint`), and the shape itself
    /// is not drawn when its `DisplayMode` is 0. A text box of a group (a rectangle with no line and no fill) has an outline for the pointer to meet and paints nothing.
    pub painted: Vec<bool>,
    /// For each path of [`Item::outline`], whether the page fills it (the same length): a click inside a filled path meets the shape, and one inside a path that is not meets what lies
    /// behind it ([`Item::hit`]).
    pub filled: Vec<Fill>,
    /// The curves of the sections of the outline that hold one, or a rounded corner, as the page draws them: the pointer meets these in place of the paths of [`Item::outline`] that they stand
    /// for. Read for the pointer alone, and empty for a shape that is straight all over.
    pub(crate) curves: Vec<Curve>,
    /// The paths the pointer meets besides the outline: a block of words that is met as the geometry is (a title, a block with a background, the words of a shape that paints nothing).
    pub more: Vec<Reach>,
    /// How many of [`Item::text_blocks`], from the first, are the shape's own: the rest are its members' labels.
    pub(crate) own_blocks: usize,
    /// For each path of [`Item::outline`], what the page puts on it (the same length). [`Ink::colour`] is read for a tile (`Scene::build_all`); any other scene takes every filled path for
    /// one that shows, and `Item::fill_shows` says otherwise once it is read.
    pub inks: Vec<Ink>,
    /// Whether the shape's fill shows on white paper, once read (`Scene::read_fills`, for the shapes a drag holds): `None` before, and in a tile's scene, where [`Item::inks`] says it.
    pub(crate) fill_shows: Cell<Option<bool>>,
    /// What the cells say of the shape's fill and line. Read for a tile (`Scene::build_all`), and [`Dress::UNREAD`] in any other scene.
    pub dress: Dress,
    /// What the shape says, its own words or its master shape's, cut one past [`MAX_SAID`](crate::edit::scene::MAX_SAID) characters. Read for a tile alone.
    pub said: Option<Box<str>>,
    /// Whether every one of the shape's `Geometry` sections is hidden (`NoShow`), and the shape is not a group, shows no text and draws no picture: nothing of it is seen, and a click passes over it
    /// (a hit test ignores hidden geometry). A hidden marker of a group's member is such a shape. A group is picked by its box whatever its own geometry says, and **a shape that
    /// shows text is picked in its frame, the text block, as a shape with no geometry is**: its text is there to be clicked.
    pub hidden: bool,
    /// The text blocks of the shape on the page, in inches, each as its four corners in the order of the block's own frame (`text_block_in_frame`): the shape's own when it shows text, and for
    /// a group those of its members at every depth that show text, whether the members are read as items or not (a group set to group only is met at its labels too). At most
    /// [`MAX_BLOCKS`](crate::edit::scene::MAX_BLOCKS). **A click in a text block meets the shape wherever the block lies** (`Item::hit_text`): a label that sits under its shape is not part of the geometry.
    /// The shape's own block is left out where it lies inside a path the page does not fill, but for a title, a block with a background and the words of a shape that paints nothing. A
    /// top-level group holds every label of its members here, filled round or not: a click takes those that its members' own blocks say (`below.rs`).
    pub text_blocks: Vec<[P; 4]>,
    /// For a connector: where it begins and ends.
    pub ends: Option<(P, P)>,
    /// For a connector: the shape each end is glued to and its connection point, `None` for the whole of the shape, begin first.
    pub glue: EndsGlue,
    /// The smallest box that holds the corners and the outline.
    pub bounds: (P, P),
    /// What a stretch of its group reads of the shape; read for a member of a group.
    pub resizing: Resizing,
}

/// What the page's fill makes of a path of an outline.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    /// The page does not fill the path: it is met by its line alone.
    #[default]
    Open,
    /// The page fills the inside of the path.
    Inside,
    /// The path and the `n - 1` after it are the runs of one section that the page fills, not each closed: the inside of this path and that of all of them joined are met.
    Joined(usize),
    /// The pointer passes over the path: a phase's separator, a mark across the lanes behind it.
    Passed,
}

/// A path the pointer meets that is no path of a shape's own outline.
#[derive(Clone, Debug, PartialEq)]
pub struct Reach {
    pub points: Arc<[P]>,
    /// Whether the inside of the path takes the pointer, and not its line alone.
    pub filled: bool,
    /// Whether the page paints the path: a line or a fill that shows, or a picture. Beyond its own frame a group is met only by what its parts paint.
    pub painted: bool,
    /// For a path with a curve: the curves themselves, which the pointer meets in place of [`Reach::points`], the corners of their box.
    pub(crate) curve: Option<Arc<Curve>>,
}

/// What a stretch of its group reads of a shape.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Resizing {
    /// The `ResizeMode` the shape reads.
    pub mode: f64,
    /// Whether the `Width` cell and the `Height` cell hold formulas: a stretch leaves them to those.
    pub formula: (bool, bool),
}

/// What the two ends of a connector are glued to, begin first: the shape and its connection point, `None` for the whole of the shape.
pub type EndsGlue = [Option<(u32, Option<u32>)>; 2];

impl Item {
    /// Whether an end is glued to **a place on the path** of this shape, and not to the whole of it: a connector, or a line the Line tool drew ([`Item::open_line`]).
    pub fn takes_places(&self) -> bool {
        self.kind == Kind::Connector || self.open_line
    }

    /// The paths of the outline that the page paints something of, as the renderer reads the sections ([`Item::painted`]): what a picture of the shape is drawn from. A shape that
    /// paints nothing (a text box with no line and no fill) has none, and a picture that wants something to show draws its box.
    pub(crate) fn painted_paths(&self) -> impl Iterator<Item = &Vec<P>> {
        self.outline.iter().zip(&self.painted).filter(|(_, painted)| **painted).map(|(path, _)| path)
    }

    /// `Item::painted_paths`, each with what the page puts on it ([`Item::inks`]).
    pub(crate) fn inked_paths(&self) -> impl Iterator<Item = (&Vec<P>, Ink)> {
        let all = self.outline.iter().zip(&self.painted).enumerate();
        all.filter(|(_, (_, painted))| **painted).map(|(at, (path, _))| (path, self.inks.get(at).copied().unwrap_or(Ink::LINE)))
    }

    /// Whether `Scene::read_fills` has something to read of the shape: a painted path with no line, which the paper may hide, and nothing read yet.
    pub(crate) fn asks_fill(&self) -> bool {
        self.fill_shows.get().is_none() && self.inked_paths().any(|(_, ink)| !ink.line)
    }

    /// The paths a picture of the shape is outlined with: those the page paints that the paper shows ([`Item::seen`]).
    pub(crate) fn outlined_paths(&self) -> Vec<&Vec<P>> {
        let hidden = self.fill_shows.get() == Some(false);
        Item::seen(self.inked_paths().map(|(path, ink)| (path, Ink { colour: ink.colour && !hidden, ..ink })).collect())
    }

    /// Of `paths`, in the order the page draws them, those a picture of lines draws. **A picture of lines draws no fills**, so a path that the page gives no line and fills with the paper's own white
    /// is no part of the figure: each valve of Pipes and Valves stands on such a box, which lets it cover the pipe under it, and the outline of that box is a closed box where the page shows an open
    /// bow tie. **Over a colour** such a fill shows (a white detail of an icon) and stays, and a fill of a colour is seen by its edge. Where nothing at all would be left (the white box of a label),
    /// every path stays, so that the picture still says where the shape is.
    pub(crate) fn seen(paths: Vec<(&Vec<P>, Ink)>) -> Vec<&Vec<P>> {
        let kept = Item::shows_among(&paths);
        paths.into_iter().zip(kept).filter(|(_, kept)| *kept).map(|((path, _), _)| path).collect()
    }

    /// For each of `paths`, whether [`Item::seen`] keeps it.
    pub(crate) fn shows_among(paths: &[(&Vec<P>, Ink)]) -> Vec<bool> {
        // The box round the colours painted so far.
        let mut colours: Option<(P, P)> = None;
        let mut kept: Vec<bool> = paths
            .iter()
            .map(|(path, ink)| {
                let here = bounds_of(path.iter());
                let over_a_colour = here.zip(colours).is_some_and(|(a, b)| overlap(a, b));
                if ink.colour {
                    colours = here.map(|here| colours.map_or(here, |before| union(before, here))).or(colours);
                }
                ink.line || ink.colour || over_a_colour
            })
            .collect();
        if !kept.contains(&true) {
            kept.fill(true);
        }
        kept
    }

    /// Whether `p` is on the shape as the pointer takes it, with `tol` inches of reach round a line: inside a path the page fills, or on a path. A connector is met along its path only, a shape of
    /// one dimension also inside a closed path of its own that the page fills, and a shape with no path at all in its box. **A shape whose geometry is all hidden is never hit** ([`Item::hidden`]). What a group's members give it and what a lane shows of a list's fill are the
    /// scene's to say (`take.rs`).
    pub fn hit(&self, p: P, tol: f64) -> bool {
        self.hit_backed(p, tol, Backing::None, &[])
    }

    /// [`Item::hit`] for a shape the scene knows more of: what it is to the fill of a cross-functional flowchart, and the paths of its members, `below`.
    pub(super) fn hit_backed(&self, p: P, tol: f64, backing: Backing, below: &[Reach]) -> bool {
        crate::test_support::edit::hit_asked();
        // A part of a group may stand beyond the group's own frame (a face of a 3-D box). There the group is met only by what its parts paint: a box that only holds words is not seen,
        // and takes nothing from what lies there.
        if !self.within(p, tol) {
            return below.iter().any(|reach| reach.painted && takes(reach, p, tol));
        }
        if self.kind == Kind::Connector || backing == Backing::List {
            // A group of one dimension is met by its members too; a plain connector is met along its path alone, and a bar of one dimension inside its body too.
            let parts = self.kind == Kind::Connector && self.is_group && below.iter().any(|reach| takes(reach, p, tol));
            return parts || self.in_a_body(p) || self.on_line(p, tol, false);
        }
        if self.more.is_empty() && below.is_empty() && !self.outline.iter().any(|path| path.len() >= 2) {
            // A shape of its own is met in its box. A member of a group only where the words it shows are: its box is not seen.
            return if self.parent.is_some() { self.hit_own_text(p, tol) } else { self.on_box(p, tol) };
        }
        let painted_behind = matches!(backing, Backing::Lane { filled: true }) && inside_polygon(&self.corners, p);
        painted_behind || self.on_outline(p, tol) || self.more.iter().chain(below).any(|reach| takes(reach, p, tol))
    }

    /// Whether `p` is inside a body of a shape of one dimension, a bar or a block arrow: a closed path of its own that the page fills. A connector has none: its paths are read as open
    /// (`read.rs`).
    fn in_a_body(&self, p: P) -> bool {
        let straight =
            || self.straight().any(|(at, path)| is_body(path, self.filled.get(at).copied().unwrap_or_default()) && inside_polygon(path, p));
        self.kind == Kind::Connector && (straight() || self.curves.iter().any(|curve| curve.inside(p)))
    }

    /// The paths of the outline that no curve of [`Item::curves`] stands for, each with its place in the outline.
    pub(crate) fn straight(&self) -> impl Iterator<Item = (usize, &Vec<P>)> {
        self.outline.iter().enumerate().filter(|(at, _)| !self.curves.iter().any(|curve| curve.covers(*at)))
    }

    /// Whether `p` is within `tol` of a path of the outline: along the curve where it has one, as the page draws it. `closed` adds the straight piece back to where each path began.
    fn on_line(&self, p: P, tol: f64, closed: bool) -> bool {
        self.straight().any(|(_, line)| near_polyline(line, closed, p, tol)) || self.curves.iter().any(|curve| curve.near(p, tol, closed))
    }

    /// Whether `p` is within the shape as a drop on it and the glue of a connector end go: inside any closed outline, filled or not, or in the box of a shape that has none. A connector only along
    /// its path. **What the pointer takes is [`Item::hit`].**
    pub(crate) fn covers(&self, p: P, tol: f64) -> bool {
        if !self.within(p, tol) {
            return false;
        }
        if self.kind == Kind::Connector {
            return self.on_line(p, tol, false);
        }
        let areas: Vec<&Vec<P>> = self.straight().map(|(_, path)| path).filter(|path| path.len() >= 3).collect();
        if areas.is_empty() && self.curves.is_empty() {
            // Only lines: a line shape is met along its lines.
            return if self.outline.iter().any(|line| line.len() >= 2) { self.on_line(p, tol, false) } else { self.on_box(p, tol) };
        }
        let in_a_curve = || self.curves.iter().any(|curve| curve.encloses(p) || curve.near(p, tol, true));
        areas.iter().any(|path| inside_polygon(path, p) || near_polyline(path, true, p, tol)) || in_a_curve()
    }

    /// What the pointer meets of the shape as a member of a group, whose own members give `below`: its paths, filled or not as the page fills them, what [`Item::more`] holds and `below`. A shape
    /// with no path at all gives the block of the words it shows, but for a group, whose members give theirs.
    pub(super) fn reaches(&self, below: &[Reach]) -> Vec<Reach> {
        if self.hidden {
            return Vec::new();
        }
        let reach = |points: &[P], filled: bool, painted: bool| Reach { points: Arc::from(points), filled, painted, curve: None };
        if self.kind != Kind::Group && self.more.is_empty() && !self.outline.iter().any(|path| path.len() >= 2) {
            // A member with no path is met where its words are, and one that shows none (`read.rs`) by nothing.
            return self.text_blocks.iter().take(self.own_blocks).map(box_of).collect();
        }
        let mut found = Vec::with_capacity(self.outline.len().saturating_add(self.more.len()).saturating_add(below.len()));
        found.extend(self.curves.iter().map(curve_reach));
        for (at, path) in self.straight() {
            let fill = self.filled.get(at).copied().unwrap_or_default();
            if fill == Fill::Passed {
                continue;
            }
            let painted = self.painted.get(at).copied().unwrap_or(false);
            let filled = if self.kind == Kind::Connector { is_body(path, fill) } else { fill != Fill::Open };
            found.push(reach(path, filled, painted));
            if let Fill::Joined(runs) = fill
                && self.kind != Kind::Connector
            {
                found.push(reach(&self.joined(at, runs), true, painted));
            }
        }
        found.extend(self.more.iter().chain(below).cloned());
        found
    }

    /// Whether `p` is near enough the box of the shape to be asked about, and the shape is one that is seen.
    pub(super) fn within(&self, p: P, tol: f64) -> bool {
        let (lo, hi) = self.bounds;
        !self.hidden && !(p.0 < lo.0 - tol || p.0 > hi.0 + tol || p.1 < lo.1 - tol || p.1 > hi.1 + tol)
    }

    /// Whether a part of the shape may be at `p`, with `tol` inches of reach: [`Item::within`], and for a group that box widened by half its longer side, which is as far as the faces of the
    /// built-in masters stand beyond their frames (the depth of a 3-D box). A member that stands farther out is told by the reach of the group (`reach.rs`).
    pub(super) fn may_reach(&self, p: P, tol: f64) -> bool {
        if !self.is_group {
            return self.within(p, tol);
        }
        let (lo, hi) = self.bounds;
        let room = tol + (hi.0 - lo.0).max(hi.1 - lo.1) / 2.0;
        !self.hidden && !(p.0 < lo.0 - room || p.0 > hi.0 + room || p.1 < lo.1 - room || p.1 > hi.1 + room)
    }

    fn on_box(&self, p: P, tol: f64) -> bool {
        inside_polygon(&self.corners, p) || near_polyline(&self.corners, true, p, tol)
    }

    fn on_outline(&self, p: P, tol: f64) -> bool {
        let curved = || self.curves.iter().any(|curve| curve.takes(p, tol));
        let straight = || {
            self.straight().any(|(at, path)| match self.filled.get(at).copied().unwrap_or_default() {
                Fill::Open => near_polyline(path, false, p, tol),
                Fill::Inside => on_area(path, p, tol),
                Fill::Joined(runs) => on_area(path, p, tol) || inside_polygon(&self.joined(at, runs), p),
                Fill::Passed => false,
            })
        };
        curved() || straight()
    }

    /// The `runs` paths of the outline from `at`, joined as one.
    fn joined(&self, at: usize, runs: usize) -> Vec<P> {
        self.outline.iter().skip(at).take(runs).flatten().copied().collect()
    }

    /// Whether `p` is in a text block of the shape (or, for a group, of a member), with `tol` inches of reach round its edge. **A text block is met wherever it lies**: the name under a BPMN
    /// event or a network device is outside the shape's frame, and a click on it is a click on the shape. [`Scene::hit`](crate::edit::scene::Scene::hit) asks this only where no shape's geometry is at the point.
    pub(crate) fn hit_text(&self, p: P, tol: f64) -> bool {
        words_at(&self.text_blocks, p, tol)
    }

    /// [`Item::hit_text`] for the shape's own block alone.
    pub(super) fn hit_own_text(&self, p: P, tol: f64) -> bool {
        words_at(self.text_blocks.get(..self.own_blocks).unwrap_or_default(), p, tol)
    }

    /// The middle of the shape's box.
    pub fn centre(&self) -> P {
        ((self.bounds.0.0 + self.bounds.1.0) / 2.0, (self.bounds.0.1 + self.bounds.1.1) / 2.0)
    }

    /// Whether a drag of the shape moves anything: a connector with both ends glued stays with its shapes.
    pub(crate) fn moves_by_itself(&self) -> bool {
        self.kind != Kind::Connector || self.glue.iter().any(Option::is_none)
    }

    /// The shape's own frame on the page, which the handles and a drag of one work in. `None` for a box with no area.
    pub fn basis(&self) -> Option<Basis> {
        Basis::of_corners(&self.corners)
    }

    /// Whether the eight handles work: a 2-D shape or a group, a member of turned and flipped groups too. A turned or flipped shape has them,
    /// and so has a group, which is sized as one shape and whose members follow it.
    pub fn resizable(&self) -> bool {
        matches!(self.kind, Kind::Shape | Kind::Group)
    }

    /// Whether the rotation handle is shown and takes a press: a 2-D shape or a group that is not locked against turning.
    /// The Size & Position pane's Angle goes by [`Item::resizable`]: a locked shape's turn there is the engine's to refuse, in its words.
    pub fn rotatable(&self) -> bool {
        self.resizable() && !self.rotate_locked && !self.no_obj_handles
    }

    /// Whether the sizing handle takes a press: not one the size locks leave nothing to change (`SizeLocks::bars_handle`).
    pub(crate) fn takes_handle(&self, handle: Handle) -> bool {
        let (x, y) = handle.edges();
        !self.no_obj_handles && !self.size_locks.bars_handle(x != 0, y != 0)
    }
}

/// Whether the path of a shape of one dimension is a body: the page fills it, and it comes back to where it began.
fn is_body(path: &[P], fill: Fill) -> bool {
    fill == Fill::Inside && closed(path)
}

/// Whether `p` is in one of the blocks of words `blocks`, with `tol` inches of reach round its edge.
pub(super) fn words_at(blocks: &[[P; 4]], p: P, tol: f64) -> bool {
    blocks.iter().any(|block| inside_polygon(block, p) || near_polyline(block, true, p, tol))
}

/// The box of `corners` as a path the pointer takes inside: what a shape with no path, or a group whose members could not all be read, is met by.
pub(super) fn box_of(corners: &[P; 4]) -> Reach {
    let first = corners.first().copied();
    Reach { points: corners.iter().copied().chain(first).collect(), filled: true, painted: false, curve: None }
}

/// What the pointer meets of the curves `curve`: itself, and the corners of the box round it.
fn curve_reach(curve: &Curve) -> Reach {
    let (lo, hi) = curve.bounds();
    let corners: [P; 4] = [lo, (hi.0, lo.1), hi, (lo.0, hi.1)];
    Reach { points: Arc::from(corners), filled: curve.is_filled(), painted: curve.is_painted(), curve: Some(Arc::new(curve.clone())) }
}

/// Whether the pointer at `p` takes what `reach` holds: inside it when it is filled, else on its line.
fn takes(reach: &Reach, p: P, tol: f64) -> bool {
    match &reach.curve {
        Some(curve) => curve.near(p, tol, false) || (reach.filled && curve.inside(p)),
        None => (reach.filled && inside_polygon(&reach.points, p)) || near_polyline(&reach.points, false, p, tol),
    }
}

/// Whether the pointer at `p` takes the filled path `points`: inside it, or on it.
fn on_area(points: &[P], p: P, tol: f64) -> bool {
    inside_polygon(points, p) || near_polyline(points, false, p, tol)
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/edit/scene/item/kani_proofs.rs"]
mod kani_proofs;
