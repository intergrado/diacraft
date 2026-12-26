//! The expression that says which resources a role takes: `getResource(name, quantity)`, or one `orResource([...])` of these.
//!
//! The grammar is flat, so the reader goes over the text once and calls itself nowhere. Any other expression is no selection and stays unread.

mod reader;

use crate::limits::MAX_SELECTION_CHARS;
use crate::names::prefixed;
use reader::Reader;

/// One resource with a quantity. The name is a text, `r1` in a drawing and an id in a BPMN file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Choice {
    pub name: String,
    pub quantity: u32,
}

/// What a selection asks for: a resource, or the first of several that is free.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    /// The alternatives in their order, one at least.
    pub choices: Vec<Choice>,
    /// Whether they stand in an `orResource`, which one alone may do too.
    pub any: bool,
}

impl Selection {
    /// The selection `text` is, whatever the prefix of its functions.
    pub fn read(text: &str) -> Option<Selection> {
        Selection::read_where(text, |_| true)
    }

    /// The selection `text` is, each of its functions with a prefix that is `bound` to BPSim's namespace or with none.
    pub(crate) fn read_where(text: &str, bound: impl Fn(&str) -> bool) -> Option<Selection> {
        if text.chars().nth(MAX_SELECTION_CHARS).is_some() {
            return None;
        }
        let mut reader = Reader::new(text, bound);
        let selection = match reader.function()? {
            "getResource" => Selection { choices: vec![reader.choice()?], any: false },
            "orResource" => Selection { choices: reader.alternatives()?, any: true },
            _ => return None,
        };
        reader.is_done().then_some(selection)
    }

    /// The selection as an expression whose functions have `prefix`. `None` when a name holds both kinds of quotes, which no expression can say.
    pub fn write(&self, prefix: &str) -> Option<String> {
        let one = |choice: &Choice| {
            let quote = if choice.name.contains('\'') { '"' } else { '\'' };
            let function = prefixed(prefix, "getResource");
            (!choice.name.contains(quote)).then(|| format!("{function}({quote}{}{quote},{})", choice.name, choice.quantity))
        };
        let choices = self.choices.iter().map(one).collect::<Option<Vec<String>>>()?.join(",");
        let text = if self.any { format!("{}([{choices}])", prefixed(prefix, "orResource")) } else { choices };
        // A long prefix must not make a text that is too long to be read again. The functions may stand without one.
        if text.chars().nth(MAX_SELECTION_CHARS).is_some() && !prefix.is_empty() { self.write("") } else { Some(text) }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/selection/tests.rs"]
mod tests;
