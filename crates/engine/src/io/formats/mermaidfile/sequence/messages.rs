//! The messages of a sequence diagram: each an instance of the master of its arrow, a straight level line glued at both ends, or a self message, with its text above the line or
//! beside the loop.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, Sheet, Value};
use diacraft_mermaid::{Head, Line, Message, Sequence, Step};

use super::maker::{Maker, unroute};
use super::plan::{BESIDE, End, LOOP, Plan, Run, TEXT_POINTS};
use super::widths::MARGINS;
use crate::draw::EndGlue;
use crate::draw::shapes::LINK_FRAME;
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Unmade, dress};
use crate::graphpage::lettering::{Letters, Ruler, paragraphs, set_edge_block};
use crate::graphpage::{LABEL_SPACE, path};
use crate::stencil::{length_formula, plain};

const CALL: &str = "uml-sequence.message";
const REPLY: &str = "uml-sequence.reply-message";
const SIGNAL: &str = "uml-sequence.async-message";
const OWN: &str = "uml-sequence.self-message";

/// The text of a message stands this far above its line.
const ABOVE: f64 = 0.04;

/// The shapes the messages are glued to: the lifelines by participant and the bars in the plan's order.
pub(super) struct Held<'a> {
    pub(super) lifelines: &'a [u32],
    pub(super) bars: &'a [u32],
}

/// Makes the messages in the order of the text.
pub(super) fn make(
    maker: &mut Maker,
    doc: &mut Document,
    sequence: &Sequence,
    plan: &Plan,
    held: &Held<'_>,
    ruler: &mut Ruler,
) -> Result<(), Unmade> {
    for run in &plan.runs {
        let Some(Step::Message(message)) = sequence.steps.get(run.step) else { continue };
        let ends = ends_of(maker, plan, held, message, run);
        let is_own = message.from == message.to;
        let master = match message.line {
            _ if is_own => OWN,
            Line::Call => CALL,
            Line::Reply => REPLY,
            Line::Signal => SIGNAL,
        };
        let mut shape = maker.line(doc, master, &message.label, ends)?;
        if is_own {
            // The loop's frame and its text block are the master's.
            unroute(&mut shape, &LINK_FRAME);
        } else {
            dress(&mut shape);
            draw_line(&mut shape, ends[0].1, ends[1].1);
        }
        marks(doc, &mut shape, message);
        let size = (!message.label.is_empty()).then(|| ruler.size(&paragraphs(&message.label), &Letters { size: TEXT_POINTS, ..Letters::USUAL }));
        if let Some((width, height)) = size {
            let block = (width + 2.0 * LABEL_SPACE.0, height + MARGINS);
            let sheet = Arc::make_mut(&mut shape.sheet);
            if is_own {
                text_beside(sheet, block);
            } else {
                text_above(sheet, block, ends[1].1.0 >= ends[0].1.0);
                set_edge_block(&mut shape);
            }
            maker.push(shape);
            maker.text_of_last(block);
        } else {
            maker.push(shape);
        }
    }
    Ok(())
}

/// The begin and the end of `message`, each with its glue.
fn ends_of(maker: &mut Maker, plan: &Plan, held: &Held<'_>, message: &Message, run: &Run) -> [(Option<EndGlue>, (f64, f64)); 2] {
    [(message.from, &run.from), (message.to, &run.to)].map(|(participant, end): (usize, &End)| {
        let glue = match end.bar.and_then(|place| plan.bars.get(place).zip(held.bars.get(place).copied())) {
            Some((bar, id)) => maker.bar_glue(id, bar, end.depth, end.on_right),
            None => held.lifelines.get(participant).copied().and_then(|id| maker.lifeline_glue(id, end.depth)),
        };
        (glue, maker.at(end.x, end.depth))
    })
}

/// Gives `shape` the straight line from `from` to `to` as its geometry: no router runs.
fn draw_line(shape: &mut Shape, from: (f64, f64), to: (f64, f64)) {
    let width = (to.0 - from.0).hypot(to.1 - from.1);
    let Some(rows) = path::rows(shape) else { return };
    path::append(rows, "MoveTo", (0.0, 0.0));
    path::append(rows, "LineTo", (width, 0.0));
    path::follow_width(rows, width);
}

/// Writes the line ends and the pattern of the arrow of `message` where the master has others.
fn marks(doc: &Document, shape: &mut Shape, message: &Message) {
    let pattern = if message.line == Line::Reply { 2.0 } else { 1.0 };
    let wanted = [("BeginArrow", mark(message.begin), 0.0), ("EndArrow", mark(message.end), 0.0), ("LinePattern", pattern, 1.0)];
    let master = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.shapes.get(0));
    let held = |name: &str| master.and_then(|theirs| theirs.sheet.cell(name)).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let changes: Vec<(&str, f64)> =
        wanted.iter().filter(|(name, value, usual)| held(name).unwrap_or(*usual) != *value).map(|(n, v, _)| (*n, *v)).collect();
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in changes {
        put(sheet, name, plain(value));
    }
}

/// The number of the line end that shows `head`.
fn mark(head: Head) -> f64 {
    match head {
        Head::None => 0.0,
        Head::Filled => 4.0,
        Head::Open => 3.0,
        Head::Cross => 23.0,
    }
}

/// Puts the text block of a message above the middle of its line by the handle the master has for its text, so that it keeps its place when the line moves. A line that
/// runs to the left is turned round, and so is what is above it.
fn text_above(sheet: &mut Sheet, (_, height): (f64, f64), is_rightward: bool) {
    let width = sheet.cell("Width").and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or_default();
    let up = ABOVE + height / 2.0;
    let (formula, up) = if is_rightward { (format!("TxtHeight*0.5+{ABOVE}"), up) } else { (format!("-{ABOVE}-TxtHeight*0.5"), -up) };
    handle(sheet, "X", length_formula("Width*0.5", width / 2.0));
    handle(sheet, "Y", length_formula(&formula, up));
    put(sheet, "TxtPinX", length_formula("SETATREF(Controls.TextPosition)", width / 2.0));
    put(sheet, "TxtPinY", length_formula("SETATREF(Controls.TextPosition.Y)", up));
    put(sheet, "TxtHeight", length_formula("TEXTHEIGHT(TheText,TxtWidth)", height));
}

/// Puts the text block of a self message right of its loop, by the same handle, as wide as its longest line.
fn text_beside(sheet: &mut Sheet, (width, height): (f64, f64)) {
    let right = format!("Width+{BESIDE}+TxtWidth*0.5");
    handle(sheet, "X", length_formula(&right, LOOP + BESIDE + width / 2.0));
    put(sheet, "TxtWidth", length_formula("TEXTWIDTH(TheText)", width));
    put(sheet, "TxtHeight", length_formula("TEXTHEIGHT(TheText,TxtWidth)", height));
    put(sheet, "TxtLocPinX", length_formula("TxtWidth*0.5", width / 2.0));
    put(sheet, "TxtLocPinY", length_formula("TxtHeight*0.5", height / 2.0));
}

/// Writes a cell of the instance's own `TextPosition` handle; the rest of the row is the master's.
fn handle(sheet: &mut Sheet, cell: &str, value: Cell) {
    let at = CellAddr::in_row("Control", None, RowKey::name("TextPosition"), cell);
    // A sheet with no room for the cell keeps the place of its master's handle.
    sheet.set_cell(&at, value).ok();
}
