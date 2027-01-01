//! Each setting and each technical detail of a part by itself, in a form that two have in common exactly when [`same`](super::same()) says that they are the same.

use std::fmt::Write as _;

use diacraft_container::xml::El;

use super::same::{Piece, pieces};
use super::strip::{is_extensions, is_of_another_program};
use super::{Part, Spaces};
use crate::names::{Colored, Holder, MODEL, Names, XML, declared, is_extension, is_foreign};
use crate::notes::space_case;

/// One setting: a foreign attribute or a foreign element of a part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Single<'a> {
    /// Its namespace as a note names it, "no namespace" for none.
    pub space: &'a str,
    /// The setting as it is compared. It holds the number of a namespace, so two forms are compared when they were made with one [`Spaces`].
    pub form: String,
}

/// One technical detail: an attribute or a child of a part's details.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailForm<'a> {
    /// The name of the attribute, or the local name of the child.
    pub name: &'a str,
    /// The detail as it is compared, made as [`Single::form`] is.
    pub form: String,
    /// The child, or `None` for an attribute.
    pub child: Option<&'a El>,
}

/// An attribute by the number of its namespace, its local name, its value and the namespace.
type Numbered<'a> = (usize, &'a str, &'a str, &'a str);

/// The settings of `part`, each by itself: its attributes and its elements, without the comments beside them. What stands under the prefix `xml` is no program's and is left out.
pub fn singles<'a>(part: &'a Part, spaces: &mut Spaces<'a>) -> Vec<Single<'a>> {
    let mut names = Names::default();
    names.declare(&part.attributes);
    let mut found: Vec<Single<'a>> = numbered(&part.attributes, &mut names, spaces, false)
        .into_iter()
        .filter(|(.., space)| *space != XML)
        .map(|attribute| {
            let mut form = String::from("A");
            write_attribute(&mut form, attribute);
            Single { space: space_case(attribute.3), form }
        })
        .collect();
    let mut names = Names::default();
    for piece in pieces(&part.content) {
        if let Piece::El(el) = piece {
            let mut form = String::new();
            let space = element(el, &mut names, spaces, &mut form, false);
            found.push(Single { space: space_case(space), form });
        }
    }
    found
}

/// Each technical detail of `part`, the attributes that are details and then the children that are, each by itself. What other programs keep in one is no part of it: that is a setting, which
/// [`singles_within`] gives.
pub fn detail_forms<'a>(part: &'a Part, spaces: &mut Spaces<'a>) -> Vec<DetailForm<'a>> {
    let Some(details) = &part.details else { return Vec::new() };
    let mut names = Names::default();
    names.declare(&details.attrs);
    let mut found: Vec<DetailForm<'a>> = Vec::new();
    for (name, value) in details.attrs.iter().filter(|(name, _)| declared(name).is_none() && !is_of_another_program(name)) {
        let (space, local) = names.expand(name, true).unwrap_or(("", name.as_str()));
        let mut form = String::from("A");
        write_attribute(&mut form, (spaces.number(space), local, value.as_str(), space));
        found.push(DetailForm { name: name.as_str(), form, child: None });
    }
    for child in details.elements().filter(|child| !is_extensions(child)) {
        let mut form = String::new();
        element(child, &mut names, spaces, &mut form, true);
        found.push(DetailForm { name: child.local(), form, child: Some(child) });
    }
    found
}

/// The settings that stand inside the technical details of `part`, each by itself, with the path to it from the details, in the order of the file.
pub fn singles_within<'a>(part: &'a Part, spaces: &mut Spaces<'a>) -> Vec<Single<'a>> {
    let mut found = Vec::new();
    if let Some(details) = &part.details {
        within(details, &mut Names::default(), spaces, 0, &mut found);
    }
    found
}

/// Adds the settings in `el`, a holder of details or an element of the model in one, whose declarations are not in scope yet. `from` is the number of the path to what holds `el`. It is no
/// deeper than the limit of a detail.
fn within<'a>(el: &'a El, names: &mut Names<'a>, spaces: &mut Spaces<'a>, from: usize, found: &mut Vec<Single<'a>>) {
    names.enter(el);
    // A form holds the number of the path, so that a long path is not copied into each of thousands of settings.
    let here = spaces.step(from, el.local());
    let start = |kind: Option<char>| {
        let mut form = String::new();
        put(&mut form, &here.to_string());
        form.extend(kind);
        form
    };
    for (name, value) in el.attrs.iter().filter(|(name, _)| declared(name).is_none()) {
        let other = names.expand(name, true).filter(|(space, _)| ![XML, ""].contains(space));
        let is_setting = |(space, local): &(&str, &str)| is_foreign(space, Holder::Attribute { on: Colored::Nothing, name: local, value });
        if let Some((space, local)) = other.filter(is_setting) {
            let mut form = start(Some('A'));
            write_attribute(&mut form, (spaces.number(space), local, value.as_str(), space));
            found.push(Single { space: space_case(space), form });
        }
    }
    let is_extension = is_extension(names.space(el), el.local());
    for child in el.elements() {
        names.enter(child);
        let space = names.expand(&child.name, false).map_or("", |(space, _)| space);
        names.leave(child);
        if space == MODEL {
            within(child, names, spaces, here, found);
        } else if is_extension {
            let mut form = start(None);
            element(child, names, spaces, &mut form, false);
            found.push(Single { space: space_case(space), form });
        }
    }
    names.leave(el);
}

/// The attributes of `written` that are no declarations, without those of other programs when `is_stripped`. One whose prefix stands for nothing is known by its whole name, which no other
/// has.
fn numbered<'a>(written: &'a [(String, String)], names: &mut Names<'a>, spaces: &mut Spaces<'a>, is_stripped: bool) -> Vec<Numbered<'a>> {
    let mut found = Vec::new();
    for (name, value) in written.iter().filter(|(name, _)| declared(name).is_none() && !(is_stripped && is_of_another_program(name))) {
        let (space, local) = names.expand(name, true).unwrap_or(("", name.as_str()));
        found.push((spaces.number(space), local, value.as_str(), space));
    }
    found
}

/// Writes `el`, whose declarations are not in scope yet, into `form`, without what other programs have in the elements of the model when `is_stripped`. → its namespace. It is no deeper than
/// its limit.
fn element<'a>(el: &'a El, names: &mut Names<'a>, spaces: &mut Spaces<'a>, form: &mut String, is_stripped: bool) -> &'a str {
    names.enter(el);
    let (space, local) = names.expand(&el.name, false).unwrap_or(("", el.name.as_str()));
    form.push('E');
    put(form, &spaces.number(space).to_string());
    put(form, local);
    let is_of_the_model = is_stripped && el.name.starts_with("bpmn:");
    let mut attributes = numbered(&el.attrs, names, spaces, is_of_the_model);
    // A set: by the number first, so that no address is read to order them.
    attributes.sort_unstable_by_key(|(number, local, value, _)| (*number, *local, *value));
    put(form, &attributes.len().to_string());
    attributes.into_iter().for_each(|attribute| write_attribute(form, attribute));
    let mut children = pieces(&el.children);
    if is_of_the_model {
        children.retain(|child| !matches!(child, Piece::El(child) if is_extensions(child)));
    }
    put(form, &children.len().to_string());
    for child in children {
        match child {
            Piece::El(child) => {
                element(child, names, spaces, form, is_stripped);
            }
            Piece::Text(text) => {
                form.push('T');
                put(form, &text);
            }
            Piece::Comment(text) => {
                form.push('C');
                put(form, text);
            }
            Piece::Pi(target, data) => {
                form.push('P');
                put(form, target);
                put(form, data);
            }
        }
    }
    names.leave(el);
    space
}

fn write_attribute(form: &mut String, (number, local, value, _): Numbered<'_>) {
    put(form, &number.to_string());
    put(form, local);
    put(form, value);
}

/// Writes `field` into `form` with its length before it, so that no two lists of fields give one text.
fn put(form: &mut String, field: &str) {
    // Writing into a text cannot fail.
    let _ = write!(form, "{}:", field.len());
    form.push_str(field);
}
