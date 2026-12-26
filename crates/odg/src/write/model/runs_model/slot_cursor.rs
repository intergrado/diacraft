//! The script type of the letters of the stretches of one paragraph, asked **in order**: one walk of the paragraph's characters serves all of them (a stretch starts where the one before it ended or later), so that the cost of the whole is the paragraph's length and not its length for each stretch.

use diacraft_fonts::script::FontSlot;

/// The script type of the letters of the stretches of one paragraph, asked **in order**: one walk of the paragraph's characters serves all of them (a stretch starts where the one before it
/// ended or later), so that the cost of the whole is the paragraph's length and not its length for each stretch. `start` and `end` are places in characters. A stretch asked for out of order
/// walks again from the start of the paragraph, and the caller counts what the cursor walked ([`SlotCursor::walked`]).
///
/// The letters of the fields ([`SlotCursor::leaving_out`]) are not counted: a reader takes a run's language from the letters its element holds itself, and a field's are in its own.
pub(crate) struct SlotCursor<'a> {
    chars: &'a str,
    /// The bytes of the fields, in order, each a start and an end.
    fields: &'a [(usize, usize)],
    /// The first field that does not end at or before the place the cursor stays at.
    field: usize,
    at_char: usize,
    at_byte: usize,
    walked: usize,
}

impl<'a> SlotCursor<'a> {
    pub(crate) fn new(chars: &'a str) -> SlotCursor<'a> {
        SlotCursor { chars, fields: &[], field: 0, at_char: 0, at_byte: 0, walked: 0 }
    }

    /// The cursor with the characters in the bytes `fields` left out of the letters. The places are in order; one that is not in the text, or out of order, leaves nothing out.
    pub(crate) fn leaving_out(mut self, fields: &'a [(usize, usize)]) -> SlotCursor<'a> {
        self.fields = fields;
        self
    }

    /// How many characters the cursor has walked so far.
    pub(crate) fn walked(&self) -> usize {
        self.walked
    }

    /// The script type most of the letters of the characters `start..end` belong to (a tie goes to the Latin type, then the Asian one).
    pub(crate) fn slot(&mut self, start: usize, end: usize) -> FontSlot {
        if start < self.at_char {
            self.at_char = 0;
            self.at_byte = 0;
            self.field = 0;
        }
        // On to the start of the stretch: the cursor stays there.
        while self.at_char < start {
            let Some(c) = self.chars.get(self.at_byte..).and_then(|rest| rest.chars().next()) else { break };
            self.at_char = self.at_char.saturating_add(1);
            self.at_byte = self.at_byte.saturating_add(c.len_utf8());
            self.walked = self.walked.saturating_add(1);
        }
        self.field = passed(self.fields, self.field, self.at_byte);
        let mut next = self.field;
        let mut letters = crate::lang::Letters::default();
        for (at, c) in self.chars.get(self.at_byte..).unwrap_or_default().char_indices().take(end.saturating_sub(start)) {
            let byte = self.at_byte.saturating_add(at);
            next = passed(self.fields, next, byte);
            if !self.fields.get(next).is_some_and(|&(from, _)| from <= byte) {
                letters.add_char(c);
            }
            self.walked = self.walked.saturating_add(1);
        }
        letters.slot()
    }
}

/// The first of the fields from `next` on that does not end at or before `byte`.
fn passed(fields: &[(usize, usize)], mut next: usize, byte: usize) -> usize {
    while fields.get(next).is_some_and(|&(_, to)| to <= byte) {
        next = next.saturating_add(1);
    }
    next
}
