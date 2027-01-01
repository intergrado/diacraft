//! Whose a name of a BPMN file is: the one rule by which the reader finds the settings of other programs and the writer takes them.
//!
//! **The namespace decides, never a list of programs.** What the standard, its schemas and DiaCraft itself name is not foreign, and all else is.

use super::space::{BOUNDS, COLOR, DIAGRAM, MODEL, OWN, POINTS, Space};
use super::survey::INSTANCE;

/// The attribute that fills a shape.
pub(crate) const FILL: &str = "background-color";
/// The attribute of a line, of a shape and of an edge.
pub(crate) const LINE: &str = "border-color";
/// The attribute of the text of a label.
pub(crate) const TEXT: &str = "color";

/// What an element may say of its colors by BPMN in Color.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Colored {
    Shape,
    Edge,
    Label,
    /// An element that has no colors: any but the three.
    Nothing,
}

/// What a name is given to, which the rule asks for beside its namespace.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Holder<'h> {
    /// An element, wherever it stands.
    Element,
    /// An attribute of an element that has the colors of `on`: its local name and its value.
    Attribute { on: Colored, name: &'h str, value: &'h str },
}

impl Colored {
    /// The colors of the element called `local` in the namespace `space`.
    pub(crate) fn of(space: Space, local: &str) -> Colored {
        match (space, local) {
            (Space::Diagram, "BPMNShape") => Colored::Shape,
            (Space::Diagram, "BPMNEdge") => Colored::Edge,
            (Space::Diagram, "BPMNLabel") => Colored::Label,
            _ => Colored::Nothing,
        }
    }

    /// Whether such an element has the color `name`.
    fn has(self, name: &str) -> bool {
        matches!((self, name), (Colored::Shape, FILL) | (Colored::Shape | Colored::Edge, LINE) | (Colored::Label, TEXT))
    }
}

/// Whether what `holder` says, whose name is in the namespace `uri`, is another program's. An empty `uri` is no namespace: an element without one is foreign, and an attribute without a prefix is
/// its element's own, so nobody asks for it here.
pub(crate) fn is_foreign(uri: &str, holder: Holder<'_>) -> bool {
    match uri {
        MODEL | DIAGRAM | BOUNDS | POINTS | INSTANCE | OWN => false,
        // A color that DiaCraft cannot read, or that the element has not, is a setting like any other.
        COLOR => match holder {
            Holder::Element => true,
            Holder::Attribute { on, name, value } => !on.has(name) || color(value).is_none(),
        },
        _ => true,
    }
}

/// Whether an element in the namespace `uri` is another program's: [`is_foreign`] of an element, for one that reads what a drawing keeps.
#[must_use]
pub fn is_foreign_element(uri: &str) -> bool {
    is_foreign(uri, Holder::Element)
}

/// Whether an element called `local` in `space` is one that holds elements of other programs: the model's `extensionElements`, and the `extension` of a thing of a diagram.
pub(crate) fn is_extension(space: Space, local: &str) -> bool {
    matches!((space, local), (Space::Model, "extensionElements") | (Space::Points, "extension"))
}

/// Whether the elements of other programs in `child` are settings of `el`, the element round it, each told by its namespace and its local name. The root and a diagram have only
/// attributes.
pub(crate) fn holds_settings(el: (Space, &str), child: (Space, &str)) -> bool {
    let wanted = match el {
        (Space::Model, "definitions") | (Space::Diagram, "BPMNDiagram") => return false,
        (Space::Model, _) => Space::Model,
        (Space::Diagram, _) => Space::Points,
        _ => return false,
    };
    child.0 == wanted && is_extension(child.0, child.1)
}

/// The color that `written` is: `#` and six hexadecimal digits, with blanks round them or none.
pub(crate) fn color(written: &str) -> Option<[u8; 3]> {
    let hex = written.trim().strip_prefix('#').filter(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))?;
    let part = |from: usize| u8::from_str_radix(hex.get(from..from.saturating_add(2))?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/names/foreign/tests.rs"]
mod tests;
