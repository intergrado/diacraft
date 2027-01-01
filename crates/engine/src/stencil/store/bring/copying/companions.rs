//! The masters that the master a copy brings names by `USE()`, brought before it (in `docs/commands/stencils.md`).
//!
//! A name the drawing has already is the drawing's own master, and a note says so when it is not the stencil's. A named master that cannot come does not hold the shape back: a
//! note names it. A limit of the copy refuses all of it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{Document, Master, MasterKeys};
use diacraft_vsdx::MasterNames;

use super::{Copying, is_new_to_the_drawing, same_but_for_a_save, same_content};
use crate::stencil::bring::companion::Companion;
use crate::stencil::bring::meter::Meter;
use crate::stencil::bring::named::{MAX_PATTERNS, StyleSheets, masters_called_charged, use_names_of_charged};
use crate::stencil::bring::same_shapes::Drawing;
use crate::stencil::bring::styles::Styles;
use crate::stencil::bring::{Brought, Identity, Refusal, Way, plan};

/// A master named by `USE()` is told from the others of its file by what it holds, not by its ids: the drawing's master of the same ids may be called otherwise.
const BY_CONTENT: Identity = Identity { unique_is_unique: false, base_is_unique: false };

/// The longest a master's name is in a note.
const SAID: usize = 64;

/// What the names of the master asked for lead to.
struct Named {
    /// The places in the source of the masters to bring, in its order.
    bring: BTreeSet<usize>,
    /// The places of the masters whose name the drawing has, with the `ID` of the drawing's.
    held: BTreeMap<usize, u32>,
    /// The names that neither the source nor the drawing has a master for.
    missing: BTreeSet<String>,
}

impl Copying {
    /// Brings the masters that master `position` of `from` names by `USE()`, and those they name. → what that added; nothing for a paste, whose caller brings them.
    pub(super) fn bring_companions(&mut self, doc: &mut Document, from: &Document, position: usize) -> Result<Brought, Refusal> {
        let mut out = Brought::default();
        if self.carried {
            return Ok(out);
        }
        self.remember_source(from);
        let Some(source) = from.masters.get(position) else { return Ok(out) };
        let names = use_names_of_charged(source, &self.source_styles, &mut self.meter)?;
        if names.is_empty() {
            return Ok(out);
        }
        let named = named_by(doc, from, position, names, &self.source_names, &self.source_styles, &mut self.meter)?;
        for (&place, &id) in &named.held {
            if !named.bring.contains(&place) && self.compared.insert(id) && self.differs(doc, from, place, id) {
                out.notes.push(format!(
                    crate::said!("this shape uses the drawing's own pattern {name}, which differs from the stencil's"),
                    name = name_at(from, place)
                ));
            }
        }
        out.notes.extend(named.missing.iter().map(|name| {
            format!(crate::said!("this shape uses the pattern {name}, which neither the stencil nor the drawing has"), name = said(name))
        }));
        for place in named.bring {
            self.bring_companion(doc, from, place, &mut out)?;
        }
        Ok(out)
    }

    /// Records the names a `USE()` of the source's formulas gives the master at `place` of `from`, where its copy `id` of `doc` holds others. A paste keeps the name that
    /// another master of the drawing answers, as it keeps the drawing's own pattern of a name.
    pub(super) fn note_names(&mut self, doc: &Document, from: &Document, place: usize, id: u32) {
        // A master just added is the last.
        let (Some(source), Some(copy)) = (from.masters.get(place), doc.masters.iter().rev().find(|master| master.id == id)) else { return };
        if self.keeps_names || (source.name == copy.name && source.name_u == copy.name_u) {
            return;
        }
        self.remember_source(from);
        for (was, is) in [(&source.name_u, &copy.name_u), (&source.name, &copy.name)] {
            let (Some(was), Some(is)) = (was, is) else { continue };
            let meant = self.source_names.find(was).is_some_and(|found| Arc::ptr_eq(found, source));
            let answered = self.carried && self.taken.as_ref().map_or_else(|| doc.master_by_use(was).is_some(), |taken| taken.holds(was));
            if was != is && meant && !answered {
                self.used.insert(crate::stencil::guid_key(was), Arc::from(is.replace('"', "\"\"").as_str()));
            }
        }
    }

    /// Reads the names and style sheets of `from` once for the copy, and again only when another source list is handed to it.
    fn remember_source(&mut self, from: &Document) {
        if !self.source_masters.as_ref().is_some_and(|list| list.is_same_list_as(&from.masters)) {
            self.source_names = source_names(from);
            self.source_masters = Some(from.masters.clone());
        }
        if !self.source_style_list.as_ref().is_some_and(|list| list.is_same_list_as(&from.styles)) {
            self.source_styles = StyleSheets::of(from);
            self.source_style_list = Some(from.styles.clone());
        }
    }

    /// Brings the master at `place` of `from` as a master of its own and adds what it brought to `out`. One that cannot come is left, with a note.
    fn bring_companion(&mut self, doc: &mut Document, from: &Document, place: usize, out: &mut Brought) -> Result<(), Refusal> {
        match self.bring_one(doc, from, place, BY_CONTENT, Way::ByIds) {
            Ok(one) => {
                out.styles_added += one.styles_added;
                out.colours_added += one.colours_added;
                out.faces_added += one.faces_added;
                out.notes.extend(one.notes);
                self.compared.insert(one.id);
                self.note_names(doc, from, place, one.id);
                if one.added {
                    out.with.push(Companion { id: one.id, name: doc.master(one.id).map_or_else(String::new, |master| name_of(master)) });
                }
                Ok(())
            }
            Err(why @ (Refusal::Holds(..) | Refusal::Picture(_) | Refusal::KeptTooComplex)) => {
                // The refused master may have been planned in part: what this copy remembers of the drawing's styles and pictures is read again.
                self.styles = Styles::default();
                self.pictures = None;
                out.notes.push(format!(
                    crate::said!("the pattern {name} that this shape uses was not copied: {why}"),
                    name = name_at(from, place),
                    why = &why
                ));
                Ok(())
            }
            Err(why) => Err(why),
        }
    }

    /// Whether the drawing's master `id` is not what a copy of the master at `place` of `from` would be: its page sheet, its shapes, its glue or its pattern flags differ, or
    /// the copy would add a style or a colour. A master that cannot be copied says nothing, and neither does one past what the comparisons of a copy may visit.
    fn differs(&mut self, doc: &Document, from: &Document, place: usize, id: u32) -> bool {
        let (Some(ours), Some(source)) = (doc.master(id), from.masters.get(place)) else { return false };
        let mut trial = Copying::new(self.meter.budget, false);
        trial.meter.used = self.compare_used;
        let planned = plan(doc, from, source, &mut trial);
        self.compare_used = trial.meter.used;
        let Ok(plan) = planned else { return false };
        if is_new_to_the_drawing(&plan) {
            return true;
        }
        // What names a master, and what a list shows of it, is not what it draws.
        let mut theirs = plan.master;
        theirs.name.clone_from(&ours.name);
        theirs.name_u.clone_from(&ours.name_u);
        theirs.raw.clone_from(&ours.raw);
        theirs.icon.clone_from(&ours.icon);
        theirs.passthrough.clone_from(&ours.passthrough);
        let theirs = Arc::new(theirs);
        let mut drawing = Drawing { doc, part: None, pictures: &mut self.pictures, rows: &mut self.held_rows };
        !(same_content(ours, &theirs, &mut drawing, false) || same_but_for_a_save(ours, &theirs, &mut drawing, &mut self.saved, false))
    }
}

/// What `names`, the `USE()` names of master `position` of `from`, lead to, one master by way of another: a name the drawing has is not followed.
fn named_by(
    doc: &Document,
    from: &Document,
    position: usize,
    names: BTreeSet<String>,
    theirs: &MasterNames,
    styles: &StyleSheets,
    meter: &mut Meter,
) -> Result<Named, Refusal> {
    let drawing = MasterKeys::of(doc.masters.iter());
    let places: HashMap<usize, usize> = from.masters.iter().enumerate().map(|(place, master)| (Arc::as_ptr(master).addr(), place)).collect();
    let (mut held, mut missing) = (BTreeMap::new(), BTreeSet::new());
    let bring = masters_called_charged(
        names,
        Vec::new(),
        MAX_PATTERNS,
        styles,
        meter,
        |name| {
            let found = theirs.find(name).and_then(|master| places.get(&Arc::as_ptr(master).addr()).copied());
            if let Some(id) = drawing.find(name) {
                if let Some(place) = found.filter(|&place| place != position) {
                    held.insert(place, id);
                }
                return None;
            }
            if found.is_none() && !name.is_empty() {
                missing.insert(name.to_owned());
            }
            found.filter(|&place| place != position)
        },
        |place| from.masters.get(place).cloned(),
    )?
    .ok_or(Refusal::TooManyPatterns)?;
    Ok(Named { bring, held, missing })
}

/// The master names of `from`, with each master's names counted as read.
fn source_names(from: &Document) -> MasterNames {
    let listed: Vec<&Arc<Master>> = from
        .masters
        .iter()
        .inspect(|master| {
            let names = usize::from(master.name_u.is_some()) + usize::from(master.name.is_some()) + usize::from(master.unique_id.is_some());
            crate::tally::stencil::master_names_read(names);
        })
        .collect();
    MasterNames::of(listed)
}

fn name_at(from: &Document, place: usize) -> String {
    from.masters.get(place).map_or_else(String::new, |master| said(&name_of(master)))
}

/// What a master is called: its name, or its universal name.
fn name_of(master: &Master) -> String {
    [&master.name, &master.name_u].into_iter().flatten().next().map_or_else(|| format!("Master {}", master.id), |name| name.to_string())
}

fn said(name: &str) -> String {
    crate::text::shown(name, SAID)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/store/bring/copying/companions/tests.rs"]
mod tests;
