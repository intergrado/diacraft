//! Whether the default graphic style of a saved file is the one that the drawing holds with no more than what a save into a file of an older program states in it.

use diacraft_doc::{RawAttrs, RawElement, RawNode, local_name};

use super::{Statement, property, property_kind};
use crate::ns::FO;

/// Whether `found`, a style of a file that was saved, is `kept`, **the default graphic style that the drawing was read with, and states beside what that says no more than a save states for a file of an older
/// program**: black letters and words on one line, each on the first properties of its kind, or on properties of their own where the style had none of the kind. A style that says a
/// colour of letters, the window's colour or a wrap option itself is given no other, so one of these in `found` is a difference, and so is anything else that is not as it was.
pub fn is_default_style_as_stated(kept: &RawElement, found: &RawElement) -> bool {
    let is_graphic = kept.attrs.iter().any(|(name, value)| local_name(name) == "family" && value == "graphic");
    if local_name(&kept.name) != "default-style" || !is_graphic || kept.name != found.name || kept.attrs != found.attrs {
        return false;
    }
    let mut open: Vec<Statement> = [Statement::NoWrap, Statement::BlackLetters].into_iter().filter(|statement| !says(kept, *statement)).collect();
    let mut left = kept.children.iter().peekable();
    for child in &found.children {
        let kind = element(child).map(|el| local_name(&el.name)).unwrap_or_default();
        let statement = open.iter().copied().find(|statement| property_kind(*statement) == kind);
        // (Only the first properties of a kind are given a statement.)
        open.retain(|open| Some(*open) != statement);
        if left.next_if_eq(&child).is_some() {
            continue;
        }
        let (Some(statement), Some(now)) = (statement, element(child)) else { return false };
        let stands = properties(kept, statement).next().is_some();
        let was = if stands { left.next().and_then(element) } else { None };
        let as_it_was = match was {
            Some(was) => was.name == now.name && was.children == now.children && states(kept, &was.attrs, &now.attrs, statement),
            None => !stands && now.children.is_empty() && states(kept, &RawAttrs::new(), &now.attrs, statement),
        };
        if !as_it_was {
            return false;
        }
    }
    left.next().is_none()
}

/// Whether the style says by itself what `statement` is of.
fn says(style: &RawElement, statement: Statement) -> bool {
    let (said, _) = property(statement);
    properties(style, statement).flat_map(|properties| properties.attrs.iter()).any(|(name, value)| {
        let name = local_name(name);
        name == said || (statement == Statement::BlackLetters && name == "use-window-font-color" && value == "true")
    })
}

/// Whether the attributes `now` of an element of `style` are `was` and, after them, the one that `statement` writes: under the prefix `fo`, where neither the element nor the style gives that to another
/// namespace, or under one that is declared for it on the same element.
fn states(style: &RawElement, was: &RawAttrs, now: &RawAttrs, statement: Statement) -> bool {
    let mut more = now.iter();
    if !was.iter().all(|attribute| more.next() == Some(attribute)) {
        return false;
    }
    let (local, value) = property(statement);
    let (Some(first), second, None) = (more.next(), more.next(), more.next()) else { return false };
    let (declared, said) = match second {
        Some(said) => match first.0.strip_prefix("xmlns:").filter(|_| first.1 == FO) {
            Some(prefix) => (prefix, said),
            None => return false,
        },
        None if [was, &style.attrs].iter().any(|attrs| attrs.get("xmlns:fo").is_some_and(|uri| uri != FO)) => return false,
        None => ("fo", first),
    };
    said.0.split_once(':') == Some((declared, local)) && said.1 == value
}

/// The properties elements of `style` of the kind that `statement` is made in.
fn properties(style: &RawElement, statement: Statement) -> impl Iterator<Item = &RawElement> {
    style.children.iter().filter_map(element).filter(move |el| local_name(&el.name) == property_kind(statement))
}

fn element(node: &RawNode) -> Option<&RawElement> {
    match node {
        RawNode::Element(el) => Some(el),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/bookkeeping/older_lines/stated/tests.rs"]
mod tests;
