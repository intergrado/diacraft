//! What a read has learned of the sizes of its pictures: a picture part's header is read once, however many frames name it.

use crate::package::picturetype::INLINE_PART;
use crate::package::picturetype::own_size::own_size;
use crate::read::{ITEM_BYTES, Reader, cost};

use super::PLACE;

use diacraft_doc::Media;

use std::cell::RefCell;
use std::collections::HashMap;

/// The own sizes of the pictures a read has met, by the name of each part.
#[derive(Default)]
pub(in crate::read) struct OwnSizes {
    parts: RefCell<HashMap<String, Option<[u32; 2]>>>,
}

impl OwnSizes {
    /// The width and height of the picture `media` holds, in micrometres, as its header states them; inline data is its frame's own, and is read where it stands.
    pub(in crate::read::elements::shapes) fn of_media(&self, r: &mut Reader, media: &Media) -> Option<[u32; 2]> {
        let inline = &*media.part == INLINE_PART;
        if !inline && let Some(&size) = self.parts.borrow().get(&*media.part) {
            return size;
        }
        r.report.work.scanned_bytes = r.report.work.scanned_bytes.saturating_add(media.bytes.len() as u64);
        let size = own_size(&media.bytes);
        if !inline {
            r.holds_for_later(PLACE.saturating_add(cost::text(media.part.len()).div_ceil(ITEM_BYTES)));
            self.parts.borrow_mut().insert(media.part.to_string(), size);
        }
        size
    }
}
