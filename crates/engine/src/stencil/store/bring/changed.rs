//! **A master that a person changed gets another `UniqueID`** (`docs/commands/stencils.md`), in the undo step of the change: it is another version of
//! the master now, and the next drop has the stencil's look again. The `BaseID` stays, and what names the master by its `UniqueID` names the new one.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Theme};

use super::copying::{rewrite, rewrite_shapes, rewrite_sheet};
use super::same_master::{guid_key, prefixes, tries};
use crate::draw::Problem;
use crate::stencil::unique::{changed_ids, prefix_key};
use crate::theme::CUSTOM_SCHEME;

/// Gives each master of `masters`, by its `ID`, a new `UniqueID` if it is not as `before` has it. A master that has another one already, or that one of the two documents does not hold, is
/// left as it is. The error is of a theme part that cannot be written, and `doc` is then to be dropped.
pub(crate) fn renew_changed(doc: &mut Document, before: &Document, masters: &[u32]) -> Result<(), Problem> {
    let mut renamed: HashMap<String, Arc<str>> = HashMap::new();
    for &id in masters {
        let Some(at) = doc.masters.iter().position(|m| m.id == id) else { continue };
        let (Some(now), Some(was)) = (doc.masters.get(at), before.master(id)) else { continue };
        if now.unique_id != was.unique_id || now == was {
            continue;
        }
        let held = prefixes(doc);
        let fresh = changed_ids(now).zip(0..tries(held.len())).map(|(id, _)| id).find(|id| !held.contains(&prefix_key(id)));
        let Some(next) = fresh.map(Arc::<str>::from) else { continue };
        // A `UniqueID` that two masters have names the first of them, whatever becomes of the other.
        if let Some(old) = was.unique_id.as_deref().filter(|old| before.master_by_use(old).is_some_and(|m| m.id == id)) {
            renamed.insert(guid_key(old), Arc::clone(&next));
        }
        if let Some(slot) = doc.masters.get_mut(at) {
            Arc::make_mut(slot).unique_id = Some(next);
        }
    }
    follow(doc, &renamed)
}

/// Makes everything in `doc` that names a master by an old `UniqueID` of `renamed` name the new one: the `USE` of a formula on any sheet, and the `schemeGUID` of a theme part.
fn follow(doc: &mut Document, renamed: &HashMap<String, Arc<str>>) -> Result<(), Problem> {
    if renamed.is_empty() {
        return Ok(());
    }
    if let Some(sheet) = rewrite_sheet(&doc.sheet, renamed) {
        doc.sheet = Arc::new(sheet);
    }
    for at in 0..doc.styles.len() {
        if let Some(sheet) = doc.styles.get(at).and_then(|style| rewrite_sheet(&style.sheet, renamed))
            && let Some(slot) = doc.styles.get_mut(at)
        {
            Arc::make_mut(slot).sheet = Arc::new(sheet);
        }
    }
    for at in 0..doc.masters.len() {
        let Some(mut master) = doc.masters.get(at).map(Arc::clone) else { continue };
        rewrite(&mut master, renamed);
        if doc.masters.get(at).is_some_and(|held| !Arc::ptr_eq(held, &master))
            && let Some(slot) = doc.masters.get_mut(at)
        {
            *slot = master;
        }
    }
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let (sheet, shapes) = (rewrite_sheet(&page.sheet, renamed), rewrite_shapes(&page.shapes, renamed, 1));
        if sheet.is_none() && shapes.is_none() {
            continue;
        }
        let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) else { continue };
        if let Some(sheet) = sheet {
            page.sheet = Arc::new(sheet);
        }
        if let Some(shapes) = shapes {
            page.edit_shapes(|list| *list = shapes);
        }
    }
    follow_in_themes(doc, renamed)
}

fn follow_in_themes(doc: &mut Document, renamed: &HashMap<String, Arc<str>>) -> Result<(), Problem> {
    let next = |guid: &str| renamed.get(&guid_key(guid)).map(|next| next.to_string());
    let names_one = |theme: &Theme| {
        let ids = [&theme.color_scheme_id, &theme.font_scheme_id, &theme.effect_scheme_id, &theme.connector_scheme_id, &theme.theme_scheme_id];
        ids.into_iter().flatten().filter(|id| id.scheme_enum == CUSTOM_SCHEME).any(|id| id.scheme_guid.as_deref().and_then(next).is_some())
    };
    for at in 0..doc.themes.len() {
        let Some(part) = doc.themes.get(at).filter(|theme| names_one(theme)) else { continue };
        let written = diacraft_vsdx::with_scheme_guids(&part.bytes, next).map_err(|why| Problem::failed(why.to_string()))?;
        let Some(theme) = written.map(|bytes| diacraft_vsdx::read_theme_part(&part.part, &bytes)) else { continue };
        if let Some(slot) = doc.themes.get_mut(at) {
            *slot = Arc::new(theme);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/changed/tests.rs"]
mod tests;
