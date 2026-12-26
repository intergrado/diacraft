//! The copies that are not to be offered again, by id, in the page's `localStorage`.
//!
//! A write to `localStorage` has ended when the call returns, and one to the database has not: a page that ends right after Don't Save has the id here, and the next visit leaves the copy out and takes
//! it away.

use std::sync::Arc;

use super::ids::is_id;
use crate::prefs::Storage;

/// The key of the ids, with a space between two.
pub const GONE_KEY: &str = "diacraft.recovery.gone";

/// The most ids that are kept: past them the oldest goes.
pub const MOST_GONE: usize = 64;

/// The ids of the copies that are not to be offered again. The key is there only while there are some.
pub struct Gone {
    storage: Arc<dyn Storage>,
}

impl Gone {
    pub fn new(storage: Arc<dyn Storage>) -> Gone {
        Gone { storage }
    }

    /// The ids, in the order they came in. A storage that may not be read has none.
    pub fn ids(&self) -> Vec<String> {
        let text = self.storage.get(GONE_KEY).ok().flatten().unwrap_or_default();
        text.split(' ').filter(|id| is_id(id)).take(MOST_GONE).map(str::to_owned).collect()
    }

    /// Adds `id`, at once.
    pub fn add(&self, id: &str) {
        let mut ids = self.ids();
        if ids.iter().any(|there| there == id) {
            return;
        }
        ids.push(id.to_owned());
        let past = ids.len().saturating_sub(MOST_GONE);
        self.keep(ids.get(past..).unwrap_or_default());
    }

    /// Takes `gone` out: their copies are in the database no more.
    pub fn forget(&self, gone: &[String]) {
        let ids = self.ids();
        let left: Vec<String> = ids.iter().filter(|id| !gone.contains(id)).cloned().collect();
        if left.len() < ids.len() {
            self.keep(&left);
        }
    }

    fn keep(&self, ids: &[String]) {
        let kept = if ids.is_empty() { self.storage.remove(GONE_KEY) } else { self.storage.set(GONE_KEY, &ids.join(" ")) };
        if let Err(why) = kept {
            log::warn!("diacraft-web: the recovery copies that are offered no more could not be noted: {why}");
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-web/src/recovery_store/gone/tests.rs"]
mod tests;
