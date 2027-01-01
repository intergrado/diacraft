//! How a shape's layers are read, and whether shapes marked `NonPrinting` are left out.

/// How a shape's layers show it, and whether shapes marked `NonPrinting` are left out ([`crate::Renderer::set_layer_rule`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerRule {
    /// What is on screen: a shape on a layer is drawn when a listed layer has `Visible` not 0, and a shape marked `NonPrinting` is drawn.
    #[default]
    Visible,
    /// A print or a PDF: a shape on a layer is drawn when a listed layer has `Print` not 0, whether visible or not, and a shape marked
    /// `NonPrinting` is left out with everything in it.
    Print,
    /// A picture of pixels: a shape on a layer is drawn when a listed layer is both visible and prints, and a shape marked `NonPrinting` is left
    /// out with everything in it.
    Both,
}

impl LayerRule {
    /// Whether a shape marked `NonPrinting` is left out under this rule: a print, a PDF and a picture of pixels leave it out; the screen draws it.
    pub(crate) fn leaves_out_non_printing(self) -> bool {
        !matches!(self, LayerRule::Visible)
    }
}
