//! The values of the app's preference store that a run keeps, and puts back when it ends.

use std::collections::BTreeMap;

/// The preference store of one app, as a run reads and writes it.
pub trait Store {
    /// Every key the store holds, with its value.
    fn values(&self) -> Result<Values, String>;
    /// Writes one key.
    fn write(&self, key: &str, value: &str) -> Result<(), String>;
    /// Removes one key.
    fn remove(&self, key: &str) -> Result<(), String>;
}

/// The store as it was when the run started. Dropped at the end of the run, when a panic unwinds it too, it puts back the keys that differ and writes no other.
pub struct Kept<S: Store> {
    store: S,
    before: Values,
}

/// The values of one store, each key with its value as the system writes it.
pub type Values = BTreeMap<String, String>;

impl<S: Store> Kept<S> {
    /// Reads `store`. An error: nothing is known to put back, and the run goes on without.
    pub fn of(store: S) -> Result<Self, String> {
        let before = store.values()?;
        Ok(Self { store, before })
    }

    /// Removes the keys the run added and writes back those it changed or removed. One that fails does not stop the others.
    fn put_back(&self) -> Result<(), String> {
        let now = self.store.values()?;
        let mut done = Ok(());
        for key in now.keys().filter(|key| !self.before.contains_key(*key)) {
            done = done.and(self.store.remove(key));
        }
        for (key, value) in self.before.iter().filter(|(key, value)| now.get(*key) != Some(*value)) {
            done = done.and(self.store.write(key, value));
        }
        done
    }
}

impl<S: Store> Drop for Kept<S> {
    fn drop(&mut self) {
        if let Err(why) = self.put_back() {
            log::warn!("the app's preference store was not all put back: {why}");
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/mac_defaults/kept/tests.rs"]
mod tests;
