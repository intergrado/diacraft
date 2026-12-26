//! Readers for the graph's tests.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::{Graph, compare};
use crate::eval::{Budget, EvalCtx, EvalOptions, Evaluator};
use crate::propagate::affected::{Key, Reader};
use crate::propagate::index::Entry;
use crate::rules::{READER_SHEET_BYTES, READING_BYTES};

impl Graph {
    /// Whether [`Graph::readers_into`]'s places by sheet are the keys of `cross`, each once: what the tests hold a graph kept through edits to.
    pub(crate) fn targets_agree(&self) -> bool {
        let noted: usize = self.targets.values().map(HashSet::len).sum();
        noted == self.cross.len() && self.cross.keys().all(|(sheet, place)| self.targets.get(sheet).is_some_and(|places| places.contains(place)))
    }

    /// Every cell read through another sheet with its readers, in the order of a walk of the page: those each sheet put in the graph and those the instances have alike.
    pub(crate) fn every_reader(&self) -> HashMap<Key, Vec<Reader>> {
        let mut entries: HashMap<Key, Vec<Entry>> = HashMap::new();
        for (key, entry) in self.patterns.every_reader() {
            entries.entry(key).or_default().push(entry);
        }
        for (key, held) in &self.cross {
            entries.entry(key.clone()).or_default().extend(held.iter().cloned());
        }
        let in_order = |mut list: Vec<Entry>| {
            list.sort_by(compare);
            list.into_iter().map(|e| e.reader).collect()
        };
        entries.into_iter().map(|(key, list)| (key, in_order(list))).collect()
    }

    /// The readers of one cell, as the walk of an edit asks for them.
    pub(crate) fn readers_of(&self, key: &Key) -> Vec<Reader> {
        let doc = Document::new_blank();
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        let mut ev = Evaluator::new(&doc, &mut ctx);
        let (before, mut out) = (ev.ctx.bytes_held(), Vec::new());
        let charged = self.readers(&mut ev, key, &mut out);
        assert_eq!(ev.ctx.bytes_held(), before + charged, "the caller is told what the list is charged");
        out
    }

    /// What a list of the readers of one cell that the instances have alike is charged.
    pub(crate) fn list_charge(&self, key: &Key) -> u64 {
        self.patterns.weight(key).1
    }

    /// What the graph is to be charged, by what it holds: each reading, each sheet that has readings of its own, and the patterns' own.
    pub(crate) fn charge_counted(&self) -> u64 {
        let entries = self.cross.values().map(Vec::len).sum::<usize>() + self.dangling.len();
        READING_BYTES * entries as u64 + READER_SHEET_BYTES * self.contributions.len() as u64 + self.patterns.charge_counted()
    }

    /// How many instances of the page have a pattern, and how many patterns there are.
    pub(crate) fn instances_and_patterns(&self) -> (usize, usize) {
        self.patterns.instances_and_patterns()
    }
}
