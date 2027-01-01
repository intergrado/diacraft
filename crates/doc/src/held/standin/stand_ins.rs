//! The stand-ins of a document, by the picture each stands for.

use super::Original;
use crate::parts::shape::{Media, ShapeList};
use std::collections::HashMap;
use std::sync::Arc;

/// The most stand-ins one document keeps, and the most bytes their PNGs have between them.
const MAX_STAND_INS: usize = 65_536;

const MAX_STAND_IN_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Clone, Debug)]
struct Entry {
    /// Held so that its address is no other picture's while the entry exists.
    original: Arc<Media>,
    png: Arc<Media>,
    from_file: bool,
}

/// The stand-ins of a document, by the picture each stands for.
#[derive(Clone, Debug, Default)]
pub struct StandIns(Option<Arc<Held>>);

#[derive(Clone, Debug, Default)]
struct Held {
    entries: HashMap<usize, Entry>,
    /// The bytes of the PNGs.
    bytes: u64,
}

impl StandIns {
    fn entry(&self, original: &Arc<Media>) -> Option<&Entry> {
        self.0.as_ref()?.entries.get(&Arc::as_ptr(original).addr()).filter(|e| Arc::ptr_eq(&e.original, original))
    }

    /// The PNG that stands for `original`.
    pub fn png(&self, original: &Arc<Media>) -> Option<&Arc<Media>> {
        self.entry(original).map(|e| &e.png)
    }

    /// The PNG that a VSDX file shows in place of `original`: none for a picture that such a file holds as it is
    /// ([`Original::drawn_from_its_bytes`]).
    pub fn png_for_vsdx(&self, original: &Arc<Media>) -> Option<&Arc<Media>> {
        self.png(original).filter(|_| !Original::of_bytes(&original.bytes).is_some_and(Original::drawn_from_its_bytes))
    }

    /// Whether the PNG of `original` is the one a file held, which a save writes again as it is.
    pub fn from_file(&self, original: &Arc<Media>) -> bool {
        self.entry(original).is_some_and(|e| e.from_file)
    }

    /// Keeps `png` as the stand-in of `original`: `from_file` when a file held it. Past 65,536 pictures or 512 MiB of PNGs nothing more is kept.
    pub fn insert(&mut self, original: Arc<Media>, png: Arc<Media>, from_file: bool) {
        self.insert_within(original, png, from_file, (MAX_STAND_INS, MAX_STAND_IN_BYTES));
    }

    /// Keeps the stand-in that `from` has for `other` as the one of `own`, a picture that shows what `other` shows, where `own` has none.
    pub fn take_from(&mut self, own: &Arc<Media>, from: &StandIns, other: &Arc<Media>) {
        if self.png(own).is_none()
            && let Some(png) = from.png(other)
        {
            self.insert(Arc::clone(own), Arc::clone(png), from.from_file(other));
        }
    }

    /// [`StandIns::take_from`] for each picture that `shapes` and their members show, where the shapes keep the pictures of where `from` came from.
    pub fn take_for(&mut self, from: &StandIns, shapes: &ShapeList) {
        if from.is_empty() {
            return;
        }
        for picture in shapes.walk().filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref()) {
            self.take_from(picture, from, picture);
        }
    }

    fn insert_within(&mut self, original: Arc<Media>, png: Arc<Media>, from_file: bool, (most, most_bytes): (usize, u64)) {
        let held = Arc::make_mut(self.0.get_or_insert_with(Arc::default));
        let key = Arc::as_ptr(&original).addr();
        let replaced = held.entries.get(&key).map_or(0, |e| e.png.bytes.len() as u64);
        let bytes = held.bytes.saturating_sub(replaced).saturating_add(png.bytes.len() as u64);
        if (held.entries.len() < most || held.entries.contains_key(&key)) && bytes <= most_bytes {
            held.entries.insert(key, Entry { original, png, from_file });
            held.bytes = bytes;
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.as_ref().is_none_or(|h| h.entries.is_empty())
    }

    /// The bytes of the PNGs held.
    pub fn bytes(&self) -> u64 {
        self.0.as_ref().map_or(0, |h| h.bytes)
    }

    /// An address that two clones of one cache share, for a count that takes each once.
    pub fn address(&self) -> Option<usize> {
        self.0.as_ref().map(|h| Arc::as_ptr(h).addr())
    }
}

/// A cache is not content: every two are equal.
impl PartialEq for StandIns {
    fn eq(&self, _: &StandIns) -> bool {
        true
    }
}

impl Eq for StandIns {}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/held/standin/stand_ins/tests.rs"]
mod tests;
