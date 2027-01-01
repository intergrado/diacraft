//! One entry of a scenario: where a parameter's normal value stands in it, and how it is put there and taken out.
//!
//! The functions work on any element whose children are groups of parameters, so they serve the parameters of the scenario itself too.

use crate::names::Space;
use crate::schema::{ENTRY_ORDER, REQUEST, VALUES, order_of};
use crate::tree::{Element, Node};

/// How many elements an edit put in and took out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Change {
    pub(crate) added: usize,
    pub(crate) removed: usize,
}

/// The group of a parameter, and its name in the group.
pub(crate) type Place = (&'static str, &'static str);

/// The parameters at `place` in `entry`, in the order of the file. A sound file has one at the most.
pub(crate) fn parameters(entry: &Element, place: Place) -> impl DoubleEndedIterator<Item = &Element> {
    entry.elements().filter(move |group| group.is(place.0)).flat_map(move |group| group.elements().filter(move |parameter| parameter.is(place.1)))
}

/// Whether `el`, a child of a parameter, is one of its values: one of the kinds that BPSim has. An edit takes out or replaces these and no other element.
pub(crate) fn is_value(el: &Element) -> bool {
    el.space == Space::Bpsim && VALUES.contains(&el.local())
}

/// Whether `el`, an element of BPSim in a parameter or in a group, stands there for something a run might use: all but a request. One that is no value is kept and said not to be read.
pub(crate) fn is_said(el: &Element) -> bool {
    el.space == Space::Bpsim && el.local() != REQUEST
}

/// Whether `el`, a child of a parameter, is a value that no calendar limits.
fn is_normal(el: &Element) -> bool {
    is_value(el) && el.attr("validFor").is_none()
}

/// The normal value of `parameter`: the first that no calendar limits.
pub(crate) fn normal(parameter: &Element) -> Option<&Element> {
    parameter.elements().find(|el| is_normal(el))
}

/// Puts the value that `make` gives for a prefix at `place`: instead of the normal value there, else where one belongs, with the parameter and the group it needs.
pub(crate) fn put(entry: &mut Element, place: Place, make: &dyn Fn(&str) -> Element) -> Change {
    let mut last_group = None;
    let mut found: Option<(usize, usize, bool)> = None;
    for (at, group) in entry.children.iter().enumerate() {
        let Node::Element(group) = group else { continue };
        if !group.is(place.0) {
            continue;
        }
        last_group = Some(at);
        for (inside, parameter) in group.children.iter().enumerate() {
            let Node::Element(parameter) = parameter else { continue };
            // The later value wins, so the later parameter with a normal value is the one to change, and the last of all when none has one.
            if parameter.is(place.1) && (normal(parameter).is_some() || found.is_none_or(|(_, _, has)| !has)) {
                found = Some((at, inside, normal(parameter).is_some()));
            }
        }
    }
    if let Some((at, inside, _)) = found
        && let Some(parameter) = child(entry, at).and_then(|group| child(group, inside))
    {
        return put_value(parameter, make);
    }
    if let Some(group) = last_group.and_then(|at| child(entry, at)) {
        return put_parameter(group, place.1, make);
    }
    let mut group = Element::new(entry.prefix(), place.0, &[]);
    let inside = put_parameter(&mut group, place.1, make);
    insert(entry, group, ENTRY_ORDER);
    Change { added: inside.added.saturating_add(1), removed: 0 }
}

/// [`put`] for the parameter `parameter` of `group`, which holds none of that name that has a value.
pub(crate) fn put_in_group(group: &mut Element, parameter: &str, make: &dyn Fn(&str) -> Element) -> Change {
    let at = group.children.iter().rposition(|node| matches!(node, Node::Element(el) if el.is(parameter)));
    match at.and_then(|at| child(group, at)) {
        Some(parameter) => put_value(parameter, make),
        None => put_parameter(group, parameter, make),
    }
}

/// Takes the normal value at `place` out of `entry`, and the parameter and the group that hold nothing without it. A second value that no calendar limits would become the normal one, so it goes
/// too. → how many elements went.
pub(crate) fn take(entry: &mut Element, place: Place) -> usize {
    retain(entry, place, &mut |value| !is_normal(value))
}

/// [`take`] for the parameter `parameter` of `group`, which stays.
pub(crate) fn take_in_group(group: &mut Element, parameter: &str) -> usize {
    retain_in_group(group, parameter, &mut |value| !is_normal(value))
}

/// Asks `keep` for each value at `place` in `entry`, and takes out those it does not keep with the parameter and the group that hold nothing without them. → how many elements went.
pub(crate) fn retain(entry: &mut Element, place: Place, keep: &mut dyn FnMut(&mut Element) -> bool) -> usize {
    let mut removed = 0_usize;
    entry.children.retain_mut(|node| match node {
        Node::Element(group) if group.is(place.0) => {
            let gone = retain_in_group(group, place.1, keep);
            let stays = gone == 0 || !is_bare(group);
            removed = removed.saturating_add(gone).saturating_add(usize::from(!stays));
            stays
        }
        _ => true,
    });
    removed
}

fn retain_in_group(group: &mut Element, parameter: &str, keep: &mut dyn FnMut(&mut Element) -> bool) -> usize {
    let mut removed = 0_usize;
    group.children.retain_mut(|node| match node {
        Node::Element(el) if el.is(parameter) => {
            let gone = retain_values(el, keep);
            let stays = gone == 0 || !is_bare(el);
            removed = removed.saturating_add(gone).saturating_add(usize::from(!stays));
            stays
        }
        _ => true,
    });
    removed
}

fn retain_values(parameter: &mut Element, keep: &mut dyn FnMut(&mut Element) -> bool) -> usize {
    let mut removed = 0_usize;
    parameter.children.retain_mut(|node| {
        let Node::Element(value) = node else { return true };
        let stays = !is_value(value) || keep(value);
        if !stays {
            removed = removed.saturating_add(value.count());
        }
        stays
    });
    removed
}

/// Whether an entry holds nothing, its name and its id aside.
pub(crate) fn is_spent(entry: &Element) -> bool {
    entry.is_empty() && entry.attrs.iter().all(|(name, _)| matches!(name, "elementRef" | "id"))
}

/// The element that stands at `at` in `el`.
fn child(el: &mut Element, at: usize) -> Option<&mut Element> {
    match el.children.get_mut(at) {
        Some(Node::Element(child)) => Some(child),
        _ => None,
    }
}

/// Whether `el` says nothing: it holds nothing and has no attribute.
fn is_bare(el: &Element) -> bool {
    el.is_empty() && el.attrs.is_empty()
}

/// Puts a value into `parameter`: instead of its normal value, else before its other values, else after its requests.
fn put_value(parameter: &mut Element, make: &dyn Fn(&str) -> Element) -> Change {
    let value = make(parameter.prefix());
    let added = value.count();
    let position = |wanted: &dyn Fn(&Element) -> bool| parameter.children.iter().position(|node| matches!(node, Node::Element(el) if wanted(el)));
    let (normal, first) = (position(&is_normal), position(&is_value));
    if let Some(old) = normal.and_then(|at| parameter.children.get_mut(at)) {
        let removed = if let Node::Element(old) = &*old { old.count() } else { 0 };
        *old = Node::Element(value);
        return Change { added, removed };
    }
    let after_requests =
        || parameter.children.iter().rposition(|node| matches!(node, Node::Element(el) if el.is(REQUEST))).map(|at| at.saturating_add(1));
    let at = first.or_else(after_requests).unwrap_or(parameter.children.len());
    parameter.children.insert(at, Node::Element(value));
    Change { added, removed: 0 }
}

/// Puts the parameter `parameter` with a value into `group`, at its place in the order of the schema.
fn put_parameter(group: &mut Element, parameter: &str, make: &dyn Fn(&str) -> Element) -> Change {
    let mut made = Element::new(group.prefix(), parameter, &[]);
    let inside = put_value(&mut made, make);
    let order = order_of(group.local());
    insert(group, made, order);
    Change { added: inside.added.saturating_add(1), removed: 0 }
}

/// Puts `new` into `parent` by `order`: after the last child that does not come after it, else before the first that does, else at the end.
pub(crate) fn insert(parent: &mut Element, new: Element, order: &[&str]) {
    let rank = |el: &Element| if el.space == Space::Bpsim { order.iter().position(|name| *name == el.local()) } else { None };
    let own = rank(&new);
    let ranked = |node: &Node, wanted: &dyn Fn(Option<usize>) -> bool| matches!(node, Node::Element(el) if rank(el).is_some() && wanted(rank(el)));
    let before = parent.children.iter().rposition(|node| ranked(node, &|rank| rank <= own)).map(|at| at.saturating_add(1));
    let after = || parent.children.iter().position(|node| ranked(node, &|rank| rank > own));
    let at = before.or_else(after).unwrap_or(parent.children.len());
    parent.children.insert(at, Node::Element(new));
}
