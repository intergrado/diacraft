//! The walk of a page: which of its shapes are BPMN elements and flows, each read once.

use diacraft_bpmn::{MAX_LINKS, MAX_NODES};
use diacraft_doc::{MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Shape, ShapeList, ShapeRef, SheetRef};

use super::connector::{Connector, kind_of};
use super::element::Element;
use super::glue::Glue;
use super::may_hold::MayHold;
use super::name::name_of;
use super::odd_kinds::OddKinds;
use super::rows::Rows;
use super::{ElementKind, ProcessGraph};
use crate::draw::subprocess::SubProcessLink;
use crate::draw::{Problem, Reader};

/// What the walk of a page has found: the graph, whose elements and flows have no place and no ends yet, and what is needed to give them.
#[derive(Default)]
pub(super) struct Found {
    pub(super) graph: ProcessGraph,
    /// Where each element is on the page.
    pub(super) at: Vec<ShapeRef>,
    pub(super) glue: Glue,
}

/// A list of shapes that is being walked.
struct Level<'d> {
    list: &'d ShapeList,
    next: usize,
    /// The nearest element that holds the list.
    inside: Option<usize>,
    /// The master to ask about for the shapes of the list ([`MayHold::below`]).
    master: Option<u32>,
}

impl Found {
    /// Walks `page`, with a list of its own and no recursion.
    pub(super) fn on(reader: &Reader<'_>, page: &Page) -> Result<Found, Problem> {
        let mut found = Found { glue: Glue::read(page), ..Found::default() };
        let mut levels = vec![Level { list: &page.shapes, next: 0, inside: None, master: None }];
        let mut path: Vec<u32> = Vec::new();
        let mut seen = 0_usize;
        let mut asked = MayHold::default();
        while let Some(level) = levels.last_mut() {
            let place = level.next;
            level.next = place.saturating_add(1);
            let (Some(shape), inside, above) = (level.list.get(place), level.inside, level.master) else {
                levels.pop();
                continue;
            };
            // A deleted member is no shape of the page.
            if shape.del {
                continue;
            }
            seen = seen.saturating_add(1);
            if seen > MAX_SHAPES_PER_PAGE {
                return Err(too_many(MAX_SHAPES_PER_PAGE, "shapes"));
            }
            path.truncate(levels.len().saturating_sub(1));
            path.push(u32::try_from(place).map_err(|_| too_many(MAX_SHAPES_PER_PAGE, "shapes"))?);
            let at = ShapeRef { owner: Owner::Page(page.id), path: path.clone() };
            if let Some(master) = shape.master {
                found.glue.of_master(reader, master, &at);
            }
            let may_hold = asked.ask(reader, shape, above, || at.clone());
            let inside = found.take(reader, shape, &at, may_hold, inside)?;
            found.glue.meet(shape.id, inside);
            if !shape.children.is_empty() && levels.len() < MAX_SHAPE_DEPTH {
                levels.push(Level { list: &shape.children, next: 0, inside, master: asked.below(reader, shape, above) });
            }
        }
        Ok(found)
    }

    /// Reads the shape at `at`, which the element `inside` holds; `may_hold` says whether it can hold the rows asked for. → the nearest element for what is inside it.
    fn take(&mut self, reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, may_hold: bool, inside: Option<usize>) -> Result<Option<usize>, Problem> {
        let sheet = SheetRef::Shape(at.clone());
        let is_line = reader.is_one_d(&sheet);
        if may_hold {
            let rows = Rows::new(reader, &sheet);
            if let Some(kind) = kind_of(&rows).filter(|_| is_line) {
                if self.graph.flows.len() >= MAX_LINKS {
                    return Err(too_many(MAX_LINKS, "BPMN flows"));
                }
                let name = name_of(reader, at, &rows);
                self.graph.flows.push(Connector { shape: shape.id, kind, name, from: None, to: None, odd_words: rows.are_odd() });
                return Ok(inside);
            }
            let rows = Rows::new(reader, &sheet);
            if let Some(kind) = ElementKind::read(&rows) {
                if self.graph.elements.len() >= MAX_NODES {
                    return Err(too_many(MAX_NODES, "BPMN elements"));
                }
                self.graph.elements.push(Element {
                    shape: shape.id,
                    kind,
                    name: name_of(reader, at, &rows),
                    pool: None,
                    lane: None,
                    scope: None,
                    attached_to: None,
                    subprocess: SubProcessLink::None,
                    is_member: at.path.len() > 1,
                    instantiates: kind.is_told_to_instantiate(&rows),
                    odd_words: rows.are_odd(),
                    odd_kinds: if rows.are_odd() { OddKinds::read(&rows) } else { OddKinds::default() },
                });
                self.at.push(at.clone());
                return Ok(self.graph.elements.len().checked_sub(1));
            }
        }
        // A line inside the figure of an element is a stroke of the figure.
        if is_line && inside.is_none() {
            self.graph.plain_lines = self.graph.plain_lines.saturating_add(1);
        }
        Ok(inside)
    }
}

/// The refusal of a page that holds more than `limit` of `what`: `This page has more than 5,000 BPMN elements.`
fn too_many(limit: usize, what: &str) -> Problem {
    let digits = limit.to_string();
    let grouped: String = digits
        .char_indices()
        .flat_map(|(at, digit)| (at > 0 && (digits.len() - at).is_multiple_of(3)).then_some(',').into_iter().chain([digit]))
        .collect();
    Problem::failed(format!(
        // i18n: what = BPMN flows | BPMN elements
        "This page has more than {grouped} {what}."
    ))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/graph/walk/tests.rs"]
mod tests;
