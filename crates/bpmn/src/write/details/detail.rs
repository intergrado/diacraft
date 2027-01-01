//! One detail of an entry: an attribute of an element, or a child of it with all it holds.

use diacraft_container::xml::El;

use super::inner::{Walk, Word};
use crate::model::Measure;
use crate::schema::{Child, Form};

/// One detail: an attribute of an element, or a child of it with all it holds.
pub(super) struct Detail<'a> {
    pub(super) what: What<'a>,
    pub(super) size: Measure,
    /// What it costs to look at it, its declarations among it.
    pub(super) cost: usize,
    /// The prefixes that the value of an attribute may count on, each once with what it stands for. A child brings its own declarations.
    pub(super) needs: Vec<(&'a str, &'a str)>,
    pub(super) walk: Walk<'a>,
}

#[derive(Clone, Copy)]
pub(super) enum What<'a> {
    Attribute {
        name: &'static str,
        value: &'a str,
        form: Form,
    },
    Child {
        el: &'a El,
        /// Which of the children of `details` it is, for its ids go by that.
        number: usize,
        /// Its place among the children of the element, and what the schema says of that.
        at: usize,
        place: &'static Child,
    },
}

impl<'a> Detail<'a> {
    /// The elements of the model in it that are to be found by an id: each with its number and the id that it had, in the order in which their new ids are given.
    pub(super) fn ids(&self) -> impl Iterator<Item = (usize, &'a str, &'a str)> + '_ {
        self.walk.inner.iter().enumerate().filter_map(|(number, inner)| Some((number, inner.el.local(), inner.el.attr("id")?)))
    }

    /// The words that `inner` has, or with none those of an attribute.
    pub(super) fn words_of(&self, inner: Option<usize>) -> impl Iterator<Item = (usize, &Word<'a>)> {
        let first = self.walk.words.partition_point(|word| word.inner < inner);
        self.walk.words.iter().enumerate().skip(first).take_while(move |(_, word)| word.inner == inner)
    }
}
