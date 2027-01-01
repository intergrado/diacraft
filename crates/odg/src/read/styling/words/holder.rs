//! The kinds of element that hold words, by what decides whether these break.

/// The kinds of element that hold words, by what decides whether these break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Holder {
    /// A `draw:custom-shape`: `fo:wrap-option`.
    Custom,
    /// A `draw:text-box` in a frame: `draw:auto-grow-width`.
    TextBox,
    /// A plain shape or a line: nothing, the words stay on one line.
    Plain,
    /// A `draw:connector`: nothing either, and its area is the box round its path, upright on the page.
    Connector,
}

impl Holder {
    /// The kind of the element called `local`, as a shape says the element it was read from (a frame stands for its text box). `None` for an element whose words are left as they are.
    pub(crate) fn of_element(local: &str) -> Option<Holder> {
        match local {
            "custom-shape" => Some(Holder::Custom),
            "frame" => Some(Holder::TextBox),
            "rect" | "ellipse" | "circle" | "polygon" | "regular-polygon" | "polyline" | "path" | "line" => Some(Holder::Plain),
            "connector" => Some(Holder::Connector),
            _ => None,
        }
    }
}
