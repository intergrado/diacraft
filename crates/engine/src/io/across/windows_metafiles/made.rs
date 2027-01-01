//! The metafiles that a save made in their other form.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Media;

use crate::draw::pictures::placeable::Extents;

/// The metafiles in their other form, each made once from one allocation however many shapes show it: a file that names one picture ten thousand times gets one copy of it.
#[derive(Default)]
pub(super) struct Made {
    /// By the allocation of the bytes.
    forms: HashMap<usize, Option<Form>>,
    /// By the allocation of the picture.
    pictures: HashMap<usize, Arc<Media>>,
}

/// A metafile in its other form, with the size that it was made with or that it said.
pub(super) type Form = (Arc<[u8]>, Extents);

impl Made {
    /// `media` in the form that `form` gives its bytes, which is asked for the first shape alone.
    pub(super) fn of(&mut self, media: &Arc<Media>, form: impl FnOnce(&[u8]) -> Option<Form>) -> Option<(Arc<Media>, Extents)> {
        let (bytes, extents) = self.forms.entry(Arc::as_ptr(&media.bytes).addr()).or_insert_with(|| form(&media.bytes)).as_ref()?;
        let made = || Arc::new(Media { bytes: Arc::clone(bytes), ..Media::clone(media) });
        Some((Arc::clone(self.pictures.entry(Arc::as_ptr(media).addr()).or_insert_with(made)), *extents))
    }
}
