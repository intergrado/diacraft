//! A sentence of a note apart: what a catalog translates, and the names it is about, which stay as they are.

/// A sentence of a note apart. [`SentenceParts::whole`] is the sentence as a program is given it; a window translates [`SentenceParts::sentence`] and puts the rest after it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SentenceParts {
    /// The sentence, which a catalog translates. It has no full stop when names may follow it.
    pub sentence: String,
    /// The names the sentence is about, with the mark before them (` (a, b)`, `: a, b`).
    pub names: String,
    /// The end of a list of names too long to name in full: the mark before it, and how many more there are.
    pub more: Option<(&'static str, u64)>,
}

impl SentenceParts {
    /// A sentence that no names follow.
    pub(crate) fn whole_of(sentence: String) -> SentenceParts {
        SentenceParts { sentence, names: String::new(), more: None }
    }

    /// The sentence with its names and its full stop.
    pub fn whole(&self) -> String {
        let mut out = format!("{}{}", self.sentence, self.names);
        if let Some((join, others)) = self.more {
            out.push_str(join);
            out.push_str(&format!("{others} more"));
        }
        let is_ended = self.names.is_empty() && self.more.is_none() && out.ends_with('.');
        if !is_ended {
            out.push('.');
        }
        out
    }
}

/// The sentence of `(one, other)` for a count of `n`: the first for 1 and the second for any other number, with `n` where `{n}` stands.
pub(crate) fn of_count((one, other): (&str, &str), n: u64) -> String {
    let said = if n == 1 { one } else { other };
    said.replace("{n}", &n.to_string())
}
