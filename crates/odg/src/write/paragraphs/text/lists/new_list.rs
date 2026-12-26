//! A list that a save makes round lines of a text.

use super::rows::Indents;
use crate::write::splice::escape_value;

/// A list that a save makes: the list style it names, and how many lists stand in one another round its items, whose mark is that of the innermost's level.
#[derive(Debug, PartialEq)]
pub(in crate::write::paragraphs::text) struct NewList {
    pub(in crate::write::paragraphs::text) name: String,
    pub(in crate::write::paragraphs::text) levels: usize,
    /// The indents of its lines that the level states.
    pub(in crate::write::paragraphs::text) indents: Indents,
}

impl NewList {
    /// The tags before its items and after them, under the prefix `t`, `declare` on the first.
    pub(in crate::write::paragraphs::text) fn tags(&self, t: &str, declare: &str) -> (String, String) {
        let deeper = self.levels.saturating_sub(1);
        let name = escape_value(&self.name, b'"');
        let open = format!("<{t}:list{declare} {t}:style-name=\"{name}\">{}", format!("<{t}:list-item><{t}:list>").repeat(deeper));
        (open, format!("{}</{t}:list>", format!("</{t}:list></{t}:list-item>").repeat(deeper)))
    }
}
