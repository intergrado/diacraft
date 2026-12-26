//! The members of the expanded sub-processes of a page: each shape is in the one that holds it in the model, wherever the two are drawn. The model says it and never the place on the
//! page, so that the sub-process takes its content along, and a file written of the drawing has it inside again.
//!
//! What stands in a sub-process is in no lane by itself: the sub-process is. An event on the edge of an expanded sub-process is a member of that one alone, by its attachment.

use std::collections::VecDeque;

use diacraft_bpmn::model::{End, Node, Page};
use diacraft_bpmn::notes::class;
use diacraft_bpmn::{MAX_SUB_PROCESS_DEPTH, Notes};
use diacraft_doc::Document;

use super::rows;
use crate::draw::container::{tie_flows, tie_members};

/// What the model holds for one tie: the call that names the container on the member, and the member's name on the container.
pub(super) const TIE_BYTES: usize = 1_024;

/// Makes each shape of `page` a member of the expanded sub-process that holds it, on the page `id`, whose shapes are `nodes`. Nothing moves and nothing gets another size. Members that the page cannot
/// be given are counted.
pub(super) fn join(doc: &mut Document, id: u32, page: &Page, nodes: &[u32], notes: &mut Notes) {
    let inside: Vec<Option<usize>> = page.nodes.iter().map(|node| holder(page, node)).collect();
    let places = outermost_first(&inside);
    let ties: Vec<(u32, u32)> = places.iter().filter_map(|(holder, member)| nodes.get(*holder).copied().zip(nodes.get(*member).copied())).collect();
    if !ties.is_empty() && tie_members(doc, id, &ties).is_err() {
        let first = places.first().and_then(|(holder, _)| page.nodes.get(*holder));
        notes.add(class::NOT_CARRIED, &format!("members of the sub-process {}", first.map_or("", |node| &*node.label.name)));
    }
}

/// Gives the connectors of the page `id` their containers, once every shape has its own. Those that the page cannot be given are counted.
pub(super) fn join_flows(doc: &mut Document, id: u32, notes: &mut Notes) {
    if tie_flows(doc, id).is_err() {
        notes.add(class::NOT_CARRIED, "flows as members of what holds both their ends");
    }
}

/// How many containers a connector of `page` from `from` to `to` is in at most: the sub-processes round both, and a lane with the list of lanes.
pub(super) fn round_both(page: &Page, from: End, to: End) -> usize {
    let of_pool = if page.pools.is_empty() { 0 } else { 2 };
    depth(page, from).min(depth(page, to)).saturating_add(of_pool)
}

/// The sub-process that `node`, a shape of `page`, is made a member of, as a place in the page's list. `None` for an event on the edge of an expanded one, which its attachment makes a member.
fn holder(page: &Page, node: &Node) -> Option<usize> {
    let is_on_edge = node.attached.and_then(|activity| page.nodes.get(activity)).is_some_and(rows::is_open);
    node.inside.filter(|_| !is_on_edge)
}

/// Each holder with each shape that it holds, as places in a list of shapes, `inside` saying what holds each. The outermost holder is first and every other comes after the tie that puts it in its own:
/// a tie is looked at for a circle by what its member holds, which is nothing yet. What a circle of holders holds is in none of the ties, and no file makes one.
fn outermost_first(inside: &[Option<usize>]) -> Vec<(usize, usize)> {
    let mut held: Vec<Vec<usize>> = vec![Vec::new(); inside.len()];
    for (at, holder) in inside.iter().enumerate() {
        if let Some(held) = holder.and_then(|holder| held.get_mut(holder)) {
            held.push(at);
        }
    }
    let mut ties = Vec::new();
    let mut next: VecDeque<usize> = inside.iter().enumerate().filter(|(_, holder)| holder.is_none()).map(|(at, _)| at).collect();
    while let Some(holder) = next.pop_front() {
        for member in held.get_mut(holder).map(std::mem::take).unwrap_or_default() {
            ties.push((holder, member));
            next.push_back(member);
        }
    }
    ties
}

/// How many expanded sub-processes of `page` are round the shape that `end` is glued to.
fn depth(page: &Page, end: End) -> usize {
    let End::Node(node) = end else { return 0 };
    let round = |at: usize| page.nodes.get(at).and_then(|node| node.inside);
    std::iter::successors(round(node), |at| round(*at)).take(MAX_SUB_PROCESS_DEPTH).count()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/scopes/tests.rs"]
mod tests;
