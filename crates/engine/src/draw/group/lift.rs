//! Taking shapes from one frame to another while they keep where they draw: group, ungroup, and a copy of a member of a group
//! (a shape's cells are in the frame of its parent). Its pose is carried by the map from the old parent's frame to
//! the new, an [`Affine`]: a turn, perhaps a mirror, and a move. The rule is in `docs/commands/shapes.md`, "Group and Ungroup".
//!
//! A glued end of a one-dimensional shape is carried by its cached value, under the `Evaluation` origin, so its formula stays and is worked out again
//! where `calc` can; an end glued by a function `calc` cannot work out (`_WALKGLUE`) is then where the file had it, and the engine's own placement
//! rule is not asked. One that lies along the axes of its parent keeps its `Angle`, and what it holds as numbers is carried
//! (`along.rs`). **A map that mirrors keeps what is drawn too**: a shape that lies along the axes of its parent, and a connector, have their numbers
//! mirrored (`along.rs`); any other turns over, its `FlipY` toggled, so that its own frame is the mirror of the one it had.

pub(in crate::draw) mod along;

use std::collections::HashSet;

use diacraft_doc::{
    CachedUnit, Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, SectionKey, ShapeRef, Sheet, SheetRef, Value, WriteOrigin,
};

use self::along::Along;
use crate::draw::Problem;
use crate::draw::arrange::{Kind, SAME_PLACE, Write, apply, same_angle, tidy_angle};
use crate::draw::connector_split::is_connector;
use crate::draw::pin_glue::PinGlue;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::stencil::number_text;

/// The most rows of paths one carry reads, of the shapes sized by their ends: past it a path is left as its rows are.
pub(in crate::draw) const MAX_CARRIED_ROWS: usize = 200_000;

/// The cells that say where a shape is in its frame: what a formula that carries a point between frames reads of it.
pub(crate) const POSE_CELLS: [&str; 7] = ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];

/// A map of the plane that a turn, a mirror and a move make: `p` goes to `R(angle) F p + t`, where `F` negates x for `flip_x` and y for `flip_y`
/// first (the order). A map that negates both is a half turn, and is held as one: at most one flip.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Affine {
    angle: f64,
    flip_x: bool,
    flip_y: bool,
    t: P,
    /// The flips of the poses the map is made of, counted axis by axis: two flips of different axes are a half turn to a point, and not to the words of a shape.
    crossed: (bool, bool),
}

/// A shape to carry to a new parent.
pub(crate) struct Lift {
    pub id: u32,
    pub at: ShapeRef,
    /// The map from the frame the shape's cells are in to the one they are to be in.
    pub by: Affine,
}

/// What a carry leaves to the formulas that place it.
#[derive(Clone, Copy)]
struct Followed<'a> {
    /// The ends of connectors that are glued: `(ID, true)` for the end, `(ID, false)` for the begin.
    ends: &'a HashSet<(u32, bool)>,
    cells: &'a Kept,
}

/// What carrying shapes writes: cells as a drag writes them, and the cached values of glued ends.
struct Plan {
    writes: Vec<Write>,
    /// The cached value of a glued end cell, or of a glued pin, carried: the cell's shape, its name and the number.
    cached: Vec<(SheetRef, &'static str, f64)>,
    /// The cells of the pins that are glued at a distance which goes another way in the new frame.
    glued: Vec<(SheetRef, [(&'static str, Cell); 2])>,
    /// The shapes sized by their ends, as they are before the ends are carried through a turn.
    along: Vec<Along>,
    /// How many rows of their paths may still be read.
    rows: usize,
}

/// The cells of places that a carry leaves to their formulas, a shape's `ID` and the name of the cell: their values are carried, and the formulas are worked out again.
pub(in crate::draw) type Kept = HashSet<(u32, &'static str)>;

impl Affine {
    /// A move by (`dx`, `dy`).
    pub(crate) fn translation(dx: f64, dy: f64) -> Affine {
        Affine { angle: 0.0, flip_x: false, flip_y: false, t: (dx, dy), crossed: (false, false) }
    }

    /// The map from a shape's frame to its parent's.
    pub(crate) fn of_pose(pose: &Pose) -> Affine {
        Affine { angle: pose.angle, flip_x: pose.flip_x, flip_y: pose.flip_y, t: pose.up((0.0, 0.0)), crossed: (pose.flip_x, pose.flip_y) }.normal()
    }

    /// The map from the frame the cells of the shape at `at` are in (its parent's) to the page: the poses of its groups, the innermost first.
    pub(crate) fn to_page(reader: &Reader<'_>, at: &ShapeRef) -> Affine {
        let mut map = Affine::translation(0.0, 0.0);
        for k in (1..at.path.len()).rev() {
            if let Some(prefix) = at.path.get(..k) {
                let group = ShapeRef { owner: at.owner, path: prefix.to_vec() };
                map = map.then(&Affine::of_pose(&reader.pose(&SheetRef::Shape(group))));
            }
        }
        map
    }

    fn normal(mut self) -> Affine {
        if self.flip_x && self.flip_y {
            self.angle += std::f64::consts::PI;
            self.flip_x = false;
            self.flip_y = false;
        }
        self
    }

    /// The parts of the map, for a copy that carries it to another drawing: the angle, the flips, and the move.
    pub(crate) fn parts(&self) -> (f64, bool, bool, P) {
        (self.angle, self.flip_x, self.flip_y, self.t)
    }

    /// The map whose parts are these ([`Affine::parts`]).
    pub(crate) fn from_parts(angle: f64, flip_x: bool, flip_y: bool, t: P) -> Affine {
        Affine { angle, flip_x, flip_y, t, crossed: (flip_x, flip_y) }.normal()
    }

    /// The pose of a shape whose frame this map takes to its parent's.
    pub(crate) fn pose(&self) -> Pose {
        Pose { pin: self.t, loc: (0.0, 0.0), angle: self.angle, flip_x: self.flip_x, flip_y: self.flip_y }
    }

    /// Where a point goes.
    pub(crate) fn apply(&self, p: P) -> P {
        self.pose().up(p)
    }

    /// Whether the map mirrors: a turn and a move do not.
    pub(crate) fn reflects(&self) -> bool {
        self.flip_x != self.flip_y
    }

    /// The map that takes each point back to where this one took it from.
    pub(crate) fn inverse(&self) -> Affine {
        // A turn is undone by the opposite turn. A turn after one mirror is its own opposite: `F R(-a) = R(a) F`.
        let angle = if self.reflects() { self.angle } else { -self.angle };
        let turn = Affine { angle, flip_x: self.flip_x, flip_y: self.flip_y, t: (0.0, 0.0), crossed: self.crossed };
        let back = turn.apply(self.t);
        Affine { t: (-back.0, -back.1), ..turn }
    }

    /// The map that does `self` and then `outer`.
    pub(crate) fn then(&self, outer: &Affine) -> Affine {
        let sign = if outer.reflects() { -1.0 } else { 1.0 };
        Affine {
            angle: outer.angle + sign * self.angle,
            flip_x: outer.flip_x != self.flip_x,
            flip_y: outer.flip_y != self.flip_y,
            t: outer.apply(self.t),
            crossed: (self.crossed.0 != outer.crossed.0, self.crossed.1 != outer.crossed.1),
        }
        .normal()
    }

    /// The pose a shape with pose `own` has once its parent's frame is carried through this map: the pin, the angle and the two flips.
    /// The local pin does not change.
    pub(crate) fn lift(&self, own: &Pose) -> (P, f64, bool, bool) {
        let sign = if self.reflects() { -1.0 } else { 1.0 };
        (self.apply(own.pin), self.angle + sign * own.angle, own.flip_x != self.flip_x, own.flip_y != self.flip_y)
    }
}

/// Whether the cell `name` of `sheet` has a formula, its own or one it inherits: a recalculation gives it its value.
fn has_formula(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> bool {
    reader
        .resolver()
        .resolve(sheet, &CellAddr::direct(name))
        .and_then(|found| found.formula.cell)
        .is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)))
}

fn push_length(writes: &mut Vec<Write>, sheet: &SheetRef, name: &'static str, was: f64, now: f64) {
    if (now - was).abs() > SAME_PLACE {
        writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Length, value: now });
    }
}

/// The writes that carry a one-dimensional shape.
fn plan_line(reader: &Reader<'_>, item: &Lift, followed: Followed<'_>, plan: &mut Plan) -> Result<(), Problem> {
    let writes = &mut plan.writes;
    let sheet = SheetRef::Shape(item.at.clone());
    let pose = reader.pose(&sheet);
    for (end, x_cell, y_cell) in [(false, "BeginX", "BeginY"), (true, "EndX", "EndY")] {
        let was = (reader.number(&sheet, x_cell), reader.number(&sheet, y_cell));
        let now = item.by.apply(was);
        let glued = followed.ends.contains(&(item.id, end));
        for (name, was, now) in [(x_cell, was.0, now.0), (y_cell, was.1, now.1)] {
            if !glued && !followed.cells.contains(&(item.id, name)) {
                push_length(writes, &sheet, name, was, now);
            } else if (now - was).abs() > SAME_PLACE {
                plan.cached.push((sheet.clone(), name, now));
            }
        }
    }
    // The cells a recalculation gives from the ends are left to it; the others are carried.
    if !has_formula(reader, &sheet, "PinX") && !has_formula(reader, &sheet, "PinY") {
        let now = item.by.apply(pose.pin);
        push_length(writes, &sheet, "PinX", pose.pin.0, now.0);
        push_length(writes, &sheet, "PinY", pose.pin.1, now.1);
    }
    if item.by.reflects() && !mirrors_as_drawn(reader, &sheet, &item.at) {
        return Err(not_mirrored(item.id));
    }
    if along::keeps_its_flags(reader, &sheet) {
        if item.by.reflects() {
            return plan_mirrored(reader, item, &pose, plan);
        }
    } else {
        keep_words_upright(reader, &sheet, item.by.crossed, item.by.reflects(), writes);
        if item.by.reflects() {
            return turn_over(reader, item, &pose, plan);
        }
    }
    let angle = tidy_angle(pose.angle + item.by.angle);
    if same_angle(angle, pose.angle) || has_formula(reader, &sheet, "Angle") {
        return Ok(());
    }
    if along::lies_along(reader, &sheet) {
        plan.along.extend(along::read(reader, &item.at, &pose, &item.by, &mut plan.rows));
    } else {
        writes.push(Write { sheet, name: "Angle", kind: Kind::Angle, value: angle });
    }
    Ok(())
}

/// Whether a one-dimensional shape is drawn as it was after it has been carried through a mirror: a line with no master behind it, or a connector, with no handles in either
/// case. Another line of a stencil draws its path, its words or its parts by rules of its own, which a mirror does not keep, so it is refused and not drawn wrongly.
fn mirrors_as_drawn(reader: &Reader<'_>, sheet: &SheetRef, at: &ShapeRef) -> bool {
    let from_master = reader.doc().shape(at).is_some_and(|shape| shape.master.is_some() || shape.master_shape.is_some());
    let handles = reader.resolver().effective_rows_within(sheet, &SectionKey::new("Control", None), 1);
    let has_handles = handles.is_some_and(|rows| !rows.is_ok_and(|rows| rows.is_empty()));
    !has_handles && (!from_master || is_connector(reader, sheet))
}

/// A shape that cannot be mirrored, in the words of the refusal.
fn not_mirrored(id: u32) -> Problem {
    Problem::failed(format!("shape {id} cannot be mirrored, so it cannot be carried into or out of a flipped group"))
}

/// The rest of what carries a one-dimensional shape that keeps its flags (`along.rs`) through a map that mirrors, its ends and pin planned: what it holds as numbers is mirrored.
fn plan_mirrored(reader: &Reader<'_>, item: &Lift, pose: &Pose, plan: &mut Plan) -> Result<(), Problem> {
    plan.along.extend(along::read_drawn(reader, &item.at, pose, &item.by, &mut plan.rows));
    Ok(())
}

/// The rest of what carries a one-dimensional shape whose frame follows its ends through a map that mirrors: it turns over as a flip of a line turns it over (FLIP-1D-1),
/// `FlipY` toggled, and an `Angle` that is a number is the way the line then points. One whose `FlipY` is under `GUARD` is refused before anything is written.
fn turn_over(reader: &Reader<'_>, item: &Lift, pose: &Pose, plan: &mut Plan) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(item.at.clone());
    let flip = reader.resolver().resolve(&sheet, &CellAddr::direct("FlipY"));
    if flip.and_then(|found| found.formula.cell).is_some_and(Cell::is_guarded) {
        return Err(not_mirrored(item.id));
    }
    plan.writes.push(Write { sheet: sheet.clone(), name: "FlipY", kind: Kind::Flag, value: if pose.flip_y { 0.0 } else { 1.0 } });
    if !has_formula(reader, &sheet, "Angle") {
        let (origin, along) = (item.by.apply((0.0, 0.0)), item.by.apply((pose.angle.cos(), pose.angle.sin())));
        let angle = tidy_angle((along.1 - origin.1).atan2(along.0 - origin.0));
        if !same_angle(angle, pose.angle) {
            plan.writes.push(Write { sheet, name: "Angle", kind: Kind::Angle, value: angle });
        }
    }
    Ok(())
}

/// The words of a shape are turned by every flip it is under, one axis at a time, where its points come to the same places. So where a carry changes the flips
/// along both axes, those of the chain (`crossed`) and the shape's own `FlipY` (`turned_over`), the words of a line are turned back by a half turn.
fn keep_words_upright(reader: &Reader<'_>, sheet: &SheetRef, crossed: (bool, bool), turned_over: bool, writes: &mut Vec<Write>) {
    if crossed.0 && crossed.1 != turned_over && !has_formula(reader, sheet, "TxtAngle") {
        let value = tidy_angle(reader.number(sheet, "TxtAngle") + std::f64::consts::PI);
        writes.push(Write { sheet: sheet.clone(), name: "TxtAngle", kind: Kind::Angle, value });
    }
}

/// The writes that carry one shape.
fn plan_one(reader: &Reader<'_>, item: &Lift, followed: Followed<'_>, plan: &mut Plan) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(item.at.clone());
    if reader.is_one_d(&sheet) {
        return plan_line(reader, item, followed, plan);
    }
    let pose = reader.pose(&sheet);
    let (pin, angle, flip_x, flip_y) = item.by.lift(&pose);
    let glue = reader.doc().shape(&item.at).and_then(|shape| PinGlue::of(shape));
    if let Some(glue) = &glue {
        carry_glued(plan, &sheet, (glue, &item.by), (pose.pin, pin));
    }
    let writes = &mut plan.writes;
    // Frame-aware pins (including attached text) recalculate in their new parent.
    // Carry their caches exactly as for glued connector ends, retaining the formulas.
    for (name, was, now) in [("PinX", pose.pin.0, pin.0), ("PinY", pose.pin.1, pin.1)].into_iter().filter(|_| glue.is_none()) {
        let frame_aware = reader
            .resolver()
            .resolve(&sheet, &CellAddr::direct(name))
            .and_then(|found| found.formula.cell)
            .is_some_and(|cell| parent_coordinate_pin(&cell.formula, name));
        if frame_aware || followed.cells.contains(&(item.id, name)) {
            if (now - was).abs() > SAME_PLACE {
                plan.cached.push((sheet.clone(), name, now));
            }
        } else {
            push_length(writes, &sheet, name, was, now);
        }
    }
    let angle = tidy_angle(angle);
    if !same_angle(angle, pose.angle) {
        if followed.cells.contains(&(item.id, "Angle")) {
            plan.cached.push((sheet.clone(), "Angle", angle));
        } else {
            writes.push(Write { sheet: sheet.clone(), name: "Angle", kind: Kind::Angle, value: angle });
        }
    }
    for (name, was, now) in [("FlipX", pose.flip_x, flip_x), ("FlipY", pose.flip_y, flip_y)] {
        if was != now {
            if followed.cells.contains(&(item.id, name)) {
                plan.cached.push((sheet.clone(), name, if now { 1.0 } else { 0.0 }));
            } else {
                writes.push(Write { sheet: sheet.clone(), name, kind: Kind::Flag, value: if now { 1.0 } else { 0.0 } });
            }
        }
    }
    Ok(())
}

/// The pin of a shape that is glued to a connection point of another shape stays glued when its shape is carried by `by` from `was` to `now`: its saved numbers are carried, and so is its distance from the
/// point, which is told in the directions of the parent.
fn carry_glued(plan: &mut Plan, sheet: &SheetRef, (glue, by): (&PinGlue, &Affine), (was, now): (P, P)) {
    let (origin, end) = (by.apply((0.0, 0.0)), by.apply(glue.off));
    let off = (end.0 - origin.0, end.1 - origin.1);
    if (off.0 - glue.off.0).abs() > SAME_PLACE || (off.1 - glue.off.1).abs() > SAME_PLACE {
        plan.glued.push((sheet.clone(), PinGlue { off, ..*glue }.cells(now)));
    }
    for (name, was, now) in [("PinX", was.0, now.0), ("PinY", was.1, now.1)] {
        if (now - was).abs() > SAME_PLACE {
            plan.cached.push((sheet.clone(), name, now));
        }
    }
}

/// Only a known parent-coordinate projection adjusts itself when reparented. A frame call in
/// an inactive IF arm, a string or arbitrary scalar arithmetic says nothing about the result's frame.
fn parent_coordinate_pin(formula: &FormulaSlot, name: &str) -> bool {
    parent_coordinate_point(formula, name).is_some()
}

pub(in crate::draw) fn parent_coordinate_point<'a>(formula: &'a FormulaSlot, name: &str) -> Option<&'a diacraft_formula::Expr> {
    use diacraft_formula::{BinaryOp, Expr};
    let FormulaSlot::Local(formula) = formula else {
        return None;
    };
    let Ok(expr) = &formula.ast else {
        return None;
    };
    let literal = |e: &Expr| matches!(e, Expr::Number(_)) || matches!(e, Expr::Unary(_, v) if matches!(v.as_ref(), Expr::Number(_)));
    let expr = match expr {
        Expr::Binary(BinaryOp::Add | BinaryOp::Sub, point, offset) if literal(offset) => point.as_ref(),
        other => other,
    };
    let Expr::Call(component) = expr else {
        return None;
    };
    if !component.qualifiers.is_empty() || !component.is(if name == "PinX" { "PNTX" } else { "PNTY" }) {
        return None;
    }
    let [Some(Expr::Call(parent))] = component.args.as_slice() else {
        return None;
    };
    if !parent.qualifiers.is_empty() || !parent.is("PAR") {
        return None;
    }
    let [Some(point)] = parent.args.as_slice() else {
        return None;
    };
    Some(point)
}

/// Carries shapes to the frames they are to be in: writes the cells that change, as a drag writes them. `glued` says which
/// ends of the connectors among them (`(ID, true)` for the end, `(ID, false)` for the begin) are glued: those are not written, their cached values
/// are carried. → for each shape of `items`, in their order, the names of the cells written under it: one pass, so that a caller finds the cells of a
/// shape by its place and does not search the whole list for each shape. The shapes are where `items` says in the document as it is now.
pub(crate) fn lift(doc: &mut Document, items: &[Lift], glued: &HashSet<(u32, bool)>) -> Result<Vec<Vec<&'static str>>, Problem> {
    lift_keeping(doc, items, glued, &Kept::new())
}

/// [`lift`] that leaves the cells `kept` to their formulas: they are among the names given back, for the caller to have them worked out.
pub(in crate::draw) fn lift_keeping(
    doc: &mut Document,
    items: &[Lift],
    glued: &HashSet<(u32, bool)>,
    kept: &Kept,
) -> Result<Vec<Vec<&'static str>>, Problem> {
    let followed = Followed { ends: glued, cells: kept };
    let mut plan = Plan { writes: Vec::new(), cached: Vec::new(), glued: Vec::new(), along: Vec::new(), rows: MAX_CARRIED_ROWS };
    let mut written: Vec<Vec<&'static str>> = Vec::with_capacity(items.len());
    {
        let reader = Reader::new(doc);
        for item in items {
            let (planned, cached, along) = (plan.writes.len(), plan.cached.len(), plan.along.len());
            plan_one(&reader, item, followed, &mut plan)?;
            let names = plan.writes.iter().skip(planned).map(|w| w.name).chain(plan.cached.iter().skip(cached).map(|(_, name, _)| *name));
            let framed: &[&'static str] = if plan.along.len() > along { &along::CHANGED } else { &[] };
            written.push(names.chain(framed.iter().copied()).collect());
        }
    }
    apply(doc, plan.writes)?;
    let glued = plan.glued.into_iter().flat_map(|(sheet, cells)| cells.map(|(name, cell)| (sheet.clone(), name, cell)));
    let glued: Vec<(SheetRef, CellWrite)> = glued
        .map(|(sheet, name, cell)| (sheet, CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing }))
        .collect();
    if !glued.is_empty() {
        doc.write_batch(glued)?;
    }
    let cached: Vec<(SheetRef, CellWrite)> = plan
        .cached
        .into_iter()
        .map(|(sheet, name, value)| {
            let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: CachedUnit::Keep };
            (sheet, CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation })
        })
        .collect();
    if !cached.is_empty() {
        doc.write_batch(cached)?;
    }
    along::carry(doc, &plan.along)?;
    Ok(written)
}

/// Refuses, in the words of the carry itself, a shape that a paste could not carry out of the turned and flipped groups that `by` leaves: a copy asks this before a Cut takes the shape off the page.
pub(in crate::draw) fn refuse_uncarried(reader: &Reader<'_>, at: &ShapeRef, by: Affine, rows: &mut usize) -> Result<(), Problem> {
    // A move alone carries every shape and every path.
    let turns = by.reflects() || !same_angle(tidy_angle(by.angle), 0.0);
    let Some(id) = reader.doc().shape(at).filter(|_| turns).map(|shape| shape.id) else { return Ok(()) };
    let (ends, cells) = (HashSet::new(), Kept::new());
    let mut plan = Plan { writes: Vec::new(), cached: Vec::new(), glued: Vec::new(), along: Vec::new(), rows: *rows };
    let planned = plan_one(reader, &Lift { id, at: at.clone(), by }, Followed { ends: &ends, cells: &cells }, &mut plan);
    *rows = plan.rows;
    planned?;
    if plan.along.iter().any(Along::is_unread) { Err(along::not_carried(id)) } else { Ok(()) }
}

/// The cells of a sheet whose formula calls a function that carries a point between frames (`PAR`, `LOC`, `LOCTOLOC`, `LOCTOPAR`, `ANGLETOLOC`,
/// `ANGLETOPAR`): the cells whose value depends on the frame the shape is in. A word of the formula that ends in `PAR(` or `LOC(` is enough; a
/// cell that only seems to call one is worked out once more and comes out as it was.
pub(crate) fn frame_cells(sheet: &Sheet) -> Vec<CellAddr> {
    let calls_one = |formula: &FormulaSlot| match formula {
        FormulaSlot::Local(f) => {
            let upper = f.source.to_ascii_uppercase();
            upper.contains("PAR(") || upper.contains("LOC(")
        }
        _ => false,
    };
    crate::draw::remap::cells(sheet).into_iter().filter(|(_, cell)| calls_one(&cell.formula)).map(|(addr, _)| addr).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/lift/tests.rs"]
mod tests;
