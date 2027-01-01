//! A place among the children of an element.

use super::{Element, Form, Is, element};

/// A place among the children of an element.
#[derive(Debug)]
pub struct Child {
    /// The names of the elements that may stand here.
    pub names: &'static [&'static str],
    pub holds: Holds,
    pub is_required: bool,
    /// Whether several may stand here.
    pub is_many: bool,
    pub(super) beside: Beside,
    pub is: Is,
}

/// What the element at a place of children is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holds {
    /// The element of its own name.
    Itself,
    /// An element of the type of this one.
    As(&'static str),
    /// A value alone, which is its text.
    Value(Form),
}

/// What a child asks of the places before its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Beside {
    Nothing,
    /// The place right before it is taken.
    After,
    /// None of so many places before it is taken.
    InsteadOf(usize),
}

impl Child {
    /// Whether an element may stand here only when one stands at the place right before.
    pub(crate) fn follows(&self) -> bool {
        self.beside == Beside::After
    }

    /// What the element called `local` at this place is in the table. `None` for one that is only a value.
    pub fn element(&self, local: &str) -> Option<&'static Element> {
        match self.holds {
            Holds::Itself => element(local),
            Holds::As(name) => element(name),
            Holds::Value(_) => None,
        }
    }
}
