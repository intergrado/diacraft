//! What a paste of HTML reads beside what a label reads ([`read_pasted_html`](super::read_pasted_html)): the formats a label has no place for, and the lists and
//! tab stops of the document. The lists beside the label's paragraphs and runs stand in their order.

use super::Label;

/// The format of a run that a label has no place for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RunExtra {
    /// `text-decoration: underline double`.
    pub double_underline: bool,
    /// `text-decoration: line-through double`, and a word processor's `text-line-through: double`.
    pub double_strike: bool,
    /// `text-transform: uppercase`.
    pub caps: bool,
    /// `text-transform: capitalize`.
    pub initial_caps: bool,
    /// `font-variant: small-caps`.
    pub small_caps: bool,
    /// A picture that the text held before this run was dropped.
    pub after_picture: bool,
}

/// What a paragraph says of the list it is in.
#[derive(Debug, Clone, PartialEq)]
pub enum ListMark {
    /// Another program's list: its sign is words of the paragraph, a tab after them.
    Signed,
    /// DiaCraft's own, whose bullet it was: the `Bullet`, the person's own sign, the size of the mark (a percentage, or points where the flag is true)
    /// and the indent of the first line in px.
    Own { bullet: u8, sign: String, size: Option<(f64, bool)>, first: f64 },
}

/// What a paragraph holds beside its runs.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ParaExtra {
    /// `dir="rtl"`.
    pub rtl: bool,
    pub list: Option<ListMark>,
}

/// How text stands at a tab stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabKind {
    Left,
    Center,
    Right,
    Decimal,
}

/// One tab stop, `px` from the edge of the text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tab {
    pub px: f64,
    pub kind: TabKind,
}

/// A document read for a paste.
#[derive(Debug, Clone, Default)]
pub struct PastedLabel {
    pub label: Label,
    /// For each run of each paragraph of `label`, in order.
    pub runs: Vec<RunExtra>,
    /// For each paragraph of `label`.
    pub paras: Vec<ParaExtra>,
    pub tabs: Vec<Tab>,
    /// A picture or another object that the text held was dropped.
    pub dropped: bool,
}
