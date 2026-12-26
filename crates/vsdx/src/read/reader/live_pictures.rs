//! The pictures of a file that something still holds, for the reads of its parts one at a time.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use diacraft_doc::Media;

/// The fewest entries the table has before it is swept of the pictures nobody holds.
const FIRST_SWEEP: usize = 64;

/// The table behind [`LivePictures`].
#[derive(Default)]
struct Table {
    of: HashMap<String, Weak<Media>>,
    /// How many entries the last sweep left.
    left: usize,
}

/// The pictures of a file that something still holds, by a key that names the part. **A picture that a master read earlier shows, and somebody still has, is given again**: it is not inflated a
/// second time, and there is one of it however many masters show it. The table itself holds none.
#[derive(Clone, Default)]
pub(crate) struct LivePictures(Arc<Mutex<Table>>);

impl LivePictures {
    /// The picture of `key`, if somebody holds it.
    pub(crate) fn get(&self, key: &str) -> Option<Arc<Media>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).of.get(key).and_then(Weak::upgrade)
    }

    /// Notes that `media` is the picture of `key`. → the one to show: `media`, or an equal one that somebody holds already.
    pub(crate) fn put(&self, key: String, media: Arc<Media>) -> Arc<Media> {
        let mut table = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(held) = table.of.get(&key).and_then(Weak::upgrade).filter(|held| *held == media) {
            return held;
        }
        // Swept when it has doubled, so that a sweep costs each entry put in a step or two.
        if table.of.len() >= table.left.saturating_mul(2).max(FIRST_SWEEP) {
            table.of.retain(|_, held| held.strong_count() > 0);
            table.left = table.of.len();
        }
        table.of.insert(key, Arc::downgrade(&media));
        media
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/read/reader/live_pictures/tests.rs"]
mod tests;
