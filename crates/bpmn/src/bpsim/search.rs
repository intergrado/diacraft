//! The search of the places where a file may hold simulation data.

use diacraft_container::xml::{El, Node};

use super::found::Found;
use super::part::Part;
use super::pass::Pass;
use super::tally::Tally;
use super::{DATA, is_simulation};
use crate::kept::Needs;
use crate::names::{Names, Space, is_extension};

/// Most `BPSimData` that are taken of a file.
const MAX_PARTS: usize = 16;

/// Why one past them is not.
const TOO_MANY: &str = "the file has more than 16 parts with simulation data";

/// The children of the root whose extension elements may hold data, beside those of the root itself.
const HOLDERS: [&str; 3] = ["collaboration", "process", "relationship"];

/// The walk of those places, with the names in scope where it stands. It looks at no other part of the file.
pub(crate) struct Search<'a> {
    names: Names<'a>,
    /// The namespace the file's own elements are named in.
    target: Option<&'a str>,
    /// How much of the limits is filled by what is taken.
    tally: Tally,
    found: Found<'a>,
}

impl<'a> Search<'a> {
    /// What the file under `root` holds, whose root is the model's and whose prefixes are all known to stand for something.
    pub(crate) fn of(root: &'a El) -> Found<'a> {
        let mut search = Search { names: Names::default(), target: root.attr("targetNamespace"), tally: Tally::default(), found: Found::default() };
        search.names.enter(root);
        for child in root.elements() {
            search.names.enter(child);
            if search.names.space(child) == Space::Model {
                if is_extension(Space::Model, child.local()) {
                    search.extension(child);
                } else if HOLDERS.contains(&child.local()) {
                    search.holder(child);
                }
            }
            search.names.leave(child);
        }
        search.found
    }

    /// Looks at the extension elements of `el`, a child of the root. The declarations of `el` are in scope.
    fn holder(&mut self, el: &'a El) {
        let mut holds = false;
        for child in el.elements().filter(|child| is_extension(Space::Model, child.local())) {
            self.names.enter(child);
            if self.names.space(child) == Space::Model {
                holds |= self.extension(child);
            }
            self.names.leave(child);
        }
        if holds && el.is("relationship") {
            self.found.carriers.insert(std::ptr::from_ref(el));
        }
    }

    /// Looks at what stands directly in the extension element `extension`, whose declarations are in scope. → whether data is among it, taken or not.
    fn extension(&mut self, extension: &'a El) -> bool {
        let mut holds = false;
        for node in &extension.children {
            let Node::El(el) = node else { continue };
            self.names.enter(el);
            let is_ours = self.names.expand(&el.name, false).is_some_and(|(uri, _)| is_simulation(uri));
            self.names.leave(el);
            if is_ours {
                self.found.places.insert(std::ptr::from_ref(el));
                if el.local() == DATA {
                    holds = true;
                    self.take(el, node);
                }
            }
        }
        holds
    }

    /// Takes the data `el`, which `node` is too, when the limits have room for it beside what is taken already.
    fn take(&mut self, el: &'a El, node: &'a Node) {
        if self.found.parts.len() >= MAX_PARTS {
            self.found.refused.push(TOO_MANY);
            return;
        }
        let mut pass = Pass { names: &mut self.names, target: self.target, tally: self.tally, references: Vec::new() };
        match pass.data(el) {
            Ok(()) => {
                let Pass { tally, references, .. } = pass;
                self.tally = tally;
                // Now it is known to be no deeper than the limit.
                let mut needs = Needs::default();
                needs.element(el, &mut self.names);
                self.found.parts.push(Part { el, node, needs, references });
            }
            Err(why) => self.found.refused.push(why),
        }
    }
}
