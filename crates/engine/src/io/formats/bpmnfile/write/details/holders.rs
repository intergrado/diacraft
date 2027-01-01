//! Every holder of a file of plain values, with what the drawing shows where each of its parts stands. **Many holders may share one entry, and an entry is as hostile as a file**: what is made of
//! it is made once for each way of standing. [`MOST_PARTS`], [`MOST_FORMS`] and [`MOST_COPIED`] bound what that takes.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_bpmn::write::model::{File, Key, Page, Text};

use super::entry::{Entry, MOST_PARTS};
use super::part::{self, Facts, Shown};
use crate::bpmnfile::write::own::walk;
use crate::draw::Problem;

/// The most ways of standing in which the holders of one entry are told apart. The kinds of activities and the three words of a holder give fewer.
const MOST_FORMS: usize = 64;

/// The most that is copied to make forms of entries: eight times the bytes that all entries of a drawing may hold.
const MOST_COPIED: usize = KEEP_LIMITS.bytes * 8;

/// Fits the entries to their holders.
struct Fitter {
    settings: bool,
    /// How much may still be copied.
    room: usize,
    entries: HashMap<*const Settings, Entry>,
}

impl Fitter {
    /// Gives `held` what of it fits where `shown` says each part stands. → whether a detail was left out that is told.
    fn fit<'a>(&mut self, held: &mut Arc<Settings>, shown: impl Fn(Of) -> Shown<'a>) -> bool {
        if held.parts.is_empty() {
            return false;
        }
        let entry = self.entries.entry(Arc::as_ptr(held)).or_insert_with(|| Entry::of(held));
        let facts = (held.parts.len() <= MOST_PARTS).then(|| {
            let parts = held.parts.iter().zip(&entry.texts);
            let global_task = entry.global_task.as_deref();
            parts.map(|(one, texts)| part::facts(texts, &Shown { held: global_task, ..shown(one.of) })).collect::<Vec<Facts>>()
        });
        let made = facts.and_then(|facts| {
            if let Some(made) = entry.forms.get(&facts) {
                return Some(made.clone());
            }
            if entry.forms.len() >= MOST_FORMS || entry.bytes > self.room {
                return None;
            }
            let made = form(held, &facts, self.settings);
            if !Arc::ptr_eq(&made.0, held) {
                self.room = self.room.saturating_sub(entry.bytes);
            }
            entry.forms.insert(facts, made.clone());
            Some(made)
        });
        // Past a bound, the details of the holder do not go into the file.
        let (less, is_told) = match made {
            Some(made) => made,
            None if entry.has_detail || !self.settings => {
                let without = Arc::clone(entry.bare.get_or_insert_with(|| bare(held, self.settings)));
                (without, entry.has_detail)
            }
            None => (Arc::clone(held), false),
        };
        *held = less;
        is_told
    }
}

/// What of `held` stays where `facts` say its parts stand, and whether a detail of it was left out that is told.
fn form(held: &Arc<Settings>, facts: &[Facts], settings: bool) -> (Arc<Settings>, bool) {
    let parts = held.parts.iter().zip(facts).enumerate();
    let changed: Vec<_> = parts.filter_map(|(at, (one, facts))| Some((at, part::fit(one, *facts, settings)?))).collect();
    if changed.is_empty() {
        return (Arc::clone(held), false);
    }
    let mut less = Settings::clone(held);
    let mut is_told = false;
    for (at, (part, told)) in changed {
        is_told |= told;
        if let Some(place) = less.parts.get_mut(at) {
            *place = part;
        }
    }
    less.parts.retain(|part| !part.is_empty());
    (Arc::new(less), is_told)
}

/// `held` with no detail.
fn bare(held: &Settings, settings: bool) -> Arc<Settings> {
    let without = |one: &Part| {
        let less = Part { details: None, was: None, beside: None, ..one.clone() };
        if settings { less } else { less.without_settings() }
    };
    let parts = held.parts.iter().map(without).filter(|one| !one.is_empty()).collect();
    Arc::new(Settings { parts, names: held.names.clone() })
}

/// Leaves out of the settings of each holder of `file` what no longer fits, and adds the holders that lost a detail to `lost`.
pub(super) fn fit(file: &mut File, settings: bool, lost: &mut Vec<Key>) -> Result<(), Problem> {
    let of_pools = pool_documentation(file);
    let mut fitter = Fitter { settings, room: MOST_COPIED, entries: HashMap::new() };
    each(file, |key, held, on| {
        let pool = of_pools.get(&key);
        let shown = |of| match of {
            // The process of a pool has notes of its own, beside those of its frame.
            Of::Process => Shown { documentation: pool.map_or("", |notes| &**notes), ..on },
            _ => on,
        };
        if fitter.fit(held, shown) {
            lost.push(key);
        }
    })?;
    for page in &mut file.pages {
        let mut held = Arc::clone(&page.settings);
        if fitter.fit(&mut held, page_shown(page)) {
            lost.push(Key::Diagram(page.page));
        }
        page.settings = held;
    }
    let title = Arc::clone(&file.name);
    if fitter.fit(&mut file.settings, |_| Shown { name: &title, ..Shown::default() }) {
        lost.push(Key::Definitions);
    }
    Ok(())
}

/// What a page shows for each part that stands on it: its name, and the notes of the page where they are.
fn page_shown<'p>(page: &'p Page) -> impl Fn(Of) -> Shown<'p> + 'p {
    let process = page.processes.iter().find(|process| process.common.key == Key::PageProcess(page.page));
    let collaboration = page.collaboration.as_ref();
    move |of| {
        let documentation = match of {
            Of::Process => process.map_or("", |process| &*process.common.documentation),
            Of::Collaboration => collaboration.map_or("", |collaboration| &*collaboration.common.documentation),
            _ => "",
        };
        Shown { name: &page.diagram.name, documentation, ..Shown::default() }
    }
}

/// The notes of the process of each pool, by the key of the pool's frame.
fn pool_documentation(file: &File) -> HashMap<Key, Text> {
    let processes = file.pages.iter().flat_map(|page| &page.processes);
    let pools = processes.filter_map(|process| match process.common.key {
        Key::PoolProcess { page, shape } => Some((Key::Shape { page, shape }, Arc::clone(&process.common.documentation))),
        _ => None,
    });
    pools.collect()
}

/// Gives `visit` the settings of each element and resource of `file`, with what the drawing shows there. Those of the pages and of the root are not among them.
pub(super) fn each(file: &mut File, mut visit: impl FnMut(Key, &mut Arc<Settings>, Shown<'_>)) -> Result<(), Problem> {
    walk::each(file, |element| {
        let walk::Element { common, activity, words, called, .. } = element;
        let shown = Shown { name: &common.name, documentation: &common.documentation, words: words.as_deref(), activity, called, held: None };
        visit(common.key, &mut common.settings, shown);
        Ok(())
    })?;
    for resource in &mut file.resources {
        visit(resource.key, &mut resource.settings, Shown { name: &resource.name, ..Shown::default() });
    }
    Ok(())
}
