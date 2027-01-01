//! The layer set of a page's own, for a page that the save writes as a whole: the drawing keeps the set with the page's markup, and the page's rows say what
//! became of its layers since it was read. The set is written with the layers that the page has now: one that the page lost is left out, one that it gained is added, and one whose `Visible`,
//! `Print` or `Lock` changed says so.

use std::collections::{HashMap, VecDeque};
use std::sync::Arc;

use diacraft_doc::{Page, RawAttrs, RawElement, RawNode, Row, Section, SectionKey};

use super::{Flags, NewLayer, ROW_BYTES, WORDS_HELD, flags_of, name_of};
use crate::read::document::layers::{PRODUCER_LAYERS, display_flags, layer_row};
use crate::read::values::units;
use crate::write::changes::structure::kept_of;
use crate::write::splice::has_bad_char;
use crate::write::{WriteError, WriteWork};

const NAME: &str = "draw:name";
const DISPLAY: &str = "draw:display";
const PROTECTED: &str = "draw:protected";

/// The layer set of its own that a page is written with.
pub(crate) struct OwnSet {
    /// The `draw:layer-set`.
    pub element: RawElement,
    /// The `Layer` rows that it gives the page: `None` for a set that gives none.
    pub rows: Option<Arc<Section>>,
}

impl OwnSet {
    /// Whether `element`, a child that a page keeps, is a layer set.
    pub(crate) fn is(element: &RawElement) -> bool {
        &*element.name == "draw:layer-set"
    }

    /// The layer set of its own that the drawing keeps with the markup of `page`, with the layers that the page has now.
    pub(crate) fn of(page: &Page, work: &mut WriteWork) -> Result<Option<OwnSet>, WriteError> {
        let Some(set) = kept_set(page) else { return Ok(None) };
        // (One look at each child that the page keeps.)
        work.charge_steps(kept_of(page).map_or(0, |kept| kept.kept.len()))?;
        let section = page.sheet.section(&SectionKey::new("Layer", None));
        // The rows of the page by name, in order: the k-th layer of a name in the set is the k-th row of it.
        let mut left: HashMap<&str, VecDeque<&Row>> = HashMap::new();
        for row in section.into_iter().flat_map(|section| section.rows.iter()) {
            work.charge_steps(1)?;
            left.entry(name_of(row).unwrap_or_default()).or_default().push_back(row);
        }
        let mut made = OwnSet { element: RawElement { name: Arc::clone(&set.name), attrs: set.attrs.clone(), children: Vec::new() }, rows: None };
        let mut rows = Section::new("Layer", None);
        for node in &set.children {
            work.charge_steps(1)?;
            let name = layer_of(node).filter(|name| !PRODUCER_LAYERS.contains(name));
            let (RawNode::Element(el), Some(name)) = (node, name) else {
                made.element.children.push(node.clone());
                continue;
            };
            let Some(row) = left.get_mut(name).and_then(VecDeque::pop_front) else { continue };
            work.hold(ROW_BYTES.saturating_add(4 * name.len() as u64), WORDS_HELD)?;
            made.element.children.push(RawNode::Element(with_flags(el, flags_of(row))));
            push_row(&mut rows, name, flags_of(row));
        }
        for row in section.into_iter().flat_map(|section| section.rows.iter()) {
            work.charge_steps(1)?;
            let name = name_of(row).unwrap_or_default();
            let is_left = left.get(name).is_some_and(|rows| rows.iter().any(|other| std::ptr::eq(*other, &**row)));
            if !is_left || name.is_empty() || has_bad_char(name) || name.contains('\r') || PRODUCER_LAYERS.contains(&name) {
                continue;
            }
            work.hold(ROW_BYTES.saturating_add(4 * name.len() as u64), WORDS_HELD)?;
            made.element.children.push(RawNode::Element(new_element(name, flags_of(row))));
            push_row(&mut rows, name, flags_of(row));
        }
        made.rows = (!rows.rows.is_empty()).then(|| Arc::new(rows));
        Ok(Some(made))
    }
}

/// Whether the drawing keeps a layer set of its own with the markup of `page`.
pub(crate) fn has_own_set(page: &Page) -> bool {
    kept_set(page).is_some()
}

fn kept_set(page: &Page) -> Option<&RawElement> {
    let kept = kept_of(page).into_iter().flat_map(|kept| kept.kept.iter());
    let elements = kept.filter_map(|placed| match &placed.node {
        RawNode::Element(el) => Some(el),
        _ => None,
    });
    elements.into_iter().find(|el| OwnSet::is(el))
}

/// The name of the layer that `node`, a child of a layer set, declares.
fn layer_of(node: &RawNode) -> Option<&str> {
    match node {
        RawNode::Element(el) if &*el.name == "draw:layer" => el.attrs.get(NAME),
        _ => None,
    }
}

fn push_row(rows: &mut Section, name: &str, (visible, print, protected): Flags) {
    let ix = u32::try_from(rows.rows.len()).unwrap_or(u32::MAX);
    rows.rows.push(Arc::new(layer_row(ix, name, visible, print, protected)));
}

/// The `draw:layer` element `el` with the flags `flags`: what says them already stays as it is.
fn with_flags(el: &RawElement, flags: Flags) -> RawElement {
    let shown = display_flags(el.attrs.get(DISPLAY).unwrap_or("always")) == (flags.0, flags.1);
    let locked = el.attrs.get(PROTECTED).and_then(units::boolean).unwrap_or(false) == flags.2;
    if shown && locked {
        return el.clone();
    }
    let stays = |name: &str| !(name == DISPLAY && !shown || name == PROTECTED && !locked);
    let said = says(flags).into_iter().filter(|(name, _)| !stays(name));
    let attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(name, _)| stays(name)).chain(said));
    RawElement { name: Arc::clone(&el.name), attrs, children: el.children.clone() }
}

fn new_element(name: &str, flags: Flags) -> RawElement {
    RawElement { name: Arc::from("draw:layer"), attrs: RawAttrs::from_pairs(std::iter::once((NAME, name)).chain(says(flags))), children: Vec::new() }
}

/// The attributes that say `flags`: none for what a layer without them is.
fn says((visible, print, protected): Flags) -> Vec<(&'static str, &'static str)> {
    let layer = NewLayer { name: String::new(), visible, print, protected };
    layer.display().map(|word| (DISPLAY, word)).into_iter().chain(protected.then_some((PROTECTED, "true"))).collect()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/layers/own_set/tests.rs"]
mod tests;
