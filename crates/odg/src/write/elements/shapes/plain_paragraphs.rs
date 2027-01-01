//! The paragraphs of a new shape whose text is characters alone, as markup (`odg-text.md` R24).

use super::{Paragraphs, plain_words};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::paragraphs::text::encode_within;

impl Editor<'_, '_> {
    /// The paragraphs of `text` as R24 writes those of characters alone in a save into a file, or one empty paragraph: plain characters only (no run, no row but what a kept empty one says). As [`Self::paragraphs_text`] gives them.
    pub(super) fn plain_paragraphs(&mut self, text: Option<&diacraft_doc::Text>, pfx: &Pfx) -> Result<Paragraphs, WriteError> {
        let whole = text.map(|text| plain_words::plain_words(text, &mut *self.work)).transpose()?;
        let Some(whole) = whole.filter(|whole| !whole.is_empty()) else {
            let empty = format!("<{}:p/>", pfx.text);
            self.count_markup(empty.len())?;
            return Ok((empty, false, vec![(0, String::new())], String::new(), self.kept.beside.says_the_rows));
        };
        let mut out = String::new();
        let mut read: Vec<(usize, String)> = Vec::new();
        for (index, para) in whole.split('\n').enumerate() {
            let body = encode_within(para, &pfx.text, "", self.markup_left());
            let paragraph = if body.is_empty() { format!("<{}:p/>", pfx.text) } else { format!("<{0}:p>{body}</{0}:p>", pfx.text) };
            self.push_markup(&mut out, &paragraph)?;
            read.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a new shape", max: index as u64 })?;
            read.push((index, para.to_owned()));
        }
        Ok((out, true, read, whole, false))
    }
}
