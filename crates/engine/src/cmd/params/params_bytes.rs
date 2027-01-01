//! The short form of a command's parameter text, the one the browser version holds: the names and whether each may be left out, without the prose that agents and the command line read.
//!
//! A browser reads a `params` text for the names ([`param_keys`](crate::param_keys)) and to know whether a command can run with nothing typed, and for nothing else. So the
//! short form of `id: whole number; page: whole number, optional` is `id:x;page:?`, and [`param_keys`](crate::param_keys) reads the same names from both, or refuses
//! both. It is made while compiling, so the prose does not reach the module.

/// The `params` of a command's row: the whole text, and in the browser version the short form.
#[cfg(not(target_arch = "wasm32"))]
macro_rules! row_params {
    ($doc:expr) => {
        $doc
    };
}

/// The `params` of a command's row: the whole text, and in the browser version the short form.
#[cfg(target_arch = "wasm32")]
macro_rules! row_params {
    ($doc:expr) => {
        short_params!($doc)
    };
}

/// The short form of a text that is known while compiling: its bytes alone reach the program.
#[cfg(any(target_arch = "wasm32", test))]
macro_rules! short_params {
    ($doc:expr) => {{
        const DOC: &str = $doc;
        const LEN: usize = $crate::cmd::short_len(DOC);
        const BYTES: &$crate::cmd::ParamsBytes<LEN> = &$crate::cmd::ParamsBytes::of(DOC);
        const SHORT: &str = BYTES.as_str();
        SHORT
    }};
}

/// The description that stands in the short form for one that says its parameter may be left out.
const LEFT_OUT_MARK: u8 = b'?';
/// The description that stands for every other one.
const GIVEN_MARK: u8 = b'x';
/// The words by which a description says that its parameter may be left out. A flag says it by "true to ...".
const LEFT_OUT_WORDS: &[&str] = &["optional", "default", "without it", "left out", "omitted", "true to", "pass true"];

/// The short forms of `params` texts, one after the other, in a buffer of `N` bytes. A buffer of no bytes only counts.
pub struct ParamsBytes<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> ParamsBytes<N> {
    /// A buffer that holds nothing.
    pub const EMPTY: Self = Self { bytes: [0; N], len: 0 };

    /// The short form of `doc`.
    pub const fn of(doc: &str) -> Self {
        let mut out = Self::EMPTY;
        out.push_doc(doc);
        out
    }

    /// Adds the short form of `doc` after what is held.
    pub const fn push_doc(&mut self, doc: &str) {
        if matches!(doc.as_bytes(), b"none") {
            self.push_all(b"none");
            return;
        }
        let mut rest = doc.as_bytes();
        loop {
            let (entry, after) = split_at_first(rest, b';');
            self.push_entry(entry);
            let Some(after) = after else { return };
            self.push(b';');
            rest = after;
        }
    }

    /// The text held; the empty text when it did not fit.
    pub const fn as_str(&self) -> &str {
        match self.bytes.split_at_checked(self.len) {
            Some((held, _)) => match core::str::from_utf8(held) {
                Ok(text) => text,
                Err(_) => "",
            },
            None => "",
        }
    }

    /// One entry as `name:mark`. An entry that no reader takes (no colon, or nothing described) stays one that no reader takes.
    const fn push_entry(&mut self, entry: &[u8]) {
        let (name, description) = split_at_first(entry, b':');
        self.push_all(name.trim_ascii());
        let Some(description) = description else { return };
        self.push(b':');
        if !description.trim_ascii().is_empty() {
            self.push(if says_left_out(description) { LEFT_OUT_MARK } else { GIVEN_MARK });
        }
    }

    const fn push_all(&mut self, mut bytes: &[u8]) {
        while let [first, rest @ ..] = bytes {
            self.push(*first);
            bytes = rest;
        }
    }

    const fn push(&mut self, byte: u8) {
        if self.len < N {
            self.bytes[self.len] = byte;
        }
        self.len = self.len.saturating_add(1);
    }
}

/// How long the short form of `doc` is, in bytes.
pub const fn short_len(doc: &str) -> usize {
    ParamsBytes::<0>::of(doc).len
}

/// Whether the description of a parameter says that the parameter may be left out: by its words, or by the mark that the short form keeps for them.
pub const fn may_be_left_out(description: &str) -> bool {
    says_left_out(description.as_bytes())
}

const fn says_left_out(description: &[u8]) -> bool {
    if matches!(description.trim_ascii(), [LEFT_OUT_MARK]) {
        return true;
    }
    let mut words = LEFT_OUT_WORDS;
    while let [word, rest @ ..] = words {
        if holds_word(description, word.as_bytes()) {
            return true;
        }
        words = rest;
    }
    false
}

/// Whether `text` holds `word`, whatever the case of its ASCII letters.
const fn holds_word(mut text: &[u8], word: &[u8]) -> bool {
    loop {
        if starts_with_word(text, word) {
            return true;
        }
        let [_, rest @ ..] = text else { return false };
        text = rest;
    }
}

const fn starts_with_word(mut text: &[u8], mut word: &[u8]) -> bool {
    while let [wanted, more @ ..] = word {
        let [found, rest @ ..] = text else { return false };
        if !found.eq_ignore_ascii_case(wanted) {
            return false;
        }
        text = rest;
        word = more;
    }
    true
}

/// `bytes` before the first `at`, and what follows it; `None` when there is no `at`.
const fn split_at_first(bytes: &[u8], at: u8) -> (&[u8], Option<&[u8]>) {
    let mut rest = bytes;
    while let [first, tail @ ..] = rest {
        if *first == at {
            let (before, _) = bytes.split_at(bytes.len() - rest.len());
            return (before, Some(tail));
        }
        rest = tail;
    }
    (bytes, None)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/params/params_bytes/tests.rs"]
mod tests;
