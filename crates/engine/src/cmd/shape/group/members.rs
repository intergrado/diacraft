//! `shape.members`: the shapes directly inside a group, which no other query lists (`select.by_type` lists a page's top-level shapes only). The reading is in `draw/group/members/list.rs`, the rule in `docs/commands/shapes.md`.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, page_for};
use crate::cmd::{CommandSpec, has_document, required_u32};
use crate::draw;
use crate::error::Result;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "shape.members",
        "List Group Members",
        [],
        None,
        "id: whole number, the group shape; page: whole number, optional, the id of the page (default: the first page with \
         the shape). The answer is {page, id, members, count, unread?}: members is the shapes directly inside the group in \
         its order (back to front), each {id, group}. In each, group says the member is itself a group, whose members \
         another call with its id lists. A cell of a table is {id, group, row, column, rows_spanned, columns_spanned}, its row and column counted from 1. \
         The other members of a table draw its lines and have no words. At most 50,000 members are read, \
         and unread says how many were left. A shape that is not a group is refused in words, and nothing is changed",
        has_document,
        list_members
    )]
}

/// One member as the answer lists it, with its place when it is a cell of a table.
fn listed_member(id: u32, group: bool, cell: Option<&draw::TableCell>) -> Value {
    let mut entry = json!({ "id": id, "group": group });
    if let Some(cell) = cell
        && let Some(map) = entry.as_object_mut()
    {
        for (name, value) in
            [("row", cell.row), ("column", cell.column), ("rows_spanned", cell.rows_spanned), ("columns_spanned", cell.columns_spanned)]
        {
            map.insert(name.to_owned(), json!(value));
        }
    }
    entry
}

/// The members of a group → `{page, id, members, count, unread?}`.
fn list_members(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.members";
    let id = required_u32(p, "id", ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = page_for(doc, named, &[id], ID)?;
    let (members, unread) = draw::direct_members(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let count = members.len();
    // Read once for the group: a lookup for each member takes minutes on a group of many.
    let cells = draw::tables::table_places(doc, page, id);
    let listed: Vec<Value> = members.iter().map(|member| listed_member(member.id, member.group, cells.get(&member.id))).collect();
    let mut out = json!({ "page": page, "id": id, "members": listed, "count": count });
    if unread > 0
        && let Some(map) = out.as_object_mut()
    {
        map.insert("unread".to_owned(), json!(unread));
    }
    Ok(out)
}
