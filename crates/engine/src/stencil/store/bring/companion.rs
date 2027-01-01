//! A master that comes with the one asked for, because a formula names it by `USE()`, and the `brought_with` key of an answer that lists such masters.

use serde_json::{Value, json};

/// A master added to the drawing because a formula of the master asked for, or of one it names, calls it by `USE()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Companion {
    /// Its `ID` in the drawing.
    pub(crate) id: u32,
    pub(crate) name: String,
}

/// Adds `brought_with: [{id, name}]` to the answer `out`, where any master came with the one asked for.
pub(crate) fn add_brought_with(out: &mut Value, with: &[Companion]) {
    if let (false, Some(map)) = (with.is_empty(), out.as_object_mut()) {
        map.insert("brought_with".to_owned(), with.iter().map(|one| json!({ "id": one.id, "name": one.name })).collect());
    }
}
