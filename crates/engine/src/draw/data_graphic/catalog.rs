//! The data graphics of a drawing as the gallery's tile menu changes them: [`rename`], [`duplicate`] and [`delete`].
//! The commands are `data_graphic.rename`, `data_graphic.duplicate` and `data_graphic.delete` (`cmd/data/data_graphic_definitions.rs`).
//!
//! * Our rule (the menu's entries are read, not their rules). A data graphic is renamed in place: its master keeps its place and `UniqueID`, and the shapes that use it
//!   name it by that `UniqueID`, so they follow. A name another master has is refused, in any letter case; the same name in another letter case is a rename.
//! * Observed: the copy of "Data Graphic" was "Data Graphic.15". A copy has the items and settings of the data graphic and no shape. Its name is the name
//!   given, else the data graphic's name, a dot and the number the new master takes (`definition::numbered`); a name that ends in a dot and digits loses them first (not read: kept as for shapes).
//! * Our rule. Delete takes the graphic off every shape that uses it, on every page, as `data_graphic.remove` does (the shapes and
//!   their data stay, a Color by Value shape gets its colours back), and then takes the data graphic out of the drawing, with each master of a style and of the border that something named
//!   before the delete and nothing names after it. What happens to a data graphic in use is one function, `free_of_users`, so that a rule that refuses it is a change of that function.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use super::definition::{self, Definition, ItemType, check_name, is_definition, same_name};
use super::page::{is_border_master, top_of};
use super::{remove, saved, style_master};
use crate::draw::Problem;
use crate::draw::layers;
use crate::error::shown;
use crate::stencil::document_stencil::Uses;

/// What [`delete`] did.
#[derive(Debug)]
pub struct Deleted {
    /// The data graphic's name, as the drawing spelled it.
    pub name: String,
    /// How many shapes had it, which no longer do.
    pub shapes: usize,
}

/// Where in the masters the data graphic called `name` is, in any letter case.
fn index_of(doc: &Document, name: &str) -> Option<usize> {
    doc.masters.iter().position(|m| is_definition(m) && saved::name_of(m).is_some_and(|n| same_name(n, name)))
}

fn missing(name: &str) -> Problem {
    Problem::failed(format!("there is no data graphic called `{}`", shown(name)))
}

/// Whether a master other than the one at `except` has `name`, in any letter case.
fn taken(doc: &Document, name: &str, except: Option<usize>) -> bool {
    doc.masters.iter().enumerate().any(|(at, m)| Some(at) != except && [&m.name, &m.name_u].into_iter().flatten().any(|n| same_name(n, name)))
}

/// Renames the data graphic `from` to `to`. → the name it has now, `None` when it had that name already.
pub fn rename(doc: &mut Document, from: &str, to: &str) -> Result<Option<String>, Problem> {
    check_name(to).map_err(Problem::bad)?;
    let at = index_of(doc, from).ok_or_else(|| missing(from))?;
    let master = doc.masters.get(at).map(Arc::clone).ok_or_else(|| missing(from))?;
    if saved::name_of(&master) == Some(to) {
        return Ok(None);
    }
    if taken(doc, to, Some(at)) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", shown(to))));
    }
    let mut renamed = Master::clone(&master);
    renamed.name = Some(Arc::from(to));
    renamed.name_u = Some(Arc::from(to));
    doc.masters.set(at, Arc::new(renamed)).map_err(|_| missing(from))?;
    Ok(Some(to.to_owned()))
}

/// The name a copy of `from` takes: its name with the number of the new master, `<name>.<n>`. A name that ends in `.<digits>` is a copy's already, and loses them first,
/// as a copied shape's name does.
fn copy_name(doc: &Document, from: &str) -> String {
    let base = from
        .rsplit_once('.')
        .filter(|(base, digits)| !base.is_empty() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()))
        .map_or(from, |(base, _)| base);
    definition::numbered(doc, base)
}

/// Makes a copy of the data graphic `from`. → its name.
pub fn duplicate(doc: &mut Document, from: &str, to: Option<&str>) -> Result<String, Problem> {
    let mut copy = definition::find(doc, from).ok_or_else(|| missing(from))?;
    let name = to.map_or_else(|| copy_name(doc, &copy.name), str::to_owned);
    check_name(&name).map_err(Problem::bad)?;
    if taken(doc, &name, None) {
        return Err(Problem::failed(format!("the drawing already has a master called `{}`", shown(&name))));
    }
    copy.name.clone_from(&name);
    definition::put(doc, copy)?;
    Ok(name)
}

/// The shapes of each page that use the data graphic `name`, by page, in document order.
pub fn users_of(doc: &Document, name: &str) -> Result<Vec<(u32, Vec<u32>)>, Problem> {
    let mut found = Vec::new();
    for page in doc.pages.iter().map(|p| p.id) {
        let ids: Vec<u32> = definition::hosts_on(doc, page, None)?.into_iter().filter(|h| same_name(&h.definition, name)).map(|h| h.shape).collect();
        if !ids.is_empty() {
            found.push((page, ids));
        }
    }
    Ok(found)
}

/// What Delete does to the shapes that use the data graphic: the graphic comes off each of them. A shape on a locked layer is not changed: it refuses the delete, in words.
/// → how many shapes had it. **This is the one place that says what a data graphic in use means for Delete.**
fn free_of_users(doc: &mut Document, name: &str) -> Result<usize, Problem> {
    let users = users_of(doc, name)?;
    for (page, ids) in &users {
        if let Some((id, _)) = layers::first_locked(doc, *page, ids)? {
            return Err(Problem::failed(format!("shape {id} on page {page} uses the data graphic and is on a locked layer: unlock it first")));
        }
    }
    let mut count = 0_usize;
    for (page, ids) in &users {
        count = count.saturating_add(remove(doc, *page, ids)?.shapes.len());
    }
    Ok(count)
}

/// The masters of styles and of the border that something names: a shape that is an instance of one or names it by `USE`, or a data graphic whose item is of the style, or which shows
/// a border. `None` where the drawing is too large to say.
fn named_parts(doc: &Document) -> Option<HashSet<u32>> {
    let uses = Uses::scan(doc);
    if uses.is_cut() {
        return None;
    }
    let definitions = definition::definitions(doc);
    let items = definitions.iter().flat_map(|d| &d.items).filter(|item| item.kind != ItemType::ColorByValue);
    let styles: HashSet<String> = items.map(|item| item.style.to_lowercase()).collect();
    let bordered = definitions.iter().any(Definition::has_border);
    // A style master says its style by the name of its group, else by its own (`style_master::find`).
    let of_a_style = |m: &Master| {
        let names = [top_of(m).and_then(|top| top.name_u.as_deref()), m.name_u.as_deref(), m.name.as_deref()];
        names.into_iter().flatten().any(|n| styles.contains(&n.to_lowercase()))
    };
    let named = |m: &Master| {
        let style = style_master::is_style_master(m);
        let border = is_border_master(m);
        (style || border) && (uses.of(m.id).is_some() || (style && of_a_style(m)) || (border && bordered))
    };
    Some(doc.masters.iter().filter(|m| named(m)).map(|m| m.id).collect())
}

/// Takes out the masters of `before`, as [`named_parts`] answered before a delete, that nothing names any more.
fn drop_unnamed(doc: &mut Document, before: &HashSet<u32>) -> Result<(), Problem> {
    let Some(after) = named_parts(doc) else { return Ok(()) };
    let gone: Vec<usize> =
        doc.masters.iter().enumerate().filter(|(_, m)| before.contains(&m.id) && !after.contains(&m.id)).map(|(at, _)| at).collect();
    for at in gone.into_iter().rev() {
        doc.masters.remove(at).ok_or_else(|| Problem::failed("a master of the data graphic went away"))?;
    }
    Ok(())
}

/// Deletes the data graphic `name`.
pub fn delete(doc: &mut Document, name: &str) -> Result<Deleted, Problem> {
    let found = definition::find(doc, name).ok_or_else(|| missing(name))?;
    let before = named_parts(doc);
    let shapes = free_of_users(doc, &found.name)?;
    let at = index_of(doc, &found.name).ok_or_else(|| missing(name))?;
    doc.masters.remove(at).ok_or_else(|| missing(name))?;
    if let Some(before) = before {
        drop_unnamed(doc, &before)?;
    }
    Ok(Deleted { name: found.name, shapes })
}
