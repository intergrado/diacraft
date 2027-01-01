//! Ducts that join (item 6): DiaCraft's own way of doing what the support page
//! describes, written in the cells of the shapes, so that a file holds what the window shows and the drop or the move is one undo step.
//!
//! [`arrive`] says when a duct joins, [`join`] turns it into place and glues it, and [`size_writes`] says what size it takes. Registers, grilles, diffusers
//! and the equipment are never joined: their masters are not ducts.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, FormulaSlot, Lookup, Origin, RowKey, ShapeRef, SheetRef, Value};

use super::frame::{from_pin, turned};
use crate::draw::{ConnectionPoint, Problem, Reader, evaluate_cell, settle, sheet_refs, write_cells};
use crate::stencil::{known_master, number_text};

/// How near two connection points must be, in paper inches, for a duct to join another: a drop or a drag that lets go with its point on the other's (a snap puts it there).
const NEAR_PAPER: f64 = 0.08;

/// The most shapes of one edit looked at: a move of more ducts than this joins none (a move of a whole plan moves ducts that are joined already).
const MAX_ARRIVING: usize = 64;

/// The stencil of the ducts.
const STENCIL: &str = "hvac-ductwork.";

/// Each duct of HVAC Ductwork that joins, and its size rows that follow its height: what a join reads of the duct that arrives.
const DUCTS: [(&str, &[&str]); 16] = [
    ("branch-duct", WIDTH_DEPTH),
    ("straight-duct", WIDTH_DEPTH),
    ("vertical-duct", WIDTH_DEPTH),
    ("3-way-junction", WIDTH_DEPTH),
    ("beveled-junction", WIDTH_DEPTH),
    ("junction", WIDTH_DEPTH),
    ("miter-bend", &[]),
    ("tee-junction", &["DuctWidth", "DuctDepth", "DuctLength"]),
    ("variable-bend", &[]),
    ("y-junction", WIDTH_DEPTH),
    ("flexible-connection-1", WIDTH_DEPTH),
    ("flexible-connection-2", WIDTH_DEPTH),
    ("offset-transition", &["DuctWidth", "DuctLength"]),
    ("transition", &["DuctWidth", "DuctLength"]),
    ("damper-with-duct", WIDTH_DEPTH),
    ("vav-box", &[]),
];
const WIDTH_DEPTH: &[&str] = &["DuctWidth", "DuctDepth"];

/// The bends, and the share of their width that each opening is drawn at. Their width and depth are data of their own (M10) and size nothing of the figure.
const BENDS: [(&str, f64); 2] = [("miter-bend", 0.5), ("variable-bend", 0.8)];

/// The share of its width that the master `id` draws each opening at, when it is a bend.
fn opening(id: &str) -> Option<f64> {
    let local = id.strip_prefix(STENCIL)?;
    BENDS.iter().find(|(bend, _)| *bend == local).map(|(_, share)| *share)
}

/// The size rows of the master `id` that follow its height, when it is a duct that joins.
pub(super) fn ties(id: &str) -> Option<&'static [&'static str]> {
    let local = id.strip_prefix(STENCIL)?;
    DUCTS.iter().find(|(duct, _)| *duct == local).map(|(_, rows)| *rows)
}

/// The master spec of a drawing master if it is a duct of HVAC Ductwork that joins: told by its identity ([`known_master`]) through the catalogue's tables, no lookup by name.
fn duct_master(master: &diacraft_doc::Master) -> Option<&'static crate::stencil::MasterSpec> {
    let (_, spec) = known_master(master).filter(|(stencil, _)| *stencil == "hvac-ductwork")?;
    ties(spec.id).map(|_| spec)
}

/// Whether the top-level shape `id` of `page` is a duct that joins: found through the session's index of the page (`require_shape_indexed`), which reads the chunks an edit replaced
/// and not the whole list.
fn is_duct(doc: &Document, page: u32, id: u32) -> bool {
    let Ok(at) = crate::draw::require_shape_indexed(doc, page, id) else { return false };
    at.path.len() == 1 && doc.shape(&at).and_then(|shape| shape.master).and_then(|m| doc.master(m)).is_some_and(|m| duct_master(m.as_ref()).is_some())
}

fn row_value(row: &str) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(row), "Value")
}

/// The shapes (`Sheet.<id>!`) that the formulas of the pin and the angle of the shape at `a` name.
fn pin_names(doc: &Document, a: &ShapeRef) -> Vec<u32> {
    let Some(shape) = doc.shape(a) else { return Vec::new() };
    ["PinX", "PinY", "Angle"]
        .iter()
        .filter_map(|name| match &shape.sheet.cell(name)?.formula {
            FormulaSlot::Local(formula) => Some(sheet_refs(&formula.source)),
            _ => None,
        })
        .flatten()
        .map(|(_, _, id)| id)
        .collect()
}

/// The ducts that follow the duct `id`: those whose pin or angle names it, and those that follow one of them, through any length of chain. A join of `id` to one of them would make pins that read
/// each other round and round.
fn followers(doc: &Document, ducts: &[(u32, ShapeRef, &'static crate::stencil::MasterSpec)], id: u32) -> HashSet<u32> {
    let mut named_by: HashMap<u32, Vec<u32>> = HashMap::new();
    for (duct, at, _) in ducts {
        for named in pin_names(doc, at) {
            named_by.entry(named).or_default().push(*duct);
        }
    }
    // Each duct is put on the list once, so the walk ends however the pins read each other.
    let mut found = HashSet::new();
    let mut next = vec![id];
    while let Some(one) = next.pop() {
        for &follower in named_by.get(&one).into_iter().flatten() {
            if follower != id && found.insert(follower) {
                next.push(follower);
            }
        }
    }
    found
}

/// A number written with every digit.
fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// The ducts `ids` of `page` that were dropped or moved join a duct their point arrived on: the caller's edit, which is then one undo step.
///
/// A duct of HVAC Ductwork that has connection points (not a line, a register or a piece of equipment), dropped or moved so
/// that one of its points lies within [`NEAR_PAPER`] of a point of another such duct on the page, on paper, joins it; of several, the nearest pair.
/// A duct that holds the other already, or that the other follows through any chain of ducts, is passed over (a duct that follows another is moved
/// with it and is not joined again; a ring of joins would make pins that read each other).
pub(super) fn arrive(doc: &mut Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    if ids.is_empty() || ids.len() > MAX_ARRIVING {
        return Ok(());
    }
    // A drop or a move of no duct costs a look at the shapes it names (most edits of most drawings).
    if !ids.iter().any(|id| is_duct(doc, page, *id)) {
        return Ok(());
    }
    let Some(p) = doc.page(page) else { return Ok(()) };
    let mut known: HashMap<u32, Option<&'static crate::stencil::MasterSpec>> = HashMap::new();
    let ducts: Vec<(u32, ShapeRef, &'static crate::stencil::MasterSpec)> = p
        .shapes
        .iter()
        .enumerate()
        .filter_map(|(at, shape)| {
            let master = shape.master?;
            let spec = (*known.entry(master).or_insert_with(|| doc.master(master).and_then(|m| duct_master(m.as_ref()))))?;
            let at = u32::try_from(at).ok()?;
            Some((shape.id, ShapeRef { owner: diacraft_doc::Owner::Page(page), path: vec![at] }, spec))
        })
        .collect();
    if ducts.len() < 2 {
        return Ok(());
    }
    let near = NEAR_PAPER * crate::draw::units_per_inch(doc, page);
    // Each duct's points are read once for the call, and again after a join, which moves ducts.
    let mut points: HashMap<u32, Vec<ConnectionPoint>> = HashMap::new();
    for id in ids {
        let Some((_, b_at, b_spec)) = ducts.iter().find(|(d, ..)| d == id) else { continue };
        let found = {
            let reader = Reader::new(doc);
            let own = points.entry(*id).or_insert_with(|| reader.connection_points(b_at)).clone();
            let mut best: Option<(f64, u32, usize, usize)> = None;
            let held = pin_names(doc, b_at);
            let mut following: Option<HashSet<u32>> = None;
            for (other, a_at, _) in ducts.iter().filter(|(d, ..)| d != id) {
                let theirs = points.entry(*other).or_insert_with(|| reader.connection_points(a_at));
                // This duct's nearest pair, if nearer than the best so far.
                let mut here = best;
                for (j, pb) in own.iter().enumerate() {
                    for (i, pa) in theirs.iter().enumerate() {
                        let d = (pa.x - pb.x).hypot(pa.y - pb.y);
                        if d <= near && here.is_none_or(|(least, ..)| d < least) {
                            here = Some((d, *other, i, j));
                        }
                    }
                }
                // Asked of a duct that would be chosen only: a duct the arriving one holds already, or one that follows it, is passed over.
                if here != best && !held.contains(other) && !following.get_or_insert_with(|| followers(doc, &ducts, *id)).contains(other) {
                    best = here;
                }
            }
            best
        };
        if let Some((_, other, i, j)) = found {
            let (_, a_at, a_spec) = ducts.iter().find(|(d, ..)| *d == other).ok_or_else(|| Problem::failed("the duct went away"))?;
            join(doc, page, (other, a_at.clone(), i, a_spec), (*id, b_at.clone(), j, b_spec))?;
            points.clear();
        }
    }
    Ok(())
}

/// Whether the shape at `at` holds a value of its own in the size row `row` and does not take its master's: a number a person gave it, or an earlier join.
fn has_own(doc: &Document, at: &ShapeRef, row: &str) -> bool {
    doc.shape(at).is_some_and(|shape| matches!(shape.sheet.lookup(&row_value(row)), Lookup::Found(cell) if cell.origin() == Origin::Local))
}

/// What the duct `b`, at `b_at`, takes of the size of the duct `a`: the writes of its width, and of its depth where that does not follow its height.
///
/// With a scale the size is the number that `a`'s rows hold. With none a straight duct's numbers are the sizes it is drawn at, and a bend's are true sizes: a duct that joins a bend takes the width of the
/// bend's opening, where nothing but its master gives the number; a bend keeps its own numbers, but for those of another bend.
fn size_writes(
    doc: &Document,
    page: u32,
    (a_at, a_spec): (&ShapeRef, &crate::stencil::MasterSpec),
    (b_at, b_spec): (&ShapeRef, &crate::stencil::MasterSpec),
) -> Vec<(SheetRef, CellAddr, CellEdit)> {
    let (a_sheet, b_sheet) = (SheetRef::Shape(a_at.clone()), SheetRef::Shape(b_at.clone()));
    let plain = (crate::draw::units_per_inch(doc, page) - 1.0).abs() < 1e-9;
    let b_is_bend = opening(b_spec.id).is_some();
    if plain && b_is_bend && opening(a_spec.id).is_none() {
        return Vec::new();
    }
    let drawn = match opening(a_spec.id) {
        Some(share) if plain && !b_is_bend => evaluate_cell(doc, &a_sheet, CellAddr::direct("Width")).map(|width| share * width),
        _ => None,
    };
    let size = |row: &str| {
        let held = evaluate_cell(doc, &a_sheet, row_value(row))?;
        Some(drawn.filter(|_| !has_own(doc, a_at, row)).unwrap_or(held))
    };
    let length = |number: f64| CellEdit::Cell(Cell::constant(Value::from_text(&number_text(number))).with_unit("MM"));
    let tied = |row: &str| ties(b_spec.id).is_some_and(|rows| rows.contains(&row));
    let mut writes = Vec::new();
    if let Some(width) = size("DuctWidth") {
        if tied("DuctWidth") {
            writes.push((b_sheet.clone(), CellAddr::direct("Height"), CellEdit::Value(Value::from_text(&number_text(width)))));
        } else {
            writes.push((b_sheet.clone(), row_value("DuctWidth"), length(width)));
        }
    }
    if !tied("DuctDepth")
        && let Some(depth) = size("DuctDepth")
        && evaluate_cell(doc, &b_sheet, row_value("DuctDepth")).is_some()
    {
        writes.push((b_sheet, row_value("DuctDepth"), length(depth)));
    }
    writes
}

/// Joins the duct `b` by its point `j` to the duct `a` at its point `i`:
///
/// * **it turns into place**: `b`'s `Angle` is `Sheet.a!Angle` plus the constant that makes its point face the other way from `a`'s (each point's
///   `DirX`, `DirY`, as the page shows them);
/// * **it takes the size** of `a` ([`size_writes`]): its `Height` where its width row follows its height, else the row itself; and its depth
///   row the same where it does not follow the height;
/// * **it glues**: `b`'s `PinX` and `PinY` are formulas of `a`'s point `i` (`Sheet.a!PinX`, `Sheet.a!Connections.X<i>`, `Sheet.a!Angle`) less `b`'s
///   own point `j` turned by its angle, so that `b` follows `a` when `a` moves, turns or is resized. A move of `b` itself writes its pin and lets go.
fn join(
    doc: &mut Document,
    page: u32,
    (a, a_at, i, a_spec): (u32, ShapeRef, usize, &crate::stencil::MasterSpec),
    (b, b_at, j, b_spec): (u32, ShapeRef, usize, &crate::stencil::MasterSpec),
) -> Result<(), Problem> {
    let before = doc.clone();
    let (a_sheet, b_sheet) = (SheetRef::Shape(a_at.clone()), SheetRef::Shape(b_at.clone()));
    let reader = Reader::new(doc);
    let (pa, pb) = (
        reader.connection_points(match &a_sheet {
            SheetRef::Shape(at) => at,
            _ => return Ok(()),
        }),
        reader.connection_points(match &b_sheet {
            SheetRef::Shape(at) => at,
            _ => return Ok(()),
        }),
    );
    let (Some(pa), Some(pb)) = (pa.get(i).copied(), pb.get(j).copied()) else { return Ok(()) };
    let (pose_a, pose_b) = (reader.pose(&a_sheet), reader.pose(&b_sheet));
    // The way B's point faces in B's frame, its flips kept (the page's way turned back by B's angle). The points of all ducts face alike, so that two that are against each other meet.
    let (s, c) = (-pose_b.angle).sin_cos();
    let local = (pb.dir_x * c - pb.dir_y * s, pb.dir_x * s + pb.dir_y * c);
    let turn = if pa.dir_x.hypot(pa.dir_y) > 1e-12 && local.0.hypot(local.1) > 1e-12 {
        (-pa.dir_y).atan2(-pa.dir_x) - local.1.atan2(local.0)
    } else {
        pose_b.angle
    };
    let offset = turn - pose_a.angle;
    let sign = |flip: bool| if flip { "-1" } else { "1" };
    let w = format!("Sheet.{a}!");
    let (ni, nj) = (i + 1, j + 1);
    let of_a = from_pin(&w, (&format!("Connections.X{ni}"), &format!("Connections.Y{ni}")), (sign(pose_a.flip_x), sign(pose_a.flip_y)));
    let of_b = from_pin("", (&format!("Connections.X{nj}"), &format!("Connections.Y{nj}")), (sign(pose_b.flip_x), sign(pose_b.flip_y)));
    let ((ax, ay), (bx, by)) = (turned(&of_a, &format!("{w}Angle")), turned(&of_b, "Angle"));
    let pin_x = format!("{w}PinX+{ax}-({bx})");
    let pin_y = format!("{w}PinY+{ay}-({by})");
    let angle = format!("{w}Angle+{}", digits(offset));
    let formula = |text: &str, unit: &str| CellEdit::Cell(Cell::with_formula(text, None).with_unit(unit));
    let mut writes = vec![
        (b_sheet.clone(), CellAddr::direct("Angle"), formula(&angle, "DEG")),
        (b_sheet.clone(), CellAddr::direct("PinX"), formula(&pin_x, "MM")),
        (b_sheet.clone(), CellAddr::direct("PinY"), formula(&pin_y, "MM")),
    ];
    writes.extend(size_writes(doc, page, (&a_at, a_spec), (&b_at, b_spec)));
    write_cells(doc, writes)?;
    settle(doc, &before, page, &[b], &[])
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/hooks/duct_join/tests.rs"]
pub(super) mod tests;
