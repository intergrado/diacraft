//! The one walk of a `BPSimData` where it stands in the file: it counts what is in it and collects the names of the file's elements.

use diacraft_container::xml::{El, Node};

use super::is_simulation;
use super::tally::Tally;
use crate::names::Names;

/// Most levels of elements under the data.
const MAX_DEPTH: usize = 64;

/// Why deeper data is not taken.
const TOO_DEEP: &str = "the XML elements of the simulation stand more than 64 levels deep";

/// The walk, with the names in scope where it stands.
pub(super) struct Pass<'n, 'a> {
    pub(super) names: &'n mut Names<'a>,
    /// The namespace the file's own elements are named in.
    pub(super) target: Option<&'a str>,
    /// What is counted, the data before this one with it.
    pub(super) tally: Tally,
    /// Each `elementRef` of an entry, without blanks at its ends, and the id it names in this file.
    pub(super) references: Vec<(&'a str, Option<&'a str>)>,
}

/// What an element is that the walk looks into.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Round {
    Data,
    Scenario,
    Calendar,
    Other,
}

impl<'a> Pass<'_, 'a> {
    /// Walks the data `el`, whose declarations are not in scope yet.
    ///
    /// # Errors
    /// The limit it passes, in words. The walk ends there, and the names in scope are those before it.
    pub(super) fn data(&mut self, el: &'a El) -> Result<(), &'static str> {
        self.names.enter(el);
        let done = self.content(el, Round::Data, 0);
        self.names.leave(el);
        done
    }

    /// Walks what is in `el`, which is `round` and stands `depth` levels under the data. The depth of the calls ends at the limit of the levels.
    fn content(&mut self, el: &'a El, round: Round, depth: usize) -> Result<(), &'static str> {
        for child in &el.children {
            match child {
                Node::El(child) => {
                    self.names.enter(child);
                    let done = self.element(child, round, depth.saturating_add(1));
                    self.names.leave(child);
                    done?;
                }
                Node::Text(text) | Node::CData(text) if round == Round::Calendar => self.tally.calendar(text.len())?,
                Node::Text(_) | Node::CData(_) | Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
        Ok(())
    }

    /// Counts `el`, which stands `depth` levels under the data and directly in `outer`, and all that is in it. Its declarations are in scope.
    fn element(&mut self, el: &'a El, outer: Round, depth: usize) -> Result<(), &'static str> {
        self.tally.element()?;
        if depth > MAX_DEPTH {
            return Err(TOO_DEEP);
        }
        let is_ours = self.names.expand(&el.name, false).is_some_and(|(uri, _)| is_simulation(uri));
        let round = match (outer, el.local()) {
            (Round::Data, "Scenario") if is_ours => {
                self.tally.scenario()?;
                Round::Scenario
            }
            (Round::Scenario, "ElementParameters") if is_ours => {
                self.tally.entry()?;
                if let Some(text) = el.attr("elementRef").map(trimmed) {
                    let id = self.names.reference(text, self.target);
                    self.references.push((text, id));
                }
                Round::Other
            }
            (_, "Calendar") if is_ours => Round::Calendar,
            _ => Round::Other,
        };
        self.content(el, round, depth)
    }
}

/// `text` without the blanks of XML at its ends, as the reader of the drawing's simulation takes a name.
fn trimmed(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r', '\n'])
}
