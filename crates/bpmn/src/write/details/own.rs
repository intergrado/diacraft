//! What a drawing says that its details depend on, found once for the file.

use std::collections::{HashMap, HashSet};

use super::beside::Beside;
use super::detail::{Detail, What};
use super::ends::Line;
use super::rows::{Rows, Stand};
use crate::write::contents::{Contents, Met};
use crate::write::model::{DataFlow, File, Key};
use crate::write::part::{Part, Place, association};
use crate::write::settings::Visit;

/// What a drawing says that its details depend on, found once for the file.
pub(super) struct Facts<'a> {
    /// The ids that the elements had in the opened file.
    pub(super) old_ids: HashMap<Key, &'a str>,
    /// How many sequence flows come into each flow node, and how many go out.
    flows: HashMap<Key, (usize, usize)>,
    /// The data associations that a line shows, in the order of the file, and the place of each among them.
    pub(super) lines: Vec<Line>,
    places: HashMap<Place, usize>,
    /// The flow nodes that a line joins to data.
    with_lines: HashSet<Key>,
    /// Who the rows of the activities name.
    rows: Rows<'a>,
}

impl<'a> Facts<'a> {
    pub(super) fn of(file: &'a File, contents: &Contents<'a>) -> Facts<'a> {
        let mut facts = Facts {
            old_ids: HashMap::new(),
            flows: HashMap::new(),
            lines: Vec::new(),
            places: HashMap::new(),
            with_lines: HashSet::new(),
            rows: Rows::of(file, contents),
        };
        for (key, id) in &file.kept {
            // Of several the one that the element keeps, which is the first of them in the order of the texts.
            let old = facts.old_ids.entry(*key).or_insert(id);
            *old = (*old).min(id);
        }
        for met in &contents.met {
            match met {
                Met::Flow(flow) => {
                    let incoming = &mut facts.flows.entry(flow.target).or_default().0;
                    *incoming = incoming.saturating_add(1);
                    let outgoing = &mut facts.flows.entry(flow.source).or_default().1;
                    *outgoing = outgoing.saturating_add(1);
                }
                Met::Node(node) => {
                    node.inputs.iter().for_each(|flow| facts.line_to(node.common.key, flow, true));
                    node.outputs.iter().for_each(|flow| facts.line_to(node.common.key, flow, false));
                }
                _ => {}
            }
        }
        facts
    }

    /// Notes the data association that `flow` is at the flow node `node`.
    fn line_to(&mut self, node: Key, flow: &DataFlow, is_input: bool) {
        let (own, port) = association(flow, is_input);
        self.places.insert(own, self.lines.len());
        self.lines.push(Line { own, port, is_input, node, data: flow.data });
        self.with_lines.insert(node);
    }

    /// The data association that a line shows and that is the element at `at`.
    pub(super) fn line(&self, at: Place) -> Option<&Line> {
        self.lines.get(*self.places.get(&at)?)
    }

    /// Whether a line joins the flow node `node` to data.
    pub(super) fn has_lines(&self, node: Key) -> bool {
        self.with_lines.contains(&node)
    }

    /// The id that the data association `line` had in the opened file. `None` for a line that was drawn since.
    pub(super) fn old_id(&self, line: &Line) -> Option<String> {
        let id = self.old_ids.get(&line.own.0)?;
        Some(match line.own.1 {
            Part::HalfInput => format!("{id}_input"),
            Part::HalfOutput => format!("{id}_output"),
            _ => (*id).to_owned(),
        })
    }

    /// What `detail` is to the rows of the element at `at`, when it is a role of an activity.
    pub(super) fn stand(&self, at: Place, detail: &Detail<'_>) -> Option<Stand> {
        if let What::Child { el, .. } = detail.what { self.rows.stand(at, el) } else { None }
    }

    /// What stands on the element that `visit` is.
    pub(super) fn beside<'v>(&self, visit: &'v Visit) -> Beside<'v> {
        Beside::of(visit, self.flows.get(&visit.at.0).copied().unwrap_or_default())
    }
}
