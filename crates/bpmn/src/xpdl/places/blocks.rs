//! The blocks and the calls that are drawn open, and where their content is counted from.

use super::board::{Board, Reading};
use super::boxes::{holds, middle, plus};
use crate::model::{Form, Kind, Point};

/// How many blocks of one set are tried until one holds its content.
const MAX_TRIED: usize = 16;

/// What the places of the content of a block are counted from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Base {
    Page,
    Block,
}

/// Opens each block that asks for it, has a box and holds the steps of its set, from the outermost in. The content goes to its page and takes every move the block has made. A set is opened
/// once: where two blocks hold it, the second is drawn closed.
pub(super) fn open(board: &mut Board<'_, '_>) {
    let given = board.given;
    let mut tried = vec![0_usize; given.sets.len()];
    let mut level: Vec<usize> = given.nodes.iter().enumerate().filter(|(_, node)| node.set.is_none()).map(|(at, _)| at).collect();
    while !level.is_empty() {
        let mut next: Vec<usize> = Vec::new();
        for block in level {
            let Some(node) = given.nodes.get(block).filter(|node| node.asks_open && has_box(board, block)) else { continue };
            let Some(set) = node.opens else {
                if is_call(board, block) {
                    board.expanded.push(block);
                }
                continue;
            };
            let (Some(tried), Some(content)) = (tried.get_mut(set), given.sets.get(set)) else { continue };
            if *tried >= MAX_TRIED || board.is_open.get(set) != Some(&false) {
                continue;
            }
            *tried = tried.saturating_add(1);
            let Some(from) = held(board, block, &content.nodes) else { continue };
            fill(board, block, &content.nodes, from);
            if let Some(is_open) = board.is_open.get_mut(set) {
                *is_open = true;
            }
            board.expanded.push(block);
            next.extend(&content.nodes);
        }
        level = next;
    }
}

/// Whether the shape at `node` is shown and the file gives it a place, a width and a height.
fn has_box(board: &Board<'_, '_>, node: usize) -> bool {
    let is_shown = board.raw.nodes.get(node).is_some_and(|node| !node.is_left_out);
    is_shown && board.nodes.get(node).is_some_and(|spot| spot.written_bounds().is_some())
}

/// Whether the shape at `node` is a call. It is drawn open with nothing in it.
fn is_call(board: &Board<'_, '_>, node: usize) -> bool {
    let kind = board.raw.nodes.get(node).map(|node| &node.kind);
    matches!(kind, Some(Kind::Activity { form: Form::CallOfProcess | Form::CallOfTask(_), .. }))
}

/// What the places of `content` are counted from, when the box of `block` holds at least half of the steps in it. By the numbers of the file, those of the block too.
fn held(board: &Board<'_, '_>, block: usize, content: &[usize]) -> Option<Base> {
    let spot = board.nodes.get(block)?;
    let bounds = spot.written_bounds()?;
    let (mut placed, mut by_page, mut by_block) = (0_usize, 0_usize, 0_usize);
    for node in content.iter().filter(|node| board.is_step(**node)) {
        let Some(step) = board.nodes.get(*node) else { continue };
        let Some(at) = step.written.and_then(|written| step.bounds_at(written)).map(|step| middle(&step)) else { continue };
        placed = placed.saturating_add(1);
        if step.page.is_none_or(|page| Some(page) == spot.page) {
            by_page = by_page.saturating_add(usize::from(holds(&bounds, at)));
            by_block = by_block.saturating_add(usize::from(holds(&bounds, plus(at, (bounds.x, bounds.y)))));
        }
    }
    let is_held = placed > 0 && by_page.max(by_block).saturating_mul(2) >= placed;
    is_held.then_some(if by_block > by_page { Base::Block } else { Base::Page })
}

/// Puts `content` in `block`, on its page.
fn fill(board: &mut Board<'_, '_>, block: usize, content: &[usize], from: Base) {
    let Some((page, written, corner)) = board.nodes.get(block).and_then(|spot| Some((spot.page, spot.written?, spot.corner?))) else { return };
    let moved = (corner.0 - written.0, corner.1 - written.1);
    let by: Point = match from {
        Base::Page => moved,
        Base::Block => plus(moved, written),
    };
    for node in content {
        if let Some(spot) = board.nodes.get_mut(*node) {
            spot.page = spot.page.or(page);
            spot.corner = spot.written.map(|written| plus(written, by));
        }
    }
    if from == Base::Block {
        board.readings.insert(Reading::StepsFromBlock);
    }
}
