//! How the rows are arranged: the engine's order (the rules in order and each rule's issues in order), or by one column.

use diacraft_i18n::n_;

/// How the rows are arranged: the engine's order (the rules in order and each rule's issues in order), or by one column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Arrange {
    #[default]
    Rules,
    Rule,
    Category,
    Page,
}

impl Arrange {
    /// The words of the menu's row.
    pub(super) fn words(self) -> &'static str {
        match self {
            Arrange::Rules => n_!("Arrange by Order of Rules"),
            Arrange::Rule => n_!("Arrange by Rule"),
            Arrange::Category => n_!("Arrange by Category"),
            Arrange::Page => n_!("Arrange by Page"),
        }
    }

    /// The word the window state says.
    pub(super) const fn word(self) -> &'static str {
        match self {
            Arrange::Rules => "rules",
            Arrange::Rule => "rule",
            Arrange::Category => "category",
            Arrange::Page => "page",
        }
    }
}
