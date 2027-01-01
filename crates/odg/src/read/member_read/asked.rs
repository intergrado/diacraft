//! What a writer asks of each shape of a file it made, taken as the read lets go of the shape.

use diacraft_doc::Shape;

use super::WordsOutput;
use crate::error::OdgError;
use crate::index::PageShapes;
use crate::read::{MemberSelection, Reader, cost};

/// What a writer asks of each shape as the read lets go of it: that its sheet is within the caps of the model, and the formatting of its words where the shape is among those named.
pub(in crate::read) struct Asked<'w> {
    worded: &'w MemberSelection,
    words: Vec<WordsOutput>,
}

impl<'w> Asked<'w> {
    /// The formatting of the words is asked for of the shapes `worded`.
    pub(super) fn of(worded: &'w MemberSelection) -> Asked<'w> {
        Asked { worded, words: Vec::new() }
    }

    /// Takes what is asked of `shape` and of all that is in it, on the page of `index`. A shape that names no style, or whose data the read asked nothing of the words of, has no formatting.
    pub(in crate::read) fn take(&mut self, r: &mut Reader<'_>, shape: &Shape, index: &PageShapes) -> Result<(), OdgError> {
        // The shapes still to visit, the next one last.
        let mut stack = vec![shape];
        while let Some(shape) = stack.pop() {
            stack.extend(shape.children.iter().rev().map(|member| &**member));
            shape.sheet.check_limits().map_err(OdgError::Model)?;
            let wanted = index.ordinal(shape.id).filter(|ordinal| self.worded.contains(&(index.source, *ordinal)));
            if let Some(ordinal) = wanted
                && let Some(format) = index.format(shape.id)
                && let Some(style) = shape.ext.get().and_then(|ext| ext.odf.style_name.clone())
            {
                r.take_model_bytes(cost::slot(size_of::<WordsOutput>()))?;
                self.words.push(WordsOutput { source: index.source, ordinal, style, format });
            }
        }
        Ok(())
    }

    /// The formatting taken, in the order the shapes were read in.
    pub(in crate::read) fn into_words(self) -> Vec<WordsOutput> {
        self.words
    }
}
