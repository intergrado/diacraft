//! DiaCraft's own part of a scenario: the level it states.

use std::sync::Arc;

use diacraft_doc::{DIACRAFT_URN, RawAttrs};
use diacraft_sim::Level;

use super::scenario::Scenario;
use crate::names::{Space, prefixed};
use crate::schema::EXTENSION;
use crate::tree::{Element, Node};

/// The name of DiaCraft's vendor extension.
const VENDOR: &str = "app.diacraft";

/// The element in it that has the level.
const SCENARIO: &str = "scenario";

/// The prefix the element declares for itself where DiaCraft's own stands for something else.
const PREFIX: &str = "dc";

impl Scenario {
    /// The level the scenario states: that of the first of DiaCraft's extensions that has one.
    pub(super) fn stated_level(&self) -> Option<Level> {
        let own = self.elements().filter(|el| is_own_extension(el)).find_map(|el| el.elements().find(|el| is_own_scenario(el)))?;
        match own.attr("level")? {
            "1" => Some(Level::Validation),
            "2" => Some(Level::Time),
            "3" => Some(Level::Resources),
            _ => None,
        }
    }

    /// States `level`, in the element that has it or in one made with `own`, DiaCraft's prefix. → how many elements that added, `None` when the scenario stated it before.
    pub(crate) fn state_level(&mut self, level: Level, own: &str) -> Option<usize> {
        if self.stated == Some(level) {
            return None;
        }
        self.stated = Some(level);
        let word = match level {
            Level::Validation => "1",
            Level::Time => "2",
            Level::Resources => "3",
        };
        let there = self.elements_mut().filter(|el| is_own_extension(el)).find_map(|el| {
            el.children.iter_mut().find_map(|node| match node {
                Node::Element(el) if is_own_scenario(el) => Some(el),
                _ => None,
            })
        });
        if let Some(there) = there {
            there.set_attr("level", word);
            return Some(0);
        }
        let made = self.own_element(own, word);
        if let Some(extension) = self.elements_mut().find(|el| is_own_extension(el)) {
            extension.children.push(Node::Element(made));
            return Some(1);
        }
        let extension = Element::new(self.shell.prefix(), EXTENSION, &[("name", VENDOR)]).with(made);
        self.push(extension);
        Some(2)
    }

    fn own_element(&self, own: &str, level: &str) -> Element {
        let declaration = format!("xmlns:{PREFIX}");
        let (prefix, attrs) = if self.own_bound {
            (own, RawAttrs::from_pairs([("level", level)]))
        } else {
            (PREFIX, RawAttrs::from_pairs([(declaration.as_str(), DIACRAFT_URN), ("level", level)]))
        };
        Element { name: Arc::from(prefixed(prefix, SCENARIO)), space: Space::Own, unread: false, attrs, children: Vec::new() }
    }
}

/// Whether `el` is a vendor extension of DiaCraft's.
pub(super) fn is_own_extension(el: &Element) -> bool {
    el.is(EXTENSION) && el.attr("name") == Some(VENDOR)
}

fn is_own_scenario(el: &Element) -> bool {
    el.space == Space::Own && el.local() == SCENARIO
}
