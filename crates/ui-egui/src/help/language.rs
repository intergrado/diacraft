//! The language of the help: which one the window shows, whether Help is translated into it, and what is made for it.

use std::sync::Arc;

use diacraft_i18n::catalogs;

use super::words::Words;
use super::{Shown, Source, candidates};
use crate::app::DiacraftApp;

/// The code of the language the help is written in.
const ENGLISH: &str = "en";

impl DiacraftApp {
    /// The window's language, and whether Help is translated into it.
    pub(crate) fn help_code(&self) -> (&'static str, bool) {
        let code = self.display_language_code();
        let has_help = code != ENGLISH && (catalogs().info(self.display_language()).help || self.ui.help.languages.iter().any(|held| held == code));
        (code, has_help)
    }

    /// Where the desktop's topics come from: the program's, or a test's own.
    pub(super) fn help_source(&self) -> Source {
        self.ui.help.tree.clone().map_or(Source::Program, Source::Held)
    }

    /// How the desktop's topics are shown in the window's language.
    pub(super) fn help_shown(&self) -> Shown {
        let (code, has_help) = self.help_code();
        if code == ENGLISH {
            return Shown::English;
        }
        if !has_help {
            return Shown::NoHelp;
        }
        let words = self.ui.help.words.clone().filter(|words| words.code() == code);
        Shown::Translated(words.unwrap_or_else(|| {
            let bundle = match self.ui.help.tree.as_deref() {
                Some(tree) => tree,
                None => diacraft_help::embedded(),
            };
            Arc::new(Words::new(code, bundle))
        }))
    }

    /// A change of language lets go of what was made for the old one: the search index and its results, the topics the program makes and the translated ones. The history
    /// holds ids and is not touched.
    pub(crate) fn help_follow_language(&mut self) {
        let ((code, _), now) = (self.help_code(), candidates::language_now());
        if self.ui.help.language != Some(code) || self.ui.help.made_in != Some(now) {
            let help = &mut self.ui.help;
            help.language = Some(code);
            help.made_in = Some(now);
            help.words = None;
            help.index = None;
            help.results = None;
            help.generated.clear();
            help.waiting_since = None;
            help.broken = None;
        }
        // The browser version's file is translated already.
        if !self.has_asset_host()
            && let Shown::Translated(words) = self.help_shown()
        {
            self.ui.help.words = Some(words);
        }
    }
}
