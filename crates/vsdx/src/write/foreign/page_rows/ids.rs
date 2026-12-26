//! The relationship ids of one part.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{RawNode, ShapeList};

use super::carried::Without;
use super::{Lead, Led, kept};
use crate::write::trees::parts::least_free_rid;

/// What was found for a shape, and the part it said its ids belong to: another shape of the same allocation that says another part asks again.
pub(super) struct Asked<T> {
    pub(super) said: Option<String>,
    pub(super) found: T,
}

/// The ids given in one part.
#[derive(Default)]
pub(super) struct Ids {
    /// Where the row of each id given leads, by the id in lower case.
    pub(super) by_id: HashMap<String, (String, String, bool)>,
    /// The id of the first row given to each place.
    pub(super) by_lead: HashMap<(String, String, bool), String>,
    /// Where each `ForeignData` met in the part leads, by its allocation, and what it is written without.
    pub(super) leads: HashMap<usize, Asked<Answer>>,
    /// Where each relationship id of kept markup met in the part leads, by the allocation of the kept nodes, the place of the node and the id: the shapes that share their kept nodes ask once.
    pub(super) kept_leads: HashMap<(usize, usize, Arc<str>), Asked<Led>>,
    /// The prefixes declared around the shapes being walked (`kept.rs`): the root of the part, its `Shapes`, and each shape and group on the way down, a chain of frames.
    pub(super) bindings: std::rc::Rc<kept::Frame>,
    /// The shapes of the part written without what their relationships lead to, for each reason.
    pub(super) unclear: usize,
    pub(super) not_found: usize,
    /// The ids, in lower case, that a new row is not given: those that a shape of the part names, met or not yet, and those of the other rows the part has.
    named: HashSet<String>,
    n: u32,
}

/// Where a `ForeignData` leads, and what its shape is written without.
type Answer = (Option<Lead>, Option<Without>);

impl Ids {
    /// For the part whose shapes are `shapes`, with `others` the ids, in lower case, of the rows it has beside theirs.
    ///
    /// **A new row takes no id that a shape names.** A shape keeps its own id in the file then, wherever a picture that names none lies among them, so the file and the drawing say the same of it: the
    /// next save finds nothing to change, and an id of the drawing leads in the file where it led in the drawing.
    pub(super) fn of(shapes: &ShapeList, others: HashSet<String>) -> Ids {
        let mut named = others;
        for (shape, _) in shapes.walk() {
            named.extend(shape.foreign.as_ref().and_then(|foreign| foreign.rel_id.as_deref()).map(str::to_ascii_lowercase));
            for placed in shape.passthrough.iter() {
                if let RawNode::Element(element) = &placed.node {
                    named.extend(kept::prefixed_ids(element).iter().map(|id| id.to_ascii_lowercase()));
                }
            }
        }
        Ids { named, ..Ids::default() }
    }

    /// Notes what a shape of the part is written without.
    pub(super) fn count(&mut self, without: Option<Without>) {
        match without {
            Some(Without::Unclear) => self.unclear = self.unclear.saturating_add(1),
            Some(Without::NotFound) => self.not_found = self.not_found.saturating_add(1),
            None => {}
        }
    }

    /// The least `rId` that no row of the part has and no shape of it names: the walk goes up the numbers once, however many are asked for.
    pub(super) fn fresh(&mut self) -> Option<String> {
        least_free_rid(&mut self.n, |key| self.by_id.contains_key(key) || self.named.contains(key), |_| {})
    }
}
