//! What the elements of a file change or leave out of the drawing, gathered in the order in which the file is made and told in the order of the drawing.

use diacraft_sort::SharedSort as _;

use crate::bpmnfile::written::{Class, Told};

/// The cases of a write.
#[derive(Debug, Default)]
pub(super) struct Notes {
    cases: Vec<Case>,
}

#[derive(Debug)]
struct Case {
    /// The place of its page among the pages asked for.
    sheet: usize,
    /// Its place on the page: that of its shape in the drawing order.
    place: usize,
    class: Class,
    words: String,
}

impl Notes {
    /// Notes a case of `class` in the words `words`, at the place `place` of the page `sheet`.
    pub(super) fn add(&mut self, (sheet, place): (usize, usize), class: Class, words: String) {
        self.cases.push(Case { sheet, place, class, words });
    }

    /// Counts every case in `told`, by the order of the tabs and then the drawing order.
    pub(super) fn tell(mut self, told: &mut Told) {
        self.cases.shared_sort_by_key(|case| (case.sheet, case.place));
        for case in &self.cases {
            told.add(case.class, &case.words);
        }
    }
}
