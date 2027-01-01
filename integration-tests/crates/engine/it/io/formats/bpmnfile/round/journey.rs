//! A drawing that goes to a BPMN file, is opened from it and goes to a second one.

use diacraft_engine::Session;
use serde_json::json;

use super::told::Told;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;

/// The classes of a save that count what the file holds, and nothing that it lacks.
const NO_LOSS: [&str; 2] = ["bpmn_write_settings_written", "bpmn_write_details_written"];

/// The classes that the open of such a file may tell: what is kept, the units it was read in, and that an `import` is not followed, which a save has again.
const TOLD_OF_IT: [&str; 4] = ["bpmn_settings_kept", "bpmn_details_kept", "bpmn_units_used", "bpmn_import_ignored"];

/// The class of a pool that the open makes round lanes that stood in none, which the rule excepts.
const POOL_MADE: &str = "bpmn_pool_added";

/// How much of two files is shown beside the first place where they differ.
const BESIDE: usize = 200;

pub(in crate::io::formats::bpmnfile) struct Journey {
    /// The classes of what the first save left out or changed.
    pub(super) lost: Vec<String>,
    /// The classes that the open told beside those it may.
    pub(super) told: Vec<String>,
    /// How the opened drawing differs from the first, but for the exceptions of the rule.
    pub(super) differences: Vec<String>,
    /// How many things the first drawing has.
    pub(super) count: usize,
    first: Vec<u8>,
    second: Vec<u8>,
}

impl Journey {
    /// The file has the name of the drawing, for a drawing is called after the file that it is opened from. Under another name what the root of the file is called is one detail more,
    /// which [`super::formats`] and [`super::bites`] have.
    pub(in crate::io::formats::bpmnfile) fn of(d: &mut Drawing) -> Journey {
        let before = Told::of(d);
        let out = d.export();
        // A drawing is called after its file, and a file has the name of its drawing.
        let first = out.dir.read("a.bpmn");
        let path = out.dir.write(&format!("{}.bpmn", d.doc().title), &first);
        let mut s = Session::isolated();
        let answer = run(&mut s, "file.open", json!({"path": path}));
        let notes = answer["imported"]["notes"].as_array().unwrap().iter().map(|note| note["class"].as_str().unwrap());
        let is_of_it = |class: &str| TOLD_OF_IT.contains(&class) || (class == POOL_MADE && before.has_a_loose_lane());
        let told = notes.filter(|class| !is_of_it(class)).map(str::to_owned).collect();
        let mut opened = Drawing::of(s);
        let differences = before.differences(&Told::of_opened(&mut opened));
        let second = opened.export().dir.read("a.bpmn");
        let lost = out.classes().into_iter().filter(|class| !NO_LOSS.contains(class)).map(str::to_owned).collect();
        Journey { lost, told, differences, count: before.count(), first, second }
    }

    /// What speaks against the rule as a whole: the first save left something out, what was opened is not what was saved, or the second file is not the first.
    pub(in crate::io::formats::bpmnfile) fn faults(&self) -> Vec<String> {
        let lost = self.lost.iter().map(|class| format!("the save counted {class}"));
        let told = self.told.iter().map(|class| format!("the open counted {class}"));
        lost.chain(told).chain(self.differences.iter().cloned()).chain(self.other_file()).collect()
    }

    /// Where the second file is not the first.
    pub(super) fn other_file(&self) -> Option<String> {
        first_difference(&self.first, &self.second)
    }

    #[track_caller]
    pub(super) fn assert_whole(&self, name: &str) {
        let faults = self.faults();
        assert!(faults.is_empty(), "{name}: {faults:#?}");
    }
}

/// The place where two files begin to differ, with what each has there; `None` for one file and the same.
pub(super) fn first_difference(first: &[u8], second: &[u8]) -> Option<String> {
    if first == second {
        return None;
    }
    let at = first.iter().zip(second).take_while(|(first, second)| first == second).count();
    let beside = |file: &[u8]| {
        let shown: Vec<u8> = file.iter().copied().skip(at.saturating_sub(BESIDE)).take(2 * BESIDE).collect();
        String::from_utf8_lossy(&shown).into_owned()
    };
    Some(format!("the files differ from byte {at} on: the first has {:?} and the second {:?}", beside(first), beside(second)))
}
