//! What a free name is for a master a command brings into a document: its own where no master of the document holds it in any case, else the name with a point and its own number.

pub(crate) use super::cloud_import::base_name as unnumbered;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Master};

use crate::draw::data_graphic::style_master::is_style_master;
use crate::stencil::known_master;

/// No name longer than this is compared: none of the names a command writes is near it.
pub(crate) const MAX_COMPARED_BYTES: usize = 4_096;

/// The names that the masters of a document hold, read once for a command that adds several and kept with those it adds. A name is compared in lower case.
pub(crate) struct TakenNames {
    held: HashSet<String>,
    /// How many masters of the document the names are of.
    masters: usize,
    /// For names that needed a number, the number to try next: the names of a command are only added to, so the ones below it stay taken.
    next: HashMap<String, usize>,
}

impl TakenNames {
    /// The names of every master of `doc`.
    pub(crate) fn of(doc: &Document) -> TakenNames {
        TakenNames::read(doc, |_| true)
    }

    /// The names a master arriving in `doc` keeps clear of: all but those of the style masters of data graphics, which yield to it.
    pub(crate) fn for_arrivals(doc: &Document) -> TakenNames {
        TakenNames::read(doc, |master| !is_style_master(master))
    }

    fn read(doc: &Document, counted: impl Fn(&Master) -> bool) -> TakenNames {
        crate::tally::stencil::drawing_names_read(doc.masters.len());
        let held = doc
            .masters
            .iter()
            .filter(|master| counted(master))
            .flat_map(|master| [master.name.as_deref(), master.name_u.as_deref()])
            .flatten()
            .filter(|held| held.len() <= MAX_COMPARED_BYTES)
            .map(str::to_lowercase)
            .collect();
        TakenNames { held, masters: doc.masters.len(), next: HashMap::new() }
    }

    /// Whether the names are those of the masters `doc` holds now, as far as their number tells.
    pub(crate) fn follows(&self, doc: &Document) -> bool {
        self.masters == doc.masters.len()
    }

    /// Whether a master holds `name`, in any case.
    pub(crate) fn holds(&self, name: &str) -> bool {
        self.held.contains(&name.to_lowercase())
    }

    /// Gives `master`, which is about to be added, its free names: `Name` and `NameU` with the one number neither is held under. → whether they changed. A style master of a data graphic
    /// keeps its names: it takes the free name of its style (`style_master::keep_names_apart`).
    pub(crate) fn take(&mut self, master: &mut Master) -> bool {
        self.masters = self.masters.saturating_add(1);
        if is_style_master(master) {
            return false;
        }
        let number = self.free_number(&[master.name.as_deref(), master.name_u.as_deref()]);
        self.rename_and_hold(master, number)
    }

    /// [`TakenNames::take`] for a master about to be added with its `ID`: where its names are held, the number starts at that `ID`, and the first number from there that neither name is
    /// held under is taken.
    pub(crate) fn take_numbered(&mut self, master: &mut Master) -> bool {
        self.masters = self.masters.saturating_add(1);
        if is_style_master(master) {
            return false;
        }
        let names = [master.name.as_deref(), master.name_u.as_deref()];
        let number = self.free_number_from(&names, usize::try_from(master.id).unwrap_or(usize::MAX));
        self.rename_and_hold(master, number)
    }

    /// Gives `master` the number `number` in both names where there is one, and holds the names it has now.
    fn rename_and_hold(&mut self, master: &mut Master, number: Option<usize>) -> bool {
        if let Some(number) = number {
            let renamed = |name: &Option<Arc<str>>| name.as_deref().map(|name| Arc::from(numbered(name, number).as_str()));
            (master.name, master.name_u) = (renamed(&master.name), renamed(&master.name_u));
        }
        for name in [&master.name, &master.name_u].into_iter().flatten().filter(|name| name.len() <= MAX_COMPARED_BYTES) {
            self.held.insert(name.to_lowercase());
        }
        number.is_some()
    }

    /// `wanted` where no master holds it, else the first of `wanted.1`, `wanted.2` and so on that none does.
    pub(crate) fn apart(&mut self, wanted: &str) -> String {
        self.free_number(&[Some(wanted)]).map_or_else(|| wanted.to_owned(), |number| numbered(wanted, number))
    }

    /// The number that keeps each of `names` apart from the held ones, or `None` where none of them is held.
    fn free_number(&mut self, names: &[Option<&str>]) -> Option<usize> {
        let names: Vec<String> = names.iter().flatten().map(|name| name.to_lowercase()).collect();
        if !names.iter().any(|name| self.held.contains(name)) {
            return None;
        }
        let key = names.join("\u{1}");
        let from = self.next.get(&key).copied().unwrap_or(1);
        let number = self.first_free(&names, from);
        self.next.insert(key, number.saturating_add(1));
        Some(number)
    }

    /// The number from `from` on that keeps each of `names` apart from the held ones, or `None` where none of them is held.
    fn free_number_from(&self, names: &[Option<&str>], from: usize) -> Option<usize> {
        let names: Vec<String> = names.iter().flatten().map(|name| name.to_lowercase()).collect();
        if !names.iter().any(|name| self.held.contains(name)) {
            return None;
        }
        Some(self.first_free(&names, from))
    }

    /// The first number from `from` on that keeps each of `names` apart from the held ones.
    fn first_free(&self, names: &[String], from: usize) -> usize {
        // A held name takes at most one number from each of the two names, so one is free by here.
        let last = self.held.len().saturating_mul(2).saturating_add(from);
        (from..=last).find(|number| names.iter().all(|name| !self.held.contains(&numbered(name, *number)))).unwrap_or(last)
    }
}

fn numbered(name: &str, number: usize) -> String {
    format!("{name}.{number}")
}

/// Whether `held` is the name `wanted`, or the name a copy of a master of `wanted` takes (`wanted.1`, `wanted.2`).
pub(crate) fn is_copy_name(held: Option<&str>, wanted: Option<&str>) -> bool {
    match (held, wanted) {
        (Some(held), Some(wanted)) => held == wanted || unnumbered(held) == wanted,
        (held, wanted) => held == wanted,
    }
}

/// The name a report or a writer calls the kind of `master` by: its `Name`, else its `NameU`, as [`without_copy_number`] has it, so that the two sizes of one built-in shape are one kind.
pub(crate) fn kind_of(master: &Master) -> Option<&str> {
    let name = [master.name.as_deref(), master.name_u.as_deref()].into_iter().flatten().find(|name| !name.trim().is_empty())?;
    Some(without_copy_number(master, name))
}

/// `name`, a name of `master`, without the number a free name put after a built-in master's own name (`Rectangle.1` for the second size of Rectangle). Reports and the names of instances call
/// such a master by its own name; a master of a person's or of a file keeps the number.
pub(crate) fn without_copy_number<'a>(master: &Master, name: &'a str) -> &'a str {
    let base = unnumbered(name);
    let built_in = base != name && known_master(master).is_some_and(|(_, spec)| spec.name == base);
    if built_in { base } else { name }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/store/taken_names/tests.rs"]
mod tests;
