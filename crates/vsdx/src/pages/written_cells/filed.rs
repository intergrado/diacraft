//! The search for what the file holds of an item of a list.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::SharedVec;

/// The list of the file beside the drawing's: an item is found at the place it has in the drawing's when the file has it there, else by its `ID` (an edit that moved an item, or took one out before
/// it, changed its place alone).
pub(super) struct Filed<'f, T> {
    list: Option<&'f SharedVec<Arc<T>>>,
    id: fn(&T) -> u32,
    /// The place of the first item of each `ID`: made when an item is first looked for that is not at its place.
    places: Option<HashMap<u32, usize>>,
}

impl<'f, T> Filed<'f, T> {
    /// The file's list, `None` when the file has none.
    pub(super) fn of(list: Option<&'f SharedVec<Arc<T>>>, id: fn(&T) -> u32) -> Filed<'f, T> {
        Filed { list, id, places: None }
    }

    /// The file's item of the `ID` `id`, which the drawing's list has at `at`.
    pub(super) fn find(&mut self, at: usize, id: u32) -> Option<&'f Arc<T>> {
        let (list, id_of) = (self.list?, self.id);
        if let Some(there) = list.get(at).filter(|there| id_of(there) == id) {
            return Some(there);
        }
        let places = self.places.get_or_insert_with(|| {
            let mut places = HashMap::new();
            for (at, item) in list.iter().enumerate() {
                places.entry(id_of(item)).or_insert(at);
            }
            places
        });
        list.get(*places.get(&id)?)
    }
}
