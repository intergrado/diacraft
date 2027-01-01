//! Whether an element has the form that the schema asks for, to its last child.
//!
//! **An element of a drawing is as hostile as one of a file.** The walk keeps a list of what is still to look at and never calls itself, looks at each child once, and stops at the first fault.
//! What is wrong is told by its kind alone, for a value may be a secret.

mod order;

use diacraft_container::xml::{El, Node};

use super::form::BLANKS;
use super::{Child, Content, Element, Holds};
use crate::names::{Holder, INSTANCE, MODEL, Names, declared, is_foreign};
use order::Order;

/// Why an element is not one of BPMN.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unfit {
    /// It has an attribute that it may not have.
    Attribute,
    /// A value has not the form of its type.
    Value,
    /// An attribute or a child that it must have is not there.
    Missing,
    /// It has a child that may not stand in it, or not beside another.
    Child,
    /// A child stands behind one that it must stand before.
    Order,
    /// There are more of a child than may stand there.
    Many,
    /// It has a text where none may stand.
    Text,
    /// It says that it is of a type that is none, or none that may stand there.
    Type,
}

/// What the walk does next.
enum Step<'a> {
    Into(&'a El, &'static Element),
    /// Takes the declarations of the element out of scope: all in it is looked at.
    OutOf(&'a El),
}

/// Tests `el`, which carries every declaration that it needs, against what the table says of `element`. The settings of other programs in it are passed over, and an address and a text may be
/// anything.
///
/// # Errors
/// The first fault that is found.
pub fn test(el: &El, element: &'static Element) -> Result<(), Unfit> {
    walk(el, element, &mut Names::default())
}

/// Tests `el`, which carries every declaration that it needs, as a child at `place`, where it may be a value alone.
///
/// # Errors
/// The first fault that is found.
pub fn test_child(el: &El, place: &Child) -> Result<(), Unfit> {
    test_within(el, place, &mut Names::default())
}

/// Tests `el`, a child at `place` of an element whose declarations `names` has in scope.
pub(crate) fn test_within<'a>(el: &'a El, place: &Child, names: &mut Names<'a>) -> Result<(), Unfit> {
    match place.element(el.local()) {
        Some(element) => walk(el, element, names),
        None => value(el, place),
    }
}

/// Walks `el` and what is in it. When it is done `names` has in scope what it had before.
fn walk<'a>(el: &'a El, element: &'static Element, names: &mut Names<'a>) -> Result<(), Unfit> {
    let mut steps = vec![Step::Into(el, element)];
    let mut found = Ok(());
    while let Some(step) = steps.pop() {
        match step {
            Step::OutOf(el) => names.leave(el),
            Step::Into(..) if found.is_err() => {}
            Step::Into(el, element) => {
                names.enter(el);
                steps.push(Step::OutOf(el));
                found = one(el, element, names, &mut steps);
            }
        }
    }
    found
}

/// Tests `el` itself, whose declarations are in scope, and adds the elements in it to `steps`.
fn one<'a>(el: &'a El, element: &'static Element, names: &mut Names<'a>, steps: &mut Vec<Step<'a>>) -> Result<(), Unfit> {
    let element = own_type(el, element, names)?;
    attributes(el, element, names)?;
    let mut order = Order::of(element);
    let mut held = 0_usize;
    for node in &el.children {
        match node {
            Node::El(child) => {
                held = held.saturating_add(1);
                // The words of a person may have one element among them, whatever it is.
                if element.content == Content::Words && held > 1 {
                    return Err(Unfit::Many);
                }
                inner(child, element, &mut order, names, steps)?;
            }
            Node::Text(text) | Node::CData(text) if element.content == Content::Nothing && !text.trim_matches(BLANKS).is_empty() => {
                return Err(Unfit::Text);
            }
            Node::Text(_) | Node::CData(_) | Node::Comment(_) | Node::Pi { .. } => {}
        }
    }
    order.end()
}

/// Tests that `child` may stand in `element`, after what `order` has seen, and adds it to `steps` when it is more than a value.
fn inner<'a>(child: &'a El, element: &Element, order: &mut Order, names: &mut Names<'a>, steps: &mut Vec<Step<'a>>) -> Result<(), Unfit> {
    let uri = space(child, names);
    match element.content {
        Content::Words if uri == MODEL => steps.push(Step::Into(child, super::element(child.local()).ok_or(Unfit::Child)?)),
        Content::Settings if uri == MODEL => return Err(Unfit::Child),
        Content::Words | Content::Settings => {}
        Content::Nothing | Content::Texts if uri == MODEL => {
            let place = order.take(child.local())?;
            match place.element(child.local()) {
                Some(element) => steps.push(Step::Into(child, element)),
                None => value(child, place)?,
            }
        }
        Content::Nothing | Content::Texts if is_foreign(uri, Holder::Element) => {}
        Content::Nothing | Content::Texts => return Err(Unfit::Child),
    }
    Ok(())
}

/// The namespace of `child`, whose own declarations are not in scope yet.
fn space<'a>(child: &'a El, names: &mut Names<'a>) -> &'a str {
    names.enter(child);
    let uri = names.expand(&child.name, false).map_or("", |(uri, _)| uri);
    names.leave(child);
    uri
}

/// What the table says of the type that `el`, whose declarations are in scope, says it is of, which may be any that extends the one of `element`. An element that says none is of the type of
/// `element`.
pub(crate) fn own_type<'a>(el: &'a El, element: &'static Element, names: &mut Names<'a>) -> Result<&'static Element, Unfit> {
    let said = el.attrs.iter().find(|(name, _)| name.contains(':') && names.expand(name, true) == Some((INSTANCE, "type")));
    let own = match said {
        None => element,
        Some((_, said)) => named(said.trim_matches(BLANKS), names).filter(|own| own.extends(element)).ok_or(Unfit::Type)?,
    };
    if own.is_abstract() { Err(Unfit::Type) } else { Ok(own) }
}

/// The element whose type is called `said`. The schema calls a type after the element, but for two.
fn named(said: &str, names: &mut Names<'_>) -> Option<&'static Element> {
    let (_, local) = names.expand(said, false).filter(|(uri, _)| *uri == MODEL)?;
    match local {
        "tInputOutputBinding" => super::element("ioBinding"),
        "tInputOutputSpecification" => super::element("ioSpecification"),
        _ => {
            let mut rest = local.strip_prefix('t')?.chars();
            let first = rest.next().filter(char::is_ascii_uppercase)?;
            super::element(&format!("{}{}", first.to_ascii_lowercase(), rest.as_str()))
        }
    }
}

/// Tests the attributes of `el`. The schema lets one of any other namespace stand, and none of its own with a prefix.
fn attributes<'a>(el: &'a El, element: &Element, names: &mut Names<'a>) -> Result<(), Unfit> {
    for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
        if name.contains(':') {
            if names.expand(name, true).is_some_and(|(uri, _)| uri == MODEL) {
                return Err(Unfit::Attribute);
            }
        } else if !element.attribute(name).ok_or(Unfit::Attribute)?.form.fits(value) {
            return Err(Unfit::Value);
        }
    }
    if has_all(el, element) { Ok(()) } else { Err(Unfit::Missing) }
}

/// Whether `el` has each attribute that `element` must have.
fn has_all(el: &El, element: &Element) -> bool {
    element.attributes().filter(|attribute| attribute.is_required).all(|attribute| el.attr(attribute.name).is_some())
}

/// Whether `el`, a copy of an element that had the form of `element`, still has all that the schema asks for, once references that name nothing were taken out of it. Its children were tested
/// before they came into it.
pub(crate) fn is_whole(el: &El, element: &'static Element) -> bool {
    if !matches!(element.content, Content::Nothing | Content::Texts) {
        return true;
    }
    let mut order = Order::of(element);
    has_all(el, element) && el.elements().all(|child| order.take(child.local()).is_ok()) && order.end().is_ok()
}

/// Tests `el`, which is a value alone: it has no attribute of its own, no element in it, and a text of the form that `place` asks for.
fn value(el: &El, place: &Child) -> Result<(), Unfit> {
    let Holds::Value(form) = place.holds else { return Err(Unfit::Child) };
    if el.attrs.iter().any(|(name, _)| !name.contains(':') && declared(name).is_none()) {
        return Err(Unfit::Attribute);
    }
    if el.elements().next().is_some() {
        return Err(Unfit::Child);
    }
    if form.fits(&el.text()) { Ok(()) } else { Err(Unfit::Value) }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/bpmn/src/schema/fit/tests.rs"]
mod tests;
