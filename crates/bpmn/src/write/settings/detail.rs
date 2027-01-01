//! The technical details of the standard among the settings of other programs: both share the limits and the prefixes of the root.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_container::xml::{El, write_element};

use super::copy::Copy;
use super::prefixes::Declared;
use super::sound::escaped_bytes;
use super::used::Used;
use super::{Added, Plan, Visit};
use crate::model::Measure;
use crate::names::{Names, declared};
use crate::write::details::{self, Built};
use crate::write::room::Further;

impl Plan<'_> {
    /// Takes the details of `details` for the element with the number `number` that `visit` is. What does not fit is noted.
    pub(super) fn details(&mut self, (number, visit): (usize, &Visit), details: &details::Plan<'_, '_>) {
        let mut further = Further::default();
        for piece in details.at(number) {
            let (before, inside) = (self.prefixes.count(), self.prefixes.count_inside());
            let (size, cost) = details.size(*piece);
            let fits = self.may_look(cost)
                && match details.build(*piece, &mut |uri| self.prefixes.made(uri)) {
                    Some(Built::Attribute { name, value, needs }) => self.detail(visit, &mut further, (name, value), needs, size, before),
                    Some(Built::Child(el)) => self.child(visit, &mut further, el, size, before),
                    None => false,
                };
            // It stands where the writer would say the same.
            if fits
                && let Some(place) = details.stands_for(*piece)
                && let Some(el) = further.children.pop()
            {
                self.room.roles.entry(place).or_default().push(el);
            }
            if !fits {
                self.prefixes.back_to(before);
                self.prefixes.back_inside(inside);
                self.unfit.push(*piece);
            }
        }
        if !further.attributes.is_empty() || !further.children.is_empty() {
            self.room.further.insert(visit.at, further);
        }
    }

    /// Takes the attribute `name`, whose value may count on the prefixes `needs`. → whether it fits.
    fn detail(
        &mut self,
        visit: &Visit,
        further: &mut Further,
        (name, value): (&'static str, Cow<'_, str>),
        needs: &[(&str, &str)],
        size: Measure,
        before: usize,
    ) -> bool {
        let mut bytes = attribute_bytes(name, &value);
        let mut own = Vec::new();
        for (prefix, uri) in needs {
            match self.prefixes.declare(visit.depth, prefix, uri) {
                None => return false,
                Some(Declared::Outside) => {}
                Some(Declared::Here) => {
                    let name = format!("xmlns:{prefix}");
                    bytes = bytes.saturating_add(attribute_bytes(&name, uri));
                    own.push((name, (*uri).to_owned()));
                }
            }
        }
        let fits = self.adds(&Added { size, bytes, around: 0, declarations: own.len() }, before);
        if fits {
            further.attributes.extend(own);
            further.attributes.push((name.to_owned(), value.into_owned()));
        }
        fits
    }

    /// Takes the child `el`, as it is but for its declarations. → whether it fits.
    fn child(&mut self, visit: &Visit, further: &mut Further, mut el: El, size: Measure, before: usize) -> bool {
        let used: HashSet<String> = Used::of(&el).into_iter().map(str::to_owned).collect();
        // What nothing in it needs would only stand in the way of a meaning at the root. An element may declare hundreds, so each is looked up and not looked for.
        el.attrs.retain(|(name, _)| declared(name).is_none_or(|prefix| used.contains(prefix)));
        for (name, uri) in &el.attrs {
            if let Some(prefix) = declared(name).filter(|prefix| !prefix.is_empty()) {
                self.prefixes.bind(prefix, uri);
            }
        }
        let mut names = Names::default();
        names.enter(&el);
        let needs_none = used.contains("") && names.binding("").is_none();
        let mut copy = Copy::new(&self.prefixes);
        let copied = copy.setting(&el, needs_none);
        let (declarations, is_past) = (copy.declarations, copy.is_past);
        // The writing says how long it is.
        let mut text = Vec::new();
        if is_past || write_element(&mut text, &copied).is_err() {
            return false;
        }
        // The first in an element that held nothing brings the end tag with it.
        let end = visit.name.len().saturating_add(visit.indent()).saturating_add(4);
        let around = visit.indent().saturating_add(if further.children.is_empty() { end } else { 0 });
        let fits = self.adds(&Added { size, bytes: text.len(), around, declarations }, before);
        if fits {
            further.children.push(copied);
        }
        fits
    }
}

/// How many bytes an attribute takes, with the blank before it, the equals sign and two quotes.
fn attribute_bytes(name: &str, value: &str) -> usize {
    name.len().saturating_add(escaped_bytes(value)).saturating_add(4)
}
