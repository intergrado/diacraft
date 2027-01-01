//! The shapes a group brings to a shape operation: its members at every depth and its own figure, in the order they are drawn, each carried into the
//! group's container.

use diacraft_doc::{CellAddr, Member, Shape, ShapeRef, SheetRef};
use kurbo::{Affine, BezPath};

use super::operand::{Operand, Picked};
use super::pieces::moved;
use super::{MAX_OPERANDS, ops};
use crate::draw::{Problem, Reader, has_members};

/// One shape that takes part for a shape named: the shape itself, or for a group each shape of it.
#[derive(Clone, Debug)]
pub(super) struct Part {
    /// The place among the shapes named of the one this shape takes part for.
    pub named: usize,
    pub id: u32,
    pub at: ShapeRef,
    /// The shape's own frame to the frame of the container of the shape named.
    pub map: Affine,
    /// Whether a command works on its geometry: a guide and a connector of a group have none for it, and a picture only as its box.
    pub takes: bool,
    /// Whether it is the figure of a group itself.
    pub own_figure: bool,
}

/// What is left to do of the walk, the next last: a shape to look into, or a group's figure to add where it is drawn.
enum Step {
    Enter(ShapeRef, Affine),
    Figure(Part),
}

impl Part {
    /// A shape that takes part with what it draws.
    pub(super) fn new(named: usize, id: u32, at: ShapeRef, map: Affine) -> Part {
        Part { named, id, at, map, takes: true, own_figure: false }
    }
}

/// The shapes of the group at `at`, which is the one named at place `named` and whose frame to its container's is `map`, back to front: a
/// group's figure behind its members at `DisplayMode` 1, in front of them at 2 and not at all at 0. `visit` sees every shape of the group, the groups too.
pub(super) fn parts_of(
    reader: &Reader<'_>,
    named: usize,
    at: &ShapeRef,
    map: Affine,
    visit: &mut dyn FnMut(&ShapeRef, &Shape) -> Result<(), Problem>,
) -> Result<Vec<Part>, Problem> {
    let mut parts = Vec::new();
    let mut steps = vec![Step::Enter(at.clone(), map)];
    while let Some(step) = steps.pop() {
        match step {
            Step::Figure(part) => push(&mut parts, part)?,
            Step::Enter(at, map) => {
                let Some(shape) = reader.doc().shape(&at) else { continue };
                visit(&at, shape)?;
                if !has_members(reader.resolver(), &at, shape) {
                    push(&mut parts, Part::new(named, shape.id, at, map))?;
                    continue;
                }
                let members = reader.resolver().effective_members(&at).unwrap_or_default();
                if members.iter().any(|member| matches!(member, Member::Omitted(_))) {
                    return Err(Problem::failed(format!("shape {} shows parts that only its master holds, and they would be lost", shape.id)));
                }
                if members.len() > MAX_OPERANDS.saturating_sub(parts.len()) {
                    return Err(too_many());
                }
                let figure = Part { own_figure: true, ..Part::new(named, shape.id, at.clone(), map) };
                let mode = display_mode(reader, &at);
                // The steps are taken from the end, so what is drawn in front goes in first.
                if mode == 2 {
                    steps.push(Step::Figure(figure.clone()));
                }
                for member in members.into_iter().rev() {
                    // A shape of the master that the instance leaves out has no sheet of its own to read.
                    let Member::Local(member) = member else { continue };
                    let pose = reader.pose(&SheetRef::Shape(member.clone())).to_affine();
                    steps.push(Step::Enter(member, map * pose));
                }
                if mode == 1 {
                    steps.push(Step::Figure(figure));
                }
            }
        }
    }
    Ok(parts)
}

/// Where the group's own figure is drawn (`DisplayMode`): 2, in front, for a group that says nothing.
fn display_mode(reader: &Reader<'_>, at: &ShapeRef) -> u8 {
    let sheet = SheetRef::Shape(at.clone());
    let held = reader.resolver().resolve(&sheet, &CellAddr::direct("DisplayMode"));
    let number = held.and_then(|found| found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()));
    match number {
        Some(0.0) => 0,
        Some(1.0) => 1,
        _ => 2,
    }
}

fn push(parts: &mut Vec<Part>, part: Part) -> Result<(), Problem> {
    if parts.len() >= MAX_OPERANDS {
        return Err(too_many());
    }
    parts.push(part);
    Ok(())
}

fn too_many() -> Problem {
    Problem::bad(format!("a shape operation takes at most {MAX_OPERANDS} shapes, the members of groups counted"))
}

/// The fills of the parts that have one, moved by `to_work`, in the order they are drawn within each shape named: the areas a Union lays together and an Intersect
/// keeps only the common part of, the members of a group one by one.
pub(super) fn fills(operands: &[Operand], to_work: Affine) -> Vec<BezPath> {
    operands.iter().filter(|o| o.has_fill()).map(|o| moved(o.fill(), to_work)).collect()
}

/// What is left of the first area once the others are taken away: the first is the first shape's, for a group that of its lowest member.
pub(super) fn subtracted(operands: &[Operand], to_work: Affine) -> Result<BezPath, Problem> {
    let mut areas = fills(operands, to_work);
    if areas.len() < 2 {
        return ops::union(&areas);
    }
    let first = areas.remove(0);
    ops::subtract(&first, &areas)
}

/// How many shapes of groups go with them though they draw nothing that a command works on.
pub(super) fn without_path(picked: &Picked, operands: &[Operand]) -> usize {
    picked.parts.iter().zip(operands).filter(|(part, operand)| picked.groups.contains(&part.named) && !part.own_figure && !operand.has_path()).count()
}
