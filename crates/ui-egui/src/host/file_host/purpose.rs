//! What a name card is for.

use diacraft_i18n::tl;

/// What a name card is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Purpose {
    /// Save As (and Save of a drawing with no file).
    Save,
    /// Save a stencil that has no file, for the question before the window closes.
    SaveStencil,
    /// Export a page as a picture.
    Export,
    /// Save what would be printed as a PDF.
    PrintPdf,
    /// Export the results of a simulation.
    SimulationResults,
}

impl Purpose {
    pub(super) fn heading(self) -> &'static str {
        match self {
            Purpose::Save => tl!("Save the drawing"),
            Purpose::SaveStencil => tl!("Save the stencil"),
            Purpose::Export => tl!("Export"),
            Purpose::PrintPdf => tl!("Save what would be printed as a PDF"),
            // i18n: The heading of the card that asks for the name of a file of the results of a simulation.
            Purpose::SimulationResults => tl!("Export Results"),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/host/file_host/purpose/tests.rs"]
mod tests;
