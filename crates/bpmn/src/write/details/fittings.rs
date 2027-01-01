//! The details that may stand on an element of the file at all, part by part and root element by root element.

use std::collections::HashMap;

use super::detail::Detail;
use super::fitting::{Fitting, Spot, root};
use super::plan::Asked;
use super::roots::element_of;
use crate::model::Part as Kept;
use crate::schema::element;
use crate::write::root::target;

/// The details that may stand on an element at all. Each part is tested once for an element of one name, however many shapes hold it.
pub(in crate::write) struct Fittings<'a> {
    pub(super) parts: HashMap<(*const Kept, &'static str), Fitting<'a>>,
    /// The root elements, by their places in the file.
    pub(super) roots: Vec<Option<Detail<'a>>>,
}

impl<'a> Fittings<'a> {
    pub(in crate::write) fn of(asked: &Asked<'a>) -> Fittings<'a> {
        let target = target(asked.file);
        let mut parts = HashMap::new();
        for visit in asked.visits {
            let Some(given) = asked.places.get(&visit.at) else { continue };
            let Some(details) = &given.part.details else { continue };
            let name = visit.local();
            parts.entry((std::ptr::from_ref(given.part), name)).or_insert_with(|| {
                let element = element(name);
                let fitting = |element| Fitting::of(details, &Spot { name, element, target, limits: asked.limits });
                // An element of the diagram has none, but for the diagram itself.
                element.map_or_else(|| Fitting { lacks: true, ..Fitting::default() }, fitting)
            });
        }
        let is_written = |at: &usize| asked.ids.root(*at) == Some(*at);
        let whole = |(at, one): (usize, &'a crate::model::Root)| {
            let (_, number, node, el) = element_of(one).filter(|_| is_written(&at))?;
            root(el, node, number, target, asked.limits)
        };
        Fittings { parts, roots: asked.file.roots.iter().enumerate().map(whole).collect() }
    }
}
