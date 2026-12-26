//! One correction of a text.

/// One correction: the characters `from..to` of [`super::Typed::before`], counted from its start, become `text`.
///
/// The character just typed stays as it is, but for three: a straight quotation mark that becomes a curly one, and the last character of a face and of an arrow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fix {
    pub from: usize,
    pub to: usize,
    pub text: String,
    /// The two letters of an ordinal to raise (`st` of `1st`), from the first to past the last, counted in `before` **with the correction in it**. They may stand outside
    /// what `text` replaced. A correction that only raises them has them for its `text`.
    pub superscript: Option<(usize, usize)>,
}

impl Fix {
    /// `before` with the correction in it.
    pub fn applied_to(&self, before: &str) -> String {
        let tail = before.chars().skip(self.to.max(self.from));
        before.chars().take(self.from).chain(self.text.chars()).chain(tail).collect()
    }
}
