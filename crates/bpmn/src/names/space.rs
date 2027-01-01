//! The namespace an element is in.

pub(crate) const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";
pub(crate) const DIAGRAM: &str = "http://www.omg.org/spec/BPMN/20100524/DI";
pub(crate) const BOUNDS: &str = "http://www.omg.org/spec/DD/20100524/DC";
pub(crate) const POINTS: &str = "http://www.omg.org/spec/DD/20100524/DI";

/// The namespace of BPMN in Color.
pub(crate) const COLOR: &str = "http://www.omg.org/spec/BPMN/non-normative/color/1.0";

/// The namespace of what DiaCraft adds to a file.
pub(crate) const OWN: &str = "urn:app.diacraft:extension";

/// The namespace of `xml:space`, `xml:lang` and `xml:id`, whose prefix no file has to declare.
pub(crate) const XML: &str = "http://www.w3.org/XML/1998/namespace";

/// The namespace an element is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Space {
    Model,
    Diagram,
    Bounds,
    Points,
    Color,
    /// DiaCraft's own.
    Own,
    /// Another program's, or none.
    Foreign,
}

impl Space {
    pub(super) fn of(uri: &str) -> Space {
        match uri {
            MODEL => Space::Model,
            DIAGRAM => Space::Diagram,
            BOUNDS => Space::Bounds,
            POINTS => Space::Points,
            COLOR => Space::Color,
            OWN => Space::Own,
            _ => Space::Foreign,
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/names/space/tests.rs"]
mod tests;
