//! The masters of a stencil that keeps the file's bytes, read together: for a master that names others by `USE()`, and for a copy of the whole stencil.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, PoisonError};

use diacraft_doc::{Document, Master};
use diacraft_vsdx::MasterNames;

use super::{Facts, LazyFile, MasterEntry, Model, NamedMasters, OpenedStencil, ReadMaster};
use crate::stencil::bring::{MAX_PATTERNS, Refusal, StyleSheets, masters_called, use_names_of};

/// Where a walk over names starts.
struct Start {
    /// The names it begins with.
    names: BTreeSet<String>,
    /// The places of the masters it begins with: each has to be read.
    masters: Vec<usize>,
    /// The master asked for, which is read already and no name leads to.
    asked: Option<usize>,
    /// The bytes of model the masters held before the walk take.
    bytes: u64,
}

/// The masters read for a walk over names, by their places in the file, and the bytes of model they take.
type Gathered = (BTreeMap<usize, ReadMaster>, u64);

impl OpenedStencil {
    /// One document that holds every listed master that is shown and those they name by `USE()`, for a copy of the whole stencil, and where the master of each entry is in
    /// it, in the order of the entries: none for a master that is not read. Each master is read once, within the room there is.
    ///
    /// # Errors
    /// In words: a master that is shown could not be read, or there is no room to hold the masters.
    pub(crate) fn whole_source(&self) -> Result<(Cow<'_, Document>, Vec<Option<usize>>), String> {
        let (file, facts) = match &self.model {
            Model::Whole(document) => return Ok((Cow::Borrowed(document.as_ref()), self.entries.iter().map(|entry| Some(entry.position)).collect())),
            Model::Lazy { file, facts } => (file, facts),
        };
        let shown = self.entries.iter().filter(|entry| !entry.hidden).map(|entry| entry.position).collect();
        let (read, _) = self.read_named(file, facts, Start { names: BTreeSet::new(), masters: shown, asked: None, bytes: 0 })?;
        let places: HashMap<usize, usize> = read.keys().enumerate().map(|(at, position)| (*position, at)).collect();
        let found = self.entries.iter().map(|entry| places.get(&entry.position).copied()).collect();
        Ok((Cow::Owned(file.document_of(read.into_values().collect())), found))
    }

    /// The master of `entry` with the masters its formulas name by `USE()` and those they name, in the file's order, and where the master of `entry` is among them; `facts`
    /// is what the listing kept of each master of the file `file`. A named master that cannot be read is left out: the copy says that the name finds none.
    ///
    /// # Errors
    /// In words: the master of `entry` could not be read, the named masters are more than a copy follows, or there is no room to hold them.
    pub(super) fn with_named(&self, entry: &MasterEntry, file: &LazyFile, facts: &[Facts]) -> Result<(Vec<ReadMaster>, usize), String> {
        if let Some((_, masters, position, _)) = self.held_named(entry) {
            return Ok((masters, position));
        }
        let asked = self.read(entry, file)?;
        let styles = StyleSheets::of(file.skeleton());
        let names = use_names_of(&asked.master, &styles);
        if names.is_empty() {
            return Ok((vec![asked], 0));
        }
        let start = Start { names, masters: Vec::new(), asked: Some(entry.position), bytes: file.master_bytes(entry.position) };
        let (mut read, bytes) = self.read_named(file, facts, start)?;
        read.insert(entry.position, asked);
        let position = read.range(..entry.position).count();
        let masters: Vec<ReadMaster> = read.into_values().collect();
        // Those that fit among the masters the file keeps are held, and counted, so that the next instance of the same master reads none again.
        if bytes <= file.most_kept() {
            *self.named.lock().unwrap_or_else(PoisonError::into_inner) = Some((entry.position, masters.clone(), position, bytes));
            self.hold.set(self.memory_bytes());
        }
        Ok((masters, position))
    }

    /// The bytes of the masters held for the last master asked for.
    pub(super) fn named_bytes(&self) -> u64 {
        self.named.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map_or(0, |held| held.3)
    }

    /// What was read the last time `entry` was asked for.
    fn held_named(&self, entry: &MasterEntry) -> Option<NamedMasters> {
        self.named.lock().unwrap_or_else(PoisonError::into_inner).as_ref().filter(|held| held.0 == entry.position).cloned()
    }

    /// Reads the masters of `start` and every master they name by `USE()`, a named one that cannot be read left out, within the room there is.
    fn read_named(&self, file: &LazyFile, facts: &[Facts], start: Start) -> Result<Gathered, String> {
        let listed = self.named_as_listed(facts);
        let by_name = MasterNames::of(listed.iter());
        let styles = StyleSheets::of(file.skeleton());
        let entries: HashMap<usize, &MasterEntry> = self.entries.iter().map(|shown| (shown.position, shown)).collect();
        let required: HashSet<usize> = start.masters.iter().copied().collect();
        let most = start.masters.len().saturating_add(MAX_PATTERNS);
        let mut read: BTreeMap<usize, ReadMaster> = BTreeMap::new();
        let (mut bytes, mut full, mut unread) = (start.bytes, false, None);
        let found = masters_called(
            start.names,
            start.masters,
            most,
            &styles,
            |name| {
                let found = by_name.find(name)?;
                let place = self.entries.get(*self.by_id.get(&found.id)?)?.position;
                (Some(place) != start.asked).then_some(place)
            },
            |place| {
                let shown = entries.get(&place)?;
                bytes = bytes.saturating_add(file.master_bytes(place));
                if bytes > file.most_kept() && bytes > crate::memory::reserve_read_brief().bytes() {
                    full = true;
                    return None;
                }
                match self.read(shown, file) {
                    Ok(found) => {
                        let master = Arc::clone(&found.master);
                        read.insert(place, found);
                        Some(master)
                    }
                    Err(why) => {
                        if required.contains(&place) {
                            unread.get_or_insert(why);
                        }
                        None
                    }
                }
            },
        );
        if full {
            return Err("there is not enough memory for the masters. Close a stencil or a drawing and try again".to_owned());
        }
        if let Some(why) = unread {
            return Err(why);
        }
        if found.is_none() {
            return Err(Refusal::TooManyPatterns.to_string());
        }
        Ok((read, bytes))
    }

    /// What the listing kept of each master, as masters that a name can find.
    fn named_as_listed(&self, facts: &[Facts]) -> Vec<Arc<Master>> {
        let text = |held: &Option<Box<str>>| -> Option<Arc<str>> { held.as_deref().map(Arc::from) };
        self.entries
            .iter()
            .zip(facts)
            .map(|(shown, kept)| {
                Arc::new(Master {
                    id: shown.id,
                    name: text(&kept.name),
                    name_u: text(&kept.name_u),
                    unique_id: text(&kept.unique_id),
                    ..Master::default()
                })
            })
            .collect()
    }
}
