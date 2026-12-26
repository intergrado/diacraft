//! A Mermaid class diagram as plain values: its classes with their members, its relations, its namespaces and its notes.
//!
//! The text holds no positions. Nothing here is drawn: the engine makes the drawing from these values, and counts what it does not draw of them.

mod member;
mod name;
mod parse;
mod statement;

pub(crate) use parse::Parser;

use crate::header::Direction;
use crate::notes::Notes;
use crate::style::Style;

/// A class diagram.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClassDiagram {
    /// The last `direction` of the text, top to bottom with none.
    pub direction: Direction,
    /// In the order the text first names them. A lollipop interface is one more each time.
    pub classes: Vec<Class>,
    /// In the order of the text.
    pub relations: Vec<Relation>,
    /// A parent stands before its children.
    pub namespaces: Vec<Namespace>,
    /// The notes, in the order of the text.
    pub remarks: Vec<Remark>,
    /// The styles the classes are given, by their places.
    pub styles: Vec<Style>,
    /// The accessible title and description, `None` where the text gives none.
    pub title: Option<String>,
    pub description: Option<String>,
    pub notes: Notes,
}

/// A class, or the interface of a lollipop.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Class {
    /// As the text writes it, without backticks.
    pub name: String,
    /// What it shows: its label or its name, and `<T>` after it for a generic type.
    pub label: String,
    /// Its annotations, in the order of the text.
    pub keywords: Vec<String>,
    pub attributes: Vec<Member>,
    pub methods: Vec<Member>,
    /// The place of its namespace in [`ClassDiagram::namespaces`].
    pub namespace: Option<usize>,
    /// The places of its styles in [`ClassDiagram::styles`], in the order they apply.
    pub styles: Vec<usize>,
    /// Whether it is the interface of a lollipop, which is no class of the text.
    pub is_lollipop: bool,
}

/// An attribute or a method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    /// As it is shown.
    pub text: String,
    pub is_static: bool,
    pub is_abstract: bool,
}

/// A line between two classes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Relation {
    /// The class the text names first, with its mark and multiplicity, and the class it names second.
    pub left: End,
    pub right: End,
    pub is_dotted: bool,
    pub label: String,
}

/// One end of a relation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct End {
    /// The place of its class in [`ClassDiagram::classes`].
    pub class: usize,
    pub mark: Option<Mark>,
    /// The multiplicity at this end, empty for none.
    pub count: String,
}

/// What stands at an end of the line of a relation. A lollipop is a class of its own and no mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Triangle,
    FilledDiamond,
    HollowDiamond,
    Arrow,
}

/// A namespace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Namespace {
    /// Its label, or the last part of its name.
    pub label: String,
    /// The place of the namespace it stands in.
    pub parent: Option<usize>,
    /// Whether a `namespace` statement wrote it, and not only the name of a child such as `A.B`.
    pub is_written: bool,
}

/// A `note`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Remark {
    pub text: String,
    /// The place of the class it is for.
    pub class: Option<usize>,
    /// Whether it is for a class that nothing makes.
    pub is_lost: bool,
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/class/tests.rs"]
mod tests;
