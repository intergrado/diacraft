//! Reverse Ends: the begin and the end of a one-dimensional shape swapped, so that the flow runs the other way, with the drawing kept.
//!
//! The rules are in `docs/commands/connectors.md`, "Reverse Ends": the end cells and the triggers swap, with their formulas; the
//! `Connect` rows swap `FromCell` and `FromPart`; the frame follows by its formulas through one recalculation, so no end is placed and no route made;
//! the `Geometry` rows are carried to the new frame and walked the other way; the label keeps its place on the page. A locked or
//! guarded shape is left alone and listed, and a path it cannot read keeps its rows ([`Reversal::geometry_kept`]). One walk of the page finds the
//! shapes; at most [`MAX_REVERSE_ROWS`] rows are read for the call, and of a shape what [`read_path`] reads; one batch of writes, one pass over the
//! `Connect` rows and one commit do the rest.
//!
//! A shape with a figure of its own ([`own_figure`]) is turned over whole ([`whole`]), after the others: its rows are not written.

mod own_figure;
mod own_words;
mod phases;
mod rows;
mod whole;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, CellWrite, Connect, Connects, Document, FormulaSlot, Shape, ShapeRef, SheetRef, Value, WriteOrigin,
};
use kurbo::{Affine, Point};

use self::own_figure::OwnFigures;
use self::own_words::OwnWords;
use self::rows::reverse_rows;
use self::whole::Whole;
use crate::draw::carried::{NewSection, OldSection, Path, SAME, carried_sections, read_path};
use crate::draw::label;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::scan;
use crate::draw::shapeops::{CRow, NurbsKnots};
use crate::draw::text_block::block_number;
use crate::draw::text_edit::stored_parts;
use crate::draw::{Problem, page_mut, require_page};
use crate::stencil::number_text;

/// The cells that swap, each with the one it swaps with: the place of the begin and the end (the two coordinates) and the triggers that name the shapes they are glued to.
const PAIRS: [(&str, &str); 3] = [("BeginX", "EndX"), ("BeginY", "EndY"), ("BegTrigger", "EndTrigger")];

/// The most rows of paths a call reads in all, counted before any is merged: past it the path of a shape is kept as it is.
pub(crate) const MAX_REVERSE_ROWS: usize = 200_000;

/// What a call of [`reverse_ends`] did. The shapes of `reversed` are in document order.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Reversal {
    /// The shapes whose begin and end were swapped.
    pub reversed: Vec<u32>,
    /// The shapes left alone because their `LockBegin` or `LockEnd` is on.
    pub locked: Vec<u32>,
    /// The other shapes left alone, each with the reason, in words.
    pub skipped: Vec<NotReversed>,
    /// Shapes of `reversed` whose path was left as their rows draw it, because it could not be read.
    pub geometry_kept: Vec<u32>,
}

/// A shape the call left as it was, and why (a whole sentence that begins with the shape).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotReversed {
    pub id: u32,
    pub why: String,
}

// ------------------------------------------------------------------ the plan

/// The label of a shape as it was: where the middle of its text block is in the shape's frame, and its `TxtAngle`.
struct Label {
    pin: P,
    angle: f64,
}

/// A shape to reverse as it was before anything was written, and what its ends become.
struct Ends {
    id: u32,
    at: ShapeRef,
    sheet: SheetRef,
    pose: Pose,
    /// The cells that swap: each name and the cell it is given.
    cells: Vec<(&'static str, Cell)>,
}

/// A shape to reverse whose drawing stays where it is on the page, with what was read of it before anything was written.
struct Plan {
    ends: Ends,
    size: P,
    path: Path,
    label: Option<Label>,
}

/// What a shape comes to before anything is written.
enum Verdict {
    /// Its path and its label are carried to its new frame.
    Reverse(Box<Plan>),
    /// It has a figure of its own, and goes over whole.
    TurnOver(Box<Whole>),
    Locked,
    Skip(String),
}

/// What one call may still read of the shapes it is given.
struct Reading {
    /// The rows of the paths to carry.
    rows: usize,
    figures: OwnFigures,
}

/// What the swap writes of one shape after the frame has been worked out again: the rows of each section that its path changes, and the label's cells.
struct Written {
    path: Vec<u32>,
    sections: Vec<NewSection>,
    label: Vec<(SheetRef, CellWrite)>,
    kept: bool,
}

impl Reversal {
    /// Why nothing was reversed, in words: the reason of the one shape named, or the first few of the several.
    pub fn refusal(&self, named: usize) -> String {
        let mut reasons: Vec<String> = self.skipped.iter().map(|k| k.why.clone()).collect();
        reasons.extend(self.locked.iter().map(|id| protected_words(*id)));
        match reasons.as_slice() {
            [only] => only.clone(),
            [] => crate::counted!(
                named,
                "none of the {n} shapes named has a begin and an end to swap",
                "none of the {n} shapes named has a begin and an end to swap",
            ),
            many => {
                let mut list = many.iter().take(3).cloned().collect::<Vec<_>>().join("; ");
                if many.len() > 3 {
                    list.push_str(&format!("; and {} more", many.len() - 3));
                }
                crate::counted!(
                    named,
                    "none of the {n} shapes named could be reversed: {words}",
                    "none of the {n} shapes named could be reversed: {words}",
                    words = list
                )
            }
        }
    }

    /// What the call did, in a sentence or two.
    pub fn says(&self) -> String {
        let mut words = match self.reversed.as_slice() {
            [only] => format!(
                crate::said!("Reversed shape {only}: its begin and end are swapped, with their glue, and the arrows stay on the ends of the path."),
                only = only
            ),
            many => crate::counted!(
                many.len(),
                "Reversed {n} shapes: their begin and end are swapped, with their glue, and the arrows stay on the ends of the path.",
                "Reversed {n} shapes: their begin and end are swapped, with their glue, and the arrows stay on the ends of the path.",
            ),
        };
        if !self.geometry_kept.is_empty() {
            words = format!(
                crate::said!(
                    "{why} The path of shape {shapes} could not be reversed (its rows are of a kind this command does not carry over, or too many), so it is drawn from its new begin as its own rows say."
                ),
                why = words,
                shapes = listed(&self.geometry_kept)
            );
        }
        let left: Vec<u32> = self.locked.iter().copied().chain(self.skipped.iter().map(|k| k.id)).collect();
        match left.len() {
            0 => words,
            1 => format!(crate::said!("{why} Left as it was: shape {shapes}."), why = words, shapes = listed(&left)),
            _ => format!(crate::said!("{why} Left as they were: shapes {shapes}."), why = words, shapes = listed(&left)),
        }
    }
}

/// Up to five `ids` as words: `3, 4, 9` and, past five, `3, 4, 9, 12, 13 and 40 more`.
fn listed(ids: &[u32]) -> String {
    let shown: Vec<String> = ids.iter().take(5).map(u32::to_string).collect();
    match ids.len().saturating_sub(5) {
        0 => shown.join(", "),
        more => format!("{} and {more} more", shown.join(", ")),
    }
}

fn protected_words(id: u32) -> String {
    format!(crate::said!("shape {id} has its begin or end protected (LockBegin or LockEnd), so it is left as it is"), id = id)
}

// ------------------------------------------------------------------ the formulas

/// The cell a reference to `name` names after a swap, if `name` is one of the cells that swap (in any letter case).
fn other_name(name: &str) -> Option<&'static str> {
    PAIRS.iter().find_map(|(a, b)| {
        if name.eq_ignore_ascii_case(a) {
            Some(*b)
        } else if name.eq_ignore_ascii_case(b) {
            Some(*a)
        } else {
            None
        }
    })
}

/// `source` with each reference to the shape's own `BeginX`, `EndX`, `BeginY`, `EndY`, `BegTrigger` or `EndTrigger` (no sheet before it, no index) naming the other one;
/// `None` when it has none, or does not parse (it is then moved as it is). The rest of the text is kept character for character.
fn swapped_refs(source: &str) -> Option<String> {
    let spans = diacraft_formula::reference_spans(source).ok()?;
    let mut out = String::with_capacity(source.len());
    let mut copied = 0_usize;
    for span in &spans {
        let reference = &span.reference;
        let [segment] = reference.path.as_slice() else { continue };
        if !reference.qualifiers.is_empty() || segment.index.is_some() || span.start < copied {
            continue;
        }
        let Some(other) = other_name(&segment.name) else { continue };
        out.push_str(source.get(copied..span.start)?);
        out.push_str(other);
        copied = span.end;
    }
    if copied == 0 {
        return None;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// The cell `name` of `shape` as a swap moves it: the cell the shape holds, its formula's references to its own ends turned; a formula that is inherited stays with its master and the
/// cell moves as the number it has; a cell the shape does not hold moves as the value it inherits. `None` for a cell with no value anywhere.
fn moved_cell(reader: &Reader<'_>, shape: &Shape, sheet: &SheetRef, name: &str) -> Option<Cell> {
    if let Some(held) = shape.sheet.cells.get(&CellName::new(name)) {
        let mut cell = held.clone();
        match &held.formula {
            FormulaSlot::Local(formula) => {
                if let Some(text) = swapped_refs(&formula.source) {
                    cell.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&text)));
                }
            }
            FormulaSlot::Inherit => cell.formula = FormulaSlot::Absent,
            FormulaSlot::Absent | FormulaSlot::NoFormula => {}
        }
        return cell.value.is_some().then_some(cell);
    }
    let found = reader.resolver().resolve(sheet, &CellAddr::direct(name))?;
    let value = found.value.cell.and_then(|c| c.value.clone())?;
    let unit = found.formula.cell.and_then(|c| c.unit.clone()).or_else(|| found.value.cell.and_then(|c| c.unit.clone()));
    Some(Cell { value: Some(value), unit, ..Cell::default() })
}

/// A clamped spline walked the other way: its control points, weights and knots go in the other order, the knots mirrored on the span they cover. `back` is where the reversed
/// row ends (where the row started); `None` for a spline whose knots are not clamped at its start, since its mirror is not a row the file format writes.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the degree is a whole number from 1 to 25")]
fn reverse_nurbs(back: Point, knots: &NurbsKnots, last_knot: f64, degree: f64, via: &[(Point, f64, f64)]) -> Option<CRow> {
    let whole = degree.round();
    if !(degree.is_finite() && (degree - whole).abs() < SAME && (1.0..=25.0).contains(&whole)) {
        return None;
    }
    // The degree is a whole number from 1 to 25.
    let d = whole as usize;
    let n = via.len().checked_add(2)?;
    if n <= d {
        return None;
    }
    let mut listed: Vec<f64> = Vec::with_capacity(n + 1);
    listed.push(knots.first_knot);
    listed.extend(via.iter().map(|v| v.1));
    listed.push(knots.second_last_knot);
    listed.push(last_knot);
    let mut weights: Vec<f64> = Vec::with_capacity(n);
    weights.push(knots.first_weight);
    weights.extend(via.iter().map(|v| v.2));
    weights.push(knots.last_weight);
    if !listed.iter().chain(&weights).all(|v| v.is_finite()) {
        return None;
    }
    // The knots the curve has: the listed ones, then the last one `degree` times.
    let mut full = listed;
    full.extend(std::iter::repeat_n(last_knot, d));
    let total = full.first()? + last_knot;
    let mirrored: Vec<f64> = full.iter().rev().map(|k| total - k).collect();
    let tolerance = SAME * total.abs().max(1.0);
    let sorted = mirrored.windows(2).all(|w| w[0] <= w[1] + tolerance);
    let clamped = mirrored.get(n..).is_some_and(|tail| tail.iter().all(|k| (k - tail[0]).abs() <= tolerance));
    if !sorted || !clamped {
        return None;
    }
    weights.reverse();
    let points: Vec<(Point, f64, f64)> =
        (1..n - 1).map(|i| Some((via.get(n - 2 - i)?.0, *mirrored.get(i)?, *weights.get(i)?))).collect::<Option<Vec<_>>>()?;
    Some(CRow::Nurbs {
        to: back,
        knots: NurbsKnots {
            second_last_knot: *mirrored.get(n - 1)?,
            last_weight: *weights.get(n - 1)?,
            first_knot: *mirrored.first()?,
            first_weight: *weights.first()?,
        },
        last_knot: *mirrored.get(n)?,
        degree,
        points,
    })
}

/// The cells that swap on the shape `id`, whose sheet is `sheet`, each with what it is given; else why its ends cannot swap, in words.
fn swapped_cells(reader: &Reader<'_>, shape: &Shape, sheet: &SheetRef, id: u32) -> Result<Vec<(&'static str, Cell)>, String> {
    let mut cells: Vec<(&'static str, Cell)> = Vec::with_capacity(6);
    for (a, b) in PAIRS {
        let (moved_a, moved_b) = (moved_cell(reader, shape, sheet, a), moved_cell(reader, shape, sheet, b));
        match (moved_a, moved_b) {
            (Some(x), Some(y)) => {
                if x != y {
                    cells.push((a, y));
                    cells.push((b, x));
                }
            }
            // A trigger on one end only (a connector made here, glued to the whole of a shape at one end) goes to the other end with the end it names, and the end it left
            // holds 0, as a style gives it. A shape that has none is left as it is; an end with no value cannot move.
            (Some(x), None) if a == "BegTrigger" => {
                cells.push((a, Cell::constant(Value::from_text("0"))));
                cells.push((b, x));
            }
            (None, Some(y)) if a == "BegTrigger" => {
                cells.push((a, y));
                cells.push((b, Cell::constant(Value::from_text("0"))));
            }
            _ if a == "BegTrigger" => {}
            _ => return Err(format!(crate::said!("shape {id} has a begin or end cell that holds no value, so its ends cannot be swapped"), id = id)),
        }
    }
    Ok(cells)
}

/// Judges the shape `id` at `at`.
fn judge(reader: &Reader<'_>, doc: &Document, id: u32, at: &ShapeRef, reading: &mut Reading) -> Verdict {
    let sheet = SheetRef::Shape(at.clone());
    let Some(shape) = doc.shape(at) else { return Verdict::Skip(format!(crate::said!("shape {id} is not there"), id = id)) };
    if !reader.is_one_d(&sheet) {
        return Verdict::Skip(format!(crate::said!("shape {id} is not a connector or a line: it has no begin and end to swap"), id = id));
    }
    if reader.number(&sheet, "LockBegin") != 0.0 || reader.number(&sheet, "LockEnd") != 0.0 {
        return Verdict::Locked;
    }
    let guarded = PAIRS
        .iter()
        .flat_map(|(a, b)| [*a, *b])
        .any(|name| reader.resolver().resolve(&sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some_and(Cell::is_guarded)));
    if guarded {
        return Verdict::Skip(format!(
            crate::said!("shape {id} has a cell of its begin or end that GUARD protects, so its ends cannot be swapped"),
            id = id
        ));
    }
    let cells = match swapped_cells(reader, shape, &sheet, id) {
        Ok(cells) => cells,
        Err(why) => return Verdict::Skip(why),
    };
    // The block is worked out for the turned frame when the shape shows text, its own or its master's, or holds a place or an angle for text typed later.
    // A master's pins are the shape's too: they stay where they are in a frame that turns.
    let block = shape.text.is_some()
        || !stored_parts(reader.resolver(), at).is_empty()
        || shape.sheet.cells.contains_key(&CellName::new("TxtAngle"))
        || label::PINS.iter().any(|(name, _)| reader.is_set(&sheet, &CellAddr::direct(name)));
    let ends = Ends { id, at: at.clone(), pose: reader.pose(&sheet), sheet, cells };
    if reading.figures.holds(reader, at, shape) {
        let words = block.then(|| OwnWords::read(reader, &ends));
        return Verdict::TurnOver(Box::new(Whole { ends, words }));
    }
    // Where no sheet holds a pin cell, the pin is where the formula puts it.
    let pin = |name| block_number(reader, &ends.sheet, name);
    let label = block.then(|| Label { pin: (pin("TxtPinX"), pin("TxtPinY")), angle: reader.number(&ends.sheet, "TxtAngle") });
    let size = (reader.number(&ends.sheet, "Width"), reader.number(&ends.sheet, "Height"));
    let path = read_path(reader, at, crate::draw::hand::MAX_ROWS, false, &mut reading.rows);
    Verdict::Reverse(Box::new(Plan { ends, size, path, label }))
}

// ------------------------------------------------------------------ the writes

/// The sections of the shape's reversed path, or `None` when a row cannot be carried over. A path the rows draw the other way already (a straight line)
/// is left as it is, with its formulas.
fn reversed_path(plan: &Plan, sections: &[OldSection], map: Affine) -> Option<Vec<NewSection>> {
    carried_sections(sections, plan.size, map, plan.size, |rows| reverse_rows(&rows))
}

/// The `TxtAngle` with which a text block that lay at `angle` in the frame `old` runs the same way on the page in the frame `new`. The block lies at the shape's angle with `TxtAngle` added,
/// or taken off under one flip.
fn turned_angle(old: &Pose, angle: f64, new: &Pose) -> f64 {
    let net = if old.flip_x == old.flip_y { old.angle + angle } else { old.angle - angle };
    if new.flip_x == new.flip_y { net - new.angle } else { new.angle - net }
}

/// The cells that keep the label where it is on the page and the way it lies there, for the frame the shape has now (`new`) and the one it had (`plan.ends.pose`). A pin that a
/// formula drives keeps it, and its number goes where [`label::pin_cell`] says, as a reroute writes it.
fn label_writes(plan: &Plan, label: &Label, map: Affine, new: &Pose, reader: &Reader<'_>) -> Vec<(SheetRef, CellWrite)> {
    let at = map * Point::new(label.pin.0, label.pin.1);
    let mut writes = Vec::new();
    let mut put = |addr: CellAddr, want: f64| {
        let edit = CellEdit::Value(Value::from_text(&number_text(want)));
        writes.push((plan.ends.sheet.clone(), CellWrite { addr, edit, origin: WriteOrigin::Drawing }));
    };
    // A pin is written only where it has to change: a pin cell that no sheet holds, and whose formula puts it there, is left to follow the line.
    for ((name, creation), want) in label::PINS.into_iter().zip([at.x, at.y]) {
        let Some(addr) = label::pin_cell(reader, &plan.ends.sheet, name, creation) else { continue };
        let now =
            if addr == CellAddr::direct(name) { block_number(reader, &plan.ends.sheet, name) } else { reader.addr_number(&plan.ends.sheet, &addr) };
        if want.is_finite() && (now - want).abs() > SAME {
            put(addr, want);
        }
    }
    let want = label::wrapped(turned_angle(&plan.ends.pose, label.angle, new));
    // A label laid along its line keeps following it: its formula is turned over with the ends, and not replaced by the angle it shows now.
    let laid = reader
        .resolver()
        .resolve(&plan.ends.sheet, &CellAddr::direct("TxtAngle"))
        .and_then(|found| found.formula.cell)
        .and_then(|cell| cell.formula.text());
    if let Some(formula) = laid.and_then(label::reversed_along_path)
        && want.is_finite()
    {
        let formula = diacraft_formula::parse(&formula).into();
        let edit = CellEdit::Formula { formula, value: Some(Value::from_text(&number_text(want))) };
        writes.push((plan.ends.sheet.clone(), CellWrite { addr: CellAddr::direct("TxtAngle"), edit, origin: WriteOrigin::Drawing }));
    } else if want.is_finite() && label::wrapped(reader.number(&plan.ends.sheet, "TxtAngle") - want).abs() > SAME {
        put(CellAddr::direct("TxtAngle"), want);
    }
    writes
}

/// Reverses the begin and the end of the one-dimensional shapes `ids` of page `page`. Each shape that has a begin and an end, whose `LockBegin` and
/// `LockEnd` are off and no cell of whose ends `GUARD` protects, is reversed; the others are left as they are and said in the answer. A shape with a figure of its own goes over whole,
/// after the others, so that what is glued to its points is routed again to where they are then. All or nothing as an edit: an error leaves the document as it was.
/// A page or a shape that is not there is an error, in words.
pub fn reverse_ends(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Reversal, Problem> {
    require_page(doc, page)?;
    let before = doc.clone();
    let (_, named) = scan::named(&before, page, ids)?;
    let mut out = Reversal::default();
    let (mut plans, mut whole): (Vec<Plan>, Vec<Whole>) = (Vec::new(), Vec::new());
    {
        let reader = Reader::new(&before);
        let mut reading = Reading { rows: MAX_REVERSE_ROWS, figures: OwnFigures::new() };
        for (id, at) in &named {
            match judge(&reader, &before, *id, at, &mut reading) {
                Verdict::Reverse(plan) => plans.push(*plan),
                Verdict::TurnOver(plan) => whole.push(*plan),
                Verdict::Locked => {
                    out.locked.push(*id);
                    continue;
                }
                Verdict::Skip(why) => {
                    out.skipped.push(NotReversed { id: *id, why });
                    continue;
                }
            }
            out.reversed.push(*id);
        }
    }
    if !plans.is_empty() {
        phases::carry_over(doc, &before, page, &plans, &mut out)?;
    }
    if !whole.is_empty() {
        let without = doc.clone();
        whole::turn_over(doc, &without, page, &whole)?;
    }
    Ok(out)
}

/// The `Connect` rows of the shapes in `ids` after a swap: `FromCell` and `FromPart` name the other end, and everything else is kept.
fn swap_connects(doc: &mut Document, page: u32, ids: &HashSet<u32>) -> Result<(), Problem> {
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    if !p.connects.iter().any(|c| ids.contains(&c.from_sheet)) {
        return Ok(());
    }
    let list: Vec<Connect> = p.connects.iter().map(|c| if ids.contains(&c.from_sheet) { swapped_connect(c) } else { c.clone() }).collect();
    p.connects = Connects::from_vec(list);
    Ok(())
}

fn swapped_connect(c: &Connect) -> Connect {
    let mut out = c.clone();
    if let Some(name) = c.from_cell.as_deref() {
        let other = [("BeginX", "EndX"), ("BeginY", "EndY")].iter().find_map(|(a, b)| {
            if name.eq_ignore_ascii_case(a) {
                Some(*b)
            } else if name.eq_ignore_ascii_case(b) {
                Some(*a)
            } else {
                None
            }
        });
        if let Some(other) = other {
            out.from_cell = Some(Arc::from(other));
        }
    }
    out.from_part = c.from_part.map(swapped_part);
    out
}

/// The `FromPart` of a `Connect` row after a swap: 7 and 8 are the begin's x and y, 10 and 11 the end's, 9 and 12 the begin and the end; any other part is as it was. A swap
/// of a swap is the part it began with.
fn swapped_part(part: u32) -> u32 {
    match part {
        7 => 10,
        10 => 7,
        8 => 11,
        11 => 8,
        9 => 12,
        12 => 9,
        other => other,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/reverse/tests.rs"]
mod tests;
