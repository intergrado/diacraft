//! **What a save says that it holds at once is no less than what the process holds, and not far above it** ([`SAID`]): the figure is what decides whether a large drawing is saved, and what the reads of
//! the file made are given. The other test of this is the garden's (`garden_panel_files/odg_size.rs`), whose shapes share little and which is far from what a save may hold.

use diacraft_engine::Session;
use diacraft_engine::test_support::odg_saves::take_last;
use diacraft_testkit::fixtures::BpmnPage;
use diacraft_testkit_base::cost::{run_child, status_kib};
use serde_json::{Value, json};

use super::caps::move_one;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// The count of a save that is compared with the process.
const SAID: &str = "bytes of memory held at once";

/// The most times what the process holds that a save may say of a drawing of thousands of shapes: a quarter above it, and a quarter of that again for what a read is charged above what it holds.
const MOST_TIMES: f64 = 1.55;

/// The drawing of the child: the numbers of Tasks, and the file it is saved from.
const PAGE: &str = "ODG_HELD_PAGE";

/// The address space of the child: more than a save may hold, so that what it holds is the save's own bound.
const ADDRESS_SPACE_KIB: u64 = 6_000_000;

const CHILD: &str = "io::formats::odgfile::odg_many_tasks::held::child";

/// What the program holds in bytes once it has opened and saved a drawing: its code, its masters, its fonts, and what a small drawing made with `made` left of the memory that it took. No count of a save
/// has those.
fn of_the_program(made: fn(usize) -> Session, edit: fn(&mut Session), folder: &str) -> u64 {
    let small = format!("{folder}/small.odg");
    run(&mut made(1), "file.save_as", json!({ "path": small }));
    let mut s = opened(&small);
    edit(&mut s);
    run(&mut s, "file.save", json!({}));
    drop(s);
    status_kib("VmRSS").unwrap() * 1024
}

/// Saves the drawing of `s` with `command`, and holds what the save says to what the process held in it, without the `program` ([`of_the_program`]): it says no less than `least` times that. The check read
/// the file and found nothing.
#[track_caller]
fn assert_what_is_said_is_held(s: &mut Session, (program, least): (u64, f64), (what, command, params): (&str, &str, Value)) -> Value {
    std::fs::write("/proc/self/clear_refs", "5").unwrap();
    let before = status_kib("VmRSS").unwrap() * 1024;
    let said = run(s, command, params);
    let held = status_kib("VmHWM").unwrap() * 1024 - program;
    assert_eq!((&said["checked"]["done"], &said["checked"]["classes"]), (&json!(true), &json!([])), "{what}: {said}");
    let taken = take_last().into_iter().find(|taken| taken.what == SAID).unwrap();
    let times = taken.used as f64 / held as f64;
    println!(
        "HELD {what}: {} bytes said, {held} held by the process beside the {program} of the program, {before} before the save: {times:.2} times",
        taken.used
    );
    assert!(times >= least, "{what} says {} bytes and the process held {held}: {times:.3} times", taken.used);
    assert!(times <= MOST_TIMES, "{what} says {} bytes and the process held {held}: {times:.2} times", taken.used);
    assert!(taken.used <= taken.cap, "{what} says {} bytes of {}", taken.used, taken.cap);
    said
}

/// What a child of [`saves_say_what_they_hold`] does: it makes the drawing of so many shapes with `made` and keeps it as a `.diacraft` file, or opens that and saves it as an `.odg`, or opens that and
/// saves it again after `edit`. Each in a process of its own, whose memory holds nothing of what came before. Each save says no less than the process holds.
pub(crate) fn child_of_a_page(made: fn(usize) -> Session, edit: fn(&mut Session)) {
    child_that_says(made, edit, 1.0);
}

/// [`child_of_a_page`] where each save says at least `least` times what the process holds: less than all of it only for a page that is far from what a save may hold.
pub(crate) fn child_that_says(made: fn(usize) -> Session, edit: fn(&mut Session), least: f64) {
    let Ok(page) = std::env::var(PAGE) else { return };
    let (step, rest) = page.split_once(' ').unwrap();
    let (count, folder) = rest.split_once(' ').unwrap();
    let (kept, odg) = (format!("{folder}/page.diacraft"), format!("{folder}/page.odg"));
    if step == "made" {
        run(&mut made(count.parse().unwrap()), "file.save_as", json!({ "path": kept }));
        return;
    }
    let program = (of_the_program(made, edit, folder), least);
    let mut s = opened(if step == "first" { &kept } else { &odg });
    let said = if step == "first" {
        assert_what_is_said_is_held(&mut s, program, (&format!("the first save of {count}"), "file.save_as", json!({ "path": odg })))
    } else {
        edit(&mut s);
        assert_what_is_said_is_held(&mut s, program, (&format!("a save of {count} after an edit"), "file.save", json!({})))
    };
    assert_eq!((&said["edited"], &said["warnings"]), (&json!(true), &json!([])), "the places of the members are in the file");
}

/// Makes a drawing of `count` shapes, saves it, opens it, changes it and saves it again, each in the `child`, whose saves are held to what they say.
#[track_caller]
pub(crate) fn saves_say_what_they_hold(child: &str, count: usize) {
    let dir = Dir::new();
    let folder = dir.path("").trim_end_matches('/').to_owned();
    for step in ["made", "first", "again"] {
        let (is_done, printed) = run_child(child, PAGE, &format!("{step} {count} {folder}"), ADDRESS_SPACE_KIB);
        assert!(is_done, "{step}: {printed}");
        // (The harness begins the line of the first of them with the name of its test.)
        printed.lines().filter_map(|line| line.get(line.find("HELD")?..)).for_each(|line| eprintln!("{line}"));
    }
}

#[test]
#[ignore = "a child process of the tests below"]
fn child() {
    child_of_a_page(|count| BpmnPage::of(count).session, move_one);
}

#[test]
fn the_saves_of_600_tasks_say_what_they_hold() {
    saves_say_what_they_hold(CHILD, 600);
}

/// Both saves of the largest page that a person is told of are within the memory that a save may hold, with the places of the members in the file.
#[test]
#[ignore = "some ten minutes and 3 GB without optimisation"]
fn the_saves_of_5000_tasks_say_what_they_hold() {
    saves_say_what_they_hold(CHILD, 5_000);
}
