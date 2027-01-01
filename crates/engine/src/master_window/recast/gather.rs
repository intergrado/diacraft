//! A group that becomes a shape: an instance of a master that had several loose shapes and is one shape or one group now. It becomes that shape at the group's pin, which stays where it is on
//! the page.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, FormulaSlot, Owner, Section, Shape, ShapeList, ShapeRef, SheetRef};

use super::Recast;
use super::glue::move_point_glue;
use super::spread::{ratio_of, tie_to_parent};
use super::stance::Stance;
use super::{pins_of, rename_inside};
use crate::draw::conn_points::glue_points_to_whole;
use crate::draw::{Problem, Reader, page_mut, shape_mut};
use crate::master_window::places::{NEAR, near};
use crate::master_window::refresh::Located;
use crate::stencil::attach_members;

/// The cells of a member's place, size and pose, which the shape takes anew.
const POSED: [&str; 11] = ["PinX", "PinY", "Width", "Height", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// The cells of a group that say how it holds its members, which a shape does not take.
const BOXED: [&str; 4] = ["LocPinX", "LocPinY", "ResizeMode", "DisplayMode"];

/// Makes the instance at `at` the one shape. → the `ID`s written.
pub(super) fn write(doc: &mut Document, before: &Document, recast: &Recast, at: &Located, next: &mut u32) -> Result<Vec<u32>, Problem> {
    let here = at.at();
    let gone = || Problem::failed("An instance went away while the update was written.");
    let instance = Arc::clone(before.shape(&here).ok_or_else(gone)?);
    let (mut shape, from) = match recast.survivor(&instance) {
        Some((k, member)) => {
            let at = here.child(u32::try_from(k).map_err(|_| gone())?);
            let posed = Stance::of(&Reader::new(before), &SheetRef::Shape(at));
            let group = Stance::of(&Reader::new(before), &SheetRef::Shape(here.clone()));
            (of_member(before, recast, &instance, member, (&posed, &group), size_of_shape(doc, recast))?, Some(member.id))
        }
        None => (of_nothing(doc, recast, &instance)?, None),
    };
    let graphics = instance.children.iter().filter(|child| child.master.is_some()).cloned();
    let below: Vec<Arc<Shape>> = shape.children.iter().cloned().chain(graphics).collect();
    shape.edit_members(|members| *members = ShapeList::from_vec(below));
    *shape_mut(doc, at.page, &at.path).ok_or_else(gone)? = shape;
    let mut written = vec![instance.id];
    written.extend(leave_on_page(doc, before, &instance, &here)?);
    match from {
        Some(member) => move_point_glue(doc, at.page, member, instance.id, true)?,
        None => {
            glue_points_to_whole(doc, at.page, instance.id)?;
            // A master that is one group gives a new drop its members.
            let above = next.saturating_sub(1);
            if let Some(highest) = attach_members(doc, at.page, instance.id, recast.master, above)? {
                *next = highest.saturating_add(1);
            }
        }
    }
    tie_to_parent(doc, &here)?;
    let at = doc.shape(&here).ok_or_else(gone)?;
    written.extend(at.children.iter().map(|child| child.id));
    Ok(written)
}

/// The shapes that a person put into the group by hand stand for nothing of the master, and there is no group for them any more: they stay where they were, after the shapes of the list the
/// instance is in, so that no other shape of it moves. → their `ID`s.
fn leave_on_page(doc: &mut Document, before: &Document, instance: &Shape, here: &ShapeRef) -> Result<Vec<u32>, Problem> {
    let group = Stance::of(&Reader::new(before), &SheetRef::Shape(here.clone()));
    let mut out = Vec::new();
    let mut ids = Vec::new();
    for (k, child) in instance.children.iter().enumerate().filter(|(_, c)| !c.del && c.master.is_none() && c.master_shape.is_none()) {
        let at = here.child(u32::try_from(k).map_err(|_| Problem::failed("too many shapes"))?);
        let posed = Stance::of(&Reader::new(before), &SheetRef::Shape(at));
        let mut shape = Shape::clone(child);
        let page = group.carry(&posed.pose);
        let cells = match posed.ends {
            Some([bx, by, ex, ey]) => {
                let (begin, end) = (group.pose.up((bx, by)), group.pose.up((ex, ey)));
                vec![("BeginX", begin.0), ("BeginY", begin.1), ("EndX", end.0), ("EndY", end.1)]
            }
            None => vec![("PinX", page.pin.0), ("PinY", page.pin.1), ("Width", posed.size.0), ("Height", posed.size.1)],
        };
        let mut cells: Vec<(&str, Cell)> = cells.into_iter().map(|(name, v)| (name, Cell::inches(v))).collect();
        if posed.ends.is_none() && (page.angle - posed.pose.angle).abs() > 1.0e-9 {
            cells.push(("Angle", Cell::angle(page.angle)));
        }
        if posed.ends.is_none() && (page.flip_x != posed.pose.flip_x || page.flip_y != posed.pose.flip_y) {
            cells.push(("FlipX", Cell::number(f64::from(u8::from(page.flip_x)))));
            cells.push(("FlipY", Cell::number(f64::from(u8::from(page.flip_y)))));
        }
        for (name, cell) in cells {
            shape.counted_sheet().set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
        ids.push(shape.id);
        out.push(Arc::new(shape));
    }
    let Some((_, up)) = here.path.split_last() else { return Ok(ids) };
    let Owner::Page(page) = here.owner else { return Ok(ids) };
    if up.is_empty() {
        let held = page_mut(doc, page).ok_or_else(|| Problem::failed("a page went away"))?;
        for shape in out {
            held.push_shape(shape);
        }
    } else if !out.is_empty() {
        let parent = shape_mut(doc, page, up).ok_or_else(|| Problem::failed("a group went away"))?;
        parent.edit_members(|members| *members = ShapeList::from_vec(members.iter().cloned().chain(out).collect()));
    }
    Ok(ids)
}

/// A shape that is the instance's `ID`, name and attributes, standing for the master alone.
fn named_as(mut shape: Shape, instance: &Shape, master: u32) -> Shape {
    shape.id = instance.id;
    shape.master = Some(master);
    shape.master_shape = None;
    shape.name = instance.name.clone();
    shape.name_u = instance.name_u.clone();
    shape.raw = instance.raw.clone();
    shape
}

/// The member that stayed, made the shape: all it held, at the group's pin, with what the group held that it does not.
fn of_member(
    before: &Document,
    recast: &Recast,
    instance: &Shape,
    member: &Shape,
    (posed, group): (&Stance, &Stance),
    designed: (f64, f64),
) -> Result<Shape, Problem> {
    let mut shape = named_as(member.clone(), instance, recast.master);
    rename_inside(&mut shape, member.id, instance.id, 0);
    for name in POSED {
        shape.counted_sheet().remove_cell(&CellAddr::direct(name));
    }
    let mut cells = pins_of(instance);
    if let Some([bx, by, ex, ey]) = posed.ends {
        // A line has no pin of its own to take the group's: its ends go so that its middle is there.
        let (begin, end) = (group.pose.up((bx, by)), group.pose.up((ex, ey)));
        let half = ((end.0 - begin.0) / 2.0, (end.1 - begin.1) / 2.0);
        let pin = group.pose.pin;
        cells = [("BeginX", pin.0 - half.0), ("BeginY", pin.1 - half.1), ("EndX", pin.0 + half.0), ("EndY", pin.1 + half.1)]
            .map(|(n, v)| (n, Cell::inches(v)))
            .to_vec();
    } else {
        let page = group.carry(&posed.pose);
        let old = before.find_shape(Owner::Master(recast.master), recast.shape).map(|at| Stance::of(&Reader::new(before), &SheetRef::Shape(at)));
        cells.extend(sized(designed, old.map_or((0.0, 0.0), |old| old.size), recast, instance, posed));
        // A turn or a flip that is not the master's was a person's, and stays.
        let (angle, flip_x, flip_y) = old.map_or((0.0, false, false), |old| (old.pose.angle, old.pose.flip_x, old.pose.flip_y));
        cells.extend(((page.angle - angle).abs() > 1.0e-9).then(|| ("Angle", Cell::angle(page.angle))));
        cells.extend((page.flip_x != flip_x).then(|| ("FlipX", Cell::number(if page.flip_x { 1.0 } else { 0.0 }))));
        cells.extend((page.flip_y != flip_y).then(|| ("FlipY", Cell::number(if page.flip_y { 1.0 } else { 0.0 }))));
    }
    for (name, cell) in cells {
        shape.counted_sheet().set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    take_from_group(&mut shape, instance)?;
    inherit_geometry(before, recast, &mut shape);
    Ok(shape)
}

/// The width and height of the one shape in the changed master, which `doc` holds.
fn size_of_shape(doc: &Document, recast: &Recast) -> (f64, f64) {
    let at = doc.find_shape(Owner::Master(recast.master), recast.shape);
    at.map_or((0.0, 0.0), |at| Stance::of(&Reader::new(doc), &SheetRef::Shape(at)).size)
}

/// The width and height of a shape that was made larger, itself or with its group: the factor that its member is larger by than the old drop's, times the size in the new master. One that is as
/// the drop made it takes the new master's size by inheritance. A turned shape has no size of its own in a drop: it had `old`, that of the old master.
fn sized(designed: (f64, f64), old: (f64, f64), recast: &Recast, instance: &Shape, posed: &Stance) -> Vec<(&'static str, Cell)> {
    let ratio = ratio_of(instance);
    let child = recast.drop.children.iter().find(|child| !child.del && child.master_shape == Some(recast.shape));
    let dropped = |name: &str| child.and_then(|child| child.sheet.cells.get(&CellName::new(name))?.value.as_ref()?.number());
    [("Width", posed.size.0, designed.0, old.0), ("Height", posed.size.1, designed.1, old.1)]
        .into_iter()
        .filter_map(|(name, now, designed, old)| {
            let was = dropped(name).unwrap_or(old);
            (was > NEAR && !near(now, ratio * was)).then(|| (name, Cell::inches(now / was * designed)))
        })
        .collect()
}

/// Gives the shape the cells, sections and text that the group held and it does not.
fn take_from_group(shape: &mut Shape, instance: &Shape) -> Result<(), Problem> {
    let cells: Vec<(CellName, Cell)> = instance
        .sheet
        .cells
        .iter()
        .filter(|(name, _)| !POSED.contains(&name.as_str()) && !BOXED.contains(&name.as_str()) && shape.sheet.cells.get(*name).is_none())
        .map(|(name, cell)| (name.clone(), cell.clone()))
        .collect();
    for (name, cell) in cells {
        shape.counted_sheet().set_cell(&CellAddr::direct(name.as_str()), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    let sections: Vec<Arc<Section>> =
        instance.sheet.sections.iter().filter(|held| !shape.sheet.sections.iter().any(|own| own.name == held.name)).cloned().collect();
    for section in sections {
        let end = shape.sheet.sections.len();
        shape.counted_sheet().insert_section(end, section);
    }
    if shape.text.is_none() {
        shape.text.clone_from(&instance.text);
    }
    Ok(())
}

/// Takes off the shape the copy of its master shape's geometry that a drop gave the member, where nobody changed it: a shape that stands alone reads it from its master.
fn inherit_geometry(before: &Document, recast: &Recast, shape: &mut Shape) {
    let Some(at) = before.find_shape(Owner::Master(recast.master), recast.shape) else { return };
    let Some(design) = before.shape(&at) else { return };
    let copied = |own: &Section| {
        own.name.as_str() == "Geometry"
            && design.sheet.sections.iter().any(|held| held.name == own.name && held.ix == own.ix && same_formulas(held, own))
    };
    if shape.sheet.sections.iter().any(|own| copied(own)) {
        Arc::make_mut(&mut shape.sheet).remove_sections(copied);
    }
}

/// Whether two sections hold the same rows with the same formulas and numbers: the values a formula works out to may differ.
fn same_formulas(a: &Section, b: &Section) -> bool {
    a.rows.len() == b.rows.len()
        && a.rows.iter().zip(b.rows.iter()).all(|(x, y)| {
            x.ix == y.ix
                && x.row_type == y.row_type
                && x.del == y.del
                && y.cells.iter().all(|(name, cell)| {
                    let Some(of) = x.cells.get(name) else { return false };
                    match &cell.formula {
                        FormulaSlot::Local(_) => of.formula == cell.formula,
                        FormulaSlot::Inherit => true,
                        _ => of.value == cell.value,
                    }
                })
        })
}

/// An instance none of whose shapes stayed: a new drop of the one shape at the group's pin.
fn of_nothing(doc: &Document, recast: &Recast, instance: &Shape) -> Result<Shape, Problem> {
    let kind = doc
        .find_shape(Owner::Master(recast.master), recast.shape)
        .and_then(|at| doc.shape(&at).map(|shape| shape.kind.clone()))
        .ok_or_else(|| Problem::failed("The master is no longer in the drawing: close the window without updating."))?;
    let mut shape = named_as(Shape::new(instance.id), instance, recast.master);
    shape.kind = kind;
    let containers = instance.sheet.cells.get(&CellName::new("Relationships")).map(|cell| ("Relationships", cell.clone()));
    for (name, cell) in pins_of(instance).into_iter().chain(containers) {
        shape.counted_sheet().set_cell(&CellAddr::direct(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    }
    Ok(shape)
}
