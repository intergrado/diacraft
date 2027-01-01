//! Why the file of a graph is not opened, and what the person is told.

use crate::HeldMemory;
use crate::error::{ImportRefusal, OpenProblem};
use crate::said;
use crate::text::with_value;

/// What kind of trouble a refusal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Trouble {
    /// The file is none of its reader's.
    NotOurs,
    Damaged,
    TooLarge,
    Memory,
}

/// Why a file is refused: the kind of trouble, its class and the words, which hold no text of the file.
#[derive(Debug)]
pub(crate) struct Refusal {
    pub(crate) trouble: Trouble,
    pub(crate) class: &'static str,
    pub(crate) words: String,
}

impl Refusal {
    /// The refusal `class` of a drawing there is not enough memory left for.
    pub(crate) fn memory(class: &'static str) -> Refusal {
        Refusal { trouble: Trouble::Memory, class, words: said!("the graph needs more memory than is left").to_owned() }
    }

    /// The kind of trouble for a read made beside what `held` says: a refusal for memory when something is held is that there is not enough beside it.
    pub(crate) fn problem(&self, held: &HeldMemory) -> OpenProblem {
        match self.trouble {
            Trouble::NotOurs => OpenProblem::NotAPackage,
            Trouble::Damaged => OpenProblem::Damaged,
            Trouble::Memory if held.total() > 0 => OpenProblem::OutOfMemory,
            Trouble::Memory | Trouble::TooLarge => OpenProblem::TooBig,
        }
    }

    /// Why the file is not taken, for a read made beside what `held` says: `None` where the words are not the importer's but say that memory is lacking.
    pub(crate) fn refusal(&self, held: &HeldMemory) -> Option<ImportRefusal> {
        match self.trouble {
            Trouble::Damaged => Some(ImportRefusal::Damaged),
            Trouble::Memory if held.total() > 0 => None,
            Trouble::NotOurs | Trouble::Memory | Trouble::TooLarge => Some(ImportRefusal::Refused),
        }
    }

    /// What the person is told.
    pub(crate) fn said(&self, held: &HeldMemory, reads: u64) -> String {
        let Refusal { class, words, .. } = self;
        let said = match self.trouble {
            Trouble::NotOurs => format!("{words} ({class})"),
            Trouble::Damaged => return cut(said!("this graph cannot be read ({class}): {words}"), class, words),
            Trouble::Memory if held.total() > 0 => return crate::nativefile::open::memory_beside(class, words, held, reads),
            Trouble::Memory | Trouble::TooLarge => return cut(said!("this graph is too big to open safely ({class}): {words}"), class, words),
        };
        crate::shown(&said, 400)
    }
}

/// `sentence` with the `class` of a refusal and the reader's `words` in their places, the words cut so that the whole stays short.
fn cut(sentence: &str, class: &str, words: &str) -> String {
    with_value(&sentence.replace("{class}", class), "{words}", words, 400)
}
