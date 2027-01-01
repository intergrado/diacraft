//! The frames of the blocks of a sequence diagram: a fragment of the UML Sequence stencil for each block, and for each `alt` and each divided `par` or `critical` a list of
//! Interaction operands, made behind everything else in the order the text opens them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, Document, Shape, Value};
use diacraft_mermaid::{Block, Sequence, Step};

use super::maker::{Maker, blank_text, left_aligned, small_letters};
use super::plan::{Frame, Guard, Plan, TEXT_POINTS};
use super::rows::is_list;
use super::widths::{MARGINS, guard};
use crate::draw::ties::{IN_LIST, LIST_MEMBERS, Ties};
use crate::graphpage::LABEL_SPACE;
use crate::graphpage::cells::put;
use crate::graphpage::instances::Unmade;
use crate::graphpage::lettering::{Letters, Ruler, paragraphs};
use crate::graphpage::node::{pin, set_size};
use crate::stencil::{length, length_formula};

const LOOP_FRAGMENT: &str = "uml-sequence.loop-fragment";
const OPTIONAL_FRAGMENT: &str = "uml-sequence.optional-fragment";
const OTHER_FRAGMENT: &str = "uml-sequence.other-fragment";
const ALTERNATIVE_FRAGMENT: &str = "uml-sequence.alternative-fragment";
const OPERAND: &str = "uml-sequence.interaction-operand";

/// The shares of its operand's width and height that the text block of the master's guard has.
const GUARD_SHARE: (f64, f64) = (0.47, 0.248);

/// The box of a shape on the plan: its left edge and its top, its right edge and its lower one.
type Room = (f64, f64, f64, f64);

/// Makes the frames of the blocks, each list with its operands after it. The page `page` holds nothing yet.
pub(super) fn make(maker: &mut Maker, doc: &mut Document, page: u32, sequence: &Sequence, plan: &Plan, ruler: &mut Ruler) -> Result<(), Unmade> {
    let parts = parts(sequence);
    for frame in &plan.frames {
        let Some(Step::Open { block, is_divided, .. }) = sequence.steps.get(frame.step) else { continue };
        let Some(texts) = parts.get(&frame.step) else { continue };
        if is_list(*block, *is_divided) {
            list(maker, doc, page, (keyword(*block), texts), frame, ruler)?;
        } else {
            single(maker, doc, page, (*block, texts.first().copied().unwrap_or_default()), frame)?;
        }
    }
    Ok(())
}

/// The texts of the parts of each block, by the step that opens it: the block's own, then one for each section.
fn parts(sequence: &Sequence) -> HashMap<usize, Vec<&str>> {
    let mut found: HashMap<usize, Vec<&str>> = HashMap::new();
    let mut open = Vec::new();
    for (place, step) in sequence.steps.iter().enumerate() {
        match step {
            Step::Open { label, .. } => {
                found.insert(place, vec![label.as_str()]);
                open.push(place);
            }
            Step::Highlight(_) => open.push(place),
            Step::Section(label) => {
                if let Some(texts) = open.last().and_then(|step| found.get_mut(step)) {
                    texts.push(label);
                }
            }
            Step::Close => {
                open.pop();
            }
            _ => {}
        }
    }
    found
}

/// The frame of a block that is not divided, with its text as the guard. The word of an other fragment stands in its tag.
fn single(maker: &mut Maker, doc: &mut Document, page: u32, (block, text): (Block, &str), frame: &Frame) -> Result<(), Unmade> {
    let master = match block {
        Block::Loop => LOOP_FRAGMENT,
        Block::Optional => OPTIONAL_FRAGMENT,
        Block::Break | Block::Alternative | Block::Parallel | Block::Critical => OTHER_FRAGMENT,
    };
    let mut shape = fragment(maker, doc, page, (master, &guard(text)), frame)?;
    if !text.is_empty() {
        left_aligned(&mut shape);
    }
    if let Some(guard) = frame.guards.first().copied().flatten() {
        stand_guard(&mut shape, guard, frame.left);
    }
    if master == OTHER_FRAGMENT {
        set_tag(doc, &mut shape, keyword(block));
    }
    maker.push(shape);
    Ok(())
}

/// The alternative fragment of a divided block with its word, and one operand for each part, tied to it as a drop ties them.
fn list(maker: &mut Maker, doc: &mut Document, page: u32, (word, texts): (&str, &[&str]), frame: &Frame, ruler: &mut Ruler) -> Result<(), Unmade> {
    let mut shape = fragment(maker, doc, page, (ALTERNATIVE_FRAGMENT, word), frame)?;
    let bottoms = frame.operands.iter().copied().skip(1).chain([frame.bottom]);
    let mut operands = Vec::with_capacity(frame.operands.len());
    for (part, ((top, bottom), text)) in frame.operands.iter().copied().zip(bottoms).zip(texts).enumerate() {
        let moved = frame.guards.get(part).copied().flatten();
        operands.push(operand(maker, doc, (&guard(text), moved), (frame.left, top, frame.right, bottom), ruler)?);
    }
    tie(&mut shape, LIST_MEMBERS, operands.iter().map(|operand| operand.id));
    let holder = maker.push(shape);
    for mut operand in operands {
        tie(&mut operand, IN_LIST, [holder]);
        maker.push(operand);
    }
    Ok(())
}

/// An instance of the fragment `master` with its members and its own text, as wide and as tall as `frame`.
fn fragment(maker: &mut Maker, doc: &mut Document, page: u32, (master, text): (&str, &str), frame: &Frame) -> Result<Shape, Unmade> {
    let mut shape = maker.instance(doc, master, text)?;
    stand(maker, &mut shape, (frame.left, frame.top, frame.right, frame.bottom));
    let mut shape = maker.grouped(doc, page, shape, master)?;
    if text.is_empty() {
        blank_text(&mut shape);
    } else {
        small_letters(&mut shape);
    }
    Ok(shape)
}

/// One part of a list, with its guard where the plan has moved it or else at its left edge.
fn operand(maker: &mut Maker, doc: &mut Document, (text, moved): (&str, Option<Guard>), room: Room, ruler: &mut Ruler) -> Result<Shape, Unmade> {
    let mut shape = maker.instance(doc, OPERAND, text)?;
    stand(maker, &mut shape, room);
    if text.is_empty() {
        blank_text(&mut shape);
    } else {
        left_aligned(&mut shape);
        fit_guard(&mut shape, ruler, text, room);
    }
    if let Some(guard) = moved {
        stand_guard(&mut shape, guard, room.0);
    }
    Ok(shape)
}

/// Moves the block of the guard of `shape`, whose left edge stands at `left` across, to `guard`, as wide as its text.
fn stand_guard(shape: &mut Shape, guard: Guard, left: f64) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(sheet, "TxtPinX", length(guard.at - left));
    put(sheet, "TxtWidth", length_formula("TEXTWIDTH(TheText)", guard.width));
}

/// Gives `shape` the box `room` of the plan.
fn stand(maker: &Maker, shape: &mut Shape, (left, top, right, bottom): Room) {
    set_size(Arc::make_mut(&mut shape.sheet), (right - left, bottom - top));
    pin(shape, maker.at(f64::midpoint(left, right), f64::midpoint(top, bottom)));
}

/// Sizes the text block of an operand's guard to its text, at least to the share of the operand that the master's block has, so that no guard is cut.
fn fit_guard(shape: &mut Shape, ruler: &mut Ruler, text: &str, (left, top, right, bottom): Room) {
    let (width, height) = ruler.size(&paragraphs(text), &Letters { size: TEXT_POINTS, ..Letters::USUAL });
    let width = ((right - left) * GUARD_SHARE.0).max(width + 2.0 * LABEL_SPACE.0);
    let height = ((bottom - top) * GUARD_SHARE.1).max(height + MARGINS);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let wide = format!("MAX(Width*{},TEXTWIDTH(TheText))", GUARD_SHARE.0);
    put(sheet, "TxtWidth", length_formula(&wide, width));
    let tall = format!("MAX(Height*{},TEXTHEIGHT(TheText,TxtWidth))", GUARD_SHARE.1);
    put(sheet, "TxtHeight", length_formula(&tall, height));
}

/// Writes `word` as the text of the member `Tag` of `shape`, and nothing else of that member.
fn set_tag(doc: &Document, shape: &mut Shape, word: &str) {
    let master = shape.master.and_then(|master| doc.master(master)).and_then(|master| master.shapes.get(0));
    let tag = master.and_then(|group| group.children.iter().find(|member| member.name_u.as_deref() == Some("Tag"))).map(|member| member.id);
    let Some(place) = shape.children.iter().position(|member| tag.is_some() && member.master_shape == tag) else { return };
    if let Some(member) = shape.children.get_mut(place) {
        Arc::make_mut(member).text = super::super::nodes::text(word);
    }
}

/// Writes the `Relationships` of `shape`: the shapes `ids` under `code`.
fn tie(shape: &mut Shape, code: u32, ids: impl IntoIterator<Item = u32>) {
    let mut ties = Ties::default();
    for id in ids {
        ties.add(code, id);
    }
    let cell = Cell::with_formula(&ties.print(), Some(Value::from_text("0")));
    put(Arc::make_mut(&mut shape.sheet), "Relationships", cell);
}

/// The word that a fragment shows for a block that has one.
fn keyword(block: Block) -> &'static str {
    match block {
        Block::Loop => "loop",
        Block::Optional => "opt",
        Block::Break => "break",
        Block::Alternative => "alt",
        Block::Parallel => "par",
        Block::Critical => "critical",
    }
}
