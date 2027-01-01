//! The Behavior dialog's Interaction style: a box (two-dimensional) made a line (one-dimensional) and back, drawn as it was.
//!
//! A line takes the four end cells: its ends are the middles of the frame's left and right sides, the begin against the way the shape points, and its pin, `Width`
//! and `Angle` follow from them by formulas. A box holds them as numbers, over the `GUARD`s that tie them to the ends of a line, and says `No Formula` for an end
//! cell that its master holds. `Height` and the flips stay, so what is drawn in the shape's own frame is drawn where it was. A connector glued to the shape lets
//! go and stays where it was, as do the ends of a line made a box, and the way back glues none of them again. Which shapes keep the way they are handled is
//! [`Blocked`]'s to say, and a guide is neither.

mod blocked;

pub use blocked::Blocked;

use std::collections::{BTreeSet, HashSet};

use diacraft_doc::{Cell, CellAddr, Connects, Document, FormulaSlot, ShapeRef, SheetRef, Value};

use super::behavior_tab::{Kind, kind_of};
use crate::draw::connectors::{Which, exact_formula_cell, set_glue};
use crate::draw::drop_scale::exact_length;
use crate::draw::protect::end_refusal;
use crate::draw::shapes::{end_cells, unglue_connectors};
use crate::draw::{Problem, Reader, checked, line_frame_cells, page_mut, scan, shape_mut};
use crate::stencil::maths::SameMaths;

/// The cells of a line that a box has none of.
const END_CELLS: [&str; 6] = ["BeginX", "BeginY", "EndX", "EndY", "BegTrigger", "EndTrigger"];

/// How a shape is handled: as a line with two ends, or as a box.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Interaction {
    Line,
    Box,
}

impl Interaction {
    /// The word `shape.set_behavior` takes.
    pub const fn word(self) -> &'static str {
        match self {
            Interaction::Line => "line",
            Interaction::Box => "box",
        }
    }

    pub(crate) fn from_word(word: &str) -> Option<Interaction> {
        [Interaction::Line, Interaction::Box].into_iter().find(|kind| kind.word() == word)
    }
}

/// How the shape at `at` is handled.
pub(super) fn of(reader: &Reader<'_>, at: &ShapeRef) -> Interaction {
    if reader.is_one_d(&SheetRef::Shape(at.clone())) { Interaction::Line } else { Interaction::Box }
}

/// Why the shape `id` cannot be made `wanted`, if it cannot. A shape that is `wanted` already is none.
pub(super) fn refusal(reader: &Reader<'_>, id: u32, at: &ShapeRef, wanted: Interaction) -> Option<Problem> {
    if kind_of(reader, at) == Kind::Guide {
        return Some(Problem::bad(format!("shape {id} is a guide: it is an aid, and it is neither a line nor a box")));
    }
    if of(reader, at) == wanted {
        return None;
    }
    Blocked::of(reader, at).map(|why| Problem::failed(why.words()))
}

/// Makes each shape of `found` what `wanted` says where it is not that already. → the `ID`s made over.
pub(super) fn apply(doc: &mut Document, page: u32, found: &[(u32, ShapeRef)], wanted: Interaction) -> Result<BTreeSet<u32>, Problem> {
    let mut made = BTreeSet::new();
    for (id, at) in found {
        if of(&Reader::new(doc), at) == wanted {
            continue;
        }
        let_go(doc, page, *id)?;
        match wanted {
            Interaction::Line => to_line(doc, page, at)?,
            Interaction::Box => to_box(doc, page, at)?,
        }
        made.insert(*id);
    }
    Ok(made)
}

/// Frees the end of each connector glued to shape `id` where it is: its glue goes with its `Connect` row and its trigger.
fn let_go(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let glued: Vec<(u32, &'static str)> = doc
        .page(page)
        .into_iter()
        .flat_map(|p| p.connects.iter())
        .filter(|c| c.to_sheet == id && c.from_sheet != id)
        .filter_map(|c| {
            let trigger = if end_cells(c.from_cell.as_deref())?.0 == "BeginX" { "BegTrigger" } else { "EndTrigger" };
            Some((c.from_sheet, trigger))
        })
        .collect();
    if glued.is_empty() {
        return Ok(());
    }
    unglue_connectors(doc, page, &BTreeSet::from([id]))?;
    let wanted: HashSet<u32> = glued.iter().map(|(from, _)| *from).collect();
    let found = scan::scan(doc, page, &wanted)?;
    for (from, trigger) in glued {
        let Some(at) = found.found.get(&from) else { continue };
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        shape.counted_sheet().remove_cell(&CellAddr::direct(trigger));
    }
    let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
    let kept = p.connects.iter().filter(|c| c.to_sheet != id || c.from_sheet == id || end_cells(c.from_cell.as_deref()).is_none()).cloned().collect();
    p.connects = Connects::from_vec(kept);
    Ok(())
}

/// Makes the two-dimensional shape at `at` a line where it stands.
fn to_line(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let cells: Vec<(&'static str, Cell)> = {
        let reader = Reader::new(doc);
        let n = |name: &str| reader.number(&sheet, name);
        let (width, height) = (n("Width"), n("Height"));
        let (sin, cos) = n("Angle").same_sin_cos();
        let mid = reader.pose(&sheet).up((width / 2.0, height / 2.0));
        let half = (width / 2.0 * cos, width / 2.0 * sin);
        let begin = (checked("BeginX", mid.0 - half.0)?, checked("BeginY", mid.1 - half.1)?);
        let end = (checked("EndX", mid.0 + half.0)?, checked("EndY", mid.1 + half.1)?);
        let mut cells =
            vec![("BeginX", exact_length(begin.0)), ("BeginY", exact_length(begin.1)), ("EndX", exact_length(end.0)), ("EndY", exact_length(end.1))];
        // `Height` stays as it is, and the local pin is in the middle of it.
        for (name, cell) in line_frame_cells(begin, end) {
            match name {
                "Height" => {}
                "LocPinY" => cells.push((name, exact_formula_cell("Height*0.5", height * 0.5))),
                _ => cells.push((name, cell)),
            }
        }
        cells
    };
    refuse_guarded(doc, at, &cells)?;
    write(doc, page, at, cells)
}

/// Makes the line at `at` a box where it stands: the glue of its ends and the ends themselves go, and its pin, `Width` and `Angle` become numbers.
fn to_box(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let id = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?.id;
    for begin in [true, false] {
        if let Some(locked) = end_refusal(doc, page, id, begin)? {
            return Err(locked);
        }
    }
    let cells: Vec<(&'static str, Cell)> = {
        let reader = Reader::new(doc);
        let n = |name: &str| reader.number(&sheet, name);
        vec![
            ("PinX", exact_length(n("PinX"))),
            ("PinY", exact_length(n("PinY"))),
            ("Width", exact_length(n("Width"))),
            ("Angle", Cell::constant(Value::from_number(n("Angle")).unwrap_or_else(|| Value::from_text("0")))),
        ]
    };
    for which in [Which::Begin, Which::End] {
        set_glue(doc, page, id, which, None)?;
    }
    // What the master or a style holds would show again where the shape's own cell only went away.
    let inherited: Vec<&str> = {
        let reader = Reader::new(doc);
        END_CELLS.into_iter().filter(|name| reader.resolver().inherits(&sheet, &CellAddr::direct(name))).collect()
    };
    write(doc, page, at, cells)?;
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut held = shape.counted_sheet();
    for gone in END_CELLS {
        let addr = CellAddr::direct(gone);
        if inherited.contains(&gone) {
            held.set_cell(&addr, Cell { formula: FormulaSlot::NoFormula, ..Cell::new() })?;
        } else {
            held.remove_cell(&addr);
        }
    }
    Ok(())
}

/// Refuses a line made of a box where `GUARD` keeps one of the cells that the line writes.
fn refuse_guarded(doc: &Document, at: &ShapeRef, cells: &[(&'static str, Cell)]) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    let kept = |name: &str| reader.resolver().resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.formula.cell).is_some_and(Cell::is_guarded);
    match cells.iter().map(|(name, _)| *name).find(|name| kept(name)) {
        Some(name) => Err(Problem::failed(format!("`{name}` is protected by GUARD and cannot be changed by a drag"))),
        None => Ok(()),
    }
}

/// Writes `cells` into the shape at `at`.
fn write(doc: &mut Document, page: u32, at: &ShapeRef, cells: Vec<(&'static str, Cell)>) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut held = shape.counted_sheet();
    for (name, cell) in cells {
        held.set_cell(&CellAddr::direct(name), cell)?;
    }
    Ok(())
}
