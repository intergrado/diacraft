//! What is left of an entry once one of the two things that it may hold is taken out of it: the settings of other programs, or the technical details. What an entry holds is told by
//! the same test.

use std::sync::Arc;

use diacraft_bpmn::model::{Of, strip_settings};
use diacraft_container::xml::El;
use diacraft_doc::{RawAttrs, RawElement, RawNode};
use diacraft_sheetxml::passthrough::{all_attrs, to_tree};

use super::entry::{ATTRIBUTES, BESIDE, CONTENT, DETAILS, KEY, KIND, OF, PART, PLACE, WAS, is_called, kept};
use super::named::{LEADS, LEADS_TO};

/// `entry`, which stands in the elements `around`, the outermost first, without the settings of other programs, those inside its details too. `None` when nothing is left of it.
pub(super) fn without_settings(entry: &RawElement, around: &[&RawElement]) -> Option<RawElement> {
    rebuilt(entry, around, |child, around| {
        if !is_called(child, PART, around) {
            return Some(child.clone());
        }
        let around: Vec<&RawElement> = around.iter().copied().chain([child]).collect();
        let children = child.children.iter().filter_map(|node| match node {
            RawNode::Element(el) if is_called(el, ATTRIBUTES, &around) || is_called(el, CONTENT, &around) => None,
            RawNode::Element(el) if is_called(el, DETAILS, &around) => stripped(el).map(RawNode::Element),
            other => Some(other.clone()),
        });
        said(RawElement { name: Arc::clone(&child.name), attrs: child.attrs.clone(), children: children.collect() })
    })
}

/// The same without the technical details: every `details`, `was`, `beside` and `names`, and the entries of root elements.
pub(super) fn without_details(entry: &RawElement, around: &[&RawElement]) -> Option<RawElement> {
    rebuilt(entry, around, |child, around| {
        if is_called(child, LEADS, around) {
            return None;
        }
        if !is_called(child, PART, around) {
            return Some(child.clone());
        }
        if child.attrs.get(OF) == Some(Of::Root.word()) {
            return None;
        }
        let around: Vec<&RawElement> = around.iter().copied().chain([child]).collect();
        let children = child.children.iter().filter(|node| !matches!(node, RawNode::Element(el) if is_called(el, DETAILS, &around)));
        let attrs = RawAttrs::from_pairs(child.attrs.iter().filter(|(name, _)| ![WAS, BESIDE].contains(name)));
        said(RawElement { name: Arc::clone(&child.name), attrs, children: children.cloned().collect() })
    })
}

/// `entry` without the `names` that lead to one of the entries `gone`. `None` when nothing is left of it.
pub(super) fn without_names_to(entry: &RawElement, around: &[&RawElement], is_gone: impl Fn(&str) -> bool) -> Option<RawElement> {
    rebuilt(entry, around, |child, around| {
        let is_lost = is_called(child, LEADS, around) && child.attrs.get(LEADS_TO).is_some_and(&is_gone);
        (!is_lost).then(|| child.clone())
    })
}

/// Whether the `details` element `held` has something of another program in it.
pub(super) fn has_settings_within(held: &RawElement) -> bool {
    let tree = to_tree(held);
    let mut less = tree.clone();
    strip_settings(&mut less);
    less != tree
}

/// Whether the `details` element `held` has a detail: something that is left when what other programs have is taken out.
pub(super) fn has_details_within(held: &RawElement) -> bool {
    let mut tree = to_tree(held);
    strip_settings(&mut tree);
    says_something(&tree)
}

/// The `details` element `held` without what other programs have in it. `None` when nothing is left of it.
fn stripped(held: &RawElement) -> Option<RawElement> {
    if !has_settings_within(held) {
        return Some(held.clone());
    }
    let mut tree = to_tree(held);
    strip_settings(&mut tree);
    says_something(&tree).then(|| RawElement { name: Arc::clone(&held.name), attrs: all_attrs(&tree), children: kept(&tree.children) })
}

/// Whether `details` says more than which prefixes are which.
fn says_something(details: &El) -> bool {
    details.attrs.iter().any(|(name, _)| !is_declaration(name)) || details.elements().next().is_some()
}

/// `entry`, each element in it as `of_child` makes it, which is told where the element stands. `None` when the entry then says no more than its key.
fn rebuilt(entry: &RawElement, around: &[&RawElement], of_child: impl Fn(&RawElement, &[&RawElement]) -> Option<RawElement>) -> Option<RawElement> {
    let around: Vec<&RawElement> = around.iter().copied().chain([entry]).collect();
    let children = entry.children.iter().filter_map(|node| match node {
        RawNode::Element(el) => of_child(el, &around).map(RawNode::Element),
        other => Some(other.clone()),
    });
    let less = RawElement { name: Arc::clone(&entry.name), attrs: entry.attrs.clone(), children: children.collect() };
    (!is_bare(&less, &[KEY])).then_some(less)
}

/// `part` when it says more than what it stands on.
fn said(part: RawElement) -> Option<RawElement> {
    (!is_bare(&part, &[OF, PLACE, KIND])).then_some(part)
}

/// Whether `el` says nothing: no attribute but declarations and those of `naming`, and no child but blank text.
fn is_bare(el: &RawElement, naming: &[&str]) -> bool {
    let says = el.attrs.iter().any(|(name, _)| !is_declaration(name) && !naming.contains(&name));
    !says && el.children.iter().all(|node| matches!(node, RawNode::Text(text) if text.trim().is_empty()))
}

fn is_declaration(name: &str) -> bool {
    name == "xmlns" || name.starts_with("xmlns:")
}
