//! What a drawing holds of an OpenDocument package that no shape shows and that a save keeps: an object's entries or a picture that nothing names, and the picture of a fill that no shape uses.
//! DiaCraft up to 0.3.0 left the picture of a deleted frame behind, and another program may leave an entry so. A save
//! cannot tell the two apart, so a person is told, and takes them out. **In doubt a thing stays**: a name said anywhere in the drawing keeps it.

mod entries;
mod fills;
mod let_go;
mod walk;

pub use entries::{UnshownEntry, UnshownEntryKind};
pub use fills::UnshownFill;
pub use let_go::let_go;

use diacraft_doc::Document;
use diacraft_doc::package::TakenOut;
pub(crate) use fills::names_of;

use crate::write::bookkeeping::objects::normalised;

/// What no shape of a drawing shows, as an `.odg` holds it.
#[derive(Debug, Default)]
pub struct UnshownParts {
    /// The objects and pictures of the package that nothing names, each once.
    pub entries: Vec<UnshownEntry>,
    /// The pictures of fills that no shape, master, shape style or background uses.
    pub fills: Vec<UnshownFill>,
}

impl UnshownParts {
    /// The fills that the take-out leaves when it is not told to take those a named style uses.
    pub fn fills_of(&self, styled_too: bool) -> impl Iterator<Item = &UnshownFill> {
        self.fills.iter().filter(move |fill| styled_too || fill.styles.is_empty())
    }
}

/// What no shape of `doc` shows. A drawing with nothing of an OpenDocument package costs no walk.
pub fn unshown(doc: &Document) -> UnshownParts {
    let has_entries = entries::candidates(doc);
    let has_fills = fills::candidates(doc);
    if !has_entries && !has_fills {
        return UnshownParts::default();
    }
    // A drawing past the limits of the walk is not judged.
    let Some(names) = walk::names(doc) else { return UnshownParts::default() };
    UnshownParts { entries: entries::unshown(doc, &names), fills: fills::unshown(doc, &names) }
}

/// `doc` without the entries of `unshown` and without its fills (those a named style uses only when `styled_too`), and the record of what went.
pub fn without_unshown(doc: &Document, unshown: &UnshownParts, styled_too: bool) -> (Document, TakenOut) {
    let mut out = doc.clone();
    let mut taken = TakenOut::default();
    entries::take_out(&mut out, &unshown.entries, &mut taken);
    fills::take_out(&mut out, unshown.fills_of(styled_too), &mut taken);
    (out, taken)
}

/// The two names of an entry that an `href` may say, as the reader tries them: percent-decoded, and as written, each without a leading `./` and a trailing `/`.
pub(crate) fn spellings(href: &str) -> [String; 2] {
    let raw = href.strip_prefix("./").unwrap_or(href);
    [normalised(href), raw.trim_end_matches('/').to_owned()]
}

/// The entries of the package that a name of `doc` leads to; `None` for a drawing past the limits of the walk.
pub(crate) fn named_entries(doc: &Document) -> Option<std::collections::HashSet<String>> {
    walk::names(doc).map(|names| names.hrefs)
}
