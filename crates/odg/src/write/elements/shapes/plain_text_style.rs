//! The paragraph style that a new shape names for its text (`draw:text-style-name`). What the paragraphs have of their own is said by the styles that they name themselves, so this one says the style
//! sheet of the text and nothing else, and **the new shapes of a part name one for each such sheet**: a page of 5,000 Tasks has one, and not 5,000 that say the same.

use super::Editor;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::markup;
use crate::write::markup::scan::Fam;
use crate::write::splice::escape_value;
use crate::write::styling::styles::Written;

impl Editor<'_, '_> {
    /// The name of the paragraph style for the text of a new shape whose text is on the common style `parent`: made for the first such shape of the part.
    pub(super) fn plain_text_style(&mut self, parent: Option<&str>) -> Result<String, WriteError> {
        const NO_BOOK: WriteError = WriteError::Mismatch("a new shape without the styles of the part");
        let key = parent.map(str::to_owned);
        let book = self.book.as_mut().ok_or(NO_BOOK)?;
        if let Some(name) = book.plain_text_styles.get(&key) {
            return Ok(name.clone());
        }
        let name = book.names.next(Fam::Paragraph);
        let scope = book.auto.as_ref().map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
        let pfx = markup::emit::Pfx::of(&mut self.scopes, scope, self.work);
        let of = parent.map_or_else(String::new, |parent| pfx.attr(Ns::Style, "parent-style-name", parent));
        let written = escape_value(&name, b'"');
        self.put_style(format!("<{0}:style {0}:name=\"{written}\" {0}:family=\"paragraph\"{of}{1}/>", pfx.style, pfx.declare))?;
        let book = self.book.as_mut().ok_or(NO_BOOK)?;
        book.written.push(Written { name: name.clone(), family: Fam::Paragraph, attrs: Vec::new(), prop: 0 });
        book.plain_text_styles.insert(key, name.clone());
        Ok(name)
    }
}
