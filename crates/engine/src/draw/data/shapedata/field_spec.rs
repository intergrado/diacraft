//! What a field is given in a list of fields.

use super::Kind;

/// What a field is given in a list: the cells it names. A field that names a `row` is that row and the cells it leaves out stay; a field with no `row` is a new row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FieldSpec {
    pub row: Option<String>,
    pub name: Option<String>,
    pub label: Option<String>,
    pub kind: Option<Kind>,
    pub format: Option<String>,
    pub value: Option<String>,
    /// Whether the row takes `value` though its fixed list has no such item: the value was checked against another row's list (`entered.rs`).
    pub off_list: bool,
    pub prompt: Option<String>,
    pub sort_key: Option<String>,
    pub invisible: Option<bool>,
    pub ask: Option<bool>,
    /// A language tag ([`super::is_language_tag`]).
    pub lang_id: Option<String>,
    /// A calendar's number, 0 to 13 ([`super::CALENDARS`]).
    pub calendar: Option<u32>,
}
