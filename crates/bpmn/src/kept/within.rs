//! What other programs have inside a detail that is kept whole.

use std::collections::HashSet;

use diacraft_container::xml::El;

use super::Once;
use super::left::{TEXT, texts, values};

/// What other programs have inside a detail that is kept whole.
#[derive(Debug, Default)]
pub(crate) struct Within<'a> {
    /// The namespaces of the settings that came along.
    pub(crate) spaces: Once<'a>,
    /// The namespaces of what stands where no setting may, which did not come along.
    pub(crate) strays: Once<'a>,
    /// The values of the attributes among the settings, and the elements.
    pub(crate) values: Vec<&'a str>,
    pub(crate) elements: Vec<&'a El>,
}

impl Within<'_> {
    /// Notes a text that stands directly in an extension element, where it is no setting.
    pub(crate) fn add_text(&mut self) {
        self.strays.add(TEXT);
    }

    /// Adds each of `ids` that is a whole value or a whole text of a setting to `named`.
    pub(super) fn name<'i>(&self, ids: &HashSet<&'i str>, named: &mut Once<'i>) {
        self.values.iter().filter_map(|value| ids.get(*value).copied()).for_each(|id| named.add(id));
        for el in &self.elements {
            values(&el.attrs, ids, named);
            texts(&el.children, ids, named);
        }
    }
}
