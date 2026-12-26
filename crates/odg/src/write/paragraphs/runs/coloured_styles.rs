//! The styles of a file that give the letters under them a colour: the automatic graphic styles that say one, and the paragraph styles that do or whose parents do. A run of the
//! automatic colour under one of them says so (item 5), and any other says nothing.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, KeptStyle, RawAttrs, RawElement, RawNode, Shape, Sheet, TextGroup, local_name};

use super::above::is_a_colour;
use super::automatic::ATTRIBUTE;

/// The names of the styles, found once for a save, so that no shape looks through every style.
#[derive(Debug, Default)]
pub(crate) struct ColouredStyles {
    /// The automatic graphic styles.
    graphic: HashSet<Box<str>>,
    /// The paragraph styles. An automatic one is here for what its parents say: what it says itself stands with each paragraph that names it.
    paragraph: HashSet<Box<str>>,
}

impl ColouredStyles {
    /// Those of the file that `doc` was read from. A step for each style.
    pub(crate) fn of(doc: &Document, steps: &mut u64) -> ColouredStyles {
        let kept = doc.ext.get().map(|data| data.odf.styles.as_slice()).unwrap_or_default();
        *steps = steps.saturating_add(kept.len() as u64).saturating_add(doc.styles.len() as u64);
        let automatic = |kind: &'static str| {
            let named = move |style: &&KeptStyle| matches!(style.family.split_once(':'), Some(("auto" | "auto-styles", of)) if of == kind);
            kept.iter().filter(named).map(|style| (&*style.name, &*style.element))
        };
        let common = common_styles(doc);
        let given = |(name, style): (&str, &RawElement)| {
            let parent = style.attrs.iter().find(|(key, _)| local_name(key) == "parent-style-name").map(|(_, parent)| parent);
            parent.is_some_and(|parent| common.get(parent) == Some(&true)).then(|| Box::from(name))
        };
        let own = common.iter().filter(|(_, is_coloured)| **is_coloured).map(|(name, _)| Box::from(*name));
        ColouredStyles {
            graphic: automatic("graphic").filter(|(_, style)| says_a_colour(style)).map(|(name, _)| Box::from(name)).collect(),
            paragraph: automatic("paragraph").filter_map(given).chain(own).collect(),
        }
    }

    /// Whether the style that the file's shape `read` names, or one that a paragraph of it names, gives its letters a colour. A step for each paragraph.
    pub(crate) fn are_over(&self, read: &Shape, steps: &mut u64) -> bool {
        let graphic = read.ext.get().and_then(|data| data.odf.style_name.as_deref());
        if graphic.is_some_and(|name| self.graphic.contains(name)) {
            return true;
        }
        let paragraphs = read.text.as_ref().and_then(|text| text.ext.get()).map(|data| data.odf.paragraphs.as_slice()).unwrap_or_default();
        paragraphs.iter().any(|paragraph| {
            *steps = steps.saturating_add(1);
            let mut own = paragraph.style.held.iter().filter(|value| value.group == TextGroup::Color);
            own.find_map(|value| colour_of(&value.attrs))
                .unwrap_or_else(|| paragraph.style.name.as_deref().is_some_and(|name| self.paragraph.contains(name)))
        })
    }
}

/// Whether the attributes of text properties give a colour (`true`) or the automatic one (`false`), `None` for ones that say neither. The mark wins over a colour beside it.
fn colour_of(attrs: &RawAttrs) -> Option<bool> {
    let said = |wanted: &str| attrs.iter().find(|(name, _)| local_name(name) == wanted).map(|(_, value)| value);
    if said(ATTRIBUTE) == Some("true") { Some(false) } else { said("color").map(|_| true) }
}

/// Whether the text properties of the style `element` give a colour.
fn says_a_colour(element: &RawElement) -> bool {
    element.children.iter().any(|node| match node {
        RawNode::Element(held) => local_name(&held.name) == "text-properties" && colour_of(&held.attrs) == Some(true),
        _ => false,
    })
}

/// Whether each common paragraph style of `doc`, by its name, gives its letters a colour: the nearest of it and its parents that says one or the automatic one decides. Each is looked at once.
fn common_styles(doc: &Document) -> HashMap<&str, bool> {
    let mut styles: HashMap<&str, (&Sheet, Option<&str>)> = HashMap::new();
    for style in doc.styles.iter() {
        let Some(odf) = style.ext.get().map(|data| &data.odf).filter(|odf| odf.family.as_deref() == Some("paragraph")) else { continue };
        if let Some(name) = odf.name.as_deref() {
            styles.entry(name).or_insert((&style.sheet, odf.parent.as_deref()));
        }
    }
    let mut known: HashMap<&str, bool> = HashMap::new();
    for start in styles.keys().copied() {
        let (mut path, mut at, mut is_coloured) = (Vec::new(), Some(start), false);
        while let Some(name) = at {
            if let Some(found) = known.get(name) {
                is_coloured = *found;
                break;
            }
            // A style that is its own parent, through any number of others, says nothing.
            known.insert(name, false);
            path.push(name);
            let Some((sheet, parent)) = styles.get(name) else { break };
            if let Some(said) = own_colour(sheet) {
                is_coloured = said;
                break;
            }
            at = *parent;
        }
        known.extend(path.into_iter().map(|name| (name, is_coloured)));
    }
    known
}

/// Whether the text of the style sheet `sheet` is given a colour by a cell of its own (`true`), or the automatic one (`false`).
fn own_colour(sheet: &Sheet) -> Option<bool> {
    let rows = sheet.sections.iter().filter(|held| held.name.as_str() == "Character").flat_map(|held| held.rows.iter());
    rows.filter_map(|row| row.cells.get("Color")).find(|cell| cell.value.is_some()).map(is_a_colour)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/runs/coloured_styles/tests.rs"]
mod tests;
