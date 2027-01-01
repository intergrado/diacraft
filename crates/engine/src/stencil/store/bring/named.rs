//! The masters a formula names by `USE()`, and those they name in turn: the one walk of a paste and of a master brought from a stencil.

#[path = "style_walk.rs"]
mod style_walk;

pub(crate) use style_walk::StyleWalk;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Master, Style};

use super::Refusal;
use super::meter::Meter;

/// The most masters named by `USE()` that a copy follows, one by way of another.
pub(crate) const MAX_PATTERNS: usize = 1_024;

/// The style sheets of a source by their `ID`, to look at the `USE()` calls of the styles that a sheet names and those above them.
#[derive(Default)]
pub(crate) struct StyleSheets {
    by_id: HashMap<u32, Arc<Style>>,
}

impl StyleSheets {
    /// The styles of `doc`, the first of two with one `ID` as everywhere.
    pub(crate) fn of(doc: &Document) -> StyleSheets {
        let mut by_id: HashMap<u32, Arc<Style>> = HashMap::with_capacity(doc.styles.len());
        for style in doc.styles.iter() {
            by_id.entry(style.id).or_insert_with(|| Arc::clone(style));
        }
        StyleSheets { by_id }
    }
}

/// The names that the `USE()` calls of `master` give: those of its page sheet, of its shapes, however deep, and of the style sheets they name.
pub(crate) fn use_names_of(master: &Master, styles: &StyleSheets) -> BTreeSet<String> {
    let mut walk = StyleWalk::of(styles);
    walk.add_master(master);
    walk.into_found()
}

/// The names that the `USE()` calls of `master` give, charging `meter` one for each style the walk visits.
pub(super) fn use_names_of_charged(master: &Master, styles: &StyleSheets, meter: &mut Meter) -> Result<BTreeSet<String>, Refusal> {
    let mut walk = StyleWalk::of(styles);
    walk.add_master_charged(master, meter)?;
    Ok(walk.into_found())
}

/// The masters that `names` call and the masters of `started`, and every master these name in turn: their places in the source they are from, in its order. `find` gives the
/// place of the master a name calls, or none where that master is not to be followed, and `load` reads the master at a place, or none where it cannot be read. Each place is
/// read and looked into once. → none when more than `most` masters are looked into.
pub(crate) fn masters_called(
    names: BTreeSet<String>,
    started: Vec<usize>,
    most: usize,
    styles: &StyleSheets,
    find: impl FnMut(&str) -> Option<usize>,
    load: impl FnMut(usize) -> Option<Arc<Master>>,
) -> Option<BTreeSet<usize>> {
    // No meter is charged, so the walk never refuses.
    masters_called_with(names, started, most, styles, None, find, load).unwrap_or_default()
}

/// [`masters_called`] charging `meter` one for each style each master's walk visits. → the error of the meter when it is used up.
pub(super) fn masters_called_charged(
    names: BTreeSet<String>,
    started: Vec<usize>,
    most: usize,
    styles: &StyleSheets,
    meter: &mut Meter,
    find: impl FnMut(&str) -> Option<usize>,
    load: impl FnMut(usize) -> Option<Arc<Master>>,
) -> Result<Option<BTreeSet<usize>>, Refusal> {
    masters_called_with(names, started, most, styles, Some(meter), find, load)
}

fn masters_called_with(
    names: BTreeSet<String>,
    started: Vec<usize>,
    most: usize,
    styles: &StyleSheets,
    mut meter: Option<&mut Meter>,
    mut find: impl FnMut(&str) -> Option<usize>,
    mut load: impl FnMut(usize) -> Option<Arc<Master>>,
) -> Result<Option<BTreeSet<usize>>, Refusal> {
    let mut walk = StyleWalk::of(styles);
    let mut seen: HashSet<usize> = HashSet::new();
    let mut pending: Vec<usize> = started.into_iter().filter(|place| seen.insert(*place)).collect();
    let mut names: Vec<String> = names.into_iter().collect();
    let mut wanted = BTreeSet::new();
    let mut looked = 0_usize;
    while !pending.is_empty() || !names.is_empty() {
        for name in std::mem::take(&mut names) {
            if let Some(place) = find(&name)
                && seen.insert(place)
            {
                pending.push(place);
            }
        }
        for place in std::mem::take(&mut pending) {
            let Some(master) = load(place) else { continue };
            looked = looked.saturating_add(1);
            if looked > most {
                return Ok(None);
            }
            wanted.insert(place);
            match meter.as_deref_mut() {
                Some(charge) => walk.add_master_charged(&master, charge)?,
                None => walk.add_master(&master),
            }
            names.extend(walk.take_found());
        }
    }
    Ok(Some(wanted))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/named/tests.rs"]
mod tests;
