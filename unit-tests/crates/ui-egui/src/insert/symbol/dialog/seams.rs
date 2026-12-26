//! What the tests ask of the Symbol dialog that the program does not.

use super::SymbolDialog;

impl SymbolDialog {
    /// Whether the face shown is being read and has not answered yet. For the tests' waiting.
    pub(crate) fn reading(&self) -> bool {
        self.reader.reading()
    }
}
