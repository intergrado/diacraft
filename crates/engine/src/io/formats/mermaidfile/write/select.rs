//! The shapes a copy of a selection takes.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Page, Shape};

use super::containers::Ties;
use crate::draw::Problem;

/// The whole page, or the shapes named with everything inside them.
pub(super) struct Selection(Option<HashSet<u32>>);

impl Selection {
    /// The selection of `page` that names `only`, or the whole page with none. `within` maps a member of a group that is one shape to that group, which is taken for it.
    ///
    /// # Errors
    /// A shape named is not on the page.
    pub(super) fn of(page: &Page, only: Option<&[u32]>, within: &HashMap<u32, u32>) -> Result<Selection, Problem> {
        let Some(only) = only else { return Ok(Selection(None)) };
        let named: HashSet<u32> = only.iter().copied().collect();
        let (mut chosen, mut found) = (HashSet::new(), HashSet::new());
        // Members are taken with a stack of their own, so that no depth of groups recurses.
        let mut open: Vec<(&Shape, bool)> = page.shapes.iter().map(|shape| (&**shape, false)).collect();
        while let Some((shape, is_inside)) = open.pop() {
            if shape.del {
                continue;
            }
            let is_named = named.contains(&shape.id);
            if is_named {
                found.insert(shape.id);
            }
            let is_taken = is_inside || is_named;
            if is_taken {
                chosen.insert(shape.id);
                chosen.extend(within.get(&shape.id).copied());
            }
            open.extend(shape.children.iter().map(|member| (&**member, is_taken)));
        }
        match only.iter().find(|&id| !found.contains(id)) {
            Some(missing) => Err(Problem::bad(format!("no shape {missing} on the page"))),
            None => Ok(Selection(Some(chosen))),
        }
    }

    /// Whether the copy takes the shape `id`, which stands in the shape `top` of the page: it is named, or a named container holds it.
    pub(super) fn takes(&self, ties: &Ties, id: u32, top: u32) -> bool {
        self.0.as_ref().is_none_or(|chosen| chosen.contains(&id) || ties.above(top).iter().any(|holder| chosen.contains(holder)))
    }

    /// Whether this is the whole page, whose title and description go with it.
    pub(super) fn is_whole_page(&self) -> bool {
        self.0.is_none()
    }
}
