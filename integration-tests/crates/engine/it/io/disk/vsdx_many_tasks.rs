//! **A page of thousands of BPMN Tasks as a `.vsdx`.** A Task is a group of twelve shapes with the geometry of every mark it can show, and the file writes each whole: some 3,820 XML items and 33 kB.
//! So a drawing that is small in the session is a page of many millions of items in its file, which the save, the check that reads it back, and the open all take one shape at a time.
#[cfg(target_os = "linux")]
use std::process::Command;
use std::time::Instant;

use diacraft_doc::{Page, Shape, Value as Held};
use diacraft_engine::Session;
use diacraft_testkit::fixtures::BpmnPage;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape_with};
use diacraft_testkit_base::cost::status_kib;
use diacraft_vsdx::Limits;
use diacraft_vsdx::limits::WEB_MAX_MEMORY;
use serde_json::{Value, json};

use crate::support::odg_build::Dir;

/// The `.vsdx` that the child opens.
const FILE: &str = "ENGINE_VSDX_MANY_TASKS_FILE";

/// What the child does with it: [`EDIT`], [`EDIT_THE_MASTER`], [`READ`] or [`READ_AS_THE_BROWSER`].
const DO: &str = "ENGINE_VSDX_MANY_TASKS_DO";

/// The numbers of Tasks of the pages that are measured.
#[cfg(target_os = "linux")]
const SIZES: &str = "ENGINE_VSDX_MANY_TASKS";

const EDIT: &str = "edit";
const EDIT_THE_MASTER: &str = "edit the master";
const READ: &str = "read";
const READ_AS_THE_BROWSER: &str = "read as the browser";

/// What a child says before the number of formulas that the reader kept as text, for want of nodes.
const NOT_PARSED: &str = "formulas kept as text: ";

/// The last words of a child that came to its end.
const NO_ABORT: &str = "many tasks: no abort";

/// A figure of the process that the system keeps, in mebibytes; 0 where it keeps none.
fn status_mib(key: &str) -> u64 {
    status_kib(key).unwrap_or(0) >> 10
}

fn run(s: &mut Session, id: &str, params: Value) -> Value {
    s.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

fn first_page(s: &Session) -> &Page {
    s.document().and_then(|doc| doc.pages.get(0)).expect("a page")
}

/// The groups of the first page: the `ID` of each, its place and its number of members.
fn tasks(s: &Session) -> Vec<(u32, [f64; 2], usize)> {
    let read = |shape: &Shape, name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Held::number).expect("a place");
    let groups = first_page(s).shapes.iter().filter(|shape| !shape.children.is_empty());
    groups.map(|task| (task.id, [read(task, "PinX"), read(task, "PinY")], task.children.len())).collect()
}

/// Moves the Task in the middle of the list up by an eighth of an inch. → its place in the list.
fn move_one(s: &mut Session) -> usize {
    let of_page = tasks(s);
    let at = of_page.len() / 2;
    let page = first_page(s).id;
    run(s, "shape.move", json!({ "page": page, "ids": [of_page[at].0], "dx": 0.0, "dy": 0.125 }));
    at
}

/// A page of `count` Tasks with their flows, saved in `dir`: its path, or why no file was made.
#[cfg(target_os = "linux")]
fn saved(dir: &Dir, count: usize) -> Result<String, String> {
    let path = dir.path(&format!("tasks-{count}.vsdx"));
    let mut made = BpmnPage::of(count);
    let answer = made.session.execute("file.save_as", &json!({ "path": path }));
    answer.map(|_| path).map_err(|refusal| refusal.to_string())
}

#[test]
fn seventeen_hundred_tasks_are_saved_and_opened() {
    let dir = Dir::new();
    let path = dir.path("tasks.vsdx");
    let mut made = BpmnPage::of(1_700);
    made.run("file.save_as", json!({ "path": path }));
    let mut read = opened(&path);
    let places = tasks(&made.session);
    assert_eq!(places.len(), 1_700);
    assert_eq!(tasks(&read), places);
    assert_eq!(first_page(&read).connects.len(), first_page(&made.session).connects.len());
    drop(made);
    // One Task moved, and the drawing saved into its file: the file holds that drawing.
    let at = move_one(&mut read);
    run(&mut read, "file.save", json!({}));
    let again = opened(&path);
    let moved = tasks(&again);
    assert!((moved[at].1[1] - places[at].1[1] - 0.125).abs() < 1e-9, "{:?} was moved from {:?}", moved[at], places[at]);
    let (page, of_file) = (first_page(&read), first_page(&again));
    assert_eq!(page.shapes.len(), of_file.shapes.len());
    let differs = page.shapes.iter().zip(of_file.shapes.iter()).find(|(shape, of_file)| shape != of_file);
    assert!(differs.is_none(), "the shape {:?} is not in the file as it is in the drawing", differs.map(|(shape, _)| shape.id));
    assert!(page.connects == of_file.connects, "the flows are glued as they were");
}

/// The items of sixteen hundred Tasks in a file that another program made: more than one tree may have, in groups of twelve shapes of 107 cells.
#[test]
fn an_opened_file_of_sixteen_hundred_tasks() {
    let cells: String = (0..107).map(|at| cell(&format!("C{at}"), "1")).collect();
    let group = |at: u32| {
        let first = at * 13 + 1;
        let members: String = (1..=12).map(|member| shape_with(first + member, " Type=\"Shape\"", &cells)).collect();
        shape_with(first, " Type=\"Group\"", &format!("<Shapes>{members}</Shapes>"))
    };
    let shapes: String = (0..1_600).map(group).collect();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Tasks").shapes(&shapes)).build();
    drop(shapes);
    let (_, report) = diacraft_vsdx::read(&bytes, &Limits::default()).unwrap_or_else(|e| panic!("{e}"));
    assert!(report.stats.max_xml_items > 6_200_000, "{} items on the page", report.stats.max_xml_items);
    let dir = Dir::new();
    let s = opened(&dir.write("tasks.vsdx", &bytes));
    let page = first_page(&s);
    assert_eq!(page.shapes.len(), 1_600);
    assert!(page.shapes.iter().all(|group| group.children.len() == 12));
}

/// Does `what`, and says how long it took, the most the process held and what the session is charged.
fn step(s: &mut Session, name: &str, what: impl FnOnce(&mut Session)) {
    let started = Instant::now();
    what(s);
    println!(
        "TASKS   {name}: {:.1} s, VmPeak {} MiB, VmHWM {} MiB, {} bytes charged",
        started.elapsed().as_secs_f64(),
        status_mib("VmPeak"),
        status_mib("VmHWM"),
        s.model_held().unwrap_or(0)
    );
}

/// Makes the lines of the Tasks' master thicker, or says why that was refused.
fn edit_the_master(s: &mut Session) {
    let doc = s.document().expect("a drawing");
    let id = first_page(s).shapes.iter().find(|shape| !shape.children.is_empty()).and_then(|task| task.master).expect("the master of a Task");
    let shape = doc.masters.iter().find(|master| master.id == id).and_then(|master| master.shapes.get(0)).expect("a shape of the master").id;
    if let Err(refusal) = s.execute("sheet.set_cell", &json!({ "master": id, "id": shape, "cell": "LineWeight", "formula": "3 pt" })) {
        println!("TASKS   the edit of the master was refused: {refusal}");
    }
}

/// Opens the file, saves it as another, and saves that after a move of one Task and, when `master` says so, after an edit of the Tasks' master. The last file opens, with every Task where it is.
fn there_and_back(path: &str, master: bool) {
    let mut s = Session::isolated();
    step(&mut s, "open", |s| drop(run(s, "file.open", json!({ "path": path }))));
    let to = format!("{path}.saved.vsdx");
    step(&mut s, "first save", |s| drop(run(s, "file.save_as", json!({ "path": to }))));
    step(&mut s, "a move", |s| {
        move_one(s);
    });
    step(&mut s, "save after a move", |s| drop(run(s, "file.save", json!({}))));
    if master {
        step(&mut s, "an edit of the master", edit_the_master);
        step(&mut s, "save after an edit of the master", |s| drop(run(s, "file.save", json!({}))));
    }
    let places = tasks(&s);
    drop(s);
    let again = opened(&to);
    assert!(tasks(&again) == places, "every Task is in the file, where it is in the drawing");
    let _ = std::fs::remove_file(&to);
}

/// Reads the file with an allowance of memory, and says how it ended and what was charged.
fn read_within(path: &str, max_memory: u64) {
    let bytes = std::fs::read(path).expect("the file");
    let started = Instant::now();
    let (read, report) = diacraft_vsdx::read_partial(&bytes, &Limits { max_memory, ..Limits::default() });
    println!(
        "TASKS   {}: {:.1} s, VmPeak {} MiB, {} bytes charged at the most and {} at the end beside a package of {}, {} items on the page, {} formula nodes, {NOT_PARSED}{}",
        read.as_ref().map(|_| "read".to_owned()).unwrap_or_else(|refusal| format!("refused, {}: {refusal}", refusal.class())),
        started.elapsed().as_secs_f64(),
        status_mib("VmPeak"),
        report.stats.memory_peak,
        report.stats.memory_bytes,
        report.stats.file_bytes + report.stats.uncompressed_bytes,
        report.stats.max_xml_items,
        report.stats.formula_nodes,
        report.formula_errors.get("too_many_nodes").copied().unwrap_or(0)
    );
}

#[test]
#[ignore = "run by the tests below in a process of its own; alone it needs the file in the environment"]
fn vsdx_many_tasks_child() {
    let path = std::env::var(FILE).expect("the file");
    match std::env::var(DO).expect("what is done").as_str() {
        EDIT => there_and_back(&path, false),
        EDIT_THE_MASTER => there_and_back(&path, true),
        READ => read_within(&path, Limits::default().max_memory),
        READ_AS_THE_BROWSER => read_within(&path, WEB_MAX_MEMORY),
        other => panic!("nothing is done for {other}"),
    }
    println!("{NO_ABORT}");
}

/// Does `what` with the file at `path` in a process of its own, with an address space of 3,000,000 KiB when it is `limited`. → what it printed.
#[cfg(target_os = "linux")]
fn child(path: &str, what: &str, limited: bool) -> String {
    let limit = if limited { "ulimit -v 3000000 && " } else { "" };
    let script = format!("{limit}exec \"$0\" --exact io::disk::vsdx_many_tasks::vsdx_many_tasks_child --ignored --nocapture --test-threads=1");
    let exe = std::env::current_exe().unwrap();
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(FILE, path).env(DO, what).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    eprintln!("TASKS  {what}{}: {}", if limited { ", in 3,000,000 KiB" } else { "" }, out.status);
    eprintln!("{}", text.lines().filter(|line| line.contains("TASKS")).collect::<Vec<_>>().join("\n"));
    text
}

#[test]
#[cfg(target_os = "linux")]
#[ignore = "a page of 167 MB of XML, saved three times and opened twice: run by hand, in release"]
fn five_thousand_tasks_there_and_back() {
    let dir = Dir::new();
    let path = saved(&dir, 5_000).expect("a page of 5,000 Tasks is saved");
    let text = child(&path, EDIT, true);
    assert!(text.contains(NO_ABORT), "{text}");
    // The drawing has its formulas, and not their text alone.
    let read = child(&path, READ, true);
    assert!(read.contains(&format!("{NOT_PARSED}0\n")), "{read}");
}

/// What the open and each save of a page of Tasks take, free and in an address space of 3,000,000 KiB, and what a read is charged, with the allowance of a program and with that of the browser.
/// `ENGINE_VSDX_MANY_TASKS` gives the numbers of Tasks (`600,1700,5000,7900` without it).
#[test]
#[cfg(target_os = "linux")]
#[ignore = "a measurement for a person to read: run it alone in a release build, with --ignored --nocapture"]
fn what_a_page_of_tasks_takes() {
    let sizes = std::env::var(SIZES).unwrap_or_else(|_| "600,1700,5000,7900".to_owned());
    for count in sizes.split(',').map(|text| text.trim().parse::<usize>().expect("a number of Tasks")) {
        let dir = Dir::new();
        let started = Instant::now();
        let path = match saved(&dir, count) {
            Ok(path) => path,
            Err(refusal) => {
                eprintln!("TASKS {count}: not saved after {:.1} s: {refusal}", started.elapsed().as_secs_f64());
                continue;
            }
        };
        let size = std::fs::metadata(&path).map_or(0, |file| file.len());
        eprintln!("TASKS {count}: made and saved in {:.1} s, a file of {size} bytes", started.elapsed().as_secs_f64());
        for (what, limited) in [(EDIT_THE_MASTER, false), (EDIT_THE_MASTER, true), (READ, false), (READ, true), (READ_AS_THE_BROWSER, true)] {
            child(&path, what, limited);
        }
    }
}
