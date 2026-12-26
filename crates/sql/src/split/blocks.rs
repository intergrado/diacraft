//! The blocks of a routine that are open.

use crate::lex::{Kind, Token};
use crate::source::Source;

/// Counts the blocks of a routine that are open: `BEGIN` and `CASE` open one and `END` closes one, but not in `END IF` and the like.
#[derive(Debug, Default)]
pub(super) struct Blocks {
    open: usize,
    after: After,
}

/// What stood before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum After {
    #[default]
    Other,
    /// A period: the word after it is part of a name.
    Period,
    /// An `END` that closed a block, or one with none open.
    End { closed: bool },
}

impl Blocks {
    /// Whether none is open.
    pub(super) fn are_closed(&self) -> bool {
        self.open == 0
    }

    pub(super) fn next(&mut self, source: &Source<'_>, token: &Token) {
        let after = std::mem::replace(&mut self.after, if token.kind == Kind::Period { After::Period } else { After::Other });
        if token.kind != Kind::Word || after == After::Period {
            return;
        }
        let is = |word: &str| source.is(token, word);
        if is("END") {
            self.after = After::End { closed: self.open > 0 };
            self.open = self.open.saturating_sub(1);
            return;
        }
        let opens = is("BEGIN") || (is("CASE") && !matches!(after, After::End { .. }));
        // `END IF` ends something that is not counted, so the block that its `END` closed is open still.
        let ended_another = after == (After::End { closed: true }) && ["IF", "LOOP", "WHILE", "REPEAT", "FOR"].into_iter().any(is);
        if opens || ended_another {
            self.open = self.open.saturating_add(1);
        }
    }
}
