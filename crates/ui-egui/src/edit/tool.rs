//! The tool the pointer works with (Home, Tools).

/// The tool the pointer works with (Home, Tools).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    /// Select, move and resize.
    #[default]
    Pointer,
    /// Drag from one shape to another to join them. **Assumed (from the spec's text): it stays on until the Pointer Tool or Esc.**
    Connector,
    /// A click or a drag on bare page makes a box of text; a click on a shape types into that shape ("Text tool and text
    /// boxes"). **Assumed (no specification says): the tool is used up by the box it opens, and the Pointer Tool is back while the person types.**
    Text,
    /// Insert, Text Box, Vertical Text Box: the Text tool for a box whose words run down it. **Ours (the spec
    /// says nothing of a click on a shape): it types into the shape as the Text tool does and leaves the way its text runs.** Used up
    /// by the box it opens, as the Text tool is.
    VerticalText,
    /// Moves, resizes and turns the text block of the one shape selected, apart from the shape. Stays on
    /// until the Pointer Tool or Esc, as the Connector tool does.
    TextBlock,
    /// One of the six drawing tools (Home, Tools, Drawing Tools; `draw.rs`): a drag draws a shape. Stays on until the Pointer Tool or Esc, as the Connector tool does.
    Draw(diacraft_engine::draw::pen::Tool),
    /// Home, Editing, Select, Area Select (`region.rs`): a drag on bare page, or on a shape that is not selected, draws a net; a drag from a selected shape moves it as the Pointer Tool
    /// does. The tool stays on until another tool is chosen or the Pointer Tool's key; a click selects the shape under it or clears the selection, and Escape clears the selection
    /// and leaves the tool on.
    AreaSelect,
    /// Home, Editing, Select, Lasso Select (and the Draw tab's): a drag on bare page, or on a shape that is not selected, draws a freeform loop, and the shapes inside it are selected.
    /// It stays on as Area Select does.
    Lasso,
}

impl Tool {
    /// The tool's name in the window's state and commands.
    pub const fn name(self) -> &'static str {
        match self {
            Tool::Pointer => "pointer",
            Tool::Connector => "connector",
            Tool::Text => "text",
            Tool::VerticalText => "vertical_text",
            Tool::TextBlock => "text_block",
            Tool::Draw(tool) => tool.name(),
            Tool::AreaSelect => "area_select",
            Tool::Lasso => "lasso_select",
        }
    }
}
