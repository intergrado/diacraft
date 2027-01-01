//! What a line of a test is glued to: a shape as a whole, or a point of its edge where it takes glue at its connection points only.

use diacraft_engine::Session;
use diacraft_engine::draw::takes_points_only;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::doc;

/// The `target` of `connector.reconnect` that glues an end to shape `id` of page `page`. A container, as a pool and an expanded sub-process are, takes glue at a point of its edge only,
/// so its first point is named, as a person picks one.
pub(crate) fn on_shape(s: &Session, page: u32, id: u32) -> Json {
    if takes_points_only(doc(s), page, id) { json!({"id": id, "point": 0}) } else { json!({"id": id}) }
}
