//! What a stretch of characters between two marks is made of, as far as its being taken for the indentation of a file goes: a program may draw nothing for a stretch of blanks and line ends, so
//! that two marks are kept apart where they would be alone in one.

/// What characters that are drawn as one are, put together one part at a time.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Blanks {
    /// It has a character that is no blank and no line end.
    word: bool,
    line_feed: bool,
    space: bool,
    /// It has a tab or a carriage return.
    other_blank: bool,
}

impl Blanks {
    /// Adds `chars` to the end of the stretch.
    pub(super) fn add(&mut self, chars: &str) {
        for byte in chars.bytes() {
            match byte {
                b'\n' => self.line_feed = true,
                b' ' => self.space = true,
                b'\t' | b'\r' => self.other_blank = true,
                _ => {
                    // Nothing after a word changes what the stretch is read as.
                    self.word = true;
                    return;
                }
            }
        }
    }

    /// Whether the stretch and `next` say other characters to such a program when no mark stands between them: one of them could be taken for indentation, or both together would be. Never where one of them
    /// has no character.
    pub(super) fn need_a_mark_before(self, next: Blanks) -> bool {
        let both = Blanks {
            word: self.word || next.word,
            line_feed: self.line_feed || next.line_feed,
            space: self.space || next.space,
            other_blank: self.other_blank || next.other_blank,
        };
        self.has_characters() && next.has_characters() && (self.is_indentation() || next.is_indentation() || both.is_indentation())
    }

    fn has_characters(self) -> bool {
        self.word || self.line_feed || self.space || self.other_blank
    }

    fn is_indentation(self) -> bool {
        !self.word && self.line_feed && self.space
    }
}
