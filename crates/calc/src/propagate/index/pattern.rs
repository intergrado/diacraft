//! What the formulas that the instances of one master take from it read beyond their sheets, held once for all the instances of one structure.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Formula, Rebind, ShapeRef, SheetRef};
use diacraft_formula::{CellRef, Qualifier};

use crate::eval::{Env, Evaluator};
use crate::facts::TextRead;
use crate::propagate::affected::{Found, Key, KeyCell, MasterCross, classify, master_cross_of, through_members};
use crate::row_numbers::numbered_form;
use crate::rules::KEY_BYTES;

use super::inherited_ord;
use super::structure::Structure;

/// What the formulas that the instances of one master take from it read beyond their sheets, **held once for all the instances of one [`Structure`]**: each reader and the cell it reads by where
/// they are in the instance. It holds the formulas whose every reference is found by the structure alone ([`found_by_structure`]); a formula with any other is one each instance is asked for by itself
/// ([`Pattern::rest_of`]).
#[derive(Debug, Default)]
pub(super) struct Pattern {
    /// The readers of a cell of the instance, by the path of the cell's shape below the instance, and the cell.
    within: HashMap<Box<[u32]>, HashMap<KeyCell, Vec<PatternReader>>>,
    /// The readers of a cell of the page's sheet or the document's.
    outside: HashMap<Key, Vec<PatternReader>>,
    /// The formulas each instance is asked for by itself, by the path of the shape that takes them.
    rest: HashMap<Box<[u32]>, Arc<[PatternFormula]>>,
    /// What the pattern is charged, as accounted.
    pub(super) bytes: u64,
}

/// A reader every instance has.
#[derive(Clone, Debug)]
pub(super) struct PatternReader {
    pub(super) ord: u64,
    /// The path of the reader's shape below the instance.
    pub(super) path: Arc<[u32]>,
    pub(super) addr: CellAddr,
}

/// A formula of the master that is looked at for each instance.
#[derive(Clone, Debug)]
pub(super) struct PatternFormula {
    pub(super) ord: u64,
    pub(super) addr: CellAddr,
    pub(super) formula: Arc<Formula>,
}

impl Pattern {
    /// The pattern of `structure`, found on one instance of it, `instance`. What the formulas read is charged as a graph's readings are, and each shape and each formula of the rest as a key.
    /// `None` when the budget ran out.
    pub(super) fn make(ev: &mut Evaluator<'_, '_>, instance: &ShapeRef, structure: &Structure, memo: &mut MasterCross) -> Option<Pattern> {
        let mut pattern = Pattern::default();
        for path in structure.paths() {
            let mut full = instance.path.clone();
            full.extend(&path);
            let at = ShapeRef { owner: instance.owner, path: full };
            let Ok(Some(step)) = ev.res.master_step(&at) else { continue };
            if step.instance == *instance {
                let formulas = master_cross_of(ev, memo, &step.shape);
                let env = Env::new(SheetRef::Shape(at), Some(Rebind { instance: step.instance, master: step.master }));
                pattern.add(ev, instance, path.into(), &env, &formulas);
            }
            if ev.ctx.stats.budget_exhausted {
                return None;
            }
        }
        Some(pattern)
    }

    /// Adds what the shape at `path`, whose sheet is `env`'s, reads through the `formulas` it takes from the master.
    fn add(&mut self, ev: &mut Evaluator<'_, '_>, instance: &ShapeRef, path: Arc<[u32]>, env: &Env, formulas: &[(CellAddr, Arc<Formula>)]) {
        let mut rest: Vec<PatternFormula> = Vec::new();
        for (n, (addr, formula)) in formulas.iter().enumerate() {
            let ord = inherited_ord(n);
            let mut found = Found::default();
            classify(ev, &mut found, &env.sheet, addr, formula, env, ord);
            if found_by_structure(ev, formula, env) && found.dynamic.is_empty() && found.dangling.is_empty() && every_place(&found, instance) {
                self.bytes = self.bytes.saturating_add(found.bytes);
                for (key, ..) in found.cross {
                    let reader = PatternReader { ord, path: Arc::clone(&path), addr: addr.clone() };
                    match below(&key.0, instance) {
                        Some(within) => self.within.entry(within.into()).or_default().entry(key.1).or_default().push(reader),
                        None => self.outside.entry(key).or_default().push(reader),
                    }
                }
            } else {
                ev.ctx.release_bytes(found.bytes);
                if ev.ctx.hold_bytes(KEY_BYTES) {
                    self.bytes = self.bytes.saturating_add(KEY_BYTES);
                    rest.push(PatternFormula { ord, addr: addr.clone(), formula: Arc::clone(formula) });
                }
            }
        }
        if !rest.is_empty() {
            self.rest.insert(Box::from(&*path), rest.into());
        }
    }

    /// The readers of the cell `place` of the shape at `path` below the instance.
    pub(super) fn readers_within(&self, path: &[u32], place: &KeyCell) -> &[PatternReader] {
        self.within.get(path).and_then(|places| places.get(place)).map_or(&[], Vec::as_slice)
    }

    /// The readers of a cell of the page's sheet or the document's.
    pub(super) fn readers_outside(&self, key: &Key) -> &[PatternReader] {
        self.outside.get(key).map_or(&[], Vec::as_slice)
    }

    /// The cells of the page's sheet and the document's that the instances read.
    pub(super) fn read_outside(&self) -> impl Iterator<Item = &Key> {
        self.outside.keys()
    }

    /// The formulas that the shape at `path` below the instance takes from the master and is asked for by itself.
    pub(super) fn rest_of(&self, path: &[u32]) -> Option<Arc<[PatternFormula]>> {
        self.rest.get(path).map(Arc::clone)
    }
}

/// Whether what `formula` reads is found by the structure of the instance alone, and so by the same shapes in every instance of it: each of its references is a plain `Sheet.<id>` of the master, or a cell
/// of the page's sheet or the document's. A name may find another shape in another instance, a row's number another row, and a call any cell. A row's name finds the row in any letter case,
/// and a reader is listed under the name in lower case; the lower case of a letter outside ASCII is left to the sheet that spells it.
fn found_by_structure(ev: &mut Evaluator<'_, '_>, formula: &Arc<Formula>, env: &Env) -> bool {
    let Some(facts) = ev.facts_of(formula) else { return false };
    let texts = facts.text_reads.iter().filter_map(|read| match read {
        TextRead::Own => None,
        TextRead::Of(r) => Some(r),
    });
    !facts.dynamic
        && facts.links().chain(texts).filter(|r| !r.qualifiers.is_empty()).all(|r| {
            (through_members(r, env) || names_page_or_document(r)) && numbered_form(&r.path).is_none() && r.path.iter().all(|s| s.name.is_ascii())
        })
}

/// Whether the reference is to a cell of the page's sheet (`ThePage!`) or the document's (`TheDoc!`).
fn names_page_or_document(r: &CellRef) -> bool {
    let [Qualifier::Path(segments)] = r.qualifiers.as_slice() else { return false };
    let [word] = segments.as_slice() else { return false };
    word.index.is_none() && ["ThePage", "TheDoc"].iter().any(|name| word.name.eq_ignore_ascii_case(name))
}

/// Whether every cell read is one of the instance, or of the page's sheet or the document's: a frame may be read of a group the instance is in.
fn every_place(found: &Found, instance: &ShapeRef) -> bool {
    found.cross.iter().all(|((sheet, _), ..)| matches!(sheet, SheetRef::Page(_) | SheetRef::Document) || below(sheet, instance).is_some())
}

/// The path of the shape `sheet` below the instance: empty for the instance itself, `None` for a sheet that is not in it.
pub(super) fn below<'a>(sheet: &'a SheetRef, instance: &ShapeRef) -> Option<&'a [u32]> {
    let SheetRef::Shape(at) = sheet else { return None };
    (at.owner == instance.owner).then(|| at.path.strip_prefix(instance.path.as_slice())).flatten()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/propagate/index/pattern/probes.rs"]
mod probes;
