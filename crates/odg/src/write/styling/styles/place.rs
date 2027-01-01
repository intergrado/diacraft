//! Where the text of a new automatic style goes: into the `office:automatic-styles` of the part, which is made for a part that has none and opened for one that writes it empty.

use crate::write::WriteError;
use crate::write::elements::frame::Editor;

impl Editor<'_, '_> {
    /// Counts the text of a new style and puts it at the end of `office:automatic-styles`.
    pub(crate) fn put_style(&mut self, text: String) -> Result<(), WriteError> {
        self.count_style(text.len())?;
        self.place_style(text)
    }

    /// Puts `text`, the styles that the caller has counted, at the end of `office:automatic-styles`.
    pub(crate) fn place_style(&mut self, text: String) -> Result<(), WriteError> {
        let auto = self
            .book
            .as_ref()
            .and_then(|b| b.auto.clone())
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        if auto.made {
            // The part has no `office:automatic-styles`: the element is made before `office:body` with the styles put in it in the order they are made
            // (edits at one place keep the order they were made in), and closed by `finish_styles` after the last.
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new style without the styles of the part"))?;
            if !std::mem::replace(&mut book.opened, true) {
                self.splicer.insert(auto.close_start, format!("<{}>", auto.qname));
            }
            self.splicer.insert(auto.close_start, text);
        } else if auto.empty {
            // The element is written empty (`<office:automatic-styles/>`): its `/>` becomes `>` once, however many styles are put in, and they follow it, at the end
            // of the tag, in the order they were made. `finish_styles` closes it after the last.
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new style without the styles of the part"))?;
            let end = auto.open.1;
            if !std::mem::replace(&mut book.opened, true) {
                // (The `/` and what stands between it and the `>`: `<q />` and `<q  />` are the same element, and the replaced bytes are those of the tag's last
                // slash alone, from the character before the `>`.)
                self.splicer.replace(end.saturating_sub(2), end, ">".to_owned());
            }
            self.splicer.insert(end, text);
        } else {
            self.splicer.insert(auto.close_start, text);
        }
        Ok(())
    }

    /// Closes the `office:automatic-styles` element a save made for a part that had none (or opened from an empty one), after the last style put in it.
    pub(crate) fn finish_styles(&mut self) {
        let Some(auto) = self.book.as_ref().filter(|b| b.opened).and_then(|b| b.auto.clone()) else { return };
        // (An element written empty has no closing tag to stand before: its `close_start` is the end of its opening tag, where the styles end: `scan.rs`.)
        self.splicer.insert(auto.close_start, format!("</{}>", auto.qname));
    }
}
