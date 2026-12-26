//! An element of a file, as the writer meets it.

use crate::names::{COLOR, Colored, Space};
use crate::write::part::Place;

/// An element of a file, as the writer meets it: what a setting has to know of the place it goes back to.
#[derive(Debug)]
pub(in crate::write) struct Visit {
    pub(in crate::write) at: Place,
    /// Its name in the file, with the writer's prefix.
    pub(in crate::write) name: &'static str,
    /// How many elements are open where it stands, itself counted.
    pub(in crate::write) depth: usize,
    /// Whether it has an extension element that takes elements of other programs. The root and a diagram have none.
    pub(in crate::write) takes_content: bool,
    /// The attributes that the writer itself gives it, each with its value, and the names of the children, in the order of the file. What is kept for it does not count.
    pub(in crate::write) attributes: Vec<(&'static str, String)>,
    pub(in crate::write) children: Vec<&'static str>,
}

impl Visit {
    /// Its name without the prefix.
    pub(in crate::write) fn local(&self) -> &'static str {
        self.name.split_once(':').map_or(self.name, |(_, local)| local)
    }

    /// The colors that such an element may have.
    pub(super) fn colored(&self) -> Colored {
        match self.name.split_once(':') {
            Some(("bpmndi", local)) => Colored::of(Space::Diagram, local),
            _ => Colored::Nothing,
        }
    }

    /// The names of the attributes that the writer gives it itself and that a setting could have too, each as its namespace and its local name. No other attribute that the
    /// writer makes has a name of another program.
    pub(super) fn own_attributes(&self) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
        self.attributes.iter().filter_map(|(name, _)| name.strip_prefix("color:")).map(|local| (COLOR, local))
    }

    /// Most bytes that the extension of such an element adds to the file beside what it holds: its two tags, the end tag of an element that held nothing, and the indents before the three.
    pub(super) fn around(&self) -> usize {
        const TAGS: usize = "<bpmn:extensionElements>\n</bpmn:extensionElements>\n</>\n".len();
        TAGS.saturating_add(self.name.len()).saturating_add(self.indent().saturating_mul(3))
    }

    /// Most bytes that stand round one element or one comment in that extension: its indent and the end of its line.
    pub(super) fn indent(&self) -> usize {
        self.depth.saturating_mul(2).saturating_add(3)
    }
}
