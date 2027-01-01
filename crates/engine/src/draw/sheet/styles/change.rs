//! Making a style and changing one: its parent, what it includes and whether it is hidden.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_calc::CellAddress;
use diacraft_doc::{Cell, CellAddr, Document, Links, RawAttrs, Style, StyleNumbers, Value};

use super::{HIDDEN, INCLUDES, require_style, style_cell, work_out};
use crate::draw::{Problem, is_built_in_style, same_name};

/// What a call asks of a style; a part that is `None` stays as it is.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StyleChange {
    pub based_on: Option<u32>,
    pub text: Option<bool>,
    pub line: Option<bool>,
    pub fill: Option<bool>,
    pub hidden: Option<bool>,
}

/// Makes a style of the name `name`, which the caller has checked, based on style 0 and including text, line and fill unless `change` says otherwise → its `ID`.
pub(crate) fn add_style(doc: &mut Document, name: &str, change: &StyleChange) -> Result<u32, Problem> {
    let parent = change.based_on.unwrap_or(0);
    require_style(doc, parent)?;
    if doc.styles.iter().any(|style| same_name(style.name.as_deref(), name) || same_name(style.name_u.as_deref(), name)) {
        return Err(Problem::bad(format!("{} is the name of another style.", crate::error::shown(name))));
    }
    let mut numbers = StyleNumbers::beside(doc.styles.iter().map(|style| style.id));
    let id = numbers.take(Some(name), None).ok_or_else(|| Problem::failed("the drawing has no room for another style"))?;
    let name: Arc<str> = Arc::from(name);
    let mut style = Style { id, name: Some(Arc::clone(&name)), name_u: Some(name), ..Style::default() };
    style.raw = RawAttrs::from_pairs([("IsCustomName", "1"), ("IsCustomNameU", "1")]);
    if is_built_in_style(&style) {
        return Err(Problem::bad(format!("{} is the name of a built-in style.", crate::error::shown(style.name.as_deref().unwrap_or_default()))));
    }
    Arc::make_mut(&mut style.sheet).links = linked(parent);
    let before = doc.clone();
    doc.add_style(style).map_err(|refused| Problem::failed(refused.to_string()))?;
    let flags = StyleChange {
        based_on: None,
        text: Some(change.text.unwrap_or(true)),
        line: Some(change.line.unwrap_or(true)),
        fill: Some(change.fill.unwrap_or(true)),
        hidden: Some(change.hidden.unwrap_or(false)),
    };
    let written = write_flags(doc, id, &flags)?;
    work_out(doc, &before, written)?;
    Ok(id)
}

/// Changes the style `id` as `change` asks.
pub(crate) fn change_style(doc: &mut Document, id: u32, change: &StyleChange) -> Result<(), Problem> {
    require_style(doc, id)?;
    let before = doc.clone();
    let mut written = Vec::new();
    if let Some(parent) = change.based_on {
        require_style(doc, parent)?;
        if parent == id {
            return Err(Problem::bad("a style cannot be based on itself"));
        }
        if reaches(doc, parent, id) {
            return Err(Problem::bad("a style cannot be based on one that is based on it"));
        }
        if let Some(style) = style_mut(doc, id)
            && style.sheet.links != linked(parent)
        {
            Arc::make_mut(&mut style.sheet).links = linked(parent);
            written.push(style_cell(id, "LineWeight"));
        }
    }
    written.extend(write_flags(doc, id, change)?);
    work_out(doc, &before, written)
}

fn linked(parent: u32) -> Links {
    Links { line: Some(parent), fill: Some(parent), text: Some(parent) }
}

fn style_mut(doc: &mut Document, id: u32) -> Option<&mut Style> {
    let at = doc.styles.iter().position(|style| style.id == id)?;
    doc.styles.get_mut(at).map(Arc::make_mut)
}

/// Whether the style `from`, or a style it is based on through any of its links, is `target`. A ring is walked once.
fn reaches(doc: &Document, from: u32, target: u32) -> bool {
    let links: std::collections::HashMap<u32, Links> = doc.styles.iter().map(|style| (style.id, style.sheet.links)).collect();
    let (mut seen, mut open) = (HashSet::new(), vec![from]);
    while let Some(id) = open.pop() {
        if id == target {
            return true;
        }
        if !seen.insert(id) {
            continue;
        }
        if let Some(own) = links.get(&id) {
            open.extend([own.line, own.fill, own.text].into_iter().flatten());
        }
    }
    false
}

/// Writes the flags that `change` names into the style's sheet → the cells written.
fn write_flags(doc: &mut Document, id: u32, change: &StyleChange) -> Result<Vec<CellAddress>, Problem> {
    let asked = [change.text, change.line, change.fill].into_iter().zip(INCLUDES.map(|(_, name)| name));
    let mut wanted: Vec<(&str, bool)> = asked.filter_map(|(on, name)| on.map(|on| (name, on))).collect();
    wanted.extend(change.hidden.map(|on| (HIDDEN, on)));
    let mut written = Vec::new();
    let Some(style) = style_mut(doc, id) else { return Ok(written) };
    for (name, on) in wanted {
        let value = Value::from_text(if on { "1" } else { "0" });
        if style.sheet.cell(name).is_some_and(|cell| cell.value.as_ref() == Some(&value)) {
            continue;
        }
        let set = Arc::make_mut(&mut style.sheet).set_cell(&CellAddr::direct(name), Cell::constant(value));
        set.map_err(|refused| Problem::failed(refused.to_string()))?;
        written.push(style_cell(id, name));
    }
    Ok(written)
}
