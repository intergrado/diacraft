//! `data.rows`: the rows of a data set with the shapes linked to each, a run of them from a place in the set or the ones named by their ids.

use std::collections::HashSet;

use diacraft_doc::data_sets::{Column, MAX_DATA_ROWS};
use serde_json::{Value, json};

use super::{ROWS_ANSWER_BYTES, data_set};
use crate::Session;
use crate::cmd::params::{optional_count, optional_whole};
use crate::cmd::required_u32;
use crate::error::{Result, bad};

/// The rows `data.rows` answers when `count` is not given.
const ROWS_ANSWERED: usize = 1_000;

/// The most rows `ids` names.
const MOST_IDS: usize = 256;

pub(super) fn rows(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.rows";
    let id = required_u32(p, "set", ID)?;
    let named = ids_asked(p, ID)?;
    let from = optional_whole(p, "from", ID)?.map_or(0, |n| usize::try_from(n).unwrap_or(usize::MAX));
    let count = optional_count(p, "count", MAX_DATA_ROWS, ID)?.unwrap_or(ROWS_ANSWERED);
    let doc = s.document_or(ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    // The values of each row in the order the window shows the columns.
    let mut places: Vec<(u32, usize, &Column)> = set.columns().iter().enumerate().map(|(i, c)| (c.order, i, c)).collect();
    places.sort_by_key(|&(order, i, _)| (order, i));
    let linked = set.shapes_by_row();
    // With `ids` there is no `from` and no `count`, and no more ids than the rows a call answers by default.
    let picked = set.rows().iter().filter(|row| named.as_ref().is_none_or(|ids| ids.contains(&row.id))).skip(from).take(count);
    let mut answered = Vec::new();
    let (mut spent, mut cut) = (0_usize, false);
    for row in picked {
        let values: Vec<Option<&str>> = places.iter().map(|&(_, i, _)| row.values.get(i).and_then(|v| v.as_deref())).collect();
        spent = spent.saturating_add(values.iter().map(|v| v.map_or(4, str::len)).sum());
        if spent > ROWS_ANSWER_BYTES && !answered.is_empty() {
            cut = true;
            break;
        }
        let shapes: Vec<Value> = linked.get(&row.id).into_iter().flatten().map(|&(page, shape)| json!({"page": page, "shape": shape})).collect();
        answered.push(json!({"id": row.id, "values": values, "shapes": shapes}));
    }
    // More rows: after the ones answered, or, of the ones named, any that was too long for this answer.
    let more = if named.is_some() { cut } else { from.saturating_add(answered.len()) < set.rows().len() };
    let names: Vec<&str> = places.iter().map(|&(_, _, c)| &*c.identity).collect();
    Ok(json!({"set": id, "from": from, "total": set.rows().len(), "columns": names, "rows": answered, "more": more}))
}

/// The rows `ids` names, or `None` when it is not given: 1 to [`MOST_IDS`] whole numbers, with no `from` or `count` beside them.
fn ids_asked(p: &Value, cmd: &str) -> Result<Option<HashSet<u32>>> {
    let Some(given) = p.get("ids").filter(|v| !v.is_null()) else { return Ok(None) };
    let wrong = || bad(cmd, format!("`ids` must be an array of 1 to {MOST_IDS} whole numbers"));
    let items = given.as_array().filter(|items| !items.is_empty() && items.len() <= MOST_IDS).ok_or_else(wrong)?;
    if let Some(other) = ["from", "count"].into_iter().find(|key| p.get(*key).is_some_and(|v| !v.is_null())) {
        return Err(bad(cmd, format!("`ids` names the rows to answer: leave `{other}` out")));
    }
    items.iter().map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)).collect::<Result<_>>().map(Some)
}
