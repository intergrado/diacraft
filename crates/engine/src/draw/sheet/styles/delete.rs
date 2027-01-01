//! Deleting a style: what has it takes the style it is based on and keeps its own cells.

use std::sync::Arc;

use diacraft_doc::{Document, Links, Owner, RawAttrs, RawNode, ShapeList, ShapeRef, SheetRef, local_name};

use super::held_root::hold_the_root;
use super::{MAX_SHAPES_WALKED, require_style, style_cell, work_out};
use crate::draw::{Problem, is_built_in_style};

/// The defaults of a drawing's settings that name a style, each with the family whose parent replaces a deleted one.
const DEFAULTS: [&str; 4] = ["DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"];

/// What a deletion moved: the shapes, of pages and masters, and the styles that were based on the deleted one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Deleted {
    pub shapes: usize,
    pub styles: usize,
}

/// What replaces the deleted style's `ID` in each family's link: the style it is based on, else style 0.
#[derive(Clone, Copy)]
struct Parent {
    gone: u32,
    line: u32,
    fill: u32,
    text: u32,
}

/// Takes the style `id` out of the drawing: every link to it goes to the style it is based on, in the same family.
pub(crate) fn delete_style(doc: &mut Document, id: u32) -> Result<Deleted, Problem> {
    let style = require_style(doc, id)?;
    if is_built_in_style(style) {
        return Err(Problem::bad("A built-in style is not deleted."));
    }
    let held = style.sheet.links;
    let there = |link: Option<u32>| link.filter(|parent| *parent != id && doc.styles.iter().any(|s| s.id == *parent)).unwrap_or(0);
    let parent = Parent { gone: id, line: there(held.line), fill: there(held.fill), text: there(held.text) };
    let users = users_of(doc, id, MAX_SHAPES_WALKED)?;
    let before = doc.clone();
    let at = doc.styles.iter().position(|s| s.id == id).ok_or_else(|| Problem::failed("the style is no longer there"))?;
    doc.styles.remove(at);
    let mut deleted = Deleted::default();
    for sheet in &users {
        relink(doc, sheet, parent)?;
        match sheet {
            SheetRef::Shape(_) => deleted.shapes = deleted.shapes.saturating_add(1),
            SheetRef::Style(_) => deleted.styles = deleted.styles.saturating_add(1),
            _ => {}
        }
    }
    relink_defaults(doc, parent);
    let mut written = [parent.line, parent.fill, parent.text].map(|id| style_cell(id, "LineWeight")).to_vec();
    let places: Vec<ShapeRef> = users.into_iter().filter_map(|sheet| if let SheetRef::Shape(at) = sheet { Some(at) } else { None }).collect();
    written.extend(hold_the_root(doc, &places)?);
    work_out(doc, &before, written)?;
    Ok(deleted)
}

/// The sheets that have a link to the style `id`: the drawing's, a page's, a master's, another style's and every shape's.
fn users_of(doc: &Document, id: u32, most: usize) -> Result<Vec<SheetRef>, Problem> {
    let links_to = |links: Links| [links.line, links.fill, links.text].contains(&Some(id));
    let mut users = Vec::new();
    if links_to(doc.sheet.links) {
        users.push(SheetRef::Document);
    }
    users.extend(doc.styles.iter().filter(|s| s.id != id && links_to(s.sheet.links)).map(|s| SheetRef::Style(s.id)));
    users.extend(doc.pages.iter().filter(|p| links_to(p.sheet.links)).map(|p| SheetRef::Page(p.id)));
    users.extend(doc.masters.iter().filter(|m| links_to(m.sheet.links)).map(|m| SheetRef::Master(m.id)));
    let lists = doc.pages.iter().map(|p| (Owner::Page(p.id), &p.shapes)).chain(doc.masters.iter().map(|m| (Owner::Master(m.id), &m.shapes)));
    let mut walked = 0_usize;
    let mut open: Vec<(Owner, Vec<u32>, &ShapeList)> = lists.map(|(owner, shapes)| (owner, Vec::new(), shapes)).collect();
    while let Some((owner, path, shapes)) = open.pop() {
        for (place, shape) in shapes.iter().enumerate() {
            walked = walked.saturating_add(1);
            if walked > most {
                return Err(Problem::failed("the drawing has too many shapes to delete a style from: nothing was changed"));
            }
            let used = links_to(shape.sheet.links);
            if !used && shape.children.is_empty() {
                continue;
            }
            let Ok(place) = u32::try_from(place) else { continue };
            let mut at = path.clone();
            at.push(place);
            if used {
                users.push(SheetRef::Shape(ShapeRef { owner, path: at.clone() }));
            }
            if !shape.children.is_empty() {
                open.push((owner, at, &shape.children));
            }
        }
    }
    Ok(users)
}

/// Sends the links of `sheet` that name the deleted style to its parent; a style that would be based on itself is based on style 0.
fn relink(doc: &mut Document, sheet: &SheetRef, parent: Parent) -> Result<(), Problem> {
    let own = match sheet {
        SheetRef::Style(id) => Some(*id),
        _ => None,
    };
    let counted = doc.counted_mut(sheet).ok_or_else(|| Problem::failed("a sheet that has the style is no longer there"))?;
    let sent = |link: Option<u32>, family: u32| match link {
        Some(at) if at == parent.gone => Some(if Some(family) == own { 0 } else { family }),
        other => other,
    };
    let links = counted.sheet.links;
    counted.sheet.links = Links { line: sent(links.line, parent.line), fill: sent(links.fill, parent.fill), text: sent(links.text, parent.text) };
    Ok(())
}

/// Sends the default styles of the drawing's settings that name the deleted style to its parent.
fn relink_defaults(doc: &mut Document, parent: Parent) {
    let gone = parent.gone.to_string();
    let named = |node: &RawNode| match node {
        RawNode::Element(el) => local_name(&el.name) == "DocumentSettings" && el.attrs.iter().any(|(n, v)| DEFAULTS.contains(&n) && v == gone),
        _ => false,
    };
    if !doc.passthrough.iter().any(|placed| named(&placed.node)) {
        return;
    }
    for placed in doc.passthrough.nodes_mut() {
        if !named(&placed.node) {
            continue;
        }
        let RawNode::Element(el) = &mut placed.node else { continue };
        let family = |name: &str| match name {
            "DefaultTextStyle" => parent.text,
            "DefaultFillStyle" => parent.fill,
            _ => parent.line,
        };
        let pairs: Vec<(Arc<str>, String)> = el
            .attrs
            .iter()
            .map(|(name, value)| {
                let named = DEFAULTS.contains(&name) && value == gone;
                (Arc::from(name), if named { family(name).to_string() } else { value.to_owned() })
            })
            .collect();
        el.attrs = RawAttrs::from_pairs(pairs);
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/sheet/styles/delete/tests.rs"]
mod tests;
