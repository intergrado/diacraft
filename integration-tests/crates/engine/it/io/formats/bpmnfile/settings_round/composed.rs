//! Settings that nobody planned, on files that nobody planned: they go into a drawing and back into a file the same, twice, whatever prefixes, texts and nesting they have.

pub(in crate::io::formats::bpmnfile) mod maker;
mod meaning;
pub(in crate::io::formats::bpmnfile) mod model;

use std::collections::{BTreeMap, BTreeSet};

use diacraft_bpmn::model::{Of, Settings};
use diacraft_container::xml::to_bytes;
use diacraft_engine::Session;

use super::kept::{self, assert_same};
use super::{drawing_of, exported, settings_classes};
use crate::draw::shapes::edit::doc;
use meaning::meanings;
use model::file;

/// The tests take 25 files each, so that they run beside each other.
macro_rules! files {
    ($($name:ident $test:literal)*) => {
        $(
            #[test]
            fn $name() {
                files($test);
            }
        )*
    };
}

files! {
    composed_settings_0_to_24 0
    composed_settings_25_to_49 1
    composed_settings_50_to_74 2
    composed_settings_75_to_99 3
    composed_settings_100_to_124 4
    composed_settings_125_to_149 5
    composed_settings_150_to_174 6
    composed_settings_175_to_199 7
}

/// How many files one test takes. nextest ends a test at two minutes.
const FILES: u64 = 25;
const TESTS: u64 = 8;

/// The words of the parts that a file of these tests may have settings on.
const PARTS: [&str; 15] = [
    "element",
    "multiplicity",
    "diagram",
    "plane",
    "collaboration",
    "process",
    "lanes",
    "loop",
    "definition",
    "behind",
    "state",
    "condition",
    "shape",
    "label",
    // Two definitions in one event.
    "definition 2",
];

/// Fails when the drawing of `s` does not keep what `wanted` says, or when a name in a value or a text stands for something else in it.
#[track_caller]
pub(in crate::io::formats::bpmnfile) fn assert_kept(s: &Session, wanted: &BTreeMap<String, Settings>, what: &str) {
    let found = kept::of(doc(s));
    assert_same(&found, wanted, what);
    for (holder, settings) in &found {
        assert_eq!(meanings(settings), meanings(&wanted[holder]), "{what}: the names in the settings of {holder}");
    }
}

/// Takes the file of `seed` into a drawing and back, twice. → how many parts of settings it has.
fn there_and_back(seed: u64) -> usize {
    let (root, wanted) = file(seed);
    let first = String::from_utf8(to_bytes(&root, b"", b"", false).unwrap()).unwrap();
    let mut s = drawing_of(&first);
    assert_kept(&s, &wanted.held, &format!("seed {seed}, opened\n{first}"));

    let (second, answer) = exported(&mut s);
    // Everything has its place, so nothing is left out, and the summary counts the programs.
    let programs = u64::try_from(wanted.spaces).unwrap();
    let written: Vec<(String, u64)> = [("written".to_owned(), programs)].into_iter().filter(|(_, count)| *count > 0).collect();
    assert_eq!(settings_classes(&answer), written, "seed {seed}\n{first}\n{second}");
    let mut again = drawing_of(&second);
    assert_kept(&again, &wanted.held, &format!("seed {seed}, opened again\n{first}\n{second}"));

    // The drawing of a third file would be that of the second, for the two are one.
    let (third, answer) = exported(&mut again);
    assert_eq!(settings_classes(&answer), written, "seed {seed}, the second time");
    assert!(third == second, "seed {seed}\n{first}\n{second}\n{third}");
    wanted.held.values().map(|settings| settings.parts.len()).sum()
}

/// Takes the files of the test `test`.
fn files(test: u64) {
    diacraft_engine::measure::use_bundled_fonts();
    let count: usize = (test * FILES..(test + 1) * FILES).map(there_and_back).sum();
    assert!(count > 100, "{count} parts with settings");
}

/// The files together have a setting on every element that a drawing keeps those of, but for what other tests have: data on a flow, a message and what a call names.
#[test]
fn the_composed_files_have_settings_on_every_part() {
    let mut met = BTreeSet::new();
    for seed in 0..TESTS * FILES {
        let (_, wanted) = file(seed);
        for part in wanted.held.values().flat_map(|settings| &settings.parts) {
            met.insert(match part.of {
                Of::Definition { n: 2, .. } => "definition 2",
                of => of.word(),
            });
        }
    }
    assert_eq!(met, BTreeSet::from(PARTS));
}
