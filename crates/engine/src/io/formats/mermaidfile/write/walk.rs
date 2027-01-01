//! The shapes of a page as a flowchart takes them: a group of no master that no connector is glued to gives its members, and every other shape is one.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Owner, Shape, ShapeRef, ShapeType};

/// One shape of the page as the flowchart takes it.
pub(super) struct Seen<'a> {
    pub(super) shape: &'a Shape,
    pub(super) at: ShapeRef,
    /// The shape of the page it stands in, or itself: what holds that one holds it.
    pub(super) top: u32,
}

/// The shapes of a page in drawing order, and the group each member of a group that is one shape belongs to.
pub(super) struct Walk<'a> {
    pub(super) shapes: Vec<Seen<'a>>,
    pub(super) within: HashMap<u32, u32>,
}

/// The walk of the shapes `tops` of page `page`. `whole` are the ids of the groups that are one shape besides those of a master: the ones a connector is glued to and the containers.
/// Deleted markers and guides are passed over, and the second shape of an `ID`.
pub(super) fn walk<'a>(page: u32, tops: impl Iterator<Item = &'a Shape>, whole: &HashSet<u32>) -> Walk<'a> {
    let mut out = Walk { shapes: Vec::new(), within: HashMap::new() };
    let mut seen: HashSet<u32> = HashSet::new();
    for (place, top) in (0u32..).zip(tops) {
        // Members are taken with a stack of their own, so that no depth of groups recurses.
        let mut open: Vec<(&'a Shape, Vec<u32>)> = vec![(top, vec![place])];
        while let Some((shape, path)) = open.pop() {
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            if shape.kind == ShapeType::Group && shape.master.is_none() && !whole.contains(&shape.id) {
                let members = (0u32..).zip(shape.children.iter()).map(|(at, member)| (&**member, path.iter().copied().chain([at]).collect()));
                let from = open.len();
                open.extend(members);
                // The last pushed is taken first: the members are turned round so that they come in their drawing order.
                open[from..].reverse();
                continue;
            }
            if seen.insert(shape.id) {
                members_of(shape, &mut out.within);
                out.shapes.push(Seen { shape, at: ShapeRef { owner: Owner::Page(page), path }, top: top.id });
            }
        }
    }
    out
}

/// Notes of each shape inside the group `group`, at any depth, that it belongs to it.
fn members_of(group: &Shape, within: &mut HashMap<u32, u32>) {
    let mut open: Vec<&Shape> = group.children.iter().map(|member| &**member).collect();
    while let Some(member) = open.pop() {
        if !member.del {
            within.entry(member.id).or_insert(group.id);
        }
        open.extend(member.children.iter().map(|inner| &**inner));
    }
}
