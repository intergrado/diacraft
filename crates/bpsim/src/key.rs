//! How an entry names its element in a drawing: `p0.s2`, `p0`, `r1` and `p0.s2.r1`.

use std::fmt;

/// The element an entry of a drawing belongs to. Pages and shapes go by their `ID`, resources by their number in the drawing's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Key {
    /// A shape of a page: an event, an activity, a gateway, a flow, or a pool's frame, which stands for its process.
    Shape { page: u32, id: u32 },
    /// The process a page shows outside every pool.
    Page(u32),
    /// A resource.
    Resource(u32),
    /// What a resource does for an activity: a selection stands on it.
    Role { page: u32, id: u32, resource: u32 },
}

impl Key {
    /// The key `text` is, blanks at its ends aside. A number with a leading zero or a sign, or one past `u32`, makes it none.
    pub fn read(text: &str) -> Option<Key> {
        let mut parts = crate::number::trimmed(text).split('.');
        let first = parts.next()?;
        if let Some(number) = first.strip_prefix('r') {
            return if parts.next().is_none() { counted(number).map(Key::Resource) } else { None };
        }
        let page = counted(first.strip_prefix('p')?)?;
        let Some(shape) = parts.next() else { return Some(Key::Page(page)) };
        let id = counted(shape.strip_prefix('s')?)?;
        let Some(role) = parts.next() else { return Some(Key::Shape { page, id }) };
        let resource = counted(role.strip_prefix('r')?)?;
        if parts.next().is_none() { Some(Key::Role { page, id, resource }) } else { None }
    }

    /// The number of the resource that a selection of a drawing names by `name`.
    pub(crate) fn resource(name: &str) -> Option<u32> {
        counted(name.strip_prefix('r')?)
    }
}

impl fmt::Display for Key {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Key::Shape { page, id } => write!(out, "p{page}.s{id}"),
            Key::Page(page) => write!(out, "p{page}"),
            Key::Resource(resource) => write!(out, "r{resource}"),
            Key::Role { page, id, resource } => write!(out, "p{page}.s{id}.r{resource}"),
        }
    }
}

/// The number `digits` says in its one spelling.
fn counted(digits: &str) -> Option<u32> {
    let plain = digits.bytes().all(|byte| byte.is_ascii_digit()) && (digits == "0" || !digits.starts_with('0'));
    if plain { digits.parse().ok() } else { None }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpsim/src/key/tests.rs"]
mod tests;
