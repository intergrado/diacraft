//! **How often a save of a page of Tasks goes through the parts it writes**: once to write them and once to stamp them, whether the file is new or the drawing was opened from one. So a page of 5,000
//! Tasks stays under each cap of the bytes and the attributes that a save goes through.

use diacraft_engine::test_support::odg_saves::{Taken, take_last};
use diacraft_testkit::fixtures::BpmnPage;
use serde_json::{Value, json};

use super::members;
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::part_of;

/// The Tasks of the page that each cap has to leave room for.
const TASKS: u64 = 5_000;

/// The Tasks of the smaller page that is counted, and what the larger one has more: each Task takes the same.
const PAGES: (u64, u64) = (100, 50);

/// What a save goes through, by the name of its count.
const BYTES: [&str; 5] =
    ["bytes of parts scanned", "bytes copied", "bytes of start tags looked at", "bytes looked through for a name given twice", "attributes written"];

/// A save of a page of Tasks: what it took of each cap, and the bytes of the parts it wrote.
struct Save {
    what: &'static str,
    taken: Vec<Taken>,
    parts: u64,
}

impl Save {
    /// The last save, whose check `said` that it read the file and found nothing.
    fn last(what: &'static str, said: &Value, file: &[u8]) -> Save {
        assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
        let parts = ["content.xml", "styles.xml"].map(|part| part_of(file, part).len() as u64).iter().sum();
        Save { what, taken: take_last(), parts }
    }

    /// What it took of `what`.
    fn of(&self, what: &str) -> Taken {
        *self.taken.iter().find(|taken| taken.what == what).unwrap()
    }
}

/// The first save of a page of `count` Tasks, and one after a Task of the opened file was moved.
fn saves(count: u64) -> [Save; 2] {
    let (dir, name) = (Dir::new(), "tasks.odg");
    let path = dir.path(name);
    let said = BpmnPage::of(usize::try_from(count).unwrap()).run("file.save_as", json!({ "path": path }));
    let first = Save::last("the first save", &said, &dir.read(name));
    let mut s = opened(&path);
    let task = doc(&s).pages.get(0).unwrap().shapes.iter().find(|shape| members(shape) == 11).unwrap().id;
    run(&mut s, "shape.move", json!({ "page": 1, "ids": [task], "dx": 0.25, "dy": 0.25 }));
    let said = run(&mut s, "file.save", json!({}));
    [first, Save::last("a save after a move", &said, &dir.read(name))]
}

#[test]
fn a_save_of_tasks_writes_its_parts_twice_and_five_thousand_tasks_stay_under_each_cap() {
    let (small, more) = PAGES;
    for (small_page, page) in saves(small).iter().zip(&saves(small + more)) {
        let looked = page.of("bytes looked through for a name given twice").used;
        assert!(looked <= page.parts * 2 + page.parts / 8, "{}: {looked} bytes written for parts of {}", page.what, page.parts);
        for what in BYTES {
            let (less, taken) = (small_page.of(what).used, page.of(what));
            let of_all = less + (taken.used - less) * ((TASKS - small) / more);
            eprintln!(
                "{}: {of_all} of {} {what} for {TASKS} Tasks, {:.2} times the parts",
                page.what,
                taken.cap,
                taken.used as f64 / page.parts as f64
            );
            assert!(less > 0 && of_all <= taken.cap, "{}: {of_all} {what} for {TASKS} Tasks, of {}", page.what, taken.cap);
        }
    }
}
