//! What a page means as a flowchart: its values as a reader gives them back.

use super::{Form, Item, Join, Page};
use crate::arrow::{Mark, Stroke};
use crate::label;

/// The order of the items in the text, and each text and link as a flowchart holds it.
pub(super) struct Meant<'a> {
    pub(super) page: &'a Page,
    pub(super) steps: Vec<Step>,
    /// The label of each item, by its place in [`Page::items`].
    pub(super) labels: Vec<String>,
    pub(super) links: Vec<Wire>,
    pub(super) title: String,
    pub(super) description: String,
}

/// What the text does next: an item is written, or the subgraph at a place is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Step {
    Enter(usize),
    Leave,
}

/// A link as the text writes it.
pub(super) struct Wire {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) stroke: Stroke,
    pub(super) begin: Option<Mark>,
    pub(super) end: Option<Mark>,
    pub(super) label: String,
}

impl<'a> Meant<'a> {
    /// `page` as it is meant. It holds what [`guard`](super::guard) lets through.
    pub(super) fn of(page: &'a Page) -> Meant<'a> {
        let title = page.title.replace("\r\n", " ").replace(['\r', '\n'], " ");
        Meant {
            page,
            steps: steps(&page.items),
            labels: page.items.iter().map(|item| label::held(&item.label)).collect(),
            links: page.links.iter().map(wire).collect(),
            title: label::held(&title),
            description: label::held(&page.description),
        }
    }

    /// The places of the nodes, in the order the text mentions them.
    pub(super) fn nodes(&self) -> impl Iterator<Item = usize> {
        self.steps.iter().filter_map(|step| match *step {
            Step::Enter(at) if self.page.items.get(at).is_some_and(|item| item.form != Form::Subgraph) => Some(at),
            _ => None,
        })
    }
}

/// The items in the order of the text: each subgraph followed by its members, then closed. A loop and not a call, so that no nesting recurses.
fn steps(items: &[Item]) -> Vec<Step> {
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); items.len()];
    let mut top = Vec::new();
    for (at, item) in items.iter().enumerate() {
        match item.parent.and_then(|parent| members.get_mut(parent)) {
            Some(list) => list.push(at),
            None => top.push(at),
        }
    }
    let mut steps = Vec::with_capacity(items.len());
    let mut next: Vec<Step> = top.into_iter().rev().map(Step::Enter).collect();
    while let Some(step) = next.pop() {
        steps.push(step);
        if let Step::Enter(at) = step
            && items.get(at).is_some_and(|item| item.form == Form::Subgraph)
        {
            next.push(Step::Leave);
            next.extend(members.get(at).into_iter().flatten().rev().map(|member| Step::Enter(*member)));
        }
    }
    steps
}

/// A mark at the begin with none at the end is written from the end to the begin.
fn wire(join: &Join) -> Wire {
    let is_turned = join.begin.is_some() && join.end.is_none();
    let (from, to, begin, end) = if is_turned { (join.to, join.from, None, join.begin) } else { (join.from, join.to, join.begin, join.end) };
    let label = if join.stroke == Stroke::Invisible { String::new() } else { label::held(&join.label) };
    Wire { from, to, stroke: join.stroke, begin, end, label }
}
