//! Details that nobody planned, on files that nobody planned, beside settings of other programs: they go into a drawing and back into a file the same, twice. The files are those
//! of the settings (`settings_round::composed`), and the details those that the writer's tests make from the table of the schema.

#[path = "../../../../../../bpmn/it/write/details/maker.rs"]
#[expect(dead_code, reason = "the tests of the crate make files of their own with it")]
mod maker;
mod model;

use std::collections::BTreeSet;

use diacraft_container::xml::{El, to_bytes};
use diacraft_doc::RawNode;
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::io::formats::bpmnfile::details::{noted, open};
use crate::io::formats::bpmnfile::round::journey::Journey;
use crate::io::formats::bpmnfile::settings::element;
use crate::io::formats::bpmnfile::settings_round::composed::assert_kept;
use crate::io::formats::bpmnfile::settings_round::drawing_of;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::support::native_common::Dir;
use model::file;

/// The tests take 10 files each, so that they run beside each other.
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
    composed_details_0_to_9 0
    composed_details_10_to_19 1
    composed_details_20_to_29 2
    composed_details_30_to_39 3
    composed_details_40_to_49 4
    composed_details_50_to_59 5
    composed_details_60_to_69 6
    composed_details_70_to_79 7
    composed_details_80_to_89 8
    composed_details_90_to_99 9
    composed_details_100_to_109 10
    composed_details_110_to_119 11
    composed_details_120_to_129 12
    composed_details_130_to_139 13
    composed_details_140_to_149 14
    composed_details_150_to_159 15
    composed_details_160_to_169 16
    composed_details_170_to_179 17
    composed_details_180_to_189 18
    composed_details_190_to_199 19
}

/// How many files one test takes. nextest ends a test at two minutes.
const FILES: u64 = 10;
/// How many files the tests above take together, and how many of them in a row have to have details on many elements.
const SEEDS: u64 = 200;
const RUN: u64 = 25;

/// The words of the parts that a file of these tests may have details on.
const PARTS: [&str; 12] =
    ["element", "multiplicity", "collaboration", "process", "lanes", "loop", "definition", "behind", "state", "condition", "diagram", "root"];

fn text_of(root: &El) -> String {
    String::from_utf8(to_bytes(root, b"", b"", false).unwrap()).unwrap()
}

/// What a save of the drawing of `s` over the file `path` would take from it, by the question before it.
fn taken(s: &mut Session, path: &str) -> Vec<String> {
    match s.execute("file.save_as", &json!({ "path": path })) {
        Ok(_) => Vec::new(),
        Err(EngineError::RemovesUnread { lines, .. }) => lines,
        Err(other) => vec![other.to_string()],
    }
}

/// Takes the file of `seed` into a drawing and back, twice.
fn there_and_back(seed: u64) {
    let (root, wanted, _) = file(seed);
    let first = text_of(&root);
    let dir = Dir::new();
    let (mut s, told) = open(&dir, &first);
    assert_eq!(noted(&told, "imported", "bpmn_details_left_out"), None, "seed {seed}\n{first}");
    assert_kept(&s, &wanted.held, &format!("seed {seed}, opened\n{first}"));

    // Each detail of the file is in the one that is saved in its place.
    let taken = taken(&mut s, &dir.path("m.bpmn"));
    assert!(taken.is_empty(), "seed {seed}: {taken:?}\n{first}");
    let second = String::from_utf8(dir.read("m.bpmn")).unwrap();
    let faults = Journey::of(&mut Drawing::of(s)).faults();
    assert!(faults.is_empty(), "seed {seed}: {faults:#?}\n{first}\n{second}");
    assert_kept(&drawing_of(&second), &wanted.held, &format!("seed {seed}, opened again\n{first}\n{second}"));
}

/// Takes the files of the test `test`.
fn files(test: u64) {
    diacraft_engine::measure::use_bundled_fonts();
    (test * FILES..(test + 1) * FILES).for_each(there_and_back);
}

/// Each run of [`RUN`] files of those above has details on more than a hundred elements, so that the tests above go through many of them.
#[test]
fn each_run_of_the_composed_files_has_details_on_many_elements() {
    for first in (0..SEEDS).step_by(usize::try_from(RUN).unwrap()) {
        let count: usize = (first..first + RUN).map(|seed| file(seed).2).sum();
        assert!(count > 100, "{count} elements with details in the files from {first} on");
    }
}

/// The first files together have a detail on every element that a drawing keeps those of, but for what other tests have: data on a flow, a message that is drawn and what a call names.
#[test]
fn the_composed_files_have_details_on_every_part() {
    let mut met = BTreeSet::new();
    for seed in 0..2 * RUN {
        let s = drawing_of(&text_of(&file(seed).0));
        let Some(entries) = element(doc(&s)) else { continue };
        let elements = |el: &diacraft_doc::RawElement| -> Vec<diacraft_doc::RawElement> {
            el.children.iter().filter_map(|node| if let RawNode::Element(held) = node { Some(held.clone()) } else { None }).collect()
        };
        for part in elements(entries).iter().flat_map(elements) {
            if elements(&part).iter().any(|held| &*held.name == "details") {
                met.insert(part.attrs.get("of").unwrap().to_owned());
            }
        }
    }
    assert_eq!(met, BTreeSet::from(PARTS.map(str::to_owned)));
}
