//! What a run goes on without, in words.

use diacraft_bpsim::Name;

use super::places::Place;
use super::words;
use crate::error::shown;
use crate::solutions::process::graph::{Connector, Element};

/// Something that is drawn or given and that a run does not use.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftOut {
    pub at: Place,
    pub kind: LeftOutKind,
    pub words: String,
}

/// What is left out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeftOutKind {
    /// A flow that does not lead from one element of the run to another.
    Flow,
    /// A value that is not read, by BPSim's name of its parameter.
    Value(String),
}

impl LeftOut {
    /// The flow `flow`, which leads from `from` to `to` as far as the run has them.
    pub(super) fn flow(page: u32, flow: &Connector, from: Option<&Element>, to: Option<&Element>) -> LeftOut {
        let which = match (flow.name.is_empty(), from, to) {
            (false, ..) => format!("The flow {}", shown(&flow.name)),
            (true, Some(from), Some(to)) => format!("The flow from {} to {}", who(from), who(to)),
            (true, Some(from), None) => format!("The flow from {}", who(from)),
            (true, None, Some(to)) => format!("The flow to {}", who(to)),
            (true, None, None) => "A flow without a name".to_owned(),
        };
        let fault = match (from, to) {
            (_, None) => "leads nowhere.",
            (None, Some(_)) => "comes from nowhere.",
            (Some(_), Some(_)) => "leads from one process or sub-process into another. The run leaves it out.",
        };
        LeftOut { at: Place::Shape { page, id: flow.shape }, kind: LeftOutKind::Flow, words: format!("{which} {fault}") }
    }

    /// The value of the parameter `parameter` that `of` has and no run reads, for the reason `why`.
    pub(super) fn value(at: Place, of: &str, parameter: &str, why: &str) -> LeftOut {
        let parameter = shown(parameter);
        let known = Name::ALL.into_iter().find(|name| words::parameter(*name) == parameter);
        let what = if let Some(name) = known { words::value_words(name) } else { parameter.as_str() };
        let words = format!("{of}, {what}: {why}");
        LeftOut { at, kind: LeftOutKind::Value(parameter), words }
    }
}

/// An element at the start of a sentence: its name as it was written, or its kind when it has none.
pub(super) fn who_first(element: &Element) -> String {
    if element.name.is_empty() { format!("{} without a name", words::element_words(element.kind)) } else { shown(&element.name) }
}

/// An element inside a sentence.
fn who(element: &Element) -> String {
    let mut words = who_first(element);
    if element.name.is_empty()
        && let Some(first) = words.get_mut(..1)
    {
        first.make_ascii_lowercase();
    }
    words
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/simulation/left_out/tests.rs"]
mod tests;
