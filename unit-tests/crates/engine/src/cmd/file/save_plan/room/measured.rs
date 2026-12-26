//! **What a save takes, measured in a process of its own, beside what it was said to take.** The child opens a file under `ulimit -v 3000000`, moves a shape and saves it twice; the parent makes the
//! file, so that the making is in no figure of the child.

use std::path::PathBuf;

use diacraft_testkit::fixtures::BpmnPage;
use diacraft_testkit_base::cost::{run_child, status_kib};
use serde_json::json;

use super::super::{FileSize, Needs, OpenFile, save_peak};
use super::plain_shapes;
use crate::Session;

/// The type to save as and the path of the file, for the child.
const FILE: &str = "ENGINE_SAVE_MEASURED";

/// The numbers of shapes to measure, for a person.
const SIZES: &str = "ENGINE_SAVE_MEASURED_SHAPES";

const CHILD: &str = "cmd::file::save_plan::room::tests::measured::child";

/// A folder of its own on the disk, gone when the test ends.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let dir = std::env::temp_dir().join(format!("diacraft-save-measured-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_string_lossy().into_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn mib(bytes: u64) -> u64 {
    bytes >> 20
}

/// Opens the file, and saves it twice, each time after a move of the first shape. Each line says the terms of the figure in MiB, and what the process then took.
#[test]
#[ignore = "run by the tests below under `ulimit -v`; alone it needs a file in the environment"]
fn child() {
    let scenario = std::env::var(FILE).expect("the type and the file");
    let (saved_as, path) = scenario.split_once(':').expect("type:path");
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).expect("the reader admits the file");
    let shape = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let out = format!("{path}.out.{saved_as}");
    for (save, id, params) in [("first", "file.save_as", json!({ "path": out })), ("second", "file.save", json!({}))] {
        s.execute("shape.move", &json!({ "ids": [shape], "dx": 0.5, "dy": 0.0 })).expect("an edit");
        let doc = s.document().unwrap();
        let (size, needs) = (FileSize::of(doc, s.source().map(OpenFile::bytes), true), Needs::to_write(doc, doc, s.source(), true));
        let held = s.model_held().unwrap();
        let said = match save_peak(held, needs.least) {
            Ok(room) => held + room.beside,
            Err(peak) => peak,
        };
        println!(
            "SAVE {save} .{saved_as}: held {}, file {}, its package {}, new text {}, packed {}, kept {}, pictures {}; said {}",
            mib(held),
            mib(size.stands_on),
            mib(size.before),
            mib(size.text),
            mib(needs.file),
            mib(size.blobs),
            mib(size.pictures),
            mib(said)
        );
        // (Writing 5 to `clear_refs` starts the peak again.)
        let _ = std::fs::write("/proc/self/clear_refs", "5");
        let before = status_kib("VmRSS").unwrap_or(0) << 10;
        let answer = s.execute(id, &params).map(|_| "saved".to_owned()).unwrap_or_else(|refusal| refusal.to_string());
        let (peak, mapped) = (status_kib("VmHWM").unwrap_or(0) << 10, status_kib("VmPeak").unwrap_or(0) << 10);
        println!("TOOK {save} .{saved_as}: resident {} before and {} at the most, mapped {}: {answer}", mib(before), mib(peak), mib(mapped));
        if saved_as == "vsdx" && answer == "saved" {
            assert!(peak <= said, "the save took {} MiB and was said to take {}", mib(peak), mib(said));
            println!("OVER {save}: {}", said * 100 / peak.max(1));
        }
        if answer != "saved" {
            return;
        }
    }
}

/// Runs the child with the file `bytes`, and gives what it printed.
fn measured(what: &str, saved_as: &str, bytes: &[u8]) -> String {
    let dir = Dir::new(&what.replace(' ', "-"));
    let path = dir.path("a.vsdx");
    std::fs::write(&path, bytes).unwrap();
    let (ended_well, said) = run_child(CHILD, FILE, &format!("{saved_as}:{path}"), 3_000_000);
    assert!(ended_well, "{what}: the child aborted, or its save took more than was said");
    for line in said.lines().filter(|line| ["SAVE", "TOOK", "OVER"].iter().any(|word| line.starts_with(word))) {
        eprintln!("{what}: {line}");
    }
    said
}

#[test]
fn a_save_takes_no_more_than_it_was_said_to_take() {
    let said = measured("3900 plain shapes", "vsdx", &plain_shapes::file(3_900, 3));
    assert_eq!(said.lines().filter(|line| line.starts_with("TOOK") && line.ends_with(": saved")).count(), 2, "{said}");
}

/// The table of what each term is and what each save takes, for one page and three, plain shapes, long texts and BPMN Tasks, as both types. `ENGINE_SAVE_MEASURED_SHAPES` gives the numbers of shapes.
/// **The figure is over the peak by 15 percent at the most** for plain shapes from 50,000 on.
#[test]
#[ignore = "a measurement of drawings of up to 77,000 shapes: run it alone in a release build, with --ignored --nocapture"]
fn what_the_saves_of_large_drawings_take() {
    let sizes = std::env::var(SIZES).unwrap_or_else(|_| "20000,50000,69000,77000".to_owned());
    for shapes in sizes.split(',').map(|size| size.trim().parse::<usize>().expect("a number of shapes")) {
        for pages in [1, 3] {
            let file = plain_shapes::file(shapes, pages);
            for saved_as in ["vsdx", "diacraft"] {
                let said = measured(&format!("{shapes} plain shapes on {pages}"), saved_as, &file);
                let over = said.lines().filter_map(|line| line.strip_prefix("OVER")?.split(": ").nth(1)?.parse::<u64>().ok());
                assert!(shapes < 50_000 || over.max().is_none_or(|over| over <= 115), "{said}");
            }
            // Texts of 2,000 characters that no two shapes share, for a tenth of the shapes.
            let long = plain_shapes::file_with_texts(shapes / 10, pages, |i| format!("{i:x}").repeat(2_000 / format!("{i:x}").len()));
            for saved_as in ["vsdx", "diacraft"] {
                measured(&format!("{} long texts on {pages}", shapes / 10), saved_as, &long);
            }
        }
    }
    for tasks in [600, 1_700, 5_000] {
        let dir = Dir::new("tasks");
        let path = dir.path("tasks.vsdx");
        BpmnPage::of(tasks).session.execute("file.save_as", &json!({ "path": path })).expect("a page of Tasks is saved");
        let file = std::fs::read(&path).unwrap();
        for saved_as in ["vsdx", "diacraft"] {
            measured(&format!("{tasks} Tasks"), saved_as, &file);
        }
    }
}
