//! The topics in the window's language on a desktop: each is translated when it is first read, and kept while the language stays.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use diacraft_engine::shown;
use diacraft_help::catalog::{Catalog, translate};
use diacraft_help::{Bundle, Problem, Topic};
use diacraft_i18n::{HelpFile, folder_help};

/// The most problems of the catalogs read for one topic that reach the log.
const MOST_LOGGED: usize = 20;

/// The translated topics of one language, made as they are read.
pub(crate) struct Words {
    code: &'static str,
    /// The catalogs of a person's own folder for this language, whose rows stand over the built-in ones.
    folder: Vec<HelpFile>,
    /// A place for each topic of the help tree: nothing until it is read, `None` for a topic with no catalog.
    made: BTreeMap<String, OnceLock<Option<Box<Topic>>>>,
}

impl Words {
    /// The topics of `bundle` in the language `code`, none made yet.
    pub(crate) fn new(code: &'static str, bundle: &Bundle) -> Words {
        let folder = folder_help().into_iter().filter(|file| file.code == code).collect();
        let made = bundle.ids().into_iter().map(|id| (id.to_owned(), OnceLock::new())).collect();
        Words { code, folder, made }
    }

    /// The language's code (`de`).
    pub(crate) fn code(&self) -> &'static str {
        self.code
    }

    /// The topic `id` (not an alias) in the language, or `None` when the language has no catalog of it.
    pub(crate) fn topic(&self, bundle: &Bundle, id: &str) -> Option<&Topic> {
        self.made.get(id)?.get_or_init(|| self.translate(bundle, id).map(Box::new)).as_deref()
    }

    /// The topic translated by the built-in catalog, with the rows of the person's own catalog over it.
    fn translate(&self, bundle: &Bundle, id: &str) -> Option<Topic> {
        let english = bundle.topic(id)?;
        let built = bundle.catalog(self.code, id);
        for (file, problem) in bundle.take_problems().into_iter().take(MOST_LOGGED) {
            log::warn!("help: {}: {problem}", shown(&file, 80));
        }
        let Some(file) = self.folder.iter().find(|file| file.topic == id) else {
            return Some(translate(english, built?).topic);
        };
        let (mut catalog, problems) = Catalog::parse(&file.text, false);
        if let Some(built) = built {
            catalog.fill_from(built);
        }
        let done = translate(english, &catalog);
        let skipped = done.skipped.into_iter().map(|(_, problem)| problem);
        log_problems(&format!("{}/{id}.tsv", self.code), problems.into_iter().chain(skipped));
        Some(done.topic)
    }
}

/// Puts what was wrong in a catalog file in the log.
fn log_problems(file: &str, problems: impl Iterator<Item = Problem>) {
    for problem in problems.take(MOST_LOGGED) {
        log::warn!("help: {}: {problem}", shown(file, 80));
    }
}
