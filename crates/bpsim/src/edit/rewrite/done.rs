//! What the walk over the entries of one scenario did to them.

use crate::selection::Selection;
use crate::simulation::{is_spent, retain, selection};
use crate::tree::Element;
use crate::value::Name;

/// What the walk over the entries of one scenario did.
#[derive(Default)]
pub(super) struct Done {
    /// The first copy of each entry that has one, then the second copies, and so on.
    pub(super) copies: Vec<Vec<Element>>,
    /// Whether a selection has other names, and whether one went.
    pub(super) renamed: bool,
    pub(super) emptied: bool,
    /// How many elements and entries went.
    pub(super) elements: usize,
    pub(super) entries: usize,
}

impl Done {
    /// Gives the resources that `entry` selects their new names, makes its copies and gives it its own `name`. → the entry, `None` for one that goes.
    pub(super) fn entry(
        &mut self,
        mut entry: Element,
        name: Option<String>,
        copies: Vec<String>,
        names: &mut impl FnMut(&str) -> Option<String>,
    ) -> Option<Element> {
        let mut renamed = false;
        let gone = retain(&mut entry, Name::Needs.place(), &mut |value| {
            let Some(old) = selection(value) else { return true };
            let new = named_anew(&old, names).and_then(|new| Some((new.write(value.prefix())?, new)));
            match new {
                Some((_, new)) if new == old => true,
                Some((text, _)) => {
                    renamed |= value.set_attr("value", &text);
                    true
                }
                None => false,
            }
        });
        self.renamed |= renamed;
        self.emptied |= gone > 0;
        self.elements = self.elements.saturating_add(gone);
        let name = if gone > 0 && is_spent(&entry) {
            None
        } else {
            for (turn, name) in copies.iter().enumerate() {
                if turn == self.copies.len() {
                    self.copies.push(Vec::new());
                }
                if let Some(turn) = self.copies.get_mut(turn) {
                    turn.push(copy_of(&entry, name));
                }
            }
            name
        };
        let Some(name) = name else {
            self.elements = self.elements.saturating_add(entry.count());
            self.entries = self.entries.saturating_add(1);
            return None;
        };
        if entry.attr("elementRef") != Some(name.as_str()) {
            entry.set_attr("elementRef", &name);
        }
        Some(entry)
    }
}

/// `entry` for the element `name`. An id belongs to one element of a file, so a copy has none.
fn copy_of(entry: &Element, name: &str) -> Element {
    let mut copy = entry.clone();
    copy.remove_attr("id");
    copy.set_attr("elementRef", name);
    copy
}

/// `selection` with the names that `names` has for its own, `None` when no alternative is left.
fn named_anew(selection: &Selection, names: &mut impl FnMut(&str) -> Option<String>) -> Option<Selection> {
    let mut choices = selection.choices.clone();
    choices.retain_mut(|choice| match names(&choice.name) {
        Some(name) => {
            choice.name = name;
            true
        }
        None => false,
    });
    if choices.is_empty() { None } else { Some(Selection { choices, any: selection.any }) }
}
