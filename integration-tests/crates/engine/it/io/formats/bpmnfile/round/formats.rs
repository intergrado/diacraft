//! A BPMN file that is opened, saved in another format, opened from it and saved as BPMN is the same file: every cell that holds an id or a word of the file is in what that format keeps.

use diacraft_engine::Session;
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::journey::first_difference;
use super::{starters, vectors};
use crate::io::formats::bpmnfile::settings::opening::FILE;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// What a file of [`assert_each_goes_through`] is made of.
enum Source {
    Vector(fn() -> Drawing),
    Starter(&'static str),
    Settings,
}

impl Source {
    /// The BPMN file of it.
    fn file(&self) -> Vec<u8> {
        match self {
            Source::Vector(make) => make().export().dir.read("a.bpmn"),
            Source::Starter(id) => starters::made(id).export().dir.read("a.bpmn"),
            Source::Settings => {
                let dir = Dir::new();
                file_of(opened(&dir.write("in.bpmn", FILE.as_bytes())))
            }
        }
    }
}

/// The BPMN file of the drawing of `s`.
fn file_of(s: Session) -> Vec<u8> {
    Drawing::of(s).export().dir.read("a.bpmn")
}

/// Where the BPMN file `file` is another after it was a file of the format `extension`.
fn fault(file: &[u8], extension: &str) -> Option<String> {
    let dir = Dir::new();
    let mut s = opened(&dir.write("in.bpmn", file));
    let path = dir.path(&format!("between.{extension}"));
    run(&mut s, "file.save_as", json!({"path": path, "force": true}));
    first_difference(file, &file_of(opened(&path)))
}

/// Of the drawings that a file keeps whole, the starters and the file with other programs' settings, the files that are `part`'s go through the format `extension`.
fn assert_each_goes_through(extension: &str, part: Part) {
    diacraft_engine::measure::use_bundled_fonts();
    let of_vectors = vectors::whole_to_make().map(|(name, make)| (name, Source::Vector(make)));
    let of_starters = starters::STARTERS.into_iter().map(|id| (id, Source::Starter(id)));
    let all = of_vectors.chain(of_starters).chain([("settings", Source::Settings)]);
    let faults: Vec<_> = part.of(all).filter_map(|(name, source)| Some((name, fault(&source.file(), extension)?))).collect();
    assert!(faults.is_empty(), "{extension}: {faults:#?}");
}

fn each_file_is_the_same_after_it_was_a_drawing_of_diacrafts_own_format(part: Part) {
    assert_each_goes_through("diacraft", part);
}
diacraft_testkit_base::in_parts!(each_file_is_the_same_after_it_was_a_drawing_of_diacrafts_own_format: part_1, part_2);

fn each_file_is_the_same_after_it_was_a_vsdx_drawing(part: Part) {
    assert_each_goes_through("vsdx", part);
}
diacraft_testkit_base::in_parts!(each_file_is_the_same_after_it_was_a_vsdx_drawing: part_1, part_2);

fn each_file_is_the_same_after_it_was_an_odg_drawing(part: Part) {
    assert_each_goes_through("odg", part);
}
diacraft_testkit_base::in_parts!(each_file_is_the_same_after_it_was_an_odg_drawing: part_1, part_2, part_3);

/// Under another name the root is still called what the drawing was called, by one technical detail more, and the file is the same.
#[test]
fn a_file_under_another_name_keeps_what_its_root_is_called() {
    let mut d = Drawing::new();
    d.drop(1, "task", "T");
    let file = d.export().dir.read("a.bpmn");
    let dir = Dir::new();
    for (name, more) in [("order", Some(json!(1))), ("Untitled", None)] {
        let mut s = Session::isolated();
        let answer = run(&mut s, "file.open", json!({"path": dir.write(&format!("{name}.bpmn"), &file)}));
        assert_eq!(&*s.document().unwrap().title, name);
        let notes = answer["imported"]["notes"].as_array().unwrap();
        let kept = notes.iter().find(|note| note["class"] == "bpmn_details_kept").map(|note| note["count"].clone());
        assert_eq!(kept, more, "{name}");
        assert_eq!(first_difference(&file, &file_of(s)), None, "{name}");
    }
}
