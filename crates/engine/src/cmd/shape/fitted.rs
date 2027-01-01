//! What the answers of a drop, a move and a glued end say of the drain parts that joined others.

use serde_json::{Value, json};

use super::add_notes;
use crate::stencil::hooks::{Arrived, Fitted};

/// The join `fitted` as an answer holds it: the end of the part, the part it joined and that one's end, both counted from 0, the text of the size and whether the sides are swapped.
fn told(fitted: &Fitted) -> Value {
    json!({ "end": fitted.end, "to": fitted.to, "to_end": fitted.to_end, "size": fitted.size, "swapped": fitted.swapped })
}

/// Adds to the answer of a drop its `fitted`: the join of the shape dropped. A pipe that fell with each of its ends beside one is told by the first.
pub(super) fn note_dropped(out: &mut Value, fitted: &[Fitted]) {
    if let (Some(map), Some(first)) = (out.as_object_mut(), fitted.first()) {
        map.insert("fitted".to_owned(), told(first));
    }
}

/// Adds to the answer of a move its `fitted`, one for each end that joined another, with the `id` of its part, and the notes of the joins.
pub(super) fn note_moved(out: &mut Value, arrived: Arrived) {
    let Arrived { fitted, notes } = arrived;
    if let (Some(map), false) = (out.as_object_mut(), fitted.is_empty()) {
        let list = fitted.iter().map(|one| {
            let mut join = told(one);
            join["id"] = json!(one.id);
            join
        });
        map.insert("fitted".to_owned(), list.collect());
    }
    add_notes(out, notes);
}
