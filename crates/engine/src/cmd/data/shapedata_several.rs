//! The `ids` form of the Shape Data commands: the fields of several shapes, and a value given to all of them (`docs/commands/data.md`, "Shape Data").

use diacraft_doc::FormulaPages;
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::data::shapedata::{listed_json, values_of};
use crate::cmd::params::{optional_bool, required_ids_up_to, target_page};
use crate::cmd::protect;
use crate::draw::shapedata_several::{self, Given};
use crate::error::{Result, bad};
use crate::stencil::hooks;
use crate::undo_label;

/// Most shapes one call names. The window sends a whole selection, and a drag selects more shapes than Select All stops at.
const MAX_SEVERAL: usize = 200_000;

/// The page and the shapes a call with `ids` is for.
fn whose(s: &Session, p: &Value, cmd: &str) -> Result<(u32, Vec<u32>)> {
    if p.get("id").is_some_and(|id| !id.is_null()) {
        return Err(bad(cmd, "give `id` or `ids`, not both"));
    }
    let ids = required_ids_up_to(p, "ids", cmd, MAX_SEVERAL)?;
    Ok((target_page(s, p, &ids, cmd)?, ids))
}

/// The rows of the first shape that has some → `{page, id, name, fields, hidden}`, a field another shape holds differently with `differs: true`.
pub(super) fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.list";
    let (page, ids) = whose(s, p, ID)?;
    let all = optional_bool(p, "hidden", ID)?.unwrap_or(false);
    let doc = s.document_or(ID)?;
    let compared = shapedata_several::compared(doc, page, &ids, all).map_err(|problem| problem.into_engine(ID))?;
    let pages = FormulaPages::new(doc);
    let fields: Vec<Value> = compared
        .fields
        .iter()
        .map(|field| {
            let mut out = listed_json(field, &pages);
            if let (true, Some(map)) = (compared.differs.contains(&field.row), out.as_object_mut()) {
                map.insert("differs".to_owned(), Value::Bool(true));
            }
            out
        })
        .collect();
    Ok(json!({"page": page, "id": compared.id, "name": compared.name, "fields": fields, "hidden": compared.hidden}))
}

/// Gives values to the shapes → `{page, ids, changed, values, notes, kept?, locked?, says?}`, as one undo step.
pub(super) fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shapedata.set";
    let (page, ids) = whose(s, p, ID)?;
    let specs = values_of(p, ID)?;
    let given = s.edit_if(undo_label::SHAPE_DATA, |doc| {
        // A drain part whose new size is not that of an end it is joined to says so.
        let sizes: Vec<(u32, (usize, usize))> = ids.iter().filter_map(|&id| hooks::fitting_sizes(doc, page, id).map(|was| (id, was))).collect();
        let mut given = shapedata_several::give(doc, page, &ids, &specs).map_err(|problem| problem.into_engine(ID))?;
        if let Some(problem) = given.refusal(&specs) {
            return Err(problem.into_engine(ID));
        }
        for (id, was) in sizes {
            given.note(hooks::unlike_fittings(doc, page, id, Some(was)));
        }
        let changed = given.changed;
        Ok((given, changed))
    })?;
    Ok(answer(page, &given))
}

/// The answer of [`set`].
fn answer(page: u32, given: &Given) -> Value {
    let mut out = Map::new();
    out.insert("page".to_owned(), json!(page));
    out.insert("ids".to_owned(), json!(given.taken));
    out.insert("changed".to_owned(), json!(given.changed));
    out.insert("values".to_owned(), json!(given.values));
    out.insert("notes".to_owned(), json!(given.notes));
    if !given.kept.is_empty() {
        let kept: Vec<Value> = given.kept.iter().map(|kept| json!({"ids": kept.ids, "why": kept.why})).collect();
        out.insert("kept".to_owned(), Value::Array(kept));
    }
    let mut out = Value::Object(out);
    protect::note(&given.passed, "changed", &mut out);
    out
}
