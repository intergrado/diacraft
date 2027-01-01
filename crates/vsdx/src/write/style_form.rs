//! The styles of a drawing as a VSDX file of DiaCraft's holds them: a style under one of the numbers 1 to 4 whose name is not the one that belongs
//! to it has another number, with every link along, and a drawing with a *Theme* style holds the styles that stand beside it.
//!
//! The program that opens the file names the styles 1 to 3 itself, and gives the shapes drawn there the third. The drawing the caller keeps is not changed: a drawing of an older DiaCraft goes on with
//! its own numbers, and each save gives its styles the numbers that the file has for them already ([`numbers`]). **A file that another program made keeps its styles as they are**: its numbers and names
//! are its own.

mod numbers;

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::root_text::came_from_a_vsdx_package;
use diacraft_doc::{Document, Format, Links, RawAttrs, RawNode, ShapeList, Sheet, StyleNumbers, local_name};

use crate::pages::follow::each_shape;
use crate::pages::place::shape_mut;
use crate::write::beside_pages::props::{APPLICATION, BUILD_NUMBER_EDITED};

/// What a save says when the file could not take the styles so.
pub(super) const KEPT_STYLES: &str = "the styles kept their numbers, because this file cannot take the change: another program may show a style numbered 1, 2 or 3 under a name of its own";

/// The attributes of `DocumentSettings` that name a style.
const SETTINGS_LINKS: [&str; 4] = ["DefaultTextStyle", "DefaultLineStyle", "DefaultFillStyle", "DefaultGuideStyle"];

/// The drawing `doc` as a save into the file that reads as `base` gives it its styles; `None` when it has them so, and for a file that another program made, but that the default
/// styles go with a theme that was chosen for it. `stencil` is said of a file of masters,
/// which is given no style that its masters do not follow.
pub(super) fn for_a_file(doc: &Document, base: &Document, stencil: bool) -> Option<Document> {
    if is_ours(base) {
        return in_form(doc, Some(base), stencil);
    }
    // A theme that was chosen in the window gave the drawing the styles, which its file had not.
    let chosen = base.default_style() == 0 && doc.lacks_default_style();
    chosen.then(|| {
        let mut out = doc.clone();
        out.name_default_style();
        out
    })
}

/// The drawing `doc` as a file made from it alone gives it its styles; `None` when it has them so, and for a drawing that came from a file that another program made.
pub(super) fn for_a_new_file(doc: &Document, stencil: bool) -> Option<Document> {
    if !came_from_a_vsdx_package(doc) || is_ours(doc) { in_form(doc, None, stencil) } else { None }
}

/// Whether the styles of `doc` are not as a save writes them.
pub(super) fn is_out_of_form(doc: &Document, stencil: bool) -> bool {
    doc.styles.iter().any(|style| StyleNumbers::is_anothers(style)) || (!stencil && (doc.lacks_theme_form() || doc.lacks_default_style()))
}

/// Whether DiaCraft made the VSDX package the drawing came from. **`Application` alone does not say it**: a save into a file names DiaCraft there whoever made it, and leaves the build numbers that the file
/// had. Only a package made here has the number of the last build and none of the first.
pub(crate) fn is_ours(doc: &Document) -> bool {
    let holds = |name: &str| doc.props.custom.iter().find(|prop| prop.format == Format::Vsdx && prop.name.eq_ignore_ascii_case(name));
    doc.vsdx.as_deref().and_then(|held| held.application()).is_some_and(|name| name.trim() == APPLICATION)
        && holds("BuildNumberEdited").is_some_and(|prop| prop.value.trim().parse() == Ok(BUILD_NUMBER_EDITED))
        && holds("BuildNumberCreated").is_none()
}

fn in_form(doc: &Document, base: Option<&Document>, stencil: bool) -> Option<Document> {
    if !is_out_of_form(doc, stencil) {
        return None;
    }
    let numbers = numbers::in_the_file(doc, base)?;
    let mut out = doc.clone();
    renumber(&mut out, &numbers);
    if !stencil {
        out.add_theme_form();
        out.name_default_style();
    }
    Some(out)
}

/// Gives the styles of `doc` the numbers `numbers`, by their places, and every link to one of them.
fn renumber(doc: &mut Document, numbers: &[u32]) {
    // A link names the first style of a number.
    let mut after: HashMap<u32, u32> = HashMap::new();
    for (style, id) in doc.styles.iter().zip(numbers) {
        after.entry(style.id).or_insert(*id);
    }
    after.retain(|old, new| old != new);
    for (at, id) in numbers.iter().enumerate() {
        if doc.styles.get(at).is_some_and(|style| style.id != *id)
            && let Some(slot) = doc.styles.get_mut(at)
        {
            let style = Arc::make_mut(slot);
            style.id = *id;
            // (A text of the old number that is not written as a number is, `03`, is no text of the new one.)
            if style.raw.get("ID").is_some() {
                style.raw = RawAttrs::from_pairs(style.raw.iter().filter(|(name, _)| *name != "ID"));
            }
        }
    }
    if after.is_empty() {
        return;
    }
    let follows = |sheet: &Sheet| followed(sheet.links, &after) != sheet.links;
    if follows(&doc.sheet) {
        relink(&mut doc.sheet, &after);
    }
    for at in 0..doc.styles.len() {
        if doc.styles.get(at).is_some_and(|style| follows(&style.sheet))
            && let Some(slot) = doc.styles.get_mut(at)
        {
            relink(&mut Arc::make_mut(slot).sheet, &after);
        }
    }
    for at in 0..doc.pages.len() {
        let Some((own, shapes)) = doc.pages.get(at).map(|page| (follows(&page.sheet), followers(&page.shapes, &after))) else { continue };
        if (own || !shapes.is_empty())
            && let Some(slot) = doc.pages.get_mut(at)
        {
            let page = Arc::make_mut(slot);
            if own {
                relink(&mut page.sheet, &after);
            }
            relink_shapes(&mut page.shapes, &shapes, &after);
        }
    }
    for at in 0..doc.masters.len() {
        let Some((own, shapes)) = doc.masters.get(at).map(|master| (follows(&master.sheet), followers(&master.shapes, &after))) else { continue };
        if (own || !shapes.is_empty())
            && let Some(slot) = doc.masters.get_mut(at)
        {
            let master = Arc::make_mut(slot);
            if own {
                relink(&mut master.sheet, &after);
            }
            relink_shapes(&mut master.shapes, &shapes, &after);
        }
    }
    renumber_settings(doc, &after);
}

/// The places of the shapes that follow a style with another number.
fn followers(shapes: &ShapeList, after: &HashMap<u32, u32>) -> Vec<Vec<u32>> {
    let mut found = Vec::new();
    each_shape(shapes, |path, shape| {
        if followed(shape.sheet.links, after) != shape.sheet.links {
            found.push(path.to_vec());
        }
    });
    found
}

fn relink_shapes(shapes: &mut ShapeList, paths: &[Vec<u32>], after: &HashMap<u32, u32>) {
    for path in paths {
        if let Some(shape) = shape_mut(shapes, path) {
            relink(&mut shape.sheet, after);
        }
    }
}

fn relink(sheet: &mut Arc<Sheet>, after: &HashMap<u32, u32>) {
    let links = followed(sheet.links, after);
    Arc::make_mut(sheet).links = links;
}

fn followed(links: Links, after: &HashMap<u32, u32>) -> Links {
    let new = |link: Option<u32>| link.map(|link| after.get(&link).copied().unwrap_or(link));
    Links { line: new(links.line), fill: new(links.fill), text: new(links.text) }
}

/// The default styles that the document's settings name, by their new numbers.
fn renumber_settings(doc: &mut Document, after: &HashMap<u32, u32>) {
    let new = |name: &str, value: &str| SETTINGS_LINKS.contains(&name).then(|| after.get(&value.trim().parse::<u32>().ok()?))?;
    let names_one = |node: &RawNode| match node {
        RawNode::Element(el) => local_name(&el.name) == "DocumentSettings" && el.attrs.iter().any(|(name, value)| new(name, value).is_some()),
        _ => false,
    };
    if !doc.passthrough.iter().any(|placed| names_one(&placed.node)) {
        return;
    }
    for placed in doc.passthrough.nodes_mut() {
        if !names_one(&placed.node) {
            continue;
        }
        if let RawNode::Element(el) = &mut placed.node {
            let pairs: Vec<(String, String)> =
                el.attrs.iter().map(|(name, value)| (name.to_owned(), new(name, value).map_or_else(|| value.to_owned(), u32::to_string))).collect();
            el.attrs = RawAttrs::from_pairs(pairs);
        }
    }
}
