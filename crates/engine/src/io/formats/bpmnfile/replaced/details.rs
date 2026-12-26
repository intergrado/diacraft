//! Which technical details of the file that would be replaced the new one lacks. Each is looked for on the element with the same id in the new file, and on the root of the new one
//! for the root, and compared as an XML tree, without what other programs keep in it, which is a setting. A detail of an element that the new file lacks is not asked about, nor a role whose
//! resource its row lacks: the person took it out. Nor is an id that nothing names any more. A root element is one, with all in it.

mod ids;
mod roots;
mod rows;

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use diacraft_bpmn::model::{DetailForm, Drawing, Of, Part, Spaces, detail_forms};

use super::count;
use super::places::{On, held, parts};
use rows::Rows;

/// What the elements of a data element are called, whose name the writer takes from the reference that stands for them.
const DATA: [&str; 2] = ["dataObject", "dataStore"];

/// The details of the new file, as many of each form as it holds, and what it holds.
struct Index<'a> {
    on: BTreeMap<(On<'a>, Of), HashMap<Rc<str>, u64>>,
    /// Every detail by its part, for the elements without an id.
    any: BTreeMap<Of, HashMap<Rc<str>, u64>>,
    held: BTreeSet<On<'a>>,
    /// What the new drawing calls each element that a node stands for.
    names: HashMap<&'a str, &'a str>,
}

impl<'a> Index<'a> {
    fn of(new: &'a Drawing, spaces: &mut Spaces<'a>, work: &mut u64) -> Index<'a> {
        let nodes = new.pages.iter().flat_map(|page| &page.nodes);
        let names = nodes.map(|node| (&*node.label.id, &*node.label.name)).collect();
        let mut index = Index { on: BTreeMap::new(), any: BTreeMap::new(), held: held(new), names };
        for (on, part) in parts(new) {
            for DetailForm { form, .. } in detail_forms(part, spaces) {
                count(work, &form);
                // One text for both.
                let form: Rc<str> = form.into();
                add(index.any.entry(part.of).or_default().entry(Rc::clone(&form)));
                add(index.on.entry((on, part.of)).or_default().entry(form));
            }
        }
        index
    }

    /// Whether an element of the old file is in the new one, or the person cannot have taken it out.
    fn is_held(&self, on: On<'_>) -> bool {
        matches!(on, On::Root | On::Element("")) || self.held.contains(&on)
    }

    /// Takes the detail `form`, a part `of` what stands on `on`, when the new file has one that nothing took yet.
    fn takes(&mut self, on: On<'a>, of: Of, form: &str) -> bool {
        let forms = if on == On::Element("") { self.any.get_mut(&of) } else { self.on.get_mut(&(on, of)) };
        let Some(left) = forms.and_then(|forms| forms.get_mut(form)).filter(|left| **left > 0) else { return false };
        *left = left.saturating_sub(1);
        true
    }

    /// Whether a file made of the drawing says the detail `name` of `part` in its own way, so that the new file lacks nothing: the direction of a gateway follows its flows, and a name is the
    /// drawing's once a person changed it.
    fn is_said_again(&self, on: On<'_>, part: &Part, name: &str) -> bool {
        match name {
            "gatewayDirection" => true,
            "name" => match part.of {
                // A link is called after its event: its name is replaced once the event's text is another.
                Of::Definition { .. } => part.beside.as_deref().is_some_and(|beside| self.is_renamed(on, beside)),
                // A process and what a reference stands for are called by the writer, and the file itself after the drawing's title.
                of => matches!(of, Of::Process | Of::Behind) || on == On::Root || part.was.as_deref().is_some_and(|was| DATA.contains(&was)),
            },
            _ => false,
        }
    }

    fn is_renamed(&self, on: On<'_>, beside: &str) -> bool {
        let On::Element(id) = on else { return false };
        self.names.get(id).is_some_and(|name| name.trim() != beside.trim())
    }
}

/// Counts one more of the form of `entry`.
fn add<K>(entry: Entry<'_, K, u64>) {
    let count = entry.or_default();
    *count = count.saturating_add(1);
}

/// How many details of `old` the new file lacks, and how much work that took: the length of what was compared.
pub(super) fn missing<'a>(old: &'a Drawing, new: &'a Drawing) -> (u64, u64) {
    let mut work = 0;
    // One for both files: their forms are compared.
    let mut spaces = Spaces::default();
    let mut index = Index::of(new, &mut spaces, &mut work);
    let rows = Rows::of(old, new);
    let (mut lacking, mut ids) = (0_u64, Vec::new());
    for (on, part) in parts(old) {
        for DetailForm { name, form, child } in detail_forms(part, &mut spaces) {
            count(&mut work, &form);
            if index.takes(on, part.of, &form) || !index.is_held(on) || index.is_said_again(on, part, name) {
                continue;
            }
            match child {
                Some(child) if rows.is_taken_out(on, part.of, child) => {}
                None if name == "id" => ids.extend(part.details.as_ref().and_then(|details| details.attr(name)).map(str::trim)),
                _ => lacking = lacking.saturating_add(1),
            }
        }
    }
    let (ids, looked) = ids::named(&ids, new);
    let (roots, more) = roots::lost(old, new, |on| index.is_held(on));
    (lacking.saturating_add(ids).saturating_add(roots), work.saturating_add(looked).saturating_add(more))
}
