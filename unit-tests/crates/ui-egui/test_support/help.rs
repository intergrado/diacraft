//! What the help tests give the window that no program has: a help tree of their own, and languages with Help beyond those of the list of languages.

use std::sync::Arc;

use diacraft_help::Bundle;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// A window whose desktop help is `tree` and not the one the program was built with.
    #[must_use]
    pub fn with_help_tree(mut self, tree: Arc<Bundle>) -> DiacraftApp {
        self.ui.help.tree = Some(tree);
        self
    }

    /// A window that takes Help to be translated into the languages `codes` too.
    #[must_use]
    pub fn with_help_languages(mut self, codes: &[&str]) -> DiacraftApp {
        self.ui.help.languages = codes.iter().map(|code| (*code).to_owned()).collect();
        self
    }
}
