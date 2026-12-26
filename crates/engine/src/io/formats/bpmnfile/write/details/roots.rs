//! The root elements that the entries of a file's holders lead to. **An entry of a drawing is as hostile as a file**: each is read once, from a list and with no
//! recursion, so that a ring of them ends, and no more of them than a drawing may hold.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::{NamedRoot, Of, Part, Root, RootRef, Settings};
use diacraft_bpmn::write::model::{File, Key, Text};

use super::holders;
use crate::draw::Problem;
use crate::solutions::process::settings::Store;

/// The root elements found, and the place of each by the key of its entry, `None` for an entry that is no root element.
#[derive(Default)]
struct Found {
    roots: Vec<Root>,
    places: HashMap<Text, Option<usize>>,
}

/// The entries that wait to be read, by their keys and the ids by which they were first named. Each waits once, and there are no more than a drawing may hold.
#[derive(Default)]
struct Waiting {
    queue: VecDeque<(Text, Text)>,
    seen: HashSet<Text>,
}

impl Waiting {
    fn add(&mut self, names: &[NamedRoot]) {
        for named in names {
            let Some(key) = key_of(named) else { continue };
            if self.seen.len() < KEEP_LIMITS.entries && self.seen.insert(Arc::clone(&key)) {
                self.queue.push_back((key, Arc::clone(&named.id)));
            }
        }
    }
}

/// Gives `file` the root elements that its holders lead to and makes each name say a place among them; one that leads to none goes. Those that the drawing's own entry leads to are the
/// document's.
pub(super) fn gather(store: &Store<'_>, file: &mut File, settings: bool) -> Result<(), Problem> {
    // The drawing's own are first, so that those nothing else names stand in the order in which its entry has them.
    let mut named: Vec<(Key, Arc<Settings>)> = vec![(Key::Definitions, Arc::clone(&file.settings))];
    named.extend(file.pages.iter().map(|page| (Key::Diagram(page.page), Arc::clone(&page.settings))));
    holders::each(file, |key, held, _| named.push((key, Arc::clone(held))))?;
    named.retain(|(_, held)| !held.names.is_empty());
    if named.is_empty() {
        return Ok(());
    }
    let mut found = follow(store, &named);
    for root in &mut found.roots {
        root.settings.names = led(&root.settings.names, &found.places);
        if !settings {
            root.settings.parts = root.settings.parts.drain(..).map(Part::without_settings).collect();
        }
    }
    for place in led(&file.settings.names, &found.places).iter().filter_map(place_of) {
        if let Some(root) = found.roots.get_mut(place) {
            root.is_of_document = true;
        }
    }
    rewrite(file, &found.places)?;
    file.roots = found.roots;
    Ok(())
}

/// Reads the entries that `named` lead to, and those that these lead to, each once.
fn follow(store: &Store<'_>, named: &[(Key, Arc<Settings>)]) -> Found {
    let mut waiting = Waiting::default();
    // Holders may share an entry, and its names are taken once.
    let mut walked = HashSet::new();
    for (_, settings) in named {
        if walked.insert(Arc::as_ptr(settings)) {
            waiting.add(&settings.names);
        }
    }
    let mut found = Found::default();
    while let Some((key, id)) = waiting.queue.pop_front() {
        let place = store.get(&key).filter(is_root).map(|settings| {
            waiting.add(&settings.names);
            found.roots.push(Root { id, settings, is_of_document: false });
            found.roots.len().saturating_sub(1)
        });
        found.places.insert(key, place);
    }
    found
}

/// Makes each name of each holder say a place among the roots. Holders that share an entry share it still.
fn rewrite(file: &mut File, places: &HashMap<Text, Option<usize>>) -> Result<(), Problem> {
    let mut made: HashMap<*const Settings, Arc<Settings>> = HashMap::new();
    let mut led_in = |held: &mut Arc<Settings>| {
        if held.names.is_empty() {
            return;
        }
        let less = made.entry(Arc::as_ptr(held)).or_insert_with(|| {
            let names = led(&held.names, places);
            Arc::new(Settings { names, ..Settings::clone(held) })
        });
        *held = Arc::clone(less);
    };
    led_in(&mut file.settings);
    file.pages.iter_mut().for_each(|page| led_in(&mut page.settings));
    holders::each(file, |_, held, _| led_in(held))
}

/// The names of `names` that lead to a root element, each saying its place.
fn led(names: &[NamedRoot], places: &HashMap<Text, Option<usize>>) -> Vec<NamedRoot> {
    let lead = |named: &NamedRoot| {
        let place = places.get(&key_of(named)?).copied().flatten()?;
        Some(NamedRoot { id: Arc::clone(&named.id), root: RootRef::Place(place) })
    };
    names.iter().filter_map(lead).collect()
}

fn key_of(named: &NamedRoot) -> Option<Text> {
    if let RootRef::Key(key) = &named.root { Some(Arc::clone(key)) } else { None }
}

fn place_of(named: &NamedRoot) -> Option<usize> {
    if let RootRef::Place(place) = named.root { Some(place) } else { None }
}

/// Whether `settings` are those of a root element: one part, which holds it.
fn is_root(settings: &Settings) -> bool {
    matches!(settings.parts.as_slice(), [part] if part.of == Of::Root && part.details.is_some())
}
