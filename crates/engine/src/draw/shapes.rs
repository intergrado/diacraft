//! Shapes: drop an instance of a master, move, resize, delete. (The text of a shape is `text_edit`.)

pub mod guard_hold;

mod asked;
pub(in crate::draw) mod bound;
pub(super) mod deleted_part;
mod drop_phases;
pub(super) mod forget;
mod glued;
pub(crate) mod instance_links;
mod labels;
mod line_path;
mod move_plan;
mod moved;
mod placed;
mod resize;
mod taken_out;

pub use line_path::{drop_for_picture, routes_on_drop};
pub use resize::guarded_resize;
pub use taken_out::delete_shapes;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Shape, ShapeList, ShapeRef, ShapeType, SheetRef, Value,
};

use self::guard_hold::{Guarded, hold_moves, keeps};
use super::drop_scale::{self, Follow, Writes};
use super::move_lock::MoveLock;
use super::read::Reader;
use super::route::P;
use super::settle::settle;
use super::{Problem, Which, checked, page_mut, require_page, require_shape, scan, shape_mut, walkglue, write_cells};
use crate::stencil::{self, MasterSpec, Way};
pub(crate) use asked::{drop_asked, drop_picked, drop_shape_from};
pub(crate) use glued::{glued_connectors, is_held};
pub(crate) use line_path::LinePath;
pub(in crate::draw) use move_plan::MovePlan;
pub(crate) use moved::ShapesMoved;
pub(crate) use resize::{Sizing, resize_shape};
pub(in crate::draw) use resize::{kept_sizes, resize_cells};
pub(in crate::draw) use taken_out::delete_paths_with_callouts;
pub(crate) use taken_out::{delete_paths, delete_shapes_since};

/// The cells of a connector's frame and text block that a link whose master holds them itself takes from its master.
pub(crate) const LINK_FRAME: [&str; 13] =
    ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight"];

/// The five routed dynamic connector masters whose drop keeps the master's fill cell: an instance of one takes `FillPattern` from its master and
/// holds no cell of its own. The masters keep `FillPattern` 1 and their identities; a routed connector's geometry holds `NoFill` 1, so the page draws the same. Every other master keeps the drop
/// rule's No Fill.
const KEEPS_THE_MASTERS_FILL: [&str; 5] = [
    "brainstorming.dynamic-connector",
    "marketing.dynamic-connector",
    "gantt.dynamic-connector",
    "pert.dynamic-connector",
    "timeline.dynamic-connector",
];

/// What a drop made.
#[derive(Debug, Clone, PartialEq)]
pub struct DropInfo {
    /// The new shape's `ID` on the page.
    pub id: u32,
    /// The master's `ID` in the document.
    pub master: u32,
    pub name: String,
    /// The size the instance has: the master's, or beyond the range of eight of the page's drawing scale the master's times the ratio (`drop_scale.rs`).
    pub width: f64,
    pub height: f64,
    /// The ratio written as `DropOnPageScale` when the master was dropped beyond the range of eight; `None` when nothing was written.
    pub drop_scale: Option<f64>,
    /// Words for a ratio of scales that could not be used, when it could not (the master was dropped at its own size).
    pub note: Option<String>,
    /// Whether the master is page-sized (`page_sized.rs`): the shape then has the page's size and stands on its middle, whatever the place of the drop.
    pub page_sized: bool,
}

/// The highest `ID` on a page, nested shapes counted, as [`super::counted_ids::counted_highest`] answers it, and how many shapes it holds, no deeper than the model allows. Asked of the
/// index of the page's chunks that the session keeps ([`super::page_index`]), so that a drop reads the chunks an edit replaced and not the whole list.
pub(crate) fn page_stats(doc: &Document, page: u32) -> Option<(u32, usize)> {
    let top = &doc.page(page)?.shapes;
    Some(super::page_index::ask(|index| index.stats(top)))
}

/// The `ID`s of a shape and everything inside it.
pub(crate) fn subtree_ids(shape: &Shape) -> Vec<u32> {
    let mut out = vec![shape.id];
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&shape.children, 1)];
    while let Some((list, depth)) = stack.pop() {
        for member in list.iter() {
            crate::tally::draw::subtree_node();
            out.push(member.id);
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                stack.push((&member.children, depth + 1));
            }
        }
    }
    out
}

/// Drops an instance of `spec` centred at (`x`, `y`) on a page: the master is copied into the document if it is not there, and the
/// instance holds only its pin (what an instance can inherit it does not copy). The instance has the master's size, so
/// every inherited result is the master's own but for the few that read the place or the page ([`placed::settle`]). The new shape's `ID`
/// is the highest on the page plus 1; a caller that keeps the `ID`s it has given (the session does) uses [`drop_shape_above`].
pub fn drop_shape(doc: &mut Document, page: u32, spec: &MasterSpec, x: f64, y: f64) -> Result<DropInfo, Problem> {
    drop_shape_above(doc, page, spec, x, y, 0)
}

/// [`drop_shape`] with an `ID` above `above` as well as above every `ID` on the page: the highest `ID` the caller has given on the page
/// or that its baseline file holds (the session's **high-water mark**, `Session::id_floor`). An `ID` that was a shape's is then never a
/// new shape's, though the shape is gone: a formula that named it does not name the new one, and the writer does not meet a new shape where
/// the file had a picture.
pub fn drop_shape_above(doc: &mut Document, page: u32, spec: &MasterSpec, x: f64, y: f64, above: u32) -> Result<DropInfo, Problem> {
    drop_shape_following(doc, page, spec, (x, y), above, Follow::Page)
}

/// [`drop_shape_above`] that says whether the drop follows the page's drawing scale (`drop_scale.rs`): a master of another scale than the page's is scaled when it is dropped
/// beyond the range of eight ([`Follow::Page`], every drop), and not by Change Shape's trial instance ([`Follow::Never`]), which is not a drop on a page.
pub(crate) fn drop_shape_following(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    at: (f64, f64),
    above: u32,
    follow: Follow,
) -> Result<DropInfo, Problem> {
    drop_shape_from(doc, page, spec, at, above, follow, None)
}

/// [`drop_shape_from`] of the master that `way` finds. A drop on a page (not Change Shape's trial) puts the new shape on the layers the master names there
/// (`MasterSpec::layers_in`), in the same edit ([`super::layers::join_named`]); a layer passed over is said in the answer's note. A drop on a page of a page-sized master stands it on the page
/// ([`super::page_sized::stand`]).
fn drop_by(
    doc: &mut Document,
    page: u32,
    (spec, stencil): (&MasterSpec, Option<&str>),
    at: (f64, f64),
    above: u32,
    (follow, line): (Follow, LinePath),
    way: Way,
) -> Result<DropInfo, Problem> {
    let mut info = place_shape(doc, page, spec, at, above, (follow, line), way)?;
    if follow != Follow::Never {
        let passed = super::layers::join_named(doc, page, info.id, &spec.layers_in(stencil))?;
        stencil::join_page_data(doc, page, spec.page_data());
        super::page_sized::stand(doc, page, &mut info)?;
        // A component takes its tag's number, and a UML Node, Artifact, Deployment Spec or Component its page's next one.
        super::arrival_numbers::arrive(doc, page, &[info.id], true)?;
        drop_phases::arrived(doc, page, spec, &mut info)?;
        if !passed.is_empty() {
            let passed = passed.join("; ");
            info.note = Some(info.note.map_or_else(|| passed.clone(), |note| format!("{note}; {passed}")));
        }
    }
    Ok(info)
}

/// Makes the instance of [`drop_shape_from`], whatever kind of master it is.
fn place_shape(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    (x, y): (f64, f64),
    above: u32,
    (follow, line): (Follow, LinePath),
    way: Way,
) -> Result<DropInfo, Problem> {
    // A hidden pattern master is a fill or line pattern only, never a shape of the page (ours; the garden tiles): it is applied by `format.shape`.
    if spec.is_hidden()
        && let Some(pattern) = spec.pattern()
    {
        let key = if pattern.word() == "line" { "line_pattern_master" } else { "fill_pattern_master" }; // i18n: word = fill | line
        return Err(Problem::bad(format!("{} is a {} pattern, not a shape: give its id to format.shape as {key}", spec.name, pattern.word())));
    }
    let (x, y) = (checked("x", x)?, checked("y", y)?);
    require_page(doc, page)?;
    if spec.is_connector() {
        return drop_connector(doc, page, spec, (x, y), above, (follow, line), way);
    }
    // A group master (or one whose family's finisher gives it members) is dropped with a member for each member of the master, as a stencil file's group master is (`stencil/store/instance.rs`).
    if stencil::drops_as_group(spec, stencil::Units::of_page(doc, page)) {
        return stencil::drop_group_master(doc, page, spec, (x, y), above, follow, way);
    }
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if count >= MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let id = highest.max(above).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    // A master with a US and a metric size is the one of the units of the page it is dropped on.
    let units = stencil::Units::of_page(doc, page);
    let master = stencil::ensure_master_by(doc, spec, units, way)?;
    let mut shape = Shape::new(id);
    // The first instance on the page is the master's name alone (`names.rs`).
    let name = super::names::instance_name(doc, page, spec.name, id, None);
    super::names::set_name(&mut shape, Arc::clone(&name));
    shape.kind = ShapeType::Shape;
    shape.master = Some(master);
    let mut sheet = diacraft_doc::Sheet::default();
    for (cell, value) in [("PinX", x), ("PinY", y)] {
        sheet.cells.insert(diacraft_doc::CellName::new(cell), Cell::constant(Value::from_text(&stencil::number_text(value))).with_unit("IN"));
    }
    // A position of the Organization Chart Shapes keeps the text that shows its name and title (the shown form of a field lives in the text that holds it) and its marker.
    if let Some((text, marker)) = stencil::hooks::dressing(spec) {
        sheet.sections.push(Arc::new(marker));
        shape.text = Some(Arc::new(text));
    } else if let Some(text) = stencil::hooks::dropped_text(spec) {
        // A master whose text holds fields (`Dress`): the shown form of a field lives in the text that holds it.
        shape.text = Some(Arc::new(text));
    } else {
        // A text a family's finisher gave its master (a callout's placeholder) is the shape's own too, for the same reason.
        shape.text = master_text(doc, master);
    }
    // Beyond the range of eight of the page's drawing scale the instance keeps the master's size on paper (`drop_scale.rs`): its `DropOnPageScale`, `Width` and `Height`.
    let writes = Writes::of_shape(doc, page, master, follow);
    writes.put(&mut sheet);
    shape.sheet = Arc::new(sheet);
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.push_shape(Arc::new(shape));
    let scaled = placed::settle(doc, page, id, (x, y), &writes)?;
    let (width, height) = scaled.unwrap_or_else(|| spec.size_in(units));
    Ok(DropInfo { id, master, name: name.to_string(), width, height, drop_scale: writes.written, note: writes.note, page_sized: false })
}

/// The text of the master `master`'s own shape.
fn master_text(doc: &Document, master: u32) -> Option<Arc<diacraft_doc::Text>> {
    doc.master(master)?.shapes.get(0)?.text.clone()
}

/// Drops a one-dimensional master: its ends are the master's length apart, centred on (`x`, `y`) and level, or the master's own vector apart where its cells span one.
/// **The instance inherits the master's look** (its line ends, pattern, weight and route): the arrowhead the connector tool writes on a connector of its own is taken out,
/// so that the master's cells are what draws. A connector master is routed as any connector is. **A `Fixed1D` master is not routed**: it has no route marker and none of the route's own
/// geometry, so its geometry is the master's, stretched along the line as its ends move, and the master's `ShapeRouteStyle` 16 keeps a reroute from laying a path over it. One
/// whose frame reads its ends keeps that frame, text block and all. One whose master's shape is a group lists a member for each member of it (**GEN-1D-2**).
fn drop_connector(
    doc: &mut Document,
    page: u32,
    spec: &MasterSpec,
    xy: (f64, f64),
    above: u32,
    (follow, line): (Follow, LinePath),
    way: Way,
) -> Result<DropInfo, Problem> {
    let opened = drop_phases::master_of(doc, page, spec, way)?;
    let ends = drop_phases::ends(doc, page, spec, &opened, xy, above, (follow, line))?;
    let line = ends.line;
    let mut state = drop_phases::Drop {
        doc,
        page,
        spec,
        above,
        master: opened.master,
        height: opened.height,
        keeps_frame: ends.keeps_frame,
        scaling: ends.scaling,
        half: ends.half,
        before: ends.before,
        info_id: ends.info_id,
        at: ends.at,
        master_says_no_fill: ends.master_says_no_fill,
        own_text: ends.own_text,
    };
    let name = drop_phases::name(&mut state)?;
    drop_phases::text(&mut state)?;
    drop_phases::links(&mut state)?;
    drop_phases::splittable(&mut state)?;
    drop_phases::fill(&mut state)?;
    drop_phases::frame(&mut state)?;
    drop_phases::master_line(&mut state, line)?;
    drop_phases::readers(&mut state)?;
    drop_phases::factor(&mut state, &name)
}

/// Writes on the new instance `id` of `spec` what differs for it in the stencil `stencil` (`stencil/model/family.rs`): the cells the membership gives the instance, worked out with the
/// rest of the edit. → the size the instance has then, or `None` where nothing differs.
pub(crate) fn apply_membership(doc: &mut Document, page: u32, id: u32, stencil: &str, spec: &MasterSpec) -> Result<Option<(f64, f64)>, Problem> {
    let Some(change) = stencil::hooks::member_change(stencil, spec) else { return Ok(None) };
    let units = stencil::Units::of_page(doc, page);
    let before = doc.clone();
    let at = require_shape(doc, page, id)?;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the new shape went away"))?;
    change(spec, units, shape);
    settle(doc, &before, page, &[id], &[])?;
    let at = require_shape(doc, page, id)?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at);
    Ok(Some((reader.number(&sheet, "Width"), reader.number(&sheet, "Height"))))
}

/// Moves shapes by (`dx`, `dy`). A shape moves by its pin; a one-dimensional shape (a connector) moves its ends that are not glued, and
/// the glued ones stay where their targets hold them (**MOVE-1D**, ours: moving a glued end would break the glue). Connectors glued
/// to a moved shape follow by their formulas and are rerouted.
///
/// (`dx`, `dy`) is a distance on the page. A member of a group has its pin in the group's frame, which is the page's only for a group that is
/// not turned or flipped, so the distance is carried into the frame of the shape's parent first.
///
/// → how many of the shapes named moved: a connector whose two ends are glued has no end of its own to move (it follows its shapes), and when
/// nothing moves the document is not touched, so that the caller can leave it as it was.
pub fn move_shapes(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<usize, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    let ids: BTreeSet<u32> = ids.iter().copied().collect();
    let moves: Vec<(u32, P)> = ids.into_iter().map(|id| (id, (dx, dy))).collect();
    move_each(doc, page, &moves)
}

/// [`move_shapes`] for a move a person asks for (`shape.move`): a shape named or following goes no further than its move locks and guards let it, a kept cell
/// (its pin, or an end of a line that is not glued, MOVE-1D) is not written and is named in the answer, where [`move_shapes`] refuses the whole
/// move. A follower on a locked layer refuses it, in the words that name its layer.
pub(crate) fn move_shapes_held(doc: &mut Document, page: u32, ids: &[u32], dx: f64, dy: f64) -> Result<ShapesMoved, Problem> {
    let (dx, dy) = (checked("dx", dx)?, checked("dy", dy)?);
    let MovePlan { paths, named, locks, locked, guarded } = MovePlan::of(doc, page, ids, (dx, dy))?;
    let moved = move_planned(doc, page, &paths, named, &locks)?;
    Ok(ShapesMoved { moved, guarded, locked })
}

/// [`move_shapes`] with a distance of its own for each shape (`shape.align`): each `(id, (dx, dy))` moves that shape by that distance
/// on the page, by the same rules (**MOVE-1D**), and the document is recalculated and the connectors routed once. A shape
/// named twice moves twice.
pub(crate) fn move_each(doc: &mut Document, page: u32, moves: &[(u32, P)]) -> Result<usize, Problem> {
    move_each_with(doc, page, moves, false).map(|done| done.moved.len())
}

/// [`move_each`] for a move a person asks for (`shape.align`): a shape named goes no further than its move locks let it. → the shapes that moved, and the shapes
/// the locks held.
pub(super) fn move_each_held(doc: &mut Document, page: u32, moves: &[(u32, P)]) -> Result<ShapesMoved, Problem> {
    move_each_with(doc, page, moves, true)
}

fn move_each_with(doc: &mut Document, page: u32, moves: &[(u32, P)], held: bool) -> Result<ShapesMoved, Problem> {
    // Found in one walk of the page, where a search for each walks the page from its top for each; each move is checked in its order.
    let named = scan::Named::of(doc, page, moves.iter().map(|(id, _)| *id))?;
    let mut paths: Vec<(u32, ShapeRef, P)> = Vec::with_capacity(moves.len());
    for (id, d) in moves {
        paths.push((*id, named.require(*id)?, (checked("dx", d.0)?, checked("dy", d.1)?)));
    }
    let (mut locks, mut locked, mut guarded) = (Vec::new(), Vec::new(), Guarded::default());
    let named = paths.len();
    // The callouts tied to the shapes moved go with them, by the same distance (`callouts/following.rs`), and so do a container's members, which a person's move holds by their own locks;
    // they are not counted among the shapes moved. Their places come with them, found by the one walk of the page that finding them costs, so none is searched for again.
    if held {
        (locks, locked) = super::move_lock::hold_named(doc, &mut paths);
        guarded = hold_moves(doc, page, &mut paths, &mut locks);
        let follow = super::callouts::followers_held(doc, page, &paths, &HashSet::new())?;
        guarded.merge(follow.guarded);
        paths.extend(follow.shapes);
        locks.extend(follow.locks);
    } else {
        paths.extend(super::callouts::followers(doc, page, &paths)?);
    }
    let moved = move_planned(doc, page, &paths, named, &locks)?;
    Ok(ShapesMoved { moved, guarded, locked })
}

/// [`move_each`] for shapes found already, each with its place and its distance, of which the first `named` are the answer. `locks` are their move locks, in the same order
/// (`move_lock::hold_named`, `callouts::followers_held`; none for a layout): a cell of an axis a lock holds is not written.
pub(super) fn move_planned(
    doc: &mut Document,
    page: u32,
    paths: &[(u32, ShapeRef, P)],
    named: usize,
    locks: &[MoveLock],
) -> Result<Vec<u32>, Problem> {
    let before = doc.clone();
    let (moved, written) = write_moves_counting(doc, page, paths, named, locks)?;
    if !written {
        return Ok(Vec::new());
    }
    let touched: Vec<u32> = paths.iter().map(|(id, _, _)| *id).collect::<BTreeSet<u32>>().into_iter().collect();
    settle(doc, &before, page, &touched, &[])?;
    Ok(moved)
}

/// Writes the cells that move the shapes `paths` (each with its place and its distance on the page, by the rules of **MOVE-1D**) and **nothing else**: the caller
/// settles the page (`draw::settle`) once for all it changed. `locks` are as in [`move_planned`]. → how many shapes were written.
pub(super) fn write_moves(doc: &mut Document, page: u32, paths: &[(u32, ShapeRef, P)], locks: &[MoveLock]) -> Result<usize, Problem> {
    Ok(write_moves_counting(doc, page, paths, paths.len(), locks)?.0.len())
}

/// [`write_moves`], giving the shapes among the first `named` that moved, and saying whether any cell was written. A shape that `locks` holds (by its place in `paths`) has the cells of a held
/// axis left as they are (the distance was held already, and a cell not written keeps its formula).
fn write_moves_counting(
    doc: &mut Document,
    page: u32,
    paths: &[(u32, ShapeRef, P)],
    named: usize,
    locks: &[MoveLock],
) -> Result<(Vec<u32>, bool), Problem> {
    let mut plan: Vec<(SheetRef, &'static str, f64)> = Vec::new();
    let mut moved: Vec<u32> = Vec::new();
    {
        for (_, _, d) in paths {
            checked("dx", d.0)?;
            checked("dy", d.1)?;
        }
        let carried = crate::draw::floorplan::carried_moves(doc, paths, labels::co_moved_labels(doc, page, paths)?);
        let reader = Reader::new(doc);
        for (k, (id, at, d)) in paths.iter().enumerate() {
            let sheet = SheetRef::Shape(at.clone());
            let lock = locks.get(k).copied().unwrap_or(MoveLock::NONE);
            let (dx, dy) = lock.hold(reader.vector_from_page(at, *d)).0;
            let planned = plan.len();
            // A move by nothing (a nudge of 0, an align that finds the shape in line) writes nothing: it would only put the numbers the cells hold in them again (and take a formula out
            // of them), and the shape is not counted among those moved.
            if dx == 0.0 && dy == 0.0 {
                continue;
            }
            if carried.contains(&k) {
                moved.extend((k < named).then_some(*id));
                continue;
            }
            // A shape with an entry in `locks` is one a person moves: a cell its guard keeps is left as it is; a layout's move is refused by it.
            let person = locks.get(k).is_some();
            for (x_cell, y_cell) in moved_cells(doc, page, &reader, *id, &sheet) {
                if !lock.x && !(person && keeps(&reader, &sheet, x_cell)) {
                    plan.push((sheet.clone(), x_cell, reader.number(&sheet, x_cell) + dx));
                }
                if !lock.y && !(person && keeps(&reader, &sheet, y_cell)) {
                    plan.push((sheet.clone(), y_cell, reader.number(&sheet, y_cell) + dy));
                }
            }
            if k < named && plan.len() > planned {
                moved.push(*id);
            }
        }
    }
    if plan.is_empty() {
        return Ok((Vec::new(), false));
    }
    crate::draw::pen::oned::write_planned(doc, plan)?;
    Ok((moved, true))
}

/// The pairs of cells a move of the shape `id` (at `sheet`) writes, each moved by the distance on its axis: its pin, or for a one-dimensional shape the ends that are not glued
/// (**MOVE-1D**).
pub(in crate::draw) fn moved_cells(doc: &Document, page: u32, reader: &Reader<'_>, id: u32, sheet: &SheetRef) -> Vec<(&'static str, &'static str)> {
    if !reader.is_one_d(sheet) {
        return vec![("PinX", "PinY")];
    }
    let glued =
        |from_cell: &str| doc.page(page).is_some_and(|p| p.connects.iter().any(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(from_cell)));
    [("BeginX", "BeginY"), ("EndX", "EndY")].into_iter().filter(|(x_cell, _)| !glued(x_cell)).collect()
}

/// What a cell directly under `sheet` works out to now, if it is a number.
pub(super) fn evaluate_number(doc: &Document, sheet: &SheetRef, name: &str) -> Option<f64> {
    super::read::evaluate_cell(doc, sheet, CellAddr::direct(name))
}

/// The `ID`s of `gone` (those of the shapes at `paths` and of everything inside them) whose first shape on the page, in document order, is one of them: what
/// a `Connect` row or a reference that names the `ID` finds. On a page whose `ID`s are all different that is every one of `gone`.
pub(super) fn named_by(doc: &Document, page: u32, paths: &[Vec<u32>], gone: &BTreeSet<u32>) -> Result<BTreeSet<u32>, Problem> {
    let wanted: HashSet<u32> = gone.iter().copied().collect();
    let found = scan::scan(doc, page, &wanted)?;
    // A shape is one of those taken out when a path of theirs is the start of its own: its depth's worth of lookups, whatever the number of paths.
    let taken: HashSet<&[u32]> = paths.iter().map(Vec::as_slice).collect();
    let inside = |at: &ShapeRef| (1..=at.path.len()).any(|k| at.path.get(..k).is_some_and(|start| taken.contains(start)));
    Ok(gone.iter().copied().filter(|id| found.found.get(id).is_some_and(inside)).collect())
}

/// The connectors outside `gone` glued to a shape inside it, each end made a plain point where it is. → their `ID`s.
///
/// The connectors are found in **one walk of the page** (`scan::scan`), not by a search from the top of the page for each `Connect` row, which was
/// the product of the rows and the shapes (500,000 connectors glued to one group is about 1e11 visits).
pub(super) fn unglue_connectors(doc: &mut Document, page: u32, gone: &BTreeSet<u32>) -> Result<Vec<u32>, Problem> {
    let Some(p) = doc.page(page) else { return Ok(Vec::new()) };
    let rows: Vec<(&diacraft_doc::Connect, (&'static str, &'static str))> = p
        .connects
        .iter()
        .filter(|c| gone.contains(&c.to_sheet) && !gone.contains(&c.from_sheet))
        .filter_map(|c| Some((c, end_cells(c.from_cell.as_deref())?)))
        .collect();
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let wanted: HashSet<u32> = rows.iter().map(|(c, _)| c.from_sheet).collect();
    let found = scan::scan(doc, page, &wanted)?;
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::with_capacity(rows.len() * 2);
    let mut ids: BTreeSet<u32> = BTreeSet::new();
    {
        let reader = Reader::new(doc);
        for (c, (x_cell, y_cell)) in rows {
            let Some(at) = found.found.get(&c.from_sheet) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            for name in [x_cell, y_cell] {
                let value = reader.number(&sheet, name);
                writes.push((
                    sheet.clone(),
                    CellAddr::direct(name),
                    CellEdit::Cell(Cell::constant(Value::from_text(&stencil::number_text(value))).with_unit("IN")),
                ));
            }
            // The trigger of an end glued to the whole of the shape that goes names it: the application writes `_XFTRIGGER(REF())` for a shape that is gone.
            let which = if x_cell == "BeginX" { Which::Begin } else { Which::End };
            let trigger = walkglue::trigger_name(which);
            if let Some(cell) =
                doc.shape(at).and_then(|shape| shape.sheet.cell(trigger)).and_then(|cell| walkglue::trigger_after_delete(cell, c.to_sheet))
            {
                writes.push((sheet, CellAddr::direct(trigger), CellEdit::Cell(cell)));
            }
            ids.insert(c.from_sheet);
        }
    }
    write_cells(doc, writes)?;
    Ok(ids.into_iter().collect())
}

/// The two cells of the end a `Connect` row's `FromCell` names.
pub(super) fn end_cells(from_cell: Option<&str>) -> Option<(&'static str, &'static str)> {
    match from_cell {
        Some("BeginX") | Some("BeginY") => Some(("BeginX", "BeginY")),
        Some("EndX") | Some("EndY") => Some(("EndX", "EndY")),
        _ => None,
    }
}

/// Takes the shape at `path` out of its parent.
pub(super) fn remove_at(doc: &mut Document, page: u32, path: &[u32]) {
    let Some((last, parent)) = path.split_last() else { return };
    let Ok(last) = usize::try_from(*last) else { return };
    if parent.is_empty() {
        if let Some(p) = page_mut(doc, page) {
            p.remove_shape(last);
        }
    } else if let Some(shape) = shape_mut(doc, page, parent) {
        shape.remove_member(last);
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/shapes/tests.rs"]
mod tests;
