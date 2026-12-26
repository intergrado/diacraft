//! A row of the search box's list: a command, a menu, a search in help or a recent drawing.

use diacraft_i18n::reason;

use super::{RowKind, RowTarget};
use crate::window::icons::Icon;
use crate::window::sentence::capitalised;

/// A row of the list.
#[derive(Clone)]
pub(super) struct Row {
    pub(super) kind: RowKind,
    pub(super) label: String,
    pub(super) place: String,
    pub(super) id: String,
    pub(super) enabled: bool,
    /// Why it cannot run, as the verdict of its command says it: in English, which a program is answered with ([`Row::reason`]); a person reads [`Row::said`].
    pub(super) why: Option<String>,
    pub(super) about: Option<&'static str>,
    pub(super) key: Option<String>,
    pub(super) icon: Option<Icon>,
    pub(super) target: RowTarget,
}

impl Row {
    /// Why it cannot run, in English, for a program.
    pub(super) fn reason(&self) -> Option<String> {
        self.why.as_deref().map(capitalised)
    }

    /// Why it cannot run, in the display language, for a person.
    pub(super) fn said(&self) -> Option<String> {
        self.why.as_deref().map(|why| capitalised(&reason(why)))
    }
}
