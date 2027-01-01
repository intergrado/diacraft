//! The masters of a stencil that a sheet shows, as the Shapes window lists them, and the ids nearest to one that is no stencil.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::distance;
use crate::draw::Problem;
use crate::error::shown;
use crate::stencil::{bundled_rows, stencils};

/// The most characters of an id that is measured against the ids.
const MAX_MEASURED: usize = 64;

/// A master to draw.
pub(super) struct Master {
    /// What a drop names it by.
    pub(super) key: String,
    pub(super) name: String,
}

/// The masters the Shapes window shows of the stencil `id`, in its order: a built-in stencil that is not open is opened, and a stencil opened from a
/// file is named by the id its open gave.
pub(super) fn of_stencil(session: &mut Session, id: &str) -> Result<Vec<Master>, Problem> {
    let entry = match listed(session, id)? {
        Some(entry) => entry,
        None => {
            session.execute("stencil.open", &json!({ "id": id })).map_err(|e| Problem::failed(e.to_string()))?;
            listed(session, id)?.ok_or_else(|| Problem::failed(format!("the stencil `{}` is not open", shown(id))))?
        }
    };
    let held = entry.get("masters").and_then(Value::as_array).map(Vec::as_slice).unwrap_or_default();
    let total = entry.get("masters_total").and_then(Value::as_u64).unwrap_or(0);
    if usize::try_from(total).unwrap_or(usize::MAX) > held.len() && held.len() >= super::MAX_MASTERS {
        return Err(Problem::failed(format!("the stencil has {total} shapes: a sheet takes at most {}", super::MAX_MASTERS)));
    }
    let shows = held.iter().filter(|master| master.get("hidden").and_then(Value::as_bool) != Some(true));
    let word = |master: &Value, key: &str| master.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    Ok(shows.map(|master| Master { key: word(master, "id"), name: word(master, "name") }).collect())
}

/// How many tiles a sheet of the stencil `id` has: the masters that [`of_stencil`] gives.
pub fn shapes_of(session: &mut Session, id: &str) -> Result<usize, Problem> {
    of_stencil(session, id).map(|masters| masters.len())
}

/// The entry of `id` in `stencil.list`'s open stencils.
fn listed(session: &mut Session, id: &str) -> Result<Option<Value>, Problem> {
    let listing = session.execute("stencil.list", &json!({})).map_err(|e| Problem::failed(e.to_string()))?;
    let open = listing.get("stencils").and_then(Value::as_array);
    Ok(open.and_then(|all| all.iter().find(|entry| entry.get("id").and_then(Value::as_str) == Some(id))).cloned())
}

/// The ids of the built-in stencils that are nearest to `word`, the nearest first: three at most.
pub fn nearest_ids(word: &str) -> Vec<&'static str> {
    let word: String = word.chars().take(MAX_MEASURED).collect();
    let mut measured: Vec<(usize, &'static str)> =
        stencils().iter().map(|s| s.id).chain(bundled_rows::rows().iter().map(|row| row.id)).map(|id| (distance(&word, id), id)).collect();
    measured.sort_unstable();
    measured.into_iter().take(3).map(|(_, id)| id).collect()
}
