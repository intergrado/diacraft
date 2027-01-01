//! Giving the instances of a renamed master its new name.
//!
//! An instance follows when its own name is the master's old name, or that name with a point and digits, which stay. One whose new name another
//! shape of its page holds keeps the name it has. No universal name of an instance changes; one that has none gets its old name as one, so that
//! a formula that reads it by that name goes on reading it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape};

use super::master_unlink::each_shape;
use crate::draw::shape_mut;

/// Renames the instances of the master `master` on the pages of `doc`, from `old` to `new`. → whether a name changed.
pub(crate) fn follow_rename(doc: &mut Document, master: u32, old: &str, new: &str) -> bool {
    if old == new {
        return false;
    }
    let pages: Vec<u32> = doc.pages.iter().map(|page| page.id).collect();
    let mut changed = false;
    for page in pages {
        changed |= follow_page(doc, page, master, old, new);
    }
    changed
}

/// [`follow_rename`] for one page.
fn follow_page(doc: &mut Document, page: u32, master: u32, old: &str, new: &str) -> bool {
    let Some(found) = doc.page(page) else { return false };
    // How many names of the page's shapes read each text, in lower case.
    let mut held: HashMap<String, usize> = HashMap::new();
    let mut following: Vec<(Vec<u32>, String)> = Vec::new();
    each_shape(&found.shapes, |shape, path| {
        if shape.del {
            return;
        }
        for name in names(shape) {
            count(&mut held, name, 1);
        }
        let tail = shape.name.as_deref().filter(|_| shape.master == Some(master)).and_then(|name| numbering(name, old));
        if let Some(tail) = tail {
            following.push((path.to_vec(), format!("{new}{tail}")));
        }
    });
    let mut changed = false;
    for (path, name) in following {
        let Some(shape) = shape_mut(doc, page, &path) else { continue };
        let wanted = name.to_lowercase();
        let own = names(shape).filter(|held| held.to_lowercase() == wanted).count();
        if held.get(&wanted).is_some_and(|all| *all > own) {
            continue;
        }
        if shape.name_u.is_none() {
            shape.name_u.clone_from(&shape.name);
        } else if let Some(was) = &shape.name {
            count(&mut held, was, -1);
        }
        count(&mut held, &name, 1);
        shape.name = Some(Arc::from(name));
        changed = true;
    }
    changed
}

/// The `Name` and `NameU` of a shape, as many as it has.
fn names(shape: &Shape) -> impl Iterator<Item = &str> {
    [shape.name.as_deref(), shape.name_u.as_deref()].into_iter().flatten()
}

/// Adds `by` to the count of the names that read `name`.
fn count(held: &mut HashMap<String, usize>, name: &str, by: isize) {
    let all = held.entry(name.to_lowercase()).or_default();
    *all = all.saturating_add_signed(by);
}

/// What follows `old` in `name` when `name` is `old`, or `old` with a point and digits.
fn numbering<'a>(name: &'a str, old: &str) -> Option<&'a str> {
    let tail = name.strip_prefix(old)?;
    let numbered = tail.strip_prefix('.').is_some_and(|digits| !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()));
    (tail.is_empty() || numbered).then_some(tail)
}
