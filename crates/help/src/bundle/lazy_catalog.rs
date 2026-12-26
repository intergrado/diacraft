//! A catalog of one topic in one language, read when it is first asked for.

use std::borrow::Cow;
use std::sync::OnceLock;

use crate::Problem;
use crate::catalog::Catalog;

/// The text of one language's catalog of one topic, and what was read of it, once it was asked for.
#[derive(Debug)]
pub(super) struct LazyCatalog {
    text: Cow<'static, str>,
    read: OnceLock<Catalog>,
}

impl LazyCatalog {
    /// A catalog that has not been read.
    pub(super) fn new(text: Cow<'static, str>) -> LazyCatalog {
        LazyCatalog { text, read: OnceLock::new() }
    }

    /// The catalog, read the first time it is asked for; `first` is then given it and what was wrong in its text. `rtl` is whether the language is written right to left.
    pub(super) fn get(&self, rtl: bool, first: impl FnOnce(&Catalog, Vec<Problem>)) -> &Catalog {
        self.read.get_or_init(|| {
            let (catalog, problems) = Catalog::parse(&self.text, rtl);
            first(&catalog, problems);
            catalog
        })
    }

    /// Whether the catalog has been read.
    pub(super) fn is_read(&self) -> bool {
        self.read.get().is_some()
    }
}
