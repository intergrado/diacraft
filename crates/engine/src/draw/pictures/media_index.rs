//! The pictures a drawing holds and the room they take, looked up once: a command that puts many pictures on asks this index, and does not walk the drawing for each of them.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Media};

use super::{Info, MAX_DRAWING_MEDIA_BYTES, walk_pictures};
use crate::draw::Problem;

/// The pictures of a drawing, each once by its allocation, with how many shapes show it.
pub(crate) struct MediaIndex {
    /// In the order met, with the shapes that show it: 0 for one that the last shape lost.
    held: Vec<(Arc<Media>, usize)>,
    /// Where each picture of `held` is, by its allocation. `held` keeps the allocation, so no other picture is at its address.
    places: HashMap<usize, usize>,
    /// The bytes of the pictures that a shape shows.
    bytes: u64,
    /// The number of the next part name.
    next: usize,
    /// The most bytes the pictures may hold between them.
    most: u64,
}

impl MediaIndex {
    /// The index of no pictures, to hold at most `most` bytes.
    pub(crate) fn empty(most: u64) -> MediaIndex {
        MediaIndex { held: Vec::new(), places: HashMap::new(), bytes: 0, next: 1, most }
    }

    /// The pictures of the pages and masters of `doc`. Refused, in words, past [`MAX_WALK`](super::MAX_WALK) shapes.
    pub(crate) fn of(doc: &Document) -> Result<MediaIndex, Problem> {
        let mut index = MediaIndex::empty(MAX_DRAWING_MEDIA_BYTES);
        walk_pictures(doc, |media| index.show(media))?;
        Ok(index)
    }

    /// The media a picture of `bytes` (which `info` says what they are) is held as, and whether the drawing held the same bytes already. The same bytes are one picture.
    /// `replaced` is the picture that the shape which takes the new one shows now: its room is free again when no other shape shows it. A picture that
    /// would pass the most the pictures may hold is refused in words. Nothing is changed: [`MediaIndex::record`] does that once the picture is on the shape.
    pub(crate) fn media_for(&self, info: &Info, bytes: Arc<[u8]>, replaced: Option<&Arc<Media>>) -> Result<(Arc<Media>, bool), Problem> {
        if let Some((same, _)) = self.held.iter().find(|(media, shows)| *shows > 0 && media.bytes == bytes) {
            return Ok((Arc::clone(same), true));
        }
        let freed = replaced.filter(|old| self.shows(old) == 1).map_or(0, |old| old.bytes.len() as u64);
        let total = self.bytes.saturating_sub(freed).saturating_add(bytes.len() as u64);
        if total > self.most {
            return Err(Problem::failed(format!(
                "the pictures of a drawing hold at most {} MiB between them, and this one would make {} MiB: {} MiB are held now",
                self.most / (1024 * 1024),
                total.div_ceil(1024 * 1024),
                self.bytes.div_ceil(1024 * 1024)
            )));
        }
        let part = format!("media/image{}.{}", self.next, info.format.extension());
        Ok((Arc::new(Media { part: Arc::from(part), content_type: Arc::from(info.format.content_type()), bytes }), false))
    }

    /// Counts `media` as shown by one shape more, and `replaced`, the picture that shape showed before, by one less.
    pub(crate) fn record(&mut self, media: &Arc<Media>, replaced: Option<&Arc<Media>>) {
        self.show(media);
        if let Some(old) = replaced {
            self.release(old);
        }
    }

    fn shows(&self, media: &Arc<Media>) -> usize {
        self.places.get(&(Arc::as_ptr(media) as usize)).and_then(|&at| self.held.get(at)).map_or(0, |slot| slot.1)
    }

    fn show(&mut self, media: &Arc<Media>) {
        let size = media.bytes.len() as u64;
        let key = Arc::as_ptr(media) as usize;
        if let Some(slot) = self.places.get(&key).and_then(|&at| self.held.get_mut(at)) {
            if slot.1 == 0 {
                self.bytes = self.bytes.saturating_add(size);
            }
            slot.1 = slot.1.saturating_add(1);
        } else {
            self.places.insert(key, self.held.len());
            self.held.push((Arc::clone(media), 1));
            self.bytes = self.bytes.saturating_add(size);
            self.next = self.next.saturating_add(1);
        }
    }

    fn release(&mut self, media: &Arc<Media>) {
        let Some(&at) = self.places.get(&(Arc::as_ptr(media) as usize)) else { return };
        let Some(slot) = self.held.get_mut(at) else { return };
        if slot.1 == 1 {
            self.bytes = self.bytes.saturating_sub(media.bytes.len() as u64);
        }
        slot.1 = slot.1.saturating_sub(1);
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/pictures/media_index/tests.rs"]
mod tests;
