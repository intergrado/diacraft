//! The test that XML and its namespaces allow what a setting says. A drawing is as hostile as a file, and what is written has to open again.

use diacraft_container::xml::{El, escape, first_bad_char, is_name};

use crate::limits::MAX_ATTRIBUTE_BYTES;
use crate::names::{Names, XML, declared};

/// The namespace of `xmlns` itself, which nothing may declare.
const DECLARATIONS: &str = "http://www.w3.org/2000/xmlns/";

/// Whether every name, every value and every declaration in the element `el` may stand in a file. `names` holds what is in scope round it. The texts, the comments and the instructions are
/// tested as they are written. The element is no deeper than a setting may be, which bounds the calls.
pub(in crate::write) fn is_sound<'a>(el: &'a El, names: &mut Names<'a>) -> bool {
    names.enter(el);
    let is_sound = is_known(&el.name, names) && are_sound(&el.attrs, names) && el.elements().all(|child| is_sound(child, names));
    names.leave(el);
    is_sound
}

/// The prefix and the local name of `name`, both of which are XML names. An empty prefix is none.
pub(super) fn qualified(name: &str) -> Option<(&str, &str)> {
    let (prefix, local) = name.split_once(':').unwrap_or(("", name));
    (is_plain(local) && (prefix != "xmlns" && is_plain(prefix) || prefix.is_empty() && !name.starts_with(':'))).then_some((prefix, local))
}

/// Whether an element may declare that `prefix` stands for `uri`. An empty prefix is the default namespace, which alone may be none.
pub(in crate::write) fn may_declare(prefix: &str, uri: &str) -> bool {
    if prefix == "xml" || uri == XML {
        return prefix == "xml" && uri == XML;
    }
    let is_prefix = if prefix.is_empty() { true } else { prefix != "xmlns" && is_plain(prefix) && !uri.is_empty() };
    is_prefix && uri != DECLARATIONS && is_value(uri)
}

/// Whether `value` may be the value of an attribute, as long as the reader takes one.
pub(in crate::write) fn is_value(value: &str) -> bool {
    first_bad_char(value).is_none() && escaped_bytes(value) <= MAX_ATTRIBUTE_BYTES
}

/// How many bytes `value` takes as the value of an attribute.
pub(super) fn escaped_bytes(value: &str) -> usize {
    value.chars().map(escape::attribute_char_len).fold(0, usize::saturating_add)
}

fn is_plain(name: &str) -> bool {
    !name.contains(':') && name.len() <= MAX_ATTRIBUTE_BYTES && is_name(name)
}

/// Whether `name`, an element's or an attribute's, has a prefix that is declared here, or none.
fn is_known(name: &str, names: &mut Names<'_>) -> bool {
    qualified(name).is_some_and(|(prefix, _)| prefix.is_empty() || prefix == "xml" || names.binding(prefix).is_some())
}

/// Whether the attributes of an element, its declarations among them, may stand on it together: no two have one name in one namespace.
fn are_sound<'a>(attributes: &'a [(String, String)], names: &mut Names<'a>) -> bool {
    let mut seen: Vec<(&str, &str)> = Vec::new();
    for (name, value) in attributes {
        let (is_allowed, known) = match declared(name) {
            Some(prefix) => (may_declare(prefix, value), Some((DECLARATIONS, prefix))),
            None => (is_known(name, names) && is_value(value), names.expand(name, true)),
        };
        if !is_allowed {
            return false;
        }
        seen.extend(known);
    }
    seen.sort_unstable();
    seen.windows(2).all(|pair| pair.first() != pair.last())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/bpmn/src/write/settings/sound/tests.rs"]
mod tests;
