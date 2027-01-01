//! The short words that repeat in every file (the unit, the error and the type of a cell or a row), each held once.

use std::collections::HashMap;
use std::sync::Arc;

use crate::sheet::price;

/// Most distinct words a reader keeps. A file has a few dozen units and error words; a hostile one could have a million different `U`.
const MOST: usize = 4096;

/// The longest word, in bytes, that the table takes: a unit, an error value, a type is a few bytes, and a long string is not one that repeats.
const LONGEST: usize = 32;

/// The words that one reader has met.
#[derive(Default)]
pub(super) struct Words {
    table: HashMap<String, Arc<str>>,
    /// What the words of the table were charged, with their entries.
    bytes: u64,
}

impl Words {
    /// `text` as an `Arc<str>`, shared with every other equal short word read so far.
    pub(super) fn intern(&mut self, text: &str) -> Arc<str> {
        if let Some(found) = self.table.get(text) {
            return Arc::clone(found);
        }
        let made: Arc<str> = Arc::from(text);
        if self.takes(text) {
            self.bytes = self.bytes.saturating_add(price::with_margin(self.price(text)));
            self.table.insert(text.to_owned(), Arc::clone(&made));
        }
        made
    }

    /// What `text` costs as a word that repeats in every file (`U`, `E`, `T`): nothing when it is held already, else its own and its entry in the table.
    pub(super) fn price(&self, text: &str) -> u64 {
        if self.table.contains_key(text) {
            return 0;
        }
        let entry = if self.takes(text) { price::INTERN_ENTRY_BYTES } else { 0 };
        price::arc_str(text.len()).saturating_add(entry)
    }

    /// What the words of the table were charged: they outlive the sheets that said them.
    pub(super) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Whether the table takes `text` as a new entry: it is not full ([`MOST`]) and the word is short ([`LONGEST`] bytes at the most). The one place that says so, for the table and for the price of
    /// the table, which must agree on every word.
    fn takes(&self, text: &str) -> bool {
        self.table.len() < MOST && text.len() <= LONGEST
    }
}
