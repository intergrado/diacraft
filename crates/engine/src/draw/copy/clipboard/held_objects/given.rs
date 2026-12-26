//! The rows that a paste gives the part of a page, each under an `Id` that is free there.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::package::{Care, NamedLeads, each_named_id, is_lead};
use diacraft_doc::{Document, Rel};
use diacraft_opc::name::fold;

use super::taken_ids::Taken;
use super::{Key, MAX_STEPS, key, leads_to};
use crate::draw::Problem;

/// The rows that a paste gives the part of a page.
pub(super) struct Given<'d> {
    doc: &'d Document,
    page: u32,
    /// The rows the drawing holds, by their part and `Id`. The first of an `Id` stands, as the reader takes it.
    there: HashMap<Key, &'d Rel>,
    /// For a page that the shapes were not copied from: the `Id` of each row that a shape names, and of each one given, by where it leads.
    by_place: Option<HashMap<Place, Arc<str>>>,
    taken: HashMap<String, Taken>,
    rows: Vec<Rel>,
}

/// What tells where a row of a part leads: the part it is of, folded, its type, whether it leads outside, and the folded name or the address.
type Place = (String, Arc<str>, bool, String);

impl<'d> Given<'d> {
    /// The rows for page `page` of `doc`, which holds `rels`. A shape names the row of the part `shared` that leads where its own does, when a shape names it already: a row that no shape names is
    /// the file's own, and stays when the shape goes.
    pub(super) fn new(doc: &'d Document, rels: &'d [Rel], page: u32, shared: Option<&str>) -> Given<'d> {
        let there = rels.iter().rev().map(|row| (key(&row.source, &row.id), row)).collect();
        let by_place = shared.map(|source| {
            let own = fold(source);
            let of_the_part = rels.iter().rev().filter(|row| own == fold(&row.source));
            of_the_part.filter(|row| is_named(&doc.named_leads, row)).filter_map(|row| Some((place(row)?, Arc::clone(&row.id)))).collect()
        });
        Given { doc, page, there, by_place, taken: HashMap::new(), rows: Vec::new() }
    }

    /// The row that leads where `asked` does, with its part and type: the one that is there, else a new one, under the `Id` of `asked` when that is free. → its part and its `Id`.
    pub(super) fn row(&mut self, asked: Rel) -> Result<(Arc<str>, Arc<str>), Problem> {
        let mut row = asked;
        let now = self.there.get(&key(&row.source, &row.id)).copied();
        if now.is_some_and(|now| same_place(now, &row) && (self.by_place.is_none() || is_named(&self.doc.named_leads, now))) {
            return Ok((row.source, row.id));
        }
        let place = place(&row);
        if let Some(id) = place.as_ref().and_then(|place| self.by_place.as_ref()?.get(place)) {
            return Ok((row.source, Arc::clone(id)));
        }
        // An `Id` with no relationship among those the drawing holds may be that of a picture: it is the page's shapes that say so.
        let source = fold(&row.source);
        let taken = match self.taken.entry(source) {
            std::collections::hash_map::Entry::Occupied(there) => there.into_mut(),
            std::collections::hash_map::Entry::Vacant(free) => {
                let ids = ids_in_use(self.doc, self.page, free.key(), &self.there);
                free.insert(Taken::of(ids))
            }
        };
        if !taken.take(&row.id) {
            let id = taken.free().ok_or_else(|| Problem::failed("no relationship id is left on the page"))?;
            row.id = Arc::from(id);
        }
        if let (Some(places), Some(place)) = (&mut self.by_place, place) {
            places.insert(place, Arc::clone(&row.id));
        }
        self.rows.push(row.clone());
        Ok((row.source, row.id))
    }

    /// The rows that the drawing lacks.
    pub(super) fn into_rows(self) -> Vec<Rel> {
        self.rows
    }
}

/// Whether a shape named the row when the drawing was read, or came with it.
fn is_named(named: &NamedLeads, row: &Rel) -> bool {
    is_lead(&row.kind) && named.holds(&row.source, &row.id)
}

/// Where a row leads; `None` for one that names no part.
fn place(row: &Rel) -> Option<Place> {
    Some((fold(&row.source), Arc::clone(&row.kind), row.external, leads_to(row)?))
}

/// Whether two rows lead to one place by one type.
fn same_place(a: &Rel, b: &Rel) -> bool {
    a.kind == b.kind && a.external == b.external && leads_to(a) == leads_to(b)
}

/// The `Id`s, in lower case, that the part `source`, which is folded, has a relationship with, or that a shape names of the page it is the part of (page `page` when no page has it).
fn ids_in_use(doc: &Document, page: u32, source: &str, there: &HashMap<Key, &Rel>) -> HashSet<String> {
    let mut ids: HashSet<String> = there.keys().filter(|(of, _)| of == source).map(|(_, id)| id.clone()).collect();
    let its_page = doc.pages.iter().find(|page| page.part_name.as_deref().is_some_and(|name| fold(name) == source));
    if let Some(page) = its_page.or_else(|| doc.pages.iter().find(|held| held.id == page)) {
        let mut room = MAX_STEPS;
        each_named_id(&page.shapes, &[], Care::MayBe, &mut room, &mut |_, id| {
            ids.insert(id.to_ascii_lowercase());
        });
    }
    ids
}
