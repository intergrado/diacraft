//! A command's work on the document: the originals go by the engine's own delete (Offset keeps them), the produced shapes are put
//! at the front of the container, what reads them is calculated, and for Fit Curve the geometry and the frame of the shapes are changed in place.
//!
//! Nothing here keeps its own copy of the rules for glue, guides or jumps: [`delete_originals`] (the engine's `delete_paths`) settles them (a connector glued to a shape that goes
//! keeps that end where it is, unglued, and its `Connect` row goes), which is R14. The caller (`Session::edit`) works on a copy of the document, so a refusal at
//! any step leaves it as it was, and a success is one undo step.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{CellName, Document, MAX_SECTIONS_PER_SHEET, MAX_SHAPES_PER_PAGE, Section, Shape, ShapeRef, Sheet, SheetRef};
use kurbo::{Affine, Point, Rect, Vec2};

use super::operand::{self, Operand, Picked};
use super::piece::{self, Piece};
use super::pieces::{moved, pieces};
use super::rows::{self, Flags, Frame};
use super::runs::{Run, runs_of};
use super::{Args, Budget, MAX_LOOK_UNITS, MAX_PRODUCED, MAX_REACH, MAX_WORK_EXTENT, MERGE, Op, fit, group, look, offset, ops};
use crate::draw::shapes::{delete_paths, subtree_ids};
use crate::draw::{Pose, Problem, Reader, page_mut, require_page, settle, shape_mut, write_length};

/// What a command did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Made {
    /// The `ID`s of the shapes it made, in the order of the drawing (the last frontmost, SHAPEOPS-ORDER).
    pub produced: Vec<u32>,
    /// The `ID`s of the shapes it deleted.
    pub deleted: Vec<u32>,
    /// The `ID`s of the shapes it changed in place: Fit Curve's, those whose geometry the fit made smaller.
    pub changed: Vec<u32>,
    /// The `ID`s of the shapes Fit Curve **left as they were** though they hold something to fit (a section of more than two rows): the tolerance was too tight for the fit to
    /// make any of them smaller, or the library gave up on them (its work for a command is bounded, and past it the rest stays as it was). Empty for the others, and for a
    /// tolerance of 0, which asks for an exact match and changes nothing by design.
    pub not_fitted: Vec<u32>,
    /// How many shapes of groups went with them though they drew nothing to work on.
    pub without_path: usize,
    /// The notes for the containers on a locked layer that a produced shape passed over.
    pub notes: Vec<String>,
}

// ---- the new shapes -------------------------------------------------------------------------------------------------------------

/// A piece to make with the map from the frame it is in to the container's, and the operand whose formatting it takes: the first for every command but Offset, whose copies
/// each follow their own original.
struct Planned {
    piece: Piece,
    from_work: Affine,
    look_of: usize,
}

/// What one operand's formatting gives the shapes made of it: its look, and its sections held once (`Arc`s) for all the shapes made.
struct Looks {
    look: look::Look,
    shared: Vec<Arc<Section>>,
    /// What each shape made of it holds of the look and of its frame (the cells and the rows of the sections), as `MAX_LOOK_UNITS` counts.
    per_shape: usize,
}

/// What a shape changed in place needs to know before its geometry is replaced: the frame the new geometry is written in, whether that is the shape's own, and the
/// shape's pose as it was.
struct Prior {
    keep_frame: bool,
    frame: Frame,
    pose: Pose,
}

/// One shape whose geometry is replaced in place: where it is now, the sections replaced and the `count` that take their place, made by `make` (its place among the new
/// ones, its `IX` and the frame they are written in), and what [`prior`] found.
struct Change<'a> {
    id: u32,
    at: ShapeRef,
    replaced: BTreeSet<u32>,
    prior: Prior,
    count: usize,
    make: Make<'a>,
}

/// Where the runs of one section are among the runs of the command.
struct Candidate {
    /// The operand and the place of the section among its sections.
    operand: usize,
    section: usize,
    ix: u32,
    /// The runs of the section: from `first`, `count` of them.
    first: usize,
    count: usize,
}

/// What makes a new section of a shape changed in place: its place among the new ones, its `IX` and the frame it is written in.
type Make<'a> = Box<dyn Fn(usize, u32, &Frame) -> Section + 'a>;

/// Whether the command may run on these shapes, and if not why not in words: everything `run` checks before it builds anything, and the reading of
/// each shape's geometry that says whether it has a path and a fill area (for Offset and Fit Curve, which need only a path, a scan of the types of the rows). The document is
/// not changed. It costs what reading the shapes costs, so a window asks it for a selection and not for each frame.
pub fn check(doc: &Document, page: u32, op: Op, ids: &[u32]) -> Result<(), String> {
    require_page(doc, page).map_err(|p| p.message)?;
    // Pictures count: a person is asked before the command runs, and a program's call without `drop_pictures` is refused by the command itself.
    let picked = operand::validate(doc, page, op, ids, true).map_err(|p| p.message)?;
    if matches!(op, Op::Offset | Op::FitCurve) {
        // These two need no fill area, only a shown path in each shape, which the row types tell: the shapes are not built.
        return operand::check_paths(doc, op, &picked, &mut Budget::new()).map_err(|p| p.message);
    }
    operand::read(doc, op, &picked, &mut Budget::new()).map(|_| ()).map_err(|p| p.message)
}

/// Runs the operation on the shapes `ids` of a page, the first named being the first shape, with no arguments: for the seven that take none. The new shapes' `ID`s
/// are above `above` and above every `ID` on the page. A refusal is a [`Problem`] and the document may then be half changed: the caller works on a copy.
pub fn run(doc: &mut Document, page: u32, op: Op, ids: &[u32], above: u32) -> Result<Made, Problem> {
    run_with(doc, page, op, ids, above, &Args::default())
}

/// [`run`] with the arguments of Offset (the distance) and of Fit Curve (the tolerance and the flags), which are refused in words when they are not ones the
/// command can run with (`Args::check`).
pub fn run_with(doc: &mut Document, page: u32, op: Op, ids: &[u32], above: u32, args: &Args) -> Result<Made, Problem> {
    require_page(doc, page)?;
    args.check(op)?;
    let picked = operand::validate(doc, page, op, ids, args.drop_pictures)?;
    let operands = operand::read(doc, op, &picked, &mut Budget::new())?;
    // Fit Curve is given what the cells hold as it is; Offset works on each section near its own origin and checks its size there.
    if op == Op::FitCurve {
        check_reach(op, &operands)?;
    }
    match op {
        Op::FitCurve => fit_curve(doc, page, &operands, args),
        Op::Union | Op::Combine | Op::Fragment | Op::Intersect | Op::Join | Op::Trim | Op::Offset | Op::Subtract => {
            build(doc, page, op, &picked, &operands, above, args)
        }
    }
}

/// Refuses shapes that cover more than [`MAX_REACH`] in the cells' own units, in words: a shape that large is past what the sweep, and the numbers the rows are written in,
/// take.
fn check_reach(op: Op, operands: &[Operand]) -> Result<(), Problem> {
    let all = operands.iter().flat_map(|o| o.sections.iter().map(|s| &s.stroke));
    if let Some(rect) = ops::bounds(all)
        && rect.width().max(rect.height()) > MAX_REACH
    {
        return Err(Problem::failed(format!(
            "{} cannot work on shapes that cover more than {MAX_REACH} (the paths are too large for the path library)",
            op.name()
        )));
    }
    Ok(())
}

/// Whether the rectangle is a box: its corner and its sides are numbers (a box of paths of 1E308 apart has a side that overflows).
fn is_box(rect: &Rect) -> bool {
    rect.x0.is_finite() && rect.y0.is_finite() && rect.width().is_finite() && rect.height().is_finite()
}

/// The piece that holds `runs`, a section for each, in the box that holds them: `None` when they hold nothing (a point, or paths shorter than [`MERGE`]);
/// a number that is not finite, in a run or in the box (it overflows), is refused in words. A closed run takes the fill (`NoFill` 0) and an open one does not.
fn piece_of_runs(runs: &[Run]) -> Result<Option<Piece>, Problem> {
    let runs: Vec<&Run> = runs.iter().filter(|r| !r.segs.is_empty()).collect();
    if !runs.iter().all(|r| r.is_finite()) {
        return Err(Problem::failed("a result has a number that is not finite"));
    }
    let Some(rect) = runs.iter().map(|r| r.bounds()).reduce(|a, b| a.union(b)) else { return Ok(None) };
    if !is_box(&rect) {
        return Err(Problem::failed("a result is too large for its box to be a number"));
    }
    if rect.width().hypot(rect.height()) <= MERGE {
        return Ok(None);
    }
    if runs.len() > MAX_SECTIONS_PER_SHEET {
        return Err(Problem::failed(format!("the result has {} paths, and a shape holds at most {MAX_SECTIONS_PER_SHEET} sections", runs.len())));
    }
    let frame = Frame::of(rect);
    let sections =
        runs.iter().enumerate().map(|(i, run)| rows::section_of_run(run, &frame, u32::try_from(i).unwrap_or(u32::MAX), !run.closed())).collect();
    Ok(Some(Piece::boxed(sections, frame)))
}

/// Offset's shapes: for each shown section of each operand, the shape of its outer or left side and the shape of its inner or right side, each taking its own
/// original's formatting. Each section is worked on near its own origin, so that what the library does (its sweep's tolerance is the same wherever a shape is) is the same
/// wherever the shape is, and its piece carries the map back. The reach of every section is checked before the first library call.
fn offset_pieces(operands: &[Operand], args: &Args) -> Result<Vec<Planned>, Problem> {
    let too_many = || Problem::failed(format!("Offset would make more than {MAX_PRODUCED} shapes, and a command makes at most {MAX_PRODUCED}"));
    let mut sections: Vec<(usize, Vec2, Vec<Run>)> = Vec::new();
    for (k, operand) in operands.iter().enumerate() {
        for section in &operand.sections {
            let Some(rect) = ops::bounds(std::iter::once(&section.stroke)) else { continue };
            let reach = rect.width().max(rect.height()) / 2.0 + 2.0 * args.distance;
            if reach.is_nan() || reach > MAX_WORK_EXTENT {
                return Err(Problem::failed(format!(
                    "Offset cannot work on paths that cover more than {MAX_WORK_EXTENT} once the distance is added (half the size of a path and twice the distance must come to no more: the paths are too large for the path library)"
                )));
            }
            let origin = rect.center().to_vec2();
            let runs = runs_of(&moved(section.stroke.clone(), Affine::translate(-origin)));
            if !runs.is_empty() {
                sections.push((k, origin, runs));
            }
        }
    }
    // A side of a section is one shape with a section for each of its paths: more paths than a shape holds sections are refused before any library work is done for them.
    if let Some((_, _, runs)) = sections.iter().find(|(_, _, runs)| runs.len() > MAX_SECTIONS_PER_SHEET) {
        return Err(Problem::failed(format!("the result has {} paths, and a shape holds at most {MAX_SECTIONS_PER_SHEET} sections", runs.len())));
    }
    // The library's sweep work for the command is one limit, shared among the calls it makes (`offset::Meter`).
    let meter = offset::Meter::of(sections.iter().map(|(_, _, runs)| runs.as_slice()));
    let mut planned: Vec<Planned> = Vec::new();
    for (k, origin, runs) in &sections {
        let sides = offset::sides(runs, args.distance, &meter)?;
        for side in [sides.first, sides.second] {
            if let Some(piece) = piece_of_runs(&side)?.map(|piece| piece.line_of_copy(runs, &side)) {
                if planned.len() >= MAX_PRODUCED {
                    return Err(too_many());
                }
                planned.push(Planned { piece, from_work: Affine::translate(*origin), look_of: *k });
            }
        }
    }
    if planned.is_empty() {
        return Err(Problem::failed("no copy of the shapes is left a distance away: nothing is made"));
    }
    Ok(planned)
}

/// The look of the operand `at`, ready for the shapes made of it: the text only where the command gives it, the formulas that name what a made shape lacks frozen
/// to their values, Offset's `FillPattern` 0, and for a command that makes one shape the ties of the operand's containers and lists (SHAPEOPS-CONTAINERS).
fn looks_of(reader: &Reader<'_>, op: Op, at: &ShapeRef, ties: bool, lines: bool) -> Result<Looks, Problem> {
    let mut look = look::capture(reader, at, op.gives_text())?;
    if op == Op::Offset {
        // An offset's copy has no fill, written here so that a style it is linked to cannot bring one back.
        look.cells.retain(|(name, _)| name.as_str() != "FillPattern");
        look.cells.push((CellName::new("FillPattern"), rows::plain(0.0)));
    }
    let mut have = piece::frame_names(lines);
    have.extend(look.cells.iter().map(|(name, _)| name.clone()));
    look::freeze_unportable(&mut look.cells, &mut look.sections, &have);
    // The ties name other shapes by `Sheet.<id>!`, which is what they are for, so they are added after the formulas that would be frozen for it.
    if ties && let Some(carried) = look.ties.take() {
        look.cells.push((CellName::new("Relationships"), carried));
    }
    let shared: Vec<Arc<Section>> = std::mem::take(&mut look.sections).into_iter().map(Arc::new).collect();
    let in_sections = shared.iter().fold(0_usize, |sum, section| sum.saturating_add(look::section_units(section)));
    let per_shape = in_sections.saturating_add(look.cells.len()).saturating_add(piece::frame_cell_count());
    Ok(Looks { look, shared, per_shape })
}

fn build(doc: &mut Document, page: u32, op: Op, picked: &Picked, operands: &[Operand], above: u32, args: &Args) -> Result<Made, Problem> {
    let planned: Vec<Planned> = if op == Op::Offset {
        offset_pieces(operands, args)?
    } else {
        // The working frame: the container's coordinates, moved so that the middle of everything worked on is at the origin. A small shape far out is then as easy to
        // sweep as one near the origin, and the library's tolerance does not grow with the distance.
        let all = operands.iter().flat_map(|o| o.sections.iter().flat_map(|s| [&s.stroke, &s.fill]));
        let rect = ops::bounds(all).ok_or_else(|| Problem::failed("the shapes have no geometry"))?;
        let to_work = Affine::translate(Vec2::new(-rect.center().x, -rect.center().y));
        let from_work = to_work.inverse();
        pieces(op, operands, to_work)?.into_iter().map(|piece| Planned { piece, from_work, look_of: 0 }).collect()
    };
    // A command that makes one shape puts it where the first shape was in containers and lists (SHAPEOPS-CONTAINERS). The shapes of one that makes many, and the copies of Offset,
    // which keeps its originals where they are, join what they are made inside.
    let one_shape = planned.len() == 1 && op != Op::Offset;
    let lines = planned.iter().any(|p| p.piece.has_ends());
    let reader = Reader::new(doc);
    let mut looks: BTreeMap<usize, Looks> = BTreeMap::new();
    for plan in &planned {
        if let std::collections::btree_map::Entry::Vacant(place) = looks.entry(plan.look_of) {
            let operand = operands.get(plan.look_of).ok_or_else(|| Problem::failed("there are no shapes"))?;
            // The look and the words are those of the first shape's own sheet, which a group has its own. Offset's copies take each member's look.
            let at = picked.shapes.first().map(|(_, at)| at).filter(|_| op != Op::Offset).unwrap_or(&operand.at);
            place.insert(looks_of(&reader, op, at, one_shape, lines)?);
        }
    }
    // What each shape made holds of the formatting it takes and of its frame is charged before any is built: the cells it is given (the original's own and the frame's)
    // and the rows and cells of the look's sections, which every shape shares in memory and a file written from the drawing writes for each. What it comes to times the
    // shapes, past `MAX_LOOK_UNITS`, is refused in words.
    let mut total = 0_usize;
    for (k, held) in &looks {
        let made_of_it = planned.iter().filter(|p| p.look_of == *k).count();
        total = total.saturating_add(held.per_shape.saturating_mul(made_of_it));
    }
    if total > MAX_LOOK_UNITS {
        return Err(match looks.values().next() {
            Some(held) if looks.len() == 1 => Problem::failed(format!(
                "the first shape's formatting holds {} cells and rows with the frame each shape is given, and {} shapes would each hold them: a command writes at most {MAX_LOOK_UNITS} in all",
                held.per_shape,
                planned.len()
            )),
            _ => Problem::failed(format!(
                "the formatting of the shapes holds {total} cells and rows with the frames of the {} shapes made, and a command writes at most {MAX_LOOK_UNITS} in all",
                planned.len()
            )),
        });
    }
    let gone: Vec<&(u32, ShapeRef)> = picked.shapes.iter().filter(|_| op.deletes()).collect();
    let deleted: Vec<u32> = gone.iter().map(|(id, _)| *id).collect();
    if picked.scan.count.saturating_sub(deleted.len()).saturating_add(planned.len()) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
    }
    let mut next = picked.scan.highest.max(above);
    let mut shapes = Vec::with_capacity(planned.len());
    let mut produced = Vec::with_capacity(planned.len());
    for Planned { piece, from_work, look_of } in planned {
        let held = looks.get(&look_of).ok_or_else(|| Problem::failed("a look went missing"))?;
        next = next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
        produced.push(next);
        shapes.push(piece.into_shape(next, &held.look, &held.shared, from_work));
    }
    // The originals go by the engine's delete, which takes out every tie to them: the one shape made has taken the first one's place in containers and lists before.
    if let ([id], [(first, _), ..], true) = (produced.as_slice(), picked.shapes.as_slice(), one_shape) {
        super::ties::retarget(doc, page, *first, *id)?;
    }
    if !gone.is_empty() {
        delete_originals(doc, page, gone.iter().copied())?;
    }
    let before = doc.clone();
    append(doc, page, &picked.parent, shapes)?;
    settle(doc, &before, page, &produced, &[])?;
    // A shape operation that makes many shapes, and Offset's copies, join the containers they are made inside as a drop does; one shape takes the first
    // shape's places instead.
    let mut notes = Vec::new();
    if picked.parent.is_empty() && !one_shape {
        let (_fitted, passed) = crate::draw::container::arrive_made(doc, page, &produced, crate::snap::DEFAULT_ZOOM)?;
        notes.extend(passed);
    }
    let without_path = if op == Op::Offset { 0 } else { group::without_path(picked, operands) };
    Ok(Made { produced, deleted, changed: Vec::new(), not_fitted: Vec::new(), without_path, notes })
}

/// Deletes the shapes `found` by the engine's delete, at the places the one walk of the page found them: a search of the page for each of up to
/// 4,096 shapes would be the product of the shapes and the page. A group takes what is inside it, and the delete is told of each of those too, so that
/// nothing stays glued or tied to a member that is gone.
fn delete_originals<'a>(doc: &mut Document, page: u32, found: impl Iterator<Item = &'a (u32, ShapeRef)>) -> Result<(), Problem> {
    let (mut paths, mut gone) = (Vec::new(), BTreeSet::new());
    for (_, at) in found {
        if let Some(shape) = doc.shape(at) {
            gone.extend(subtree_ids(shape));
        }
        paths.push(at.path.clone());
    }
    delete_paths(doc, page, paths, &gone)
}

/// Puts shapes at the front of their container: at the end of the page's list, or of a group's members.
fn append(doc: &mut Document, page: u32, parent: &[u32], shapes: Vec<Shape>) -> Result<(), Problem> {
    if parent.is_empty() {
        let list = &mut page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.shapes;
        shapes.into_iter().for_each(|shape| list.push(Arc::new(shape)));
    } else {
        let list = &mut shape_mut(doc, page, parent).ok_or_else(|| Problem::failed("the group went away"))?.children;
        shapes.into_iter().for_each(|shape| list.push(Arc::new(shape)));
    }
    Ok(())
}

/// The `IX` of the `Geometry` sections of a sheet that are not deleted.
fn geometry_ixs(sheet: &Sheet, with_deleted: bool) -> BTreeSet<u32> {
    sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && (with_deleted || !s.del)).filter_map(|s| s.ix).collect()
}

/// The `IX` of the sections of the shape's master (or of the master shape it stands for): an instance inherits them, and a section of the same `IX` that it
/// deletes or replaces is a local one that says so.
fn inherited_ixs(reader: &Reader<'_>, at: &ShapeRef) -> BTreeSet<u32> {
    let res = reader.resolver();
    match res.master_step(at) {
        Ok(Some(step)) => res.shape(&step.shape).map(|s| geometry_ixs(&s.sheet, false)).unwrap_or_default(),
        _ => BTreeSet::new(),
    }
}

/// The lowest `IX` from 0 that `used` lacks, taken.
fn free_ix(used: &mut BTreeSet<u32>) -> u32 {
    let ix = (0..=u32::MAX).find(|n| !used.contains(n)).unwrap_or(u32::MAX);
    used.insert(ix);
    ix
}

/// Takes the sections `replaced` out of the shape at `at` and puts `count` new ones in their place, as sections local to the shape: a section it inherits from a
/// master (`inherited`, the `IX` of the master's) is marked deleted on the shape (`Del`), and a section of its own goes. Each new section is made by `make` (its
/// place among the new ones and its `IX`), and takes the lowest `IX` not held by the shape or its master.
fn replace_geometry(
    doc: &mut Document,
    page: u32,
    at: &ShapeRef,
    replaced: &BTreeSet<u32>,
    inherited: &BTreeSet<u32>,
    count: usize,
    make: &dyn Fn(usize, u32) -> Section,
) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    counted.remove_sections(|s| s.name.as_str() == "Geometry" && s.ix.is_some_and(|ix| replaced.contains(&ix)));
    for ix in replaced.iter().filter(|ix| inherited.contains(ix)) {
        counted.insert_geometry_section(*ix, Arc::new(Section { del: true, ..Section::new("Geometry", Some(*ix)) }));
    }
    let mut used: BTreeSet<u32> = geometry_ixs(counted.sheet, true).union(inherited).copied().collect();
    if counted.sheet.sections.len().saturating_add(count) > MAX_SECTIONS_PER_SHEET {
        return Err(Problem::failed(format!("the result has too many boundaries for a shape's {MAX_SECTIONS_PER_SHEET} sections")));
    }
    for k in 0..count {
        let ix = free_ix(&mut used);
        counted.insert_geometry_section(ix, Arc::new(make(k, ix)));
    }
    Ok(())
}

/// The frame for the geometry of the shape `shape` that replaces its sections `replaced`, and its pose: a shape that keeps sections of its own,
/// or that has two ends, whose box runs between them, or that holds its size (`LockCalcWH`), keeps its frame, so that what is kept stays where it is; otherwise the frame is the box `rect`
/// of the new geometry. A side of no length of a kept frame (a level line has no height) takes its places as lengths ([`Frame::kept`]).
fn prior(reader: &Reader<'_>, shape: &Operand, replaced: &BTreeSet<u32>, rect: Rect) -> Result<Prior, Problem> {
    let sheet = SheetRef::Shape(shape.at.clone());
    let effective = reader.resolver().effective_sections(&sheet, "Geometry").map_or(0, |keys| keys.len());
    let keep_frame = effective > replaced.len() || reader.number(&sheet, "LockCalcWH") != 0.0 || reader.is_one_d(&sheet);
    let frame = if keep_frame {
        Frame::kept(shape.size).ok_or_else(|| Problem::failed(format!("shape {} has no width or no height to write the geometry in", shape.id)))?
    } else {
        Frame::of(rect)
    };
    Ok(Prior { keep_frame, frame, pose: reader.pose(&sheet) })
}

/// Replaces the sections of each shape of `changes` by those it makes in the frame of its `prior`, and when that frame is the geometry's own (the box refitted) writes the
/// new size and moves the pin so that nothing moves on the page.
///
/// **All the shapes together, in the steps of one:** every shape's rows and size are written, then the page is recalculated once; then every pin is written, and it is
/// recalculated once more. The shapes are where the caller found them (`at`), so there is no search for one. A recalculation and a walk of the page for each of up to
/// 4,096 shapes would be the product of the shapes and the page.
fn rewrite_in_place(doc: &mut Document, page: u32, changes: &[Change<'_>]) -> Result<(), Problem> {
    if changes.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    let inherited: Vec<BTreeSet<u32>> = {
        let reader = Reader::new(doc);
        changes.iter().map(|change| inherited_ixs(&reader, &change.at)).collect()
    };
    for (change, inherited) in changes.iter().zip(&inherited) {
        replace_geometry(doc, page, &change.at, &change.replaced, inherited, change.count, &|k, ix| (change.make)(k, ix, &change.prior.frame))?;
        if !change.prior.keep_frame {
            let sheet = SheetRef::Shape(change.at.clone());
            write_length(doc, &sheet, "Width", change.prior.frame.width)?;
            write_length(doc, &sheet, "Height", change.prior.frame.height)?;
        }
    }
    let ids: Vec<u32> = changes.iter().map(|change| change.id).collect();
    settle(doc, &before, page, &ids, &[])?;
    let refitted: Vec<&Change<'_>> = changes.iter().filter(|change| !change.prior.keep_frame).collect();
    if refitted.is_empty() {
        return Ok(());
    }
    // The local pin follows the new size by its formula; the pin moves by what the box's corner and the local pin moved, so nothing moves on the page.
    let loc_after: Vec<(f64, f64)> = {
        let reader = Reader::new(doc);
        refitted
            .iter()
            .map(|change| {
                let sheet = SheetRef::Shape(change.at.clone());
                (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY"))
            })
            .collect()
    };
    let before_pin = doc.clone();
    for (change, loc_after) in refitted.iter().zip(loc_after) {
        let sheet = SheetRef::Shape(change.at.clone());
        let pose = &change.prior.pose;
        let [a, b, c, d, _, _] = pose.to_affine().as_coeffs();
        let linear = Affine::new([a, b, c, d, 0.0, 0.0]);
        let by = linear * Point::new(change.prior.frame.min.x + loc_after.0 - pose.loc.0, change.prior.frame.min.y + loc_after.1 - pose.loc.1);
        write_length(doc, &sheet, "PinX", pose.pin.0 + by.x)?;
        write_length(doc, &sheet, "PinY", pose.pin.1 + by.y)?;
    }
    let moved: Vec<u32> = refitted.iter().map(|change| change.id).collect();
    settle(doc, &before_pin, page, &moved, &[])
}

// ---- Fit Curve ------------------------------------------------------------------------------------------------------------------

/// The flags a section's rows are written with: the section's own, as it was read.
fn flags_of(section: &operand::Sect) -> Flags {
    Flags { no_fill: section.flags.no_fill, no_line: section.flags.no_line, no_snap: section.no_snap, no_quick_drag: section.no_quick_drag }
}

/// Fit Curve: each shape stays the same shape, with every cell, and the sections whose paths the fit makes smaller get new rows in their place, with the
/// flags they had. A shape whose paths the fit does not make smaller is not touched, and when none is the command changes nothing and makes no undo step.
///
/// **Smaller is rows**: a section is replaced only when the rows of the fit are fewer than the rows it holds, so that one `Ellipse` row is not made into a
/// `MoveTo` and four `NURBSTo`, nor an `ArcTo` into the cubics that draw it. Every run of every shape is fitted by **one call** ([`fit::fit`]), so that the library's work for
/// the command is bounded once; the shapes are changed together, in the steps of one ([`rewrite_in_place`]).
fn fit_curve(doc: &mut Document, page: u32, operands: &[Operand], args: &Args) -> Result<Made, Problem> {
    let options = fit::Options { tolerance: args.tolerance, flags: args.flags };
    // The sections are read in the shape's own frame, which is where the rows are written (`operand::read`).
    let mut runs: Vec<Run> = Vec::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    for (o, operand) in operands.iter().enumerate() {
        for (k, section) in operand.sections.iter().enumerate() {
            let Some(ix) = section.ix else { continue };
            let found = runs_of(&section.stroke);
            candidates.push(Candidate { operand: o, section: k, ix, first: runs.len(), count: found.len() });
            runs.extend(found);
        }
    }
    let mut steps = fit::STEPS;
    let fitted = fit::fit(&runs, &options, &mut steps)?;
    let reader = Reader::new(doc);
    let mut changes: Vec<Change<'_>> = Vec::new();
    for (o, operand) in operands.iter().enumerate() {
        let mut replaced: BTreeSet<u32> = BTreeSet::new();
        let mut made: Vec<(Vec<Run>, Flags)> = Vec::new();
        for candidate in candidates.iter().filter(|c| c.operand == o) {
            let range = candidate.first..candidate.first.saturating_add(candidate.count);
            let (Some(old), Some(new)) = (runs.get(range.clone()), fitted.get(range)) else { continue };
            if new.iter().all(Option::is_none) {
                continue;
            }
            let all: Vec<Run> = old.iter().zip(new).map(|(old, new)| new.clone().unwrap_or_else(|| old.clone())).collect();
            let Some(section) = operand.sections.get(candidate.section) else { continue };
            let rows = all.iter().fold(0_usize, |sum, run| sum.saturating_add(run.segs.len()).saturating_add(1));
            if rows >= section.row_count {
                continue;
            }
            replaced.insert(candidate.ix);
            made.push((all, flags_of(section)));
        }
        let Some(rect) = made.iter().flat_map(|(runs, _)| runs.iter().map(Run::bounds)).reduce(|a, b| a.union(b)) else { continue };
        if !is_box(&rect) {
            return Err(Problem::failed(format!("the fit of shape {} has a number that is not finite", operand.id)));
        }
        let prior = prior(&reader, operand, &replaced, rect)?;
        changes.push(Change {
            id: operand.id,
            at: operand.at.clone(),
            replaced,
            prior,
            count: made.len(),
            make: Box::new(move |k, ix, frame| match made.get(k) {
                Some((runs, flags)) => rows::section_of_runs(runs, frame, ix, *flags),
                None => Section::new("Geometry", Some(ix)),
            }),
        });
    }
    let changed: Vec<u32> = changes.iter().map(|change| change.id).collect();
    // A shape the fit left as it was and that holds something to fit is said so: with a tolerance of nothing that is the design, and with any other the tolerance is too tight
    // for the fit (or its work ran out), which a success with nothing changed would not say.
    let not_fitted: Vec<u32> = if args.tolerance > 0.0 {
        operands.iter().filter(|o| !changed.contains(&o.id) && o.sections.iter().any(|s| s.row_count > 2)).map(|o| o.id).collect()
    } else {
        Vec::new()
    };
    drop(reader);
    rewrite_in_place(doc, page, &changes)?;
    Ok(Made { changed, not_fitted, ..Made::default() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/apply/tests.rs"]
mod tests;
