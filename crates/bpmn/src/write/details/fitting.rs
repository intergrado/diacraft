//! What of the details in an entry may stand on an element of the file at all.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_container::xml::{El, Node, write_element};

use super::detail::{Detail, What};
use super::inner::{Around, Walk, is_of_model, names, word};
use crate::limits::KeepLimits;
use crate::model::{Measure, measure};
use crate::names::{INSTANCE, MODEL, Names, declared};
use crate::schema::{Child, Element, Form, Is, element, test_within};
use crate::write::ids::{MOST_CHARS, is_id};
use crate::write::settings::{before_colons, cost, declared_bytes, is_sound, is_value, may_declare};

/// The attribute that says of which type an element is, as the file names it.
pub(super) const TYPE: &str = "xsi:type";

/// The children that a drawing says too, and that an entry holds in the richer form that the file had.
const RICHER: [&str; 3] = ["documentation", "script", "text"];

/// The children of the root that are no root elements.
const AT_THE_ROOT: [&str; 3] = ["extension", "import", "relationship"];

/// What of one part may stand on an element of one name.
#[derive(Default)]
pub(super) struct Fitting<'a> {
    pub(super) details: Vec<Detail<'a>>,
    /// The id that the element had, when the drawing has no row for it.
    pub(super) id: Option<&'a str>,
    /// Whether something of the part is not among them.
    pub(super) lacks: bool,
}

/// Where a part goes, and what it is held against.
#[derive(Clone, Copy)]
pub(super) struct Spot<'a, 'l> {
    /// The local name of the element that it goes back on, and what the schema says of that.
    pub(super) name: &'static str,
    pub(super) element: &'static Element,
    /// The namespace of the file's own elements.
    pub(super) target: &'a str,
    pub(super) limits: &'l KeepLimits,
}

impl<'a> Fitting<'a> {
    /// What of `details` may stand on the element that `spot` is.
    pub(super) fn of(details: &'a El, spot: &Spot<'a, '_>) -> Fitting<'a> {
        let mut fitting = Fitting::default();
        fitting.attributes(details, spot);
        for (number, node) in details.children.iter().enumerate() {
            match node {
                Node::El(el) => match child(el, number, node, spot) {
                    Some(detail) => fitting.details.push(detail),
                    None => fitting.lacks = true,
                },
                Node::Text(text) | Node::CData(text) => fitting.lacks |= !text.trim().is_empty(),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
        fitting
    }

    fn attributes(&mut self, details: &'a El, spot: &Spot<'a, '_>) {
        let mut names = names();
        names.enter(details);
        let mut seen = HashSet::new();
        for (name, value) in details.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
            if name == "id" && is_id(value, MOST_CHARS) {
                self.id = Some(value);
                continue;
            }
            match attribute((name, value), &mut names, spot).filter(|_| seen.insert(name.as_str())) {
                Some(detail) => self.details.push(detail),
                None => self.lacks = true,
            }
        }
        // An expression that names a type is a formal one.
        let is_typed = seen.contains("evaluatesToTypeRef");
        let before = self.details.len();
        self.details.retain(|detail| !(is_typed && matches!(detail.what, What::Attribute { name: TYPE, .. })));
        self.lacks |= self.details.len() < before;
    }
}

/// The attribute `name`, when the element has one that is a detail and its value is of the right form. `names` holds the declarations it came with.
fn attribute<'a>((name, value): (&'a str, &'a str), names: &mut Names<'a>, spot: &Spot<'a, '_>) -> Option<Detail<'a>> {
    let size = Measure::of_attribute(name, value, spot.limits).ok().filter(|_| is_value(value))?;
    let needs = needs(value, names)?;
    let declared = needs.iter().map(|(prefix, uri)| prefix.len().saturating_add(uri.len())).fold(0, usize::saturating_add);
    let detail = |what, walk| Detail { what, size, cost: cost(size, declared), needs, walk };
    if name.contains(':') {
        // The one that says that a condition is of the plain type.
        let is_type = names.expand(name, true) == Some((INSTANCE, "type")) && spot.name == "conditionExpression";
        let is_plain = is_type && names.expand(value.trim(), false) == Some((MODEL, "tExpression"));
        return is_plain.then(|| detail(What::Attribute { name: TYPE, value: "bpmn:tExpression", form: Form::Text }, Walk::default()));
    }
    let known = spot.element.detail(name).filter(|known| known.form.fits(value))?;
    let mut around = Around { names, target: spot.target };
    let words = word(known.form, false, Cow::Borrowed(value), &mut around, (None, Some(known.name)))?;
    let walk = Walk { inner: Vec::new(), words: words.into_iter().collect() };
    Some(detail(What::Attribute { name: known.name, value, form: known.form }, walk))
}

/// The prefixes that `value` holds, each once with what `names` lets it stand for. `None` when nothing in a file may declare one of them, or the default namespace round it.
fn needs<'a>(value: &'a str, names: &mut Names<'a>) -> Option<Vec<(&'a str, &'a str)>> {
    if names.binding("").is_some_and(|uri| !may_declare("", uri)) {
        return None;
    }
    let (mut needs, mut seen) = (Vec::new(), HashSet::new());
    for word in before_colons(value).filter(|word| seen.insert(*word)) {
        if let Some(uri) = names.binding(word) {
            needs.push((word, uri));
        }
    }
    needs.iter().all(|(prefix, uri)| may_declare(prefix, uri)).then_some(needs)
}

/// The child `el` of a part's details, which is `node`, when it may stand in the element and is one of the schema to its last child.
fn child<'a>(el: &'a El, number: usize, node: &'a Node, spot: &Spot<'a, '_>) -> Option<Detail<'a>> {
    if !is_of_model(el) {
        return None;
    }
    let (at, place) = spot.element.child(el.local())?;
    let is_detail = spot.element.detail_child(el.local()).is_some() && (spot.name != "definitions" || AT_THE_ROOT.contains(&el.local()));
    // A data object that nothing refers to is one, for no diagram could show it.
    if !is_detail && !RICHER.contains(&el.local()) && el.local() != "dataObject" {
        return None;
    }
    whole(el, node, (at, place), number, spot)
}

/// The root element `el`, which is `node` and the only thing in its entry, when it is one of a kind that a detail may lead to.
pub(super) fn root<'a>(el: &'a El, node: &'a Node, number: usize, target: &'a str, limits: &KeepLimits) -> Option<Detail<'a>> {
    let element = element("definitions")?;
    if !is_of_model(el) || AT_THE_ROOT.contains(&el.local()) {
        return None;
    }
    let (at, place) = element.child(el.local()).filter(|(_, place)| place.is == Is::Detail)?;
    whole(el, node, (at, place), number, &Spot { name: element.name, element, target, limits })
}

/// The element `el`, which is `node`, with all it holds, when it is one of the schema at `place` to its last child.
fn whole<'a>(el: &'a El, node: &'a Node, (at, place): (usize, &'static Child), number: usize, spot: &Spot<'a, '_>) -> Option<Detail<'a>> {
    // It is measured before anything walks through it.
    let size = measure(node, spot.limits).ok()?;
    let mut names = names();
    if !is_sound(el, &mut names) || write_element(&mut Vec::new(), el).is_err() || test_within(el, place, &mut names).is_err() {
        return None;
    }
    let walk = Walk::of(el, (at, place), &mut Around { names: &mut names, target: spot.target })?;
    let has_fit_ids = walk.inner.iter().filter_map(|inner| inner.el.attr("id")).all(|id| is_id(id, MOST_CHARS));
    let cost = cost(size, declared_bytes(el));
    has_fit_ids.then_some(Detail { what: What::Child { el, number, at, place }, size, cost, needs: Vec::new(), walk })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/details/fitting/tests.rs"]
mod tests;
