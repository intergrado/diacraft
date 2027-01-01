//! A shape that becomes a group: an instance of a master that was one shape or one group and has several loose shapes now. It becomes what a drop of the new master makes about the instance's
//! pin, which stays where it is on the page, times the factor the instance was made larger by. A turn that a person gave the instance stays with the shape that stayed; the group is not turned.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef};

use super::Recast;
use super::glue::move_point_glue;
use super::stance::Stance;
use super::{own, pins_of, rename_inside};
use crate::draw::conn_points::glue_points_to_whole;
use crate::draw::{Pose, Problem, Reader, localise_geometry, shape_mut, tie_to_group};
use crate::master_window::places::NEAR;
use crate::master_window::refresh::Located;

/// The cells that place and size a shape in its group, with the axis each is scaled along: what a drop writes on a member, and what the instance held of its own.
const PLACED: [(&str, usize); 8] = [("PinX", 0), ("PinY", 1), ("Width", 0), ("Height", 1), ("BeginX", 0), ("BeginY", 1), ("EndX", 0), ("EndY", 1)];

/// The other cells of its pose, which the group takes or are the master's again.
const POSED: [&str; 5] = ["Angle", "FlipX", "FlipY", "LocPinX", "LocPinY"];

/// How the instance was made by a person: by how much larger than its master along each axis, and how it was turned or flipped.
struct Frame {
    scale: (f64, f64),
    turn: Option<(f64, bool, bool)>,
}

/// Makes the instance at `at` the group. → the `ID`s written, or none for an instance that stays as it is: a line, whose glue a group would lose.
pub(super) fn write(doc: &mut Document, before: &Document, recast: &Recast, at: &Located, next: &mut u32) -> Result<Vec<u32>, Problem> {
    let here = at.at();
    let gone = || Problem::failed("An instance went away while the update was written.");
    let instance = Arc::clone(before.shape(&here).ok_or_else(gone)?);
    let now = Stance::of(&Reader::new(before), &SheetRef::Shape(here.clone()));
    if now.ends.is_some() {
        return Ok(Vec::new());
    }
    let frame = frame_of(before, recast, &instance, &now)?;
    let mut written = vec![instance.id];
    let mut members = Vec::new();
    let mut stayed = None;
    for child in recast.drop.children.iter().filter(|child| !child.del) {
        let mut member = Shape::clone(child);
        number(&mut member, next)?;
        let design = design_of(doc, recast.master, child.master_shape);
        let turned = recast.stayed && child.master_shape == Some(recast.shape);
        if turned {
            member = stayed_member(&instance, child, member.id);
            stayed = Some(member.id);
        }
        place(&mut member, child, frame.scale, design.size)?;
        if let Some(turn) = frame.turn.filter(|_| turned) {
            turn_member(&mut member, turn, &design.pose)?;
        }
        written.push(member.id);
        members.push((member, design));
    }
    let size = fit(&mut members, frame.scale)?;
    let count = members.len();
    let group = group_of(&instance, recast.master, size, members.into_iter().map(|(member, _)| Arc::new(member)).collect())?;
    *shape_mut(doc, at.page, &at.path).ok_or_else(gone)? = group;
    let listed: Vec<ShapeRef> = (0..count).filter_map(|k| u32::try_from(k).ok()).map(|k| here.child(k)).collect();
    tie_to_group(doc, instance.id, &here, &listed, None)?;
    tie_to_parent(doc, &here)?;
    match stayed {
        Some(member) => {
            move_point_glue(doc, at.page, instance.id, member, false)?;
            let own: Vec<ShapeRef> = listed.iter().filter(|at| doc.shape(at).is_some_and(|shape| shape.id == member)).cloned().collect();
            localise_geometry(doc, at.page, &own)?;
        }
        None => {
            glue_points_to_whole(doc, at.page, instance.id)?;
        }
    }
    Ok(written)
}

/// Ties the place and size of the shape at `at` to the group it is in, when it is in one.
pub(super) fn tie_to_parent(doc: &mut Document, at: &ShapeRef) -> Result<(), Problem> {
    let Some((_, up)) = at.path.split_last().filter(|(_, up)| !up.is_empty()) else { return Ok(()) };
    let parent = ShapeRef { owner: at.owner, path: up.to_vec() };
    let Some(id) = doc.shape(&parent).map(|shape| shape.id) else { return Ok(()) };
    tie_to_group(doc, id, &parent, std::slice::from_ref(at), None)?;
    Ok(())
}

/// The ratio a drop beyond the range of eight scaled the instance by, as it holds it.
pub(super) fn ratio_of(instance: &Shape) -> f64 {
    let held = instance.sheet.cells.get(&CellName::new("DropOnPageScale")).and_then(|cell| cell.value.as_ref()?.number());
    held.filter(|ratio| ratio.is_finite() && *ratio > 0.0).unwrap_or(1.0)
}

/// Where the top shape `shape` of master `master` stands on the master's page.
fn design_of(doc: &Document, master: u32, shape: Option<u32>) -> Stance {
    let pose = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false };
    let none = Stance { pose, size: (0.0, 0.0), ends: None };
    let Some(at) = shape.and_then(|id| doc.find_shape(Owner::Master(master), id)) else { return none };
    Stance::of(&Reader::new(doc), &SheetRef::Shape(at))
}

/// By how much larger than its master a person made the instance, and how they turned or flipped it.
fn frame_of(before: &Document, recast: &Recast, instance: &Shape, now: &Stance) -> Result<Frame, Problem> {
    let ratio = ratio_of(instance);
    if !recast.stayed {
        return Ok(Frame { scale: (ratio, ratio), turn: None });
    }
    let old = before
        .find_shape(Owner::Master(recast.master), recast.shape)
        .map(|at| Stance::of(&Reader::new(before), &SheetRef::Shape(at)))
        .ok_or_else(|| Problem::failed("The master is no longer in the drawing: close the window without updating."))?;
    let by = |now: f64, was: f64| if was > NEAR { now / was } else { ratio };
    let turned = (now.pose.angle - old.pose.angle).abs() > 1.0e-9 || now.pose.flip_x != old.pose.flip_x || now.pose.flip_y != old.pose.flip_y;
    let turn = turned.then_some((now.pose.angle, now.pose.flip_x, now.pose.flip_y));
    Ok(Frame { scale: (by(now.size.0, old.size.0), by(now.size.1, old.size.1)), turn })
}

/// Gives `member` and the shapes below it `ID`s from `next` on, no deeper than a shape may be nested.
fn number(member: &mut Shape, next: &mut u32) -> Result<(), Problem> {
    member.id = *next;
    *next = next.checked_add(1).ok_or_else(|| Problem::failed("No shape ids are left on the page: nothing was changed."))?;
    for k in 0..member.children.len() {
        if let Some(child) = member.children.get_mut(k) {
            number(Arc::make_mut(child), next)?;
        }
    }
    Ok(())
}

/// The instance as the member that stayed: all it held, but its place, size and pose, its containers and the data graphics that show it.
fn stayed_member(instance: &Shape, child: &Shape, id: u32) -> Shape {
    let mut member = instance.clone();
    member.id = id;
    member.name = None;
    member.name_u = None;
    member.master = None;
    member.master_shape = child.master_shape;
    for name in POSED.into_iter().chain(["Relationships"]).chain(PLACED.map(|(name, _)| name)) {
        member.counted_sheet().remove_cell(&CellAddr::direct(name));
    }
    member.edit_members(|members| *members = ShapeList::from_vec(members.iter().filter(|m| m.master.is_none()).cloned().collect()));
    // The group round it has the `ID` it had.
    rename_inside(&mut member, instance.id, id, 0);
    member
}

/// Writes on `member` the turn and the flips that a person had given the instance, where the master's shape, posed as `design`, does not hold them.
fn turn_member(member: &mut Shape, (angle, flip_x, flip_y): (f64, bool, bool), design: &Pose) -> Result<(), Problem> {
    let mut cells = Vec::new();
    cells.extend(((angle - design.angle).abs() > 1.0e-9).then(|| ("Angle", Cell::angle(angle))));
    cells.extend((flip_x != design.flip_x).then(|| ("FlipX", Cell::number(f64::from(u8::from(flip_x))))));
    cells.extend((flip_y != design.flip_y).then(|| ("FlipY", Cell::number(f64::from(u8::from(flip_y))))));
    for (name, cell) in cells {
        member.counted_sheet().set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(())
}

/// Writes on `member` the place and size that the drop gave `child`, times `scale`. A share of the drop's group becomes its number (it is tied to the new group after); another formula is kept.
fn place(member: &mut Shape, child: &Shape, scale: (f64, f64), designed: (f64, f64)) -> Result<(), Problem> {
    let line = child.sheet.cells.get(&CellName::new("BeginX")).is_some();
    let scaled = (scale.0 - 1.0).abs() > 1.0e-9 || (scale.1 - 1.0).abs() > 1.0e-9;
    let mut writes: Vec<(&str, Option<Cell>)> = Vec::new();
    for (name, axis) in PLACED {
        let by = if axis == 0 { scale.0 } else { scale.1 };
        let cell = child.sheet.cells.get(&CellName::new(name)).map(|cell| match &cell.formula {
            FormulaSlot::Local(formula) if !formula.source.starts_with("Sheet.") => cell.clone(),
            _ => Cell::inches(by * cell.value.as_ref().and_then(diacraft_doc::Value::number).unwrap_or(0.0)),
        });
        let cell = cell.or_else(|| {
            // A turned shape of the master has no size of its own in a drop: in a scaled instance it is given the master's, scaled.
            let size = match name {
                "Width" => designed.0,
                "Height" => designed.1,
                _ => return None,
            };
            (scaled && !line).then(|| Cell::inches(by * size))
        });
        writes.push((name, cell));
    }
    for (name, cell) in writes {
        let addr = CellAddr::direct(name);
        match cell {
            Some(cell) => {
                member.counted_sheet().set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
            }
            None => {
                member.counted_sheet().remove_cell(&addr);
            }
        }
    }
    Ok(())
}

/// The points of the box that `member`, a shape of the new master posed as `design` there, takes in its group, a turned one by the corners of its own box.
fn corners(member: &Shape, design: &Stance, scale: (f64, f64)) -> Vec<(f64, f64)> {
    let number = |name: &str| own(member, name).and_then(|cell| cell.value.as_ref()?.number());
    if let (Some(bx), Some(by), Some(ex), Some(ey)) = (number("BeginX"), number("BeginY"), number("EndX"), number("EndY")) {
        return vec![(bx, by), (ex, ey)];
    }
    let width = number("Width").unwrap_or(scale.0 * design.size.0);
    let height = number("Height").unwrap_or(scale.1 * design.size.1);
    let pose = Pose {
        pin: (number("PinX").unwrap_or(0.0), number("PinY").unwrap_or(0.0)),
        loc: (scale.0 * design.pose.loc.0, scale.1 * design.pose.loc.1),
        angle: number("Angle").unwrap_or(design.pose.angle),
        flip_x: number("FlipX").map_or(design.pose.flip_x, |flip| flip != 0.0),
        flip_y: number("FlipY").map_or(design.pose.flip_y, |flip| flip != 0.0),
    };
    [(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)].map(|p| pose.up(p)).to_vec()
}

/// Moves the members so that the box round them all, a turned one by the box round it, begins at the corner of the group. → the box's width and height.
fn fit(members: &mut [(Shape, Stance)], scale: (f64, f64)) -> Result<(f64, f64), Problem> {
    let points: Vec<(f64, f64)> =
        members.iter().flat_map(|(member, design)| corners(member, design, scale)).filter(|p| p.0.is_finite() && p.1.is_finite()).collect();
    let low = points.iter().fold((f64::MAX, f64::MAX), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let high = points.iter().fold((f64::MIN, f64::MIN), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    if points.is_empty() {
        return Ok((0.0, 0.0));
    }
    for (member, _) in members.iter_mut() {
        for (name, axis) in PLACED.into_iter().filter(|(name, _)| !matches!(*name, "Width" | "Height")) {
            let by = if axis == 0 { low.0 } else { low.1 };
            let Some(value) =
                own(member, name).filter(|cell| !matches!(cell.formula, FormulaSlot::Local(_))).and_then(|cell| cell.value.as_ref()?.number())
            else {
                continue;
            };
            member.counted_sheet().set_cell(&CellAddr::direct(name), Cell::inches(value - by)).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    Ok((high.0 - low.0, high.1 - low.1))
}

/// The group that takes the instance's place: its `ID`, name, pin and containers, its box, the members, and the data graphics that showed it. The local pin is the middle of the box, unless a
/// person had given the instance one of its own. It is neither turned nor flipped.
fn group_of(instance: &Shape, master: u32, size: (f64, f64), members: Vec<Arc<Shape>>) -> Result<Shape, Problem> {
    let mut sheet = Sheet::default();
    let mut cells = vec![
        ("Width", Cell::inches(size.0)),
        ("Height", Cell::inches(size.1)),
        ("LocPinX", Cell::inches(size.0 / 2.0)),
        ("LocPinY", Cell::inches(size.1 / 2.0)),
    ];
    cells.extend(pins_of(instance));
    cells.extend(["Relationships", "DropOnPageScale"].into_iter().filter_map(|name| Some((name, own(instance, name)?.clone()))));
    for (name, cell) in cells {
        sheet.set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    let graphics = instance.children.iter().filter(|child| child.master.is_some()).cloned();
    Ok(Shape {
        id: instance.id,
        name: instance.name.clone(),
        name_u: instance.name_u.clone(),
        kind: ShapeType::Group,
        master: Some(master),
        sheet: Arc::new(sheet),
        children: ShapeList::from_vec(members.into_iter().chain(graphics).collect()),
        raw: instance.raw.clone(),
        ..Shape::default()
    })
}
