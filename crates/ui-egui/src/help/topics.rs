//! What the topics are read from, and in which language they are read.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_help::{Bundle, Code, Topic};

use super::Read;
use super::words::Words;

/// What the topics are read from.
#[derive(Clone)]
pub(crate) struct Topics {
    pub(crate) source: Source,
    pub(crate) shown: Shown,
}

/// The help tree behind [`Topics`].
#[derive(Clone)]
pub(crate) enum Source {
    /// The help tree the program was built with.
    Program,
    /// One in its place: the file the browser fetched, or a test's own tree.
    Held(Arc<Bundle>),
}

/// The language the topics are shown in.
#[derive(Clone)]
pub(crate) enum Shown {
    /// The window is in English.
    English,
    /// The window's language has no Help: the topics are English.
    NoHelp,
    /// The desktop translates each topic of a language with Help as it is read.
    Translated(Arc<Words>),
    /// The browser's file, translated already, with the ids of the topics that are still English.
    Packed { code: &'static str, english: Arc<BTreeSet<String>> },
}

impl Topics {
    pub(crate) fn bundle(&self) -> &Bundle {
        match &self.source {
            Source::Program => diacraft_help::embedded(),
            Source::Held(bundle) => bundle,
        }
    }

    /// What the topic `id` is among these (the ones the program makes are not here), translated where the language has it.
    pub(crate) fn read(&self, id: &str) -> Read<'_> {
        let bundle = self.bundle();
        let id = bundle.resolve(id);
        if let Some(topic) = bundle.topic(id) {
            let translated = match &self.shown {
                Shown::Translated(words) => words.topic(bundle, id),
                _ => None,
            };
            return Read::Topic(translated.unwrap_or(topic));
        }
        let too_large = bundle.problems().iter().any(|(file, p)| {
            file.strip_suffix(".md").unwrap_or(file) == id && matches!(p.code, Code::TopicTooLarge | Code::LineTooLong | Code::HeaderTooLarge)
        });
        if too_large { Read::Unreadable } else { Read::Missing }
    }

    /// The code of the language the translated topics are in, when some are.
    pub(crate) fn code(&self) -> Option<&'static str> {
        match &self.shown {
            Shown::English | Shown::NoHelp => None,
            Shown::Translated(words) => Some(words.code()),
            Shown::Packed { code, .. } => Some(code),
        }
    }

    /// Whether the topic `id` is shown translated.
    pub(crate) fn is_translated(&self, id: &str) -> bool {
        let bundle = self.bundle();
        let id = bundle.resolve(id);
        match &self.shown {
            Shown::English | Shown::NoHelp => false,
            Shown::Translated(words) => words.topic(bundle, id).is_some(),
            Shown::Packed { english, .. } => bundle.topic(id).is_some() && !english.contains(id),
        }
    }

    /// Whether the window is in another language than the topic `id`, so that a line says the topic is in English. The topics the program makes have the window's words.
    pub(crate) fn says_english(&self, id: &str) -> bool {
        !matches!(self.shown, Shown::English) && !diacraft_help::host::GENERATED_TOPICS.contains(&id) && !self.is_translated(id)
    }

    /// The language the topic `id` is shown in.
    pub(crate) fn language_of(&self, id: &str) -> &'static str {
        self.code().filter(|_| self.is_translated(id)).unwrap_or("en")
    }

    /// The English topic behind a translated one, whose title and keywords the search takes too.
    pub(crate) fn english(&self, id: &str) -> Option<&Topic> {
        let translated = matches!(self.shown, Shown::Translated(_)) && self.is_translated(id);
        if translated { self.bundle().topic(id) } else { None }
    }
}
