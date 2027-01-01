//! The pieces that each operation makes of its operands, in the working frame: the areas laid together, Combine's carried rows, Join's chains and
//! Trim's stretches.

use diacraft_doc::MAX_SECTIONS_PER_SHEET;
use kurbo::{Affine, BezPath, Shape as _};

use super::arcs::Arcs;
use super::operand::Operand;
use super::piece::Piece;
use super::rows::{self, Frame};
use super::runs::{Run, numbered_runs_of, runs_of};
use super::{MAX_PRODUCED, Op, carry, group, join, ops, trim};
use crate::draw::Problem;

/// The pieces the operation makes, in the working frame (the container's coordinates less `to_work`'s move).
pub(super) fn pieces(op: Op, operands: &[Operand], to_work: Affine) -> Result<Vec<Piece>, Problem> {
    match op {
        Op::Union => one_piece(&ops::union(&group::fills(operands, to_work))?, "the shapes have no area to unite"),
        Op::Subtract => {
            let id = operands.first().map_or(0, |o| o.id);
            let made = piece_of(&group::subtracted(operands, to_work)?)?;
            made.map(|piece| vec![piece]).ok_or_else(|| Problem::failed(format!("nothing of shape {id} is left once the others are taken away")))
        }
        Op::Intersect => one_piece(&ops::intersect(&group::fills(operands, to_work))?, "the shapes have no area in common"),
        Op::Combine => combined(operands, to_work),
        Op::Fragment => {
            let cuts: Vec<BezPath> = operands.iter().flat_map(|o| o.cuts()).map(|c| moved(c, to_work)).collect();
            // A shape with no fill area (an open path along one line with `NoFill` 0, which is a line there and back) is no region, only a cutting line.
            let regions: Vec<BezPath> = operands.iter().filter(|o| o.has_fill()).map(|o| moved(o.fill(), to_work)).collect();
            let faces = ops::fragment(&regions, &cuts)?;
            // The cap is met as the pieces are built, and the work stops there: a result of a hundred thousand faces is not all built to be counted.
            let mut made = Vec::with_capacity(faces.len().min(MAX_PRODUCED));
            for face in &faces {
                if let Some(piece) = piece_of(face)? {
                    if made.len() >= MAX_PRODUCED {
                        return Err(Problem::failed(format!(
                            "Fragment would make more than {MAX_PRODUCED} shapes, and a command makes at most {MAX_PRODUCED}"
                        )));
                    }
                    made.push(piece);
                }
            }
            if made.is_empty() {
                return Err(Problem::failed("the shapes have no region to make a shape of"));
            }
            Ok(made)
        }
        Op::Join => joined(operands, to_work),
        Op::Trim => trimmed(operands, to_work),
        Op::FitCurve => Err(Problem::failed(format!("{} changes shapes and makes none", op.name()))),
        Op::Offset => Err(Problem::failed("Offset works on each section on its own: see `offset_pieces`")),
    }
}

/// Combine's piece: a section for each shown section of each operand, its rows carried exactly.
fn combined(operands: &[Operand], to_work: Affine) -> Result<Vec<Piece>, Problem> {
    let mut carried = Vec::new();
    let mut strokes = Vec::new();
    for operand in operands {
        for section in operand.sections.iter().filter(|s| s.stroke.elements().len() > 1) {
            carried.push((carry::carry(&section.rows, operand.size, to_work * operand.map), section));
            strokes.push(moved(section.stroke.clone(), to_work));
        }
    }
    let rect = ops::bounds(&strokes).ok_or_else(|| Problem::failed("the shapes have no geometry to combine"))?;
    if carried.len() > MAX_SECTIONS_PER_SHEET {
        return Err(Problem::failed(format!("the shapes have {} sections, and a shape holds at most {MAX_SECTIONS_PER_SHEET}", carried.len())));
    }
    let frame = Frame::of(rect);
    let sections =
        carried.iter().enumerate().map(|(i, (rows, from))| carry::section_of(rows, from, &frame, u32::try_from(i).unwrap_or(u32::MAX))).collect();
    Ok(vec![Piece::boxed(sections, frame)])
}

/// The paths of the shown sections of every operand, in selection order and then section order, carried to the working frame: one run for each `MoveTo`.
fn runs_of_operands(operands: &[Operand], to_work: Affine) -> Vec<Run> {
    operands.iter().flat_map(|o| o.sections.iter()).flat_map(|section| runs_of(&moved(section.stroke.clone(), to_work))).collect()
}

/// Join's piece: a section for each chain of the paths whose ends meet, in the order the chains began, the paths already closed passing through as sections
/// of their own.
fn joined(operands: &[Operand], to_work: Affine) -> Result<Vec<Piece>, Problem> {
    let runs = runs_of_operands(operands, to_work);
    if runs.is_empty() {
        return Err(Problem::failed("the shapes have no path to join"));
    }
    let mut steps = join::STEPS;
    let chains = join::chains(&runs, &mut steps)?;
    // A joined shape is filled only when every path of it closes: beside an open one a closed path is not filled either.
    let open = chains.iter().any(|chain| !chain.closed());
    if chains.len() > MAX_SECTIONS_PER_SHEET {
        return Err(Problem::failed(format!("the shapes make {} chains, and a shape holds at most {MAX_SECTIONS_PER_SHEET} sections", chains.len())));
    }
    let paths: Vec<BezPath> = chains.iter().map(Run::path).collect();
    let rect = ops::bounds(&paths).ok_or_else(|| Problem::failed("the shapes have no geometry to join"))?;
    let frame = Frame::of(rect);
    let sections =
        chains.iter().enumerate().map(|(i, chain)| rows::section_of_run(chain, &frame, u32::try_from(i).unwrap_or(u32::MAX), open)).collect();
    Ok(vec![Piece::boxed(sections, frame)])
}

/// Trim's pieces: a shape for each stretch of each path between the places it is cut at, each in a box of its own, a straight one and one
/// that is one arc with a begin and an end.
fn trimmed(operands: &[Operand], to_work: Affine) -> Result<Vec<Piece>, Problem> {
    // The paths as `runs_of_operands` gives them. For each path: the place in `arcs` of the arcs of its section, and the number of its first segment in
    // the section.
    let (mut runs, mut of_path, mut arcs) = (Vec::new(), Vec::new(), Vec::new());
    for operand in operands {
        for section in &operand.sections {
            for (first, run) in numbered_runs_of(&moved(section.stroke.clone(), to_work)) {
                of_path.push((arcs.len(), first));
                runs.push(run);
            }
            arcs.push(Arcs::of(&section.rows, operand.size, to_work * operand.map));
        }
    }
    if runs.is_empty() {
        return Err(Problem::failed("the shapes have no path to trim"));
    }
    let cuts = trim::cuts(&mut runs)?;
    let mut made = Vec::with_capacity(cuts.len());
    for cut in &cuts {
        let frame = Frame::of(cut.run.path().bounding_box());
        let section = rows::section_of_run(&cut.run, &frame, 0, !cut.whole);
        let own = of_path.get(cut.path).and_then(|&(k, first)| Some(arcs.get(k)?.under(first, cut.from, cut.to))).unwrap_or_default();
        made.push(Piece::of_run(&cut.run, section, frame, &own));
    }
    Ok(made)
}

/// The loops of a path as one piece: a section for each loop, in the box that holds them. `Ok(None)` when nothing is left of it.
fn piece_of(path: &BezPath) -> Result<Option<Piece>, Problem> {
    let loops = rows::clean(path);
    let Some(rect) = rows::bounds(&loops) else { return Ok(None) };
    if loops.len() > MAX_SECTIONS_PER_SHEET {
        return Err(Problem::failed(format!(
            "the result has {} boundaries, and a shape holds at most {MAX_SECTIONS_PER_SHEET} sections",
            loops.len()
        )));
    }
    let frame = Frame::of(rect);
    let sections = loops.iter().enumerate().map(|(i, ring)| rows::section_of(ring, &frame, u32::try_from(i).unwrap_or(u32::MAX))).collect();
    Ok(Some(Piece::boxed(sections, frame)))
}

fn one_piece(path: &BezPath, nothing: &str) -> Result<Vec<Piece>, Problem> {
    piece_of(path)?.map(|piece| vec![piece]).ok_or_else(|| Problem::failed(nothing))
}

/// `path` moved by `by`.
pub(super) fn moved(mut path: BezPath, by: Affine) -> BezPath {
    path.apply_affine(by);
    path
}
