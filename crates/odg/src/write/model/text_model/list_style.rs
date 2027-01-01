//! The phases of making the automatic list style a bullet row asks for.

use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::ListSpec;

impl Editor<'_, '_> {
    /// The face of a bullet row's list style, and the prefixes of the part it is written in.
    pub(super) fn list_font(&mut self, spec: &ListSpec) -> Result<(Option<String>, Pfx), WriteError> {
        let font = match &spec.font {
            Some(family) => Some(self.face_name(family.trim().trim_matches(|c| c == '\'' || c == '"').trim())?),
            None => None,
        };
        let scope = self
            .book
            .as_ref()
            .and_then(|b| b.auto.as_ref())
            .map(|a| a.scope)
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        Ok((font, pfx))
    }

    /// The signature of a list style's content and its place in the part's index of list styles.
    pub(super) fn list_signature(&mut self, element_x: &str, key: &str) -> Result<(Option<String>, Option<String>), WriteError> {
        let signature = super::list_signature(element_x);
        let mut found_here = None;
        if let Some(signature) = &signature {
            self.index_list_styles()?;
            if let Some(found) = self.texts.list_index.as_ref().and_then(|m| m.get(signature)).cloned() {
                if let Some(book) = self.book.as_mut()
                    && let Some(i) = book.find_def(&found, Fam::List)
                {
                    book.add_reference(i);
                }
                self.texts.lists.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
                self.texts.lists.insert(key.to_owned(), found.clone());
                found_here = Some(found);
            }
        }
        Ok((signature, found_here))
    }
}
