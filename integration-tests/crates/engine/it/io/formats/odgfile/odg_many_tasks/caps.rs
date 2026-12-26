//! **What a page of Tasks takes of each cap of an `.odg` save**: counted on two small pages for the largest that a file holds, and measured on large ones by hand.

use diacraft_engine::Session;
use diacraft_engine::test_support::odg_saves::{Taken, take_last};
use diacraft_testkit::fixtures::BpmnPage;
use serde_json::json;

use super::{MOST_TASKS, formula_cell, members};
use crate::draw::shapes::edit::doc;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The Tasks of the page that a save is to hold: what the words of a refusal, Help and the docs say of an `.odg`.
const GOAL: u64 = MOST_TASKS as u64;

/// The Tasks of the smaller page that is counted. (A page of up to 50 is one process as it was opened, and a larger one is copies of it: the two are not of one kind.)
const PAGE: u64 = 100;

/// The Tasks that the larger page has more.
const STEP: u64 = 50;

/// The edits of an opened page, one after the other, each saved: one Task moved, an outline of the master changed, and a color of the master, which every Task shows.
const EDITS: [Edit; 3] = [
    ("a save after a move", move_one),
    ("a save after an edit of the master's outline", |s| edit_the_master(s, None, "Width*0.3125")),
    ("a save after an edit of the master's color", |s| edit_the_master(s, Some("FillForegnd"), "RGB(51,102,153)")),
];

/// An edit of the drawing, and what it is called.
type Edit = (&'static str, fn(&mut Session));

/// Moves the Task in the middle of the page's list.
pub(super) fn move_one(s: &mut Session) {
    let tasks: Vec<u32> = doc(s).pages.get(0).unwrap().shapes.iter().filter(|shape| members(shape) == 11).map(|shape| shape.id).collect();
    run(s, "shape.move", json!({ "page": 1, "ids": [tasks[tasks.len() / 2]], "dx": 0.25, "dy": 0.25 }));
}

/// Writes `formula` in `cell` of the first member of the Tasks' master that has an outline with a formula: in the cell of that outline without a name for it.
fn edit_the_master(s: &mut Session, cell: Option<&str>, formula: &str) {
    let master = doc(s).masters.iter().find(|master| master.shapes.get(0).is_some_and(|shape| members(shape) == 11)).unwrap();
    let (of, outlined) = formula_cell(master.shapes.get(0).unwrap().children.iter().map(|member| &**member));
    let params = json!({ "master": master.id, "id": of, "cell": cell.unwrap_or(&outlined), "formula": formula });
    run(s, "sheet.set_cell", params);
}

/// What each save of a page of `count` Tasks takes: the first, and one after each edit of the page opened. The check of each read the file.
fn taken(count: u64) -> Vec<(&'static str, Vec<Taken>)> {
    let dir = Dir::new();
    let path = dir.path("tasks.odg");
    let mut made = BpmnPage::of(usize::try_from(count).unwrap());
    let is_checked =
        |said: serde_json::Value| assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{said}");
    is_checked(made.run("file.save_as", json!({ "path": path })));
    let mut saves = vec![("the first save", take_last())];
    let mut s = opened(&path);
    for (what, edit) in EDITS {
        edit(&mut s);
        is_checked(run(&mut s, "file.save", json!({})));
        saves.push((what, take_last()));
    }
    saves
}

/// Each Task takes the same, so the counts of a page of 100 Tasks and of one of 150 say those of a page of as many as a file holds. **They do not say that such a page is saved**: what the memory left
/// gives a read of the file made is no count, and falls as the page grows. The test of the largest page saves one.
#[test]
fn each_of_fifty_tasks_takes_its_share_of_every_cap_of_a_save() {
    let (small, large) = (taken(PAGE), taken(PAGE + STEP));
    let mut over = Vec::new();
    for ((save, small), (_, large)) in small.iter().zip(&large) {
        assert!(small[0].used > 0 && small[1].used > 0, "{save} is counted: {small:?}");
        for (small, large) in small.iter().zip(large) {
            let of_the_goal = small.used + large.used.saturating_sub(small.used) * ((GOAL - PAGE) / STEP);
            eprintln!(
                "{save}: {} {} and {} on pages of {PAGE} and {}, {of_the_goal} of {} for {GOAL} Tasks",
                small.what,
                small.used,
                large.used,
                PAGE + STEP,
                small.cap
            );
            if of_the_goal > small.cap {
                over.push(format!("{save} of {GOAL} Tasks: {of_the_goal} {}, of {}", small.what, small.cap));
            }
        }
    }
    assert!(over.is_empty(), "{over:#?}");
}

#[cfg(target_os = "linux")]
mod measured {
    //! What the saves and the opens of large pages take, free and in the address space of a small machine: for a person to read.

    use std::process::Command;
    use std::time::Instant;

    use diacraft_engine::test_support::odg_saves::take_last;
    use diacraft_testkit::fixtures::BpmnPage;
    use diacraft_testkit_base::cost::status_kib;
    use serde_json::json;

    use super::{EDITS, doc, members, opened};
    use crate::io::formats::odgfile::odg_many_tasks::in_a_child::COUNT;
    use crate::support::native_common::Dir;

    /// The numbers of Tasks of the pages that are measured, `600,1700,1900` without it.
    const SIZES: &str = "ODG_MANY_TASKS_SIZES";

    /// A folder where the drawing and the first file of it stay, for other programs to measure.
    const KEEP: &str = "ODG_MANY_TASKS_KEEP";

    /// The address space of a child that is limited, in kibibytes.
    const LIMIT_KIB: u64 = 3_000_000;

    /// Does `what`, and prints how long it took, and the most that the process held in it and has asked for so far.
    fn step<T>(count: usize, name: &str, what: impl FnOnce() -> T) -> T {
        let reset = std::fs::write("/proc/self/clear_refs", "5").is_ok();
        let started = Instant::now();
        let result = what();
        let (took, mib) = (started.elapsed().as_secs_f64(), |key: &str| status_kib(key).unwrap_or(0) >> 10);
        let peak = if reset { "peak" } else { "peak so far" };
        println!("TASKS {count}\t{name}\t{took:.1} s\t{peak} {} MiB\taddress space {} MiB", mib("VmHWM"), mib("VmPeak"));
        result
    }

    /// Prints what the last save took of each cap.
    fn print_taken(count: usize, save: &str) {
        for taken in take_last() {
            let share = taken.used as f64 / taken.cap.max(1) as f64 * 100.0;
            println!("COUNT {count}\t{save}\t{}\t{}\t{}\t{share:.1} %", taken.what, taken.used, taken.cap);
        }
    }

    /// Prints what a read of the file takes.
    fn print_read(count: usize, path: &str) {
        let bytes = std::fs::read(path).unwrap();
        let limits = diacraft_odg::Limits::default();
        let (read, report) = step(count, "a read of the file alone", || diacraft_odg::read_partial(&bytes, &limits));
        let (work, cost) = (&report.work, report.index.read_cost());
        println!(
            "READ {count}\t{}\tfile {} bytes, {} inflated, {} elements, {} attributes, {} events, {} items of {}, {} of them the document file's, {} path units, {} shapes",
            read.err().map_or("read", |refusal| refusal.class()),
            bytes.len(),
            work.package.inflated,
            work.elements,
            work.attributes,
            work.package.xml_events,
            work.items,
            limits.max_items,
            work.docfile_items,
            work.path_units,
            work.shapes_built
        );
        println!(
            "READ {count}\ttree {} of {}, model {} bytes, beside it {}",
            cost.tree_nodes,
            limits.max_read_xml_nodes,
            cost.model_bytes(),
            cost.transient_bytes()
        );
    }

    /// The child: the page is saved, read, opened, and saved after each edit. A refusal is printed and ends the page.
    #[test]
    #[ignore = "a child process of the measurement below"]
    fn child() {
        let Some(count) = std::env::var(COUNT).ok().and_then(|text| text.parse::<usize>().ok()) else { return };
        let dir = Dir::new();
        let path = dir.path("tasks.odg");
        let mut made = step(count, "the page made", || BpmnPage::of(count));
        println!("TASKS {count}\tthe Task in the middle has the ID {}", made.tasks[made.middle()]);
        let keep = std::env::var(KEEP).ok();
        if let Some(keep) = &keep {
            made.run("file.save_as", json!({ "path": format!("{keep}/tasks-{count}.diacraft") }));
        }
        let saved = step(count, "the first save", || made.session.execute("file.save_as", &json!({ "path": path })));
        print_taken(count, "the first save");
        let said = match saved {
            Ok(said) => said,
            Err(refusal) => return println!("TASKS {count}\trefused: {refusal}"),
        };
        println!("TASKS {count}\tchecked {}", said["checked"]);
        drop(made);
        if let Some(keep) = &keep {
            std::fs::copy(&path, format!("{keep}/tasks-{count}.odg")).unwrap();
        }
        print_read(count, &path);
        let mut s = step(count, "an open", || opened(&path));
        for (what, edit) in EDITS {
            step(count, "the edit itself", || edit(&mut s));
            let saved = step(count, what, || s.execute("file.save", &json!({})));
            print_taken(count, what);
            match saved {
                Ok(said) => println!("TASKS {count}\tedited {}, checked {}", said["edited"], said["checked"]),
                Err(refusal) => return println!("TASKS {count}\t{what} was refused: {refusal}"),
            }
        }
        drop(s);
        let tasks = step(count, "the last file opened", || {
            doc(&opened(&path)).pages.get(0).unwrap().shapes.iter().filter(|shape| members(shape) == 11).count()
        });
        println!("TASKS {count}\t{tasks} Tasks opened, no abort");
    }

    /// Prints the figures of the pages, each free and in the address space of a small machine.
    #[test]
    #[ignore = "a measurement for a person to read: run it alone in a release build, with --ignored --nocapture"]
    fn what_a_page_of_tasks_takes() {
        let sizes = std::env::var(SIZES).unwrap_or_else(|_| "600,1700,1900".to_owned());
        let exe = std::env::current_exe().unwrap();
        for count in sizes.split(',') {
            for limit in [String::new(), format!("ulimit -v {LIMIT_KIB} && ")] {
                let child = "io::formats::odgfile::odg_many_tasks::caps::measured::child";
                let script = format!("{limit}exec \"$0\" --exact {child} --ignored --nocapture --test-threads=1");
                let out = Command::new("/bin/sh").arg("-c").arg(script).arg(&exe).env(COUNT, count.trim()).output().unwrap();
                eprintln!("PAGE of {count} Tasks{}: {}", if limit.is_empty() { "" } else { ", in 3,000,000 KiB" }, out.status);
                eprintln!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            }
        }
    }
}
