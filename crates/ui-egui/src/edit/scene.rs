//! The page as the pointer sees it: each shape's box, outline and connector ends, read from the model.
//!
//! **Hit-testing never looks at the picture**, which is stale while a drag goes on: what a click meets is the shape's frame and geometry
//! rows, read through the resolver the engine's commands use, so a shape that inherits its geometry from a master is found where its
//! instance is. Everything is in paper inches with y up, the unit of the window's view and of the editing commands. **A cell that holds a
//! formula and no saved value is read by what its formula works out to**, as the picture draws it (`diacraft_engine::draw::Worked`), in one
//! budget for the scene ([`Scene::points`] too). A scene is made when the pointer first needs it after a change, and kept until the next
//! edit. It knows where each of the page's top-level shapes is, up to [`MAX_ITEMS`], and **reads a shape, and the members of a group
//! ([`Scene::children_of`]), when they are asked for** (`demand.rs`); the window reads ahead, a share a frame.
//! Where a click meets a shape is `docs/commands/shapes.md`, "Where a click meets a shape".

mod below;
mod carry;
mod curves;
mod demand;
mod dress;
mod fill;
mod ink;
mod item;
mod items;
mod lanes;
mod look;
mod members;
mod merged;
mod near;
mod phase;
mod polylines;
mod read;
mod stamp;
mod start;
mod take;
mod words;

pub use dress::{Cover, Dress, Tone};
pub use ink::Ink;
pub use item::{EndsGlue, Fill, Item, Reach, Resizing};
pub use items::Items;
pub use members::Members;

pub(crate) use dress::line_tone;
use std::borrow::Cow;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_engine::draw::layers::Standing;
use diacraft_engine::draw::worked::{Worked, WorkedBudget};
use diacraft_engine::draw::{Pose, connection_points_within, text_block_in_frame};
use diacraft_engine::snap::MAX_CONNECTION_ROWS;
use diacraft_geom::SectionFlags;

use self::below::Below;
use self::lanes::Backing;
use self::stamp::Stamp;
use super::geom::{self, P, bounds_of, distance};
use curves::{Curves, ellipse};
use dress::fill_shows;
use look::Look;
use merged::Merged;
use polylines::{Polylines, VERTEX_BYTES};
use read::read_pose;

/// The most top-level shapes of a page the pointer reaches, the first in the page's order: the scene looks at each of them once to know where it is, and a page with more is left to the keyboard
/// and the commands, and the window says so. A page of 5,000 BPMN Tasks and the flows between them holds some 10,000.
pub const MAX_ITEMS: usize = 20_000;

/// The most members of one group the scene reads, which is also the most members of groups it reads ahead of what asks for them, and how many levels of groups down it goes: a huge group is
/// left to the commands, and a group inside a group inside a group is no deeper than a person goes with the mouse.
pub const MAX_MEMBERS: usize = 5_000;
pub const MAX_GROUP_DEPTH: usize = 8;

/// The most members the scene holds from one frame to the next, and the most points of outlines it reads ahead: past them what was read of the groups is let go, and read again when it is
/// asked for.
const MAX_HELD_MEMBERS: usize = 20_000;
const MAX_HELD_POINTS: usize = 4_000_000;

/// The most text blocks one item holds (a group holds those of its members), and the most members the scene looks into **for their text blocks alone** (a group's labels are met whether or not
/// its members are read), for one group and for the page: a hostile group is met at the labels read and no further.
pub const MAX_BLOCKS: usize = 256;
const MAX_GROUP_VISITS: usize = 20_000;
const MAX_BLOCK_VISITS: usize = 500_000;

/// The most `Geometry` sections, rows of a section and points of a shape read for its outline. [`MAX_SECTIONS`] there are, hidden ones among them, as many as one built-in master holds, so that
/// a sign cut from its plate keeps every hole. What they cost is bounded by [`MAX_POINTS`] and [`Merged`].
const MAX_SECTIONS: usize = 64;
const MAX_ROWS: usize = 400;
const MAX_POINTS: usize = 2_000;

/// The most vertices of `PolylineTo` constructors (`A`) the outline of one shape holds, and of all the shapes of one page together; the tile reading and the page's keep the same two.
/// **These differ from [`MAX_POINTS`]**, which counts rows and what rows of other kinds add: one `PolylineTo` row holds a whole ring of its points, and the bundled crop Lion's Mane Mushroom has one of
/// 2,593. A row that would take a shape or a page past these is read as a straight piece to where it ends, a constructor that cannot be read.
const MAX_SHAPE_VERTICES: usize = 8_192;

/// The most characters a shape may say for a tile to lay them out; of more, one past it is kept.
pub(crate) const MAX_SAID: usize = 256;

/// The most `Connect` rows looked at.
pub(crate) const MAX_CONNECTS: usize = 200_000;

/// How many straight pieces an ellipse is cut into for hit-testing and for the preview.
const ELLIPSE_SEGMENTS: usize = 48;

/// What a shape is to the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A shape with two dimensions: eight handles when it is not turned.
    Shape,
    /// A group: moved, resized, turned and deleted as one shape.
    Group,
    /// A one-dimensional shape with a begin and an end.
    Connector,
}

/// A connection point of a shape on the page, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The row's `IX`: what `connector.add` calls `point`.
    pub index: u32,
    pub at: P,
}

/// The shapes of one page at one revision.
pub struct Scene {
    pub page: u32,
    pub revision: u64,
    /// Drawing units to a paper inch.
    pub per_inch: f64,
    /// The page's top-level shapes in its order, a later one in front of an earlier one: those read so far. [`Scene::get`] and the hit tests read what they need of the others.
    pub items: Items,
    /// How many top-level shapes the pointer does not reach because the page has more than [`MAX_ITEMS`].
    pub unread: usize,
    /// The members of the page's groups, to any depth read, the members of a group together and in the group's order: those read so far. [`Scene::children_of`] reads a group's.
    pub members: Members,
    /// The drawing at the scene's revision, which what is asked for later is read from: a copy of it costs a few reference counts.
    doc: Document,
    /// The place among the top-level shapes of each `ID` one of them has.
    index: HashMap<u32, usize>,
    /// The place of the top-level shape each member is in, by the member's `ID`; made when a member is first asked for by its own.
    homes: OnceCell<HashMap<u32, usize>>,
    /// For a connector, by its `ID`: the shape each end is glued to and its connection point, begin first ([`Item::glue`]).
    glue: HashMap<u32, EndsGlue>,
    points: RefCell<HashMap<u32, Vec<Point>>>,
    /// What the members of a group give it, by the group's `ID`: read when a click comes to the group.
    belows: RefCell<HashMap<u32, Rc<Below>>>,
    /// What a shape is to the fill of a cross-functional flowchart, by its `ID`: read when a click comes to the shape.
    backings: RefCell<HashMap<u32, Backing>>,
    /// What the page's layers make of the shapes that are on a layer that is hidden, locked or otherwise not as a plain shape's, by `ID` (`layers::page_standing`): a shape on a
    /// hidden or a locked layer is not selectable, so a click, a rubber band and Select All pass over it.
    standing: HashMap<u32, Standing>,
    /// The shapes a click, a rubber band and Select All pass over for their `LockSelect`, while the drawing's Protect Document protects shapes: the
    /// engine's answer (`protect::unselectable`), read once per scene; empty, and nothing walked, while shapes are not protected.
    protected: HashSet<u32>,
    /// The steps the cells that hold a formula and no saved value may be worked out in, for this scene and the connection points it reads later.
    worked: WorkedBudget,
    /// How many of the page's shapes this build read from their cells, and how many it copied from the scene before it.
    pub reads: Reads,
    /// What the scene depends on besides its shapes: the scene built after this one keeps what it may of it (`carry.rs`).
    stamp: Stamp,
    shared: Rc<Shared>,
    /// Whether the window has read ahead all there is to read ahead ([`Scene::read_ahead`]).
    whole: bool,
}

/// How a scene was built: the shapes of the page, top-level and members, whose cells it read, and the ones it copied from the scene it was built after, which is what the cells it would have
/// read gave (`carry.rs`). A scene built from nothing copies none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    pub read: usize,
    pub kept: usize,
}

/// What the reads of one page share and count.
struct Shared {
    /// How many more shapes may be looked into for their text blocks alone ([`MAX_BLOCK_VISITS`] to begin with).
    visits: Cell<usize>,
    /// What `PolylineTo` rows may still read.
    polylines: Polylines,
    /// What curve rows may still add.
    curves: Curves,
    /// The shapes read from their cells so far, and the looks into members for their text blocks: what a frame's share is counted in.
    asked: Cell<usize>,
    /// The members of groups and the points of outlines the scene holds.
    members: Cell<usize>,
    points: Cell<usize>,
}

/// One path of a shape's geometry, in the shape's own frame (drawing units), whether the page paints anything of it, and what its fill makes of it.
struct Run {
    points: Vec<P>,
    painted: bool,
    fill: Fill,
    ink: Ink,
    /// The most points the path keeps: [`MAX_POINTS`] and the vertices its `PolylineTo` rows read.
    most: usize,
}

/// What [`paths_of`] found.
struct Geometry {
    runs: Vec<Run>,
    /// The shape has `Geometry` sections, and every one is hidden.
    all_hidden: bool,
}

/// Where a shape is among the shapes around it: the poses of the groups it is in (the innermost first), the group it is directly in, and the
/// path to it.
struct Place<'a> {
    path: Vec<u32>,
    groups: &'a [Pose],
    parent: Option<u32>,
}

/// What reading the shapes of a page needs to know.
struct Reading<'a> {
    doc: &'a Document,
    res: &'a Resolver<'a>,
    worked: &'a Worked<'a>,
    page: u32,
    per_inch: f64,
    /// Whether the members of a group are read whatever its `SelectMode` says (a tile draws them all).
    all_members: bool,
    shared: &'a Shared,
}

impl Scene {
    /// The shape with this `ID`: a top-level one, or a member of a group. It is read now if it has not been.
    pub fn get(&self, id: u32) -> Option<&Item> {
        // A member whose `ID` a top-level shape has too is reached through the top-level one (a hostile file).
        if let Some(at) = self.index.get(&id) {
            return self.item_at(*at);
        }
        let group = self.group_at(self.home_of(id)?)?;
        group.members.get(*group.index.get(&id)?)
    }

    /// The drawing the scene was read from.
    pub(crate) fn document(&self) -> &Document {
        &self.doc
    }

    /// Whether [`Scene::get`] has the shape `id`, told without a read of a top-level one.
    pub(crate) fn holds(&self, id: u32) -> bool {
        self.index.contains_key(&id) || self.get(id).is_some()
    }

    /// Whether the shape is a snap and glue target for what it is in: a shape in no group is, and a member is when every group above it reads `IsSnapTarget` 1.
    pub(crate) fn is_snap_target(&self, item: &Item) -> bool {
        let mut at = item;
        // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        for _ in 0..=MAX_GROUP_DEPTH + 1 {
            let Some(parent) = at.parent else { return true };
            match self.get(parent) {
                Some(group) if group.snap_members => at = group,
                _ => return false,
            }
        }
        false
    }

    /// The members of group `id`, in the group's order: a later one is in front of an earlier one.
    pub fn children_of(&self, id: u32) -> impl DoubleEndedIterator<Item = &Item> {
        self.held_with(id).iter().filter(move |member| member.parent == Some(id))
    }

    /// The members, at every depth, of the top-level shape that `id` is or is in: a member comes after the group it is in.
    pub(crate) fn held_with(&self, id: u32) -> &[Item] {
        let group = self.home_of(id).and_then(|at| self.group_at(at));
        group.map_or(&[][..], |group| group.members.as_slice())
    }

    /// The top-level shape that `id` is, or is a member of at some depth.
    pub fn root_of(&self, id: u32) -> Option<u32> {
        let mut at = self.get(id)?;
        // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        for _ in 0..=MAX_GROUP_DEPTH + 1 {
            match at.parent {
                Some(parent) => at = self.get(parent)?,
                None => return Some(at.id),
            }
        }
        None
    }

    /// What the page's layers make of the shape `id` (plain for a shape on no layer).
    pub fn standing(&self, id: u32) -> Standing {
        self.standing.get(&id).copied().unwrap_or_default()
    }

    /// Whether a click, a rubber band or Select All may pick the shape `id`: not when it is on a locked layer, or on hidden ones only, nor when its `LockSelect` is on while
    /// the drawing protects shapes (the engine's answer).
    pub fn selectable(&self, id: u32) -> bool {
        let st = self.standing(id);
        !(st.locked || st.hidden || self.protected.contains(&id))
    }

    /// The `ID`s of the top-level shapes that can be picked (see [`Scene::selectable`]), in the page's order.
    pub(crate) fn selectable_ids(&self) -> Vec<u32> {
        self.items.tops().iter().filter(|top| items::is_drawn(&top.shape)).map(|top| top.shape.id).filter(|id| self.selectable(*id)).collect()
    }

    /// The connection points of shape `id`, in inches, as the engine finds them. Read once per scene. **A `Connection` section of more than
    /// [`MAX_CONNECTION_ROWS`] rows (256), counted over the shape, its master and the styles before any is merged, is not read**, and the shape has
    /// none here, as the engine's snap reads them (a file can turn View > Connection Points on, and the reader allows 320,000
    /// rows a section). The Connector tool's marks and its pick of a point under the pointer read them here too.
    pub fn points(&self, doc: &Document, id: u32) -> Vec<Point> {
        if let Some(found) = self.points.borrow().get(&id) {
            return found.clone();
        }
        // The steps the points' cells may be worked out in are the scene's: all the shapes' points of a revision together are no more than the scene was given.
        let _scope = self.worked.enter();
        let read: Vec<Point> = connection_points_within(doc, self.page, id, MAX_CONNECTION_ROWS)
            .unwrap_or_default()
            .into_iter()
            .map(|p| Point { index: p.index, at: inches((p.x, p.y), self.per_inch) })
            .filter(|p| p.at.0.is_finite() && p.at.1.is_finite())
            .collect();
        self.points.borrow_mut().insert(id, read.clone());
        read
    }

    /// The connection point of `id` nearest `p` and within `reach` inches of it.
    pub(crate) fn nearest_point(&self, doc: &Document, id: u32, p: P, reach: f64) -> Option<Point> {
        self.points(doc, id)
            .into_iter()
            .map(|point| (distance(point.at, p), point))
            .filter(|(d, _)| *d <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, point)| point)
    }
}

/// The place on the path of the connector or line `item` nearest `p`, within `reach` inches of it: the nearest point of any piece of its outline.
pub(crate) fn nearest_on_path(item: &Item, p: P, reach: f64) -> Option<P> {
    let mut best: Option<(f64, P)> = None;
    for piece in item.outline.iter().filter(|piece| piece.len() >= 2) {
        for w in piece.windows(2) {
            let ab = (w[1].0 - w[0].0, w[1].1 - w[0].1);
            let squared = ab.0 * ab.0 + ab.1 * ab.1;
            let t =
                if squared > 0.0 && squared.is_finite() { (((p.0 - w[0].0) * ab.0 + (p.1 - w[0].1) * ab.1) / squared).clamp(0.0, 1.0) } else { 0.0 };
            let q = (w[0].0 + ab.0 * t, w[0].1 + ab.1 * t);
            let d = distance(q, p);
            if d.is_finite() && best.is_none_or(|(least, _)| d < least) {
                best = Some((d, q));
            }
        }
    }
    best.filter(|(d, _)| *d <= reach).map(|(_, q)| q)
}

/// The number a cell holds as the pointer reads it: saved, or for a cell with a formula and no saved value what the formula works out to; 0 for a cell that holds none and for one
/// that is not a finite number.
fn number(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, name: &str) -> f64 {
    worked.number_at(res, sheet, &CellAddr::direct(name)).filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn is_set(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some())
}

/// A page-space point in inches, from drawing units.
fn inches(p: P, per_inch: f64) -> P {
    (p.0 / per_inch, p.1 / per_inch)
}

/// The number the cell `name` of the shape `sheet` holds **as the renderer reads a cell of its look**: saved, or worked out; and for a shape that finds no value anywhere on the way **the root style's**
/// ("No Style" is the style every object has: `Resolver::root_standin`, the one rule the renderer and the formatting controls read by), and `default` for a cell the root style holds no
/// value of either. A shape of a stencil file that links to no style, or a document whose styles hold no line pattern, is read as the picture draws it.
fn look_number(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, name: &str, default: f64) -> f64 {
    let addr = CellAddr::direct(name);
    let Some(found) = res.resolve(sheet, &addr) else { return default };
    if found.holds_unsaved_formula() || found.value.cell.is_some() {
        return worked.number_of(sheet, &addr, &found).filter(|n| n.is_finite()).unwrap_or(default);
    }
    let root = res.root_standin(sheet, &addr, &found);
    root.and_then(|root| root.value.cell.and_then(|cell| cell.value.as_ref().and_then(Value::number))).filter(|n| n.is_finite()).unwrap_or(default)
}

/// Whether the flag cell `name` of the section `key` is set, as the renderer reads a flag: any number but 0.
fn section_flag(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, name: &str) -> bool {
    worked.number_at(res, sheet, &CellAddr::in_section("Geometry", key.ix, name)).is_some_and(|n| n != 0.0)
}

/// The geometry of a shape as paths of points in its own frame (drawing units). Moves start a path, lines continue it, an ellipse is a
/// path of its own, an arc of an ellipse (angle 0) is walked, and a curve is followed as far as [`Curves`] follows it and has room: past that
/// it is a straight piece to where it ends. **A `PolylineTo` walks the vertices of its `A`** as the page draws it, as far
/// as `shared.polylines` has room for them, and is a straight piece past that.
///
/// **A section that is hidden (`NoShow`) is left out**, as the renderer leaves it (a marker a group's member shows only for some Shape Data is there, in every variant, and hidden), and the points
/// of the others are all the budget is spent on. **A section's paths are painted** when [`SectionFlags::paint`] says the section has a stroke the shape draws (`LinePattern` not 0) or a fill (`FillPattern`
/// not 0): the page's rule, so a tile and a picture of the page agree on what is there.
fn paths_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, size: (f64, f64), look: Look, shared: &Shared) -> Geometry {
    let (width, height) = size;
    let Some(keys) = res.effective_sections(sheet, "Geometry") else { return Geometry { runs: Vec::new(), all_hidden: false } };
    let mut runs: Vec<Run> = Vec::new();
    let mut budget = MAX_POINTS;
    let mut vertices = MAX_SHAPE_VERTICES;
    let mut shown = 0;
    let mut merged = Merged::default();
    for key in keys.iter().take(MAX_SECTIONS) {
        if section_flag(res, worked, sheet, key, "NoShow") {
            continue;
        }
        shown += 1;
        let flags = SectionFlags {
            no_fill: section_flag(res, worked, sheet, key, "NoFill"),
            no_line: section_flag(res, worked, sheet, key, "NoLine"),
            no_show: false,
        };
        let paint = flags.paint(look.fill_none);
        let ink = look.ink(paint.fill, paint.stroke);
        let painted = look.shown && (paint.fill && !look.fill_clear || paint.stroke && look.line);
        let Some(rows) = merged.rows(res, sheet, key, budget) else { break };
        // Each path with the vertices it read from constructors.
        let mut paths: Vec<(Vec<P>, usize)> = Vec::new();
        let mut current: Vec<P> = Vec::new();
        let mut held = 0_usize;
        let mut each = rows.iter().enumerate().take(MAX_ROWS);
        while let Some((at, row)) = each.next() {
            let cell = |name: &str| row_number(worked, sheet, key, row, name);
            let kind = match shared.curves.follow(worked, (sheet, key), rows.get(at..).unwrap_or_default(), (&mut current, &mut held), size) {
                // The curve is in the path: nothing is left of its row, nor of the knots of a spline.
                Some(knots) => {
                    each.by_ref().take(knots).for_each(drop);
                    ""
                }
                None => row.row_type.as_deref().unwrap_or(""),
            };
            match kind {
                "MoveTo" | "RelMoveTo" => {
                    paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                    let (x, y) = (cell("X"), cell("Y"));
                    current.push(if kind == "RelMoveTo" { (x * width, y * height) } else { (x, y) });
                }
                // An arc of an ellipse whose axes lie along the shape's (angle 0), through a middle point `A`, `B`: walked, so that a round
                // end is round to the eye and to the pointer. At another angle it is followed by a straight piece like any other curve.
                "EllipticalArcTo" if cell("C").abs() < 1.0e-9 && !current.is_empty() => {
                    let from = current.last().copied().unwrap_or((0.0, 0.0));
                    current.extend(geom::elliptical_arc(from, (cell("A"), cell("B")), (cell("X"), cell("Y")), cell("D")));
                }
                _ if curves::ends_a_piece(kind) => {
                    // A polyline walks its own vertices on the way to where it ends.
                    if kind == "PolylineTo"
                        && let Some(polyline) = row_text(worked, sheet, key, row, "A").and_then(|text| shared.polylines.read(&text, &mut vertices))
                    {
                        let (sx, sy) = (if polyline.x_is_share { width } else { 1.0 }, if polyline.y_is_share { height } else { 1.0 });
                        held = held.saturating_add(polyline.points.len());
                        current.extend(polyline.points.iter().map(|(x, y)| (x * sx, y * sy)));
                    }
                    let (x, y) = (cell("X"), cell("Y"));
                    current.push(if kind.starts_with("Rel") { (x * width, y * height) } else { (x, y) });
                }
                "Ellipse" => {
                    paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                    paths.push((ellipse(cell("X"), cell("Y"), cell("A"), cell("D")), 0));
                }
                _ => {}
            }
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
        }
        paths.push((current, held));
        paths.retain(|(points, _)| !points.is_empty() && points.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
        let fills = fill::fills_of(&paths, look.shown && paint.fill);
        runs.extend(paths.into_iter().zip(fills).map(|((points, held), fill)| Run {
            points,
            painted,
            fill,
            ink,
            most: MAX_POINTS.saturating_add(held),
        }));
    }
    runs.iter_mut().for_each(|run| run.points.truncate(run.most));
    // Hidden for certain only when every section was looked at.
    Geometry { runs, all_hidden: !keys.is_empty() && keys.len() <= MAX_SECTIONS && shown == 0 }
}

/// The number the cell `name` of a geometry row holds: saved, or worked out for a cell with a formula and no saved value (on the row of the section `key`); 0 for a cell the row
/// does not hold and for one that is not a finite number.
fn row_number(worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, row: &diacraft_engine::doc::EffectiveRow<'_>, name: &str) -> f64 {
    row.cells
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .and_then(|(n, found)| {
            let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
            worked.number_of(sheet, &addr, found)
        })
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

/// The text of the cell `name` of a geometry row, read as [`row_number`] reads a number: saved, or worked out for a cell with a formula and no saved value. `None` for a cell the row
/// does not hold and one with no value. A saved text is borrowed, so a long one costs no copy.
fn row_text<'a>(
    worked: &Worked<'_>,
    sheet: &SheetRef,
    key: &SectionKey,
    row: &diacraft_engine::doc::EffectiveRow<'a>,
    name: &str,
) -> Option<Cow<'a, str>> {
    let (n, found) = row.cells.iter().find(|(n, _)| n.as_str() == name)?;
    // The address is made only for a cell that is a cache of a formula or has none: a cell read as saved costs no clone of the names.
    if found.needs_working_out() || found.inherits_formula_cache() {
        let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
        if worked.needs_working_out(sheet, &addr, found) {
            return worked.text_of(sheet, &addr, found).map(Cow::Owned);
        }
    }
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| Cow::Borrowed(v.text()))
}

/// What a click on the group at `sheet` picks: its `SelectMode`, found by inheritance, 1 when no cell gives one. A number that
/// is not 0 or 2 reads 1 (MS-VSDX treats 1 and 2 alike).
fn select_mode_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> u8 {
    let held = worked.number_at(res, sheet, &CellAddr::direct("SelectMode")).filter(|n| n.is_finite());
    match held.map(|n| n.round() as i64) {
        Some(0) => 0,
        Some(2) => 2,
        _ => 1,
    }
}

/// Whether the shape shows any text: its own, or when it has none its master shape's (the renderer's rule: an own text with nothing in it shows nothing, and the master's plays no part).
fn shows_text(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    let shows = |s: &Shape| !super::typing::text::shape_text(s).is_empty();
    if shape.text.is_some() {
        return shows(shape);
    }
    match res.master_step(at) {
        Ok(Some(step)) => res.shape(&step.shape).is_some_and(|master| shows(master)),
        _ => false,
    }
}

/// What the shape at `at` says, its own words or its master shape's, for a tile: `None` for one that shows none (`HideText`).
fn said(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> Option<Box<str>> {
    let words = if shape.text.is_some() {
        super::typing::text::shape_text(shape)
    } else {
        res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape).map(|master| super::typing::text::shape_text(master)))?
    };
    (!words.trim().is_empty()).then(|| words.chars().take(MAX_SAID.saturating_add(1)).collect::<String>().into_boxed_str())
}

/// The box the shape's picture is drawn in, in the shape's own frame, cut to the frame as the renderer clips it (`crates/render/src/painting/picture.rs` `draw_picture`): for a shape
/// that holds a picture (`ForeignData` with a picture, its own or its master's, on a `Foreign` shape or one with data of its own) whose frame and box have a size above 0 and
/// cells that are numbers. **A picture is met inside this box whatever the shape's geometry says** (an org chart position's picture member draws no frame of its own);
/// `None` for a shape that draws no picture.
fn picture_box(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, at: &ShapeRef, shape: &Shape, (w, h): (f64, f64)) -> Option<[P; 4]> {
    let holds = |s: &Shape| s.foreign.as_ref().is_some_and(|f| f.picture.is_some());
    let own = shape.foreign.is_some();
    if !(shape.kind == ShapeType::Foreign || own) {
        return None;
    }
    let pictured = if own { holds(shape) } else { matches!(res.master_step(at), Ok(Some(step)) if res.shape(&step.shape).is_some_and(|m| holds(m))) };
    if !pictured {
        return None;
    }
    // A cell that is no number reads 0, as the renderer reads it: a box of no size is no picture.
    let n = |name: &str| number(res, worked, sheet, name);
    let (iw, ih, ox, oy) = (n("ImgWidth"), n("ImgHeight"), n("ImgOffsetX"), n("ImgOffsetY"));
    if !(w > 0.0 && h > 0.0 && iw > 0.0 && ih > 0.0 && [w, h, iw, ih, ox, oy].iter().all(|v| v.is_finite())) {
        return None;
    }
    let (x0, y0, x1, y1) = (ox.max(0.0), oy.max(0.0), (ox + iw).min(w), (oy + ih).min(h));
    (x0 < x1 && y0 < y1).then_some([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// The text block of the shape `shape` at `at` on the page, in inches, when it shows text (the corners in the order of the block's own frame): the frame, with the flips of the groups
/// the shape is in (`groups` are their poses), by the engine's own rule ([`text_block_in_frame`]) and carried through the shape's pose and the groups' as its outline is. `None` for a shape that
/// shows no text, and for a block whose corners are not numbers.
fn text_block_of(reading: &Reading<'_>, at: &ShapeRef, shape: &Shape, pose: &Pose, groups: &[Pose]) -> Option<[P; 4]> {
    if !shows_text(reading.res, at, shape) {
        return None;
    }
    let flips = groups.iter().fold((false, false), |(x, y), group| (x != group.flip_x, y != group.flip_y));
    let corners = text_block_in_frame(reading.res, reading.worked, &SheetRef::Shape(at.clone()), pose, flips);
    let on_page = corners.map(|corner| inches(groups.iter().fold(pose.up(corner), |q, group| group.up(q)), reading.per_inch));
    on_page.iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some(on_page)
}

/// One shape as an item, and its own pose: `None` for a shape that is not drawn (deleted from its master, or a guide). The item holds the shape's own text block; a group's members' are added
/// by whoever reads the group ([`read_top`], and `below.rs` for its members).
fn read_item(reading: &Reading<'_>, place: &Place<'_>, shape: &Shape) -> Option<(Item, Pose)> {
    let (res, worked, page) = (reading.res, reading.worked, reading.page);
    if !items::is_drawn(shape) {
        return None;
    }
    reading.shared.asked.set(reading.shared.asked.get().saturating_add(1));
    crate::work::count(|w| w.scene_shapes_read += 1);
    let at = ShapeRef { owner: Owner::Page(page), path: place.path.clone() };
    let sheet = SheetRef::Shape(at.clone());
    let n = |name: &str| number(res, worked, &sheet, name);
    let pose = read_pose(res, worked, &sheet);
    let mut read = read::read_shape_parts(reading, place, shape, &pose, &at, &sheet);
    phase::pass_separator(reading, &sheet, &read.corners, &read.outline, &mut read.filled);
    let open_line = read::is_open_line(reading, shape, &read, &sheet);
    let all: Vec<P> =
        read.corners.iter().copied().chain(read.outline.iter().flatten().copied()).chain(read.ends.into_iter().flat_map(|(a, b)| [a, b])).collect();
    let bounds = bounds_of(&all)?;
    let words = words::words_of(reading, &sheet, &read);
    let item = Item {
        id: shape.id,
        kind: read.kind,
        is_group: read.is_group,
        corners: read.corners,
        frame: read.frame,
        turned: pose.is_turned_or_flipped(),
        in_turned_group: place.groups.iter().any(Pose::is_turned_or_flipped),
        rotate_locked: read::turn_locked(read.kind, &n),
        size_locks: read::size_locks(read.kind, &n),
        no_obj_handles: n("NoObjHandles") != 0.0 && !lanes::shows_handles(reading, place, &sheet),
        no_align_box: n("NoAlignBox") != 0.0,
        select_mode: if read.kind == Kind::Group { select_mode_of(res, worked, &sheet) } else { 1 },
        holds_members: read.of_members && n("DontMoveChildren") != 0.0,
        snap_members: !read.of_members || !is_set(res, &sheet, "IsSnapTarget") || n("IsSnapTarget") != 0.0,
        pin: read.pin,
        parent: place.parent,
        degrees: pose.angle.to_degrees(),
        open_line,
        outline: read.outline,
        painted: read.painted,
        filled: read.filled,
        more: words.solid.into_iter().collect(),
        inks: read.inks,
        fill_shows: Cell::new(None),
        dress: read.dress,
        said: if reading.all_members && !words::shows_no_words(reading, &at, shape, &sheet) { said(res, &at, shape) } else { None },
        hidden: read.hidden,
        own_blocks: usize::from(words.block.is_some()),
        text_blocks: words.block.into_iter().collect(),
        ends: read.ends,
        glue: [None, None],
        bounds,
        resizing: read::resizing(res, &sheet, &n, place.parent.is_some()),
    };
    Some((item, pose))
}

/// Appends `more` to `blocks` up to [`MAX_BLOCKS`].
fn add_blocks(blocks: &mut Vec<[P; 4]>, more: impl IntoIterator<Item = [P; 4]>) {
    let room = MAX_BLOCKS.saturating_sub(blocks.len());
    blocks.extend(more.into_iter().take(room));
}

/// The text blocks of the shapes below `group` (at `path`, with its own pose first among `groups`), at every depth, **without reading them as items**: the labels of a group are met whether or
/// not its members are read. At most [`MAX_GROUP_VISITS`] shapes are looked into, and no more than the page has left.
fn labels_below(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose]) -> Vec<[P; 4]> {
    let (mut out, page_left) = (Vec::new(), reading.shared.visits.get());
    let given = page_left.min(MAX_GROUP_VISITS);
    reading.shared.visits.set(given);
    blocks_below(reading, group, path, groups, &mut out);
    let looked = given.saturating_sub(reading.shared.visits.get());
    reading.shared.visits.set(page_left.saturating_sub(looked));
    reading.shared.asked.set(reading.shared.asked.get().saturating_add(looked));
    out
}

/// Appends to `out` the text blocks [`labels_below`] gives. Stops at [`MAX_GROUP_DEPTH`] levels, at [`MAX_BLOCKS`] blocks and when the visits are spent.
fn blocks_below(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose], out: &mut Vec<[P; 4]>) {
    if groups.len() > MAX_GROUP_DEPTH {
        return;
    }
    for (index, child) in group.children.iter().enumerate() {
        let visits = reading.shared.visits.get();
        if out.len() >= MAX_BLOCKS || visits == 0 {
            return;
        }
        reading.shared.visits.set(visits.saturating_sub(1));
        let Ok(at) = u32::try_from(index) else { continue };
        if !items::is_drawn(child) {
            continue;
        }
        let mut child_path = path.to_vec();
        child_path.push(at);
        let child_ref = ShapeRef { owner: Owner::Page(reading.page), path: child_path.clone() };
        let is_group = child.kind == ShapeType::Group;
        // The place of a shape that shows no text and holds none is not asked for.
        if !is_group && !shows_text(reading.res, &child_ref, child) {
            continue;
        }
        let pose = read_pose(reading.res, reading.worked, &SheetRef::Shape(child_ref.clone()));
        add_blocks(out, text_block_of(reading, &child_ref, child, &pose, groups));
        if is_group {
            let mut inner = vec![pose];
            inner.extend_from_slice(groups);
            blocks_below(reading, child, &child_path, &inner, out);
        }
    }
}

/// Reads the top-level shape `shape`, which is the shape at place `at` of the page: `None` for a shape that is not drawn. A group holds the text blocks of its members, at every depth, whether
/// or not the members are offered to the pointer.
fn read_top(reading: &Reading<'_>, shape: &Shape, at: u32) -> Option<Item> {
    let place = Place { path: vec![at], groups: &[], parent: None };
    let (mut item, pose) = read_item(reading, &place, shape)?;
    if item.kind == Kind::Group {
        add_blocks(&mut item.text_blocks, labels_below(reading, shape, &[at], &[pose]));
    }
    Some(item)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/edit/scene/hits.rs"]
mod hits;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/edit/scene/tests.rs"]
mod tests;
