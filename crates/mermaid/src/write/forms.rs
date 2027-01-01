//! The form each outline is written in, beside the reader's tables of brackets and names.

use crate::outline::Outline;

/// How a node is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Spelling {
    /// The text in quotes between these.
    Brackets(&'static str, &'static str),
    /// `@{ shape: ... }` with this name.
    Name(&'static str),
}

/// The form of `outline`. The brackets are used wherever there are some, so that every version of Mermaid reads them.
pub(super) fn of(outline: Outline) -> Spelling {
    use Spelling::{Brackets, Name};
    match outline {
        Outline::Process => Brackets("[", "]"),
        Outline::Rounded => Brackets("(", ")"),
        Outline::Terminator => Brackets("([", "])"),
        Outline::Subroutine => Brackets("[[", "]]"),
        Outline::Cylinder => Brackets("[(", ")]"),
        Outline::LyingCylinder => Name("h-cyl"),
        Outline::Circle => Brackets("((", "))"),
        Outline::Asymmetric => Brackets(">", "]"),
        Outline::Decision => Brackets("{", "}"),
        Outline::Hexagon => Brackets("{{", "}}"),
        Outline::LeanRight => Brackets("[/", "/]"),
        Outline::LeanLeft => Brackets("[\\", "\\]"),
        Outline::Trapezoid => Brackets("[/", "\\]"),
        Outline::ManualOperation => Brackets("[\\", "/]"),
        Outline::DoubleCircle => Brackets("(((", ")))"),
        Outline::Document => Name("doc"),
        Outline::Documents => Name("docs"),
        Outline::Delay => Name("delay"),
        Outline::Display => Name("curv-trap"),
        Outline::InternalStorage => Name("win-pane"),
        Outline::ManualInput => Name("sl-rect"),
        Outline::CrossedCircle => Name("cross-circ"),
        Outline::Triangle => Name("tri"),
        Outline::FlippedTriangle => Name("flip-tri"),
        Outline::Text => Name("text"),
        Outline::SmallCircle => Name("sm-circ"),
        Outline::FilledCircle => Name("f-circ"),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/write/forms/tests.rs"]
mod tests;
