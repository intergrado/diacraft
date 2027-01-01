//! A save in three calls (`Session::begin_save`, `SaveJob::make` and `MadeSave::write`, `Session::finish_save`): the file made beside the session is the file of the command, and what the session is
//! told of it fits the drawing as it is by then.
//!
//! **The second and third calls run on another thread in every test here.** The clock is held, so that two saves of the same drawing are the same bytes.

use std::sync::Arc;
use std::thread::ThreadId;

use diacraft_engine::file::WriteGate;
use diacraft_engine::prefs::{MemoryStore, MyShapesStore};
use diacraft_engine::test_support::disk_write::{confirm, leave_unconfirmed};
use diacraft_engine::test_support::saves::made_on;
use diacraft_engine::{EngineError, MadeSave, Result, SaveJob, Session};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::io::across::across::png;
use crate::support::native_common::{Dir, PINNED, opened, pinned, vsdx_drawing};
use crate::support::odg_build::{Drawing, rect_on};
use crate::{run, snapshot};

/// Every way a drawing is saved to a file of its own.
const DRAWINGS: [Case; 10] = [
    Case { label: "a VSDX file spliced", start: edited_vsdx, command: "file.save", params: nothing, file: "a.vsdx" },
    Case { label: "a VSDX file from the model", start: made, command: "file.save_as", params: |dir| to(dir, "out.vsdx"), file: "out.vsdx" },
    Case { label: "a VSDX file as another", start: edited_vsdx, command: "file.save_as", params: |dir| to(dir, "out.vsdx"), file: "out.vsdx" },
    Case { label: "an .odg spliced", start: edited_odg, command: "file.save", params: nothing, file: "a.odg" },
    Case { label: "an .odg from the model", start: made, command: "file.save_as", params: |dir| to(dir, "out.odg"), file: "out.odg" },
    Case { label: "an .odg with a picture as VSDX", start: edited_odg, command: "file.save_as", params: |dir| to(dir, "out.vsdx"), file: "out.vsdx" },
    Case {
        label: "a VSDX file of repeated IDs as .odg",
        start: repeated,
        command: "file.save_as",
        params: |dir| to(dir, "out.odg"),
        file: "out.odg",
    },
    Case { label: "a .diacraft file", start: made, command: "file.save_as", params: |dir| to(dir, "out.diacraft"), file: "out.diacraft" },
    Case { label: "a draw.io file", start: made, command: "file.save_as", params: |dir| to(dir, "out.drawio"), file: "out.drawio" },
    Case { label: "a scene", start: made, command: "file.save_as", params: |dir| to(dir, "out.excalidraw"), file: "out.excalidraw" },
];

/// The saves of stencils: one open for editing to a new file and to its own, and a copy of one that comes with DiaCraft.
const STENCILS: [Case; 4] = [
    Case {
        label: "a new stencil",
        start: |_| new_stencil(),
        command: "stencil.save_as",
        params: |dir| json!({ "stencil": "file-1", "path": dir.path("Mine.vssx") }),
        file: "Mine.vssx",
    },
    Case {
        label: "a new .diacraft-stencil",
        start: |_| new_stencil(),
        command: "stencil.save_as",
        params: |dir| json!({ "stencil": "file-1", "path": dir.path("Mine.diacraft-stencil") }),
        file: "Mine.diacraft-stencil",
    },
    Case {
        label: "a stencil into its own file",
        start: saved_stencil,
        command: "stencil.save",
        params: |_| json!({ "stencil": "file-1" }),
        file: "Mine.vssx",
    },
    Case {
        label: "a copy of a built-in stencil",
        start: |_| pinned(),
        command: "stencil.save_as",
        params: |dir| json!({ "stencil": "basic", "path": dir.path("Copy.vssx") }),
        file: "Copy.vssx",
    },
];

/// A drawing or a stencil that is saved: how its session starts, and the command of the save with its params in a folder.
struct Case {
    label: &'static str,
    start: fn(&Dir) -> Session,
    command: &'static str,
    params: fn(&Dir) -> Value,
    /// The file the save writes.
    file: &'static str,
}

// ------------------------------------------------------------------------------------------------------------------------------- the drawings

fn nothing(_: &Dir) -> Value {
    json!({})
}

fn to(dir: &Dir, name: &str) -> Value {
    json!({ "path": dir.path(name) })
}

/// Drops a rectangle on the first page, whose id is another in an `.odg` than in a new drawing.
fn drop_box(s: &mut Session, x: f64) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": x, "y": 3.0 }));
}

fn made(_: &Dir) -> Session {
    let mut s = pinned();
    drop_box(&mut s, 2.0);
    drop_box(&mut s, 5.0);
    s
}

fn edited_vsdx(dir: &Dir) -> Session {
    let mut s = opened(&dir.write("a.vsdx", &vsdx_drawing()));
    drop_box(&mut s, 5.0);
    s
}

/// An `.odg` of a box and a picture, which a VSDX file holds in another form than the drawing does.
fn edited_odg(dir: &Dir) -> Session {
    let picture = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="P" svg:width="4cm" svg:height="2cm" svg:x="8cm" svg:y="8cm"><draw:image xlink:href="Pictures/p.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#;
    let page = format!("{}{picture}", rect_on("gr1", "A", (2.0, 2.0, 4.0, 2.0), "hello"));
    let mut s = opened(&dir.write("a.odg", &Drawing::new().page(&page).file("Pictures/p.png", &png(7)).bytes()));
    drop_box(&mut s, 5.0);
    s
}

/// A VSDX file with two shapes of one `ID`, which an `.odg` cannot tell apart: the save gives the second another.
fn repeated(dir: &Dir) -> Session {
    let two = format!("{}{}", shape(5, r#"<Cell N="Width" V="2.50"/>"#), shape(5, r#"<Cell N="Width" V="1.50"/>"#));
    opened(&dir.write("a.vsdx", &VsdxBuilder::new().page(PageSpec::new(1, "First").shapes(&two)).build()))
}

/// A drawing, and a stencil open for editing with one master and no file. The master is a copy: two sessions give a new one two identities, and the files of the two would differ.
fn new_stencil() -> Session {
    let mut s = pinned();
    let id = run(&mut s, "stencil.new", json!({ "units": "metric" }))["id"].clone();
    assert_eq!(id, "file-1");
    run(&mut s, "master.copy_to", json!({ "from": "basic", "masters": ["5-Point Star"], "stencil": id }));
    s
}

fn saved_stencil(dir: &Dir) -> Session {
    let mut s = new_stencil();
    run(&mut s, "stencil.save_as", json!({ "stencil": "file-1", "path": dir.path("Mine.vssx") }));
    run(&mut s, "master.copy_to", json!({ "from": "basic", "masters": ["6-Point Star"], "stencil": "file-1" }));
    s
}

// ------------------------------------------------------------------------------------------------------------------------------- the calls

/// What goes to another thread. (A `SaveJob` or a `MadeSave` that may not would not compile here.)
fn sent<T: Send>(goes: T) -> T {
    goes
}

/// Runs `work` on another thread → what it gave, and the thread.
fn apart<T: Send>(work: impl FnOnce() -> T + Send) -> (T, ThreadId) {
    std::thread::scope(|scope| scope.spawn(|| (work(), std::thread::current().id())).join().unwrap())
}

/// The second and third calls of a save, on another thread.
fn made_and_written(job: SaveJob) -> Result<MadeSave> {
    let job = sent(job);
    let made = apart(move || {
        let mut made = job.make()?;
        made.write()?;
        Ok(made)
    });
    made.0.map(sent)
}

/// The save `command`, with `meanwhile` done to the session while the file is made.
fn beside(s: &mut Session, command: &str, params: &Value, meanwhile: impl FnOnce(&mut Session)) -> Result<Value> {
    let job = s.begin_save(command, params)?;
    meanwhile(s);
    let made = made_and_written(job)?;
    s.finish_save(made)
}

/// How many shapes stand on the first page.
fn boxes(s: &Session) -> usize {
    s.document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// How many shapes stand on the first page of the file at `path`.
fn boxes_in(path: &str) -> usize {
    boxes(&opened(path))
}

/// What a session holds and says beside the paths of its files: twins that differ in it were not saved alike.
fn kept(s: &mut Session) -> (Value, bool, usize, u64, Vec<String>, Option<u64>, u64, Value) {
    let (documents, held) = (run(s, "document.list", json!({})), s.budget().held());
    let seen = snapshot(s);
    let journal = seen.journal.into_iter().map(|(id, _)| id).collect();
    (documents, s.is_dirty(), seen.undo_steps, seen.revision, journal, s.model_held(), held, run(s, "file.status", json!({})))
}

/// The answer with the folder of the test taken out of its paths.
fn nowhere(answer: &Value, dir: &Dir) -> String {
    answer.to_string().replace(&dir.path(""), "")
}

#[test]
fn a_save_made_on_another_thread_is_the_file_of_today() {
    for Case { label, start, command, params, file } in DRAWINGS.iter().chain(&STENCILS) {
        let (one, two) = (Dir::new(), Dir::new());
        let (mut today, mut apart) = (start(&one), start(&two));
        let answer = run(&mut today, command, params(&one));
        let other = beside(&mut apart, command, &params(&two), |_| {}).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(nowhere(&answer, &one), nowhere(&other, &two), "{label}: the answers");
        assert!(one.read(file) == two.read(file), "{label}: the files differ");
        assert_eq!(kept(&mut today), kept(&mut apart), "{label}: what the session holds");
        assert_eq!(today.document(), apart.document(), "{label}: the drawing");
        // And the save after it goes on from the same file, model and marks.
        for s in [&mut today, &mut apart] {
            drop_box(s, 7.0);
        }
        if command.starts_with("file.") {
            let (answer, other) = (run(&mut today, "file.save", json!({})), beside(&mut apart, "file.save", &json!({}), |_| {}).unwrap());
            assert_eq!(answer, other, "{label}: the answers of the next save");
            assert!(one.read(file) == two.read(file), "{label}: the files of the next save differ");
        }
    }
}

#[test]
fn a_check_made_on_another_thread_answers_as_the_command_does_and_writes_nothing() {
    let dir = Dir::new();
    let mut s = edited_odg(&dir);
    let (params, before, files) = (to(&dir, "out.vsdx"), snapshot(&s), dir.files());
    let answer = beside(&mut s, "file.check_compatibility", &params, |_| {}).unwrap();
    assert_eq!(answer, run(&mut s, "file.check_compatibility", params));
    assert_eq!(answer["writer"], "vsdx_model");
    assert_eq!((snapshot(&s), dir.files()), (before, files));
}

/// The command makes its file on the thread that runs it, which is the window's when a person saves, and a save in three calls makes it where the caller says.
#[test]
fn a_command_saves_on_its_own_thread_and_a_job_where_it_is_made() {
    let (dir, here) = (Dir::new(), std::thread::current().id());
    let mut s = made(&dir);
    let before = made_on(here);
    run(&mut s, "file.save_as", to(&dir, "a.diacraft"));
    assert_eq!(made_on(here) - before, 1);
    drop_box(&mut s, 7.0);
    let job = s.begin_save("file.save", &json!({})).unwrap();
    let (made, there) = apart(move || job.make());
    let mut made = made.unwrap();
    made.write().unwrap();
    s.finish_save(made).unwrap();
    assert_eq!((made_on(here) - before, made_on(there)), (1, 1));
}

// ------------------------------------------------------------------------------------------------------------------------------- the drawing meanwhile

#[test]
fn a_drawing_changed_meanwhile_stays_unsaved_and_keeps_the_change() {
    for Case { label, start, command, params, file } in &DRAWINGS {
        let dir = Dir::new();
        let mut s = start(&dir);
        let saved = boxes(&s);
        let answer = beside(&mut s, command, &params(&dir), |s| drop_box(s, 7.0)).unwrap_or_else(|e| panic!("{label}: {e}"));
        assert_eq!(answer["dirty"], true, "{label}: {answer}");
        assert_eq!(boxes_in(&dir.path(file)), saved, "{label}: the file holds the drawing as it was when the save began");
        assert_eq!((boxes(&s), s.is_dirty()), (saved + 1, true), "{label}: the session keeps the change, unsaved");
        assert_eq!(s.path().unwrap().to_str().unwrap(), dir.path(file), "{label}: the file is the drawing's own");
        // The drawing as it was saved is clean, by an undo and by nothing else.
        run(&mut s, "edit.undo", json!({}));
        assert_eq!((boxes(&s), s.is_dirty()), (saved, false), "{label}: undone, the drawing is the one that was saved");
        run(&mut s, "edit.redo", json!({}));
        assert_eq!((boxes(&s), s.is_dirty()), (saved + 1, true), "{label}: redone, it is not");
        // The next save holds the change, and so does the one after it.
        for more in 1..=2 {
            let answer = run(&mut s, "file.save", json!({}));
            assert_eq!((boxes_in(&dir.path(file)), s.is_dirty()), (saved + more, false), "{label}: save {more}: {answer}");
            drop_box(&mut s, 7.0 + more as f64);
        }
    }
}

/// A save across that could not give the drawing the form of its file: the drawing takes it at the next save, whether it was changed back or not.
#[test]
fn a_drawing_changed_while_it_was_saved_across_takes_the_form_of_its_file_at_the_next_save() {
    for undone in [true, false] {
        let dir = Dir::new();
        let mut s = edited_odg(&dir);
        beside(&mut s, "file.save_as", &to(&dir, "out.vsdx"), |s| drop_box(s, 7.0)).unwrap();
        let boxed = |s: &Session| s.document().unwrap().pages.get(0).unwrap().shapes.iter().any(|shape| shape.sheet.cell("ImgWidth").is_some());
        assert!(!boxed(&s), "the frame of the .odg");
        if undone {
            run(&mut s, "edit.undo", json!({}));
        }
        let answer = run(&mut s, "file.save", json!({}));
        assert!(boxed(&s), "the picture as the VSDX file holds it");
        assert!(!answer.to_string().contains("no room"), "{answer}");
        // From then on a save is spliced into the file.
        drop_box(&mut s, 9.0);
        let answer = run(&mut s, "file.save", json!({}));
        assert!(answer["parts"]["kept"].as_u64().unwrap() > 0, "{answer}");
        assert_eq!(boxes_in(&dir.path("out.vsdx")), boxes(&s));
    }
}

/// The drawing goes back over an earlier save across while a save of it is made: the file has the form of what was saved, and the next save of the drawing writes it whole.
#[test]
fn a_drawing_undone_over_a_save_across_while_it_is_saved_takes_the_next_save() {
    let dir = Dir::new();
    let mut s = edited_odg(&dir);
    let first = boxes(&s);
    run(&mut s, "file.save_as", to(&dir, "out.vsdx"));
    drop_box(&mut s, 7.0);
    beside(&mut s, "file.save_as", &to(&dir, "out.odg"), |s| {
        for _ in 0..2 {
            run(s, "edit.undo", json!({}));
        }
    })
    .unwrap();
    assert_eq!((boxes(&s), boxes_in(&dir.path("out.odg"))), (first - 1, first + 1));
    run(&mut s, "file.save", json!({}));
    assert_eq!((boxes_in(&dir.path("out.odg")), s.is_dirty()), (first - 1, false));
}

#[test]
fn a_stencil_changed_meanwhile_keeps_the_change_and_takes_the_name_of_its_file() {
    let dir = Dir::new();
    let mut s = new_stencil();
    let params = json!({ "stencil": "file-1", "path": dir.path("Mine.vssx") });
    let answer = beside(&mut s, "stencil.save_as", &params, |s| {
        run(s, "master.new", json!({ "stencil": "file-1", "name": "Pump" }));
    })
    .unwrap();
    assert_eq!((&answer["dirty"], &answer["stencil"]), (&json!(true), &json!("file-1")));
    let entry = |s: &mut Session| run(s, "document.list", json!({}))["documents"][1].clone();
    assert_eq!((&entry(&mut s)["title"], &entry(&mut s)["unsaved"]), (&json!("Mine"), &json!(true)));
    let masters = |path: &str| {
        let mut other = pinned();
        run(&mut other, "stencil.open", json!({ "path": path }))["masters_total"].clone()
    };
    assert_eq!(masters(&dir.path("Mine.vssx")), 1);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((&entry(&mut s)["title"], &entry(&mut s)["unsaved"]), (&json!("Mine"), &json!(false)));
    run(&mut s, "edit.redo", json!({}));
    run(&mut s, "stencil.save", json!({ "stencil": "file-1" }));
    assert_eq!((masters(&dir.path("Mine.vssx")), &entry(&mut s)["unsaved"]), (json!(2), &json!(false)));
}

/// The drawing is found where it is: a master window opened meanwhile is the active document, and is told nothing.
#[test]
fn a_drawing_that_is_not_the_active_document_any_more_is_saved_all_the_same() {
    let dir = Dir::new();
    let mut s = made(&dir);
    let master = run(&mut s, "master.new", json!({ "name": "Valve" }))["id"].clone();
    beside(&mut s, "file.save_as", &to(&dir, "a.vsdx"), |s| {
        run(s, "master.edit", json!({ "master": master }));
    })
    .unwrap();
    assert!(s.path().is_none() && !s.drawing_is_dirty(), "the window has no file, and the drawing is saved");
    assert_eq!(s.drawing_path().unwrap().to_str().unwrap(), dir.path("a.vsdx"));
}

#[test]
fn a_drawing_replaced_meanwhile_is_left_alone() {
    let dir = Dir::new();
    let mut s = made(&dir);
    let job = s.begin_save("file.save_as", &to(&dir, "a.vsdx")).unwrap();
    run(&mut s, "file.new", json!({}));
    drop_box(&mut s, 1.0);
    let before = snapshot(&s);
    let answer = s.finish_save(made_and_written(job).unwrap()).unwrap();
    assert_eq!(answer["drawing_gone"], true, "{answer}");
    assert!(answer["warnings"][0].as_str().unwrap().contains("closed or replaced while it was being saved"), "{answer}");
    assert_eq!(snapshot(&s), before, "the new drawing has no file, and the journal no save");
    assert_eq!(boxes_in(&dir.path("a.vsdx")), 2, "the file holds the drawing that was saved");
    // A window opens a file in a session of its own, which takes the place of the one the save was begun in.
    let job = s.begin_save("file.save_as", &to(&dir, "b.vsdx")).unwrap();
    let mut other = pinned();
    let before = snapshot(&other);
    drop(s);
    assert_eq!(other.finish_save(made_and_written(job).unwrap()).unwrap()["drawing_gone"], true);
    assert_eq!((snapshot(&other), boxes_in(&dir.path("b.vsdx"))), (before, 1));
}

/// The drawing is counted in the memory of the process while the save alone holds it, and not after.
#[test]
fn the_memory_of_a_drawing_that_was_replaced_is_counted_until_its_save_is_done() {
    let dir = Dir::new();
    let mut s = made(&dir);
    for k in 0..40 {
        drop_box(&mut s, f64::from(k % 8));
    }
    let drawing = s.model_held().unwrap();
    let job = s.begin_save("file.save_as", &to(&dir, "a.vsdx")).unwrap();
    run(&mut s, "file.new", json!({}));
    let beside = s.budget().held();
    drop(job);
    assert_eq!(beside - s.budget().held(), drawing);
}

// ------------------------------------------------------------------------------------------------------------------------------- the file meanwhile

#[test]
#[cfg(unix)]
fn a_failed_write_leaves_the_file_and_the_session() {
    use std::os::unix::fs::PermissionsExt;

    let dir = Dir::new();
    std::fs::create_dir(dir.path("held")).unwrap();
    let path = dir.write("held/a.vsdx", &vsdx_drawing());
    let mut s = opened(&path);
    drop_box(&mut s, 5.0);
    let (before, status) = (snapshot(&s), run(&mut s, "file.status", json!({})));
    let mode = |mode| std::fs::set_permissions(dir.path("held"), std::fs::Permissions::from_mode(mode)).unwrap();
    let mut made = s.begin_save("file.save", &json!({})).unwrap().make().unwrap();
    mode(0o555);
    if std::fs::write(dir.path("held/probe"), b"x").is_ok() {
        mode(0o755);
        return; // A user who writes anywhere (root) has no folder that cannot be written.
    }
    let refused = apart(|| made.write()).0.unwrap_err().to_string();
    mode(0o755);
    assert!(refused.contains("the drawing could not be saved: the file or its folder cannot be written"), "{refused}");
    assert_eq!(dir.read("held/a.vsdx"), vsdx_drawing(), "the old file is as it was");
    assert_eq!((snapshot(&s), run(&mut s, "file.status", json!({}))), (before.clone(), status));
    // The file is still in memory: the write may be made again, and what was not written is no save.
    apart(|| made.write()).0.unwrap();
    s.finish_save(made).unwrap();
    assert!(!s.is_dirty() && dir.read("held/a.vsdx") != vsdx_drawing());
    drop_box(&mut s, 7.0);
    let before = snapshot(&s);
    let unwritten = s.begin_save("file.save", &json!({})).unwrap().make().unwrap();
    let refused = s.finish_save(unwritten).unwrap_err().to_string();
    assert!(refused.contains("the file was not written, so there is no save to finish"), "{refused}");
    assert_eq!(snapshot(&s), before);
}

#[test]
fn a_file_changed_on_the_disk_between_begin_and_write_is_not_replaced() {
    for (force, name) in [(false, "a.vsdx"), (false, "a.odg"), (true, "a.vsdx")] {
        let dir = Dir::new();
        let mut s = if name == "a.odg" { edited_odg(&dir) } else { edited_vsdx(&dir) };
        let before = snapshot(&s);
        let job = s.begin_save("file.save", &json!({ "force": force })).unwrap();
        dir.write(name, b"what another program wrote");
        let made = made_and_written(job);
        if force {
            s.finish_save(made.unwrap()).unwrap();
            assert_eq!(boxes_in(&dir.path(name)), boxes(&s), "with `force` the file is replaced");
            continue;
        }
        match made.err() {
            Some(EngineError::ChangedOnDisk { msg, .. }) => assert!(msg.contains("so it was not replaced"), "{msg}"),
            other => panic!("{name}: {other:?}"),
        }
        assert_eq!(dir.read(name), b"what another program wrote");
        assert_eq!(snapshot(&s), before);
        assert!(s.is_dirty());
        // A file that was taken away is written again, as the command does it.
        std::fs::remove_file(dir.path(name)).unwrap();
        beside(&mut s, "file.save", &json!({}), |_| {}).unwrap();
        assert_eq!(boxes_in(&dir.path(name)), boxes(&s));
    }
}

/// A folder that the system does not confirm is said in the answer, on whatever thread the file was written: the write of the save is the one that says so.
#[test]
fn a_save_into_a_folder_that_is_not_confirmed_says_flushed_false_wherever_it_was_written() {
    let dir = Dir::new();
    let folder = std::path::PathBuf::from(dir.path(""));
    let mut s = made(&dir);
    let mut saved = |command: &str, params: Value, confirmed: bool, here: bool| {
        let job = s.begin_save(command, &params).unwrap();
        let written = || {
            if !confirmed {
                leave_unconfirmed(&folder);
            }
            let mut made = job.make().unwrap();
            made.write().unwrap();
            confirm(&folder);
            made
        };
        let made = if here { written() } else { apart(written).0 };
        let answer = s.finish_save(made).unwrap();
        assert_eq!(answer.get("flushed"), (!confirmed).then_some(&json!(false)), "{command} {here}: {answer}");
        assert_eq!((answer["dirty"].as_bool(), s.is_dirty()), (Some(false), false), "the file holds the drawing");
        drop_box(&mut s, 7.0);
    };
    for here in [false, true] {
        for name in ["a.vsdx", "a.odg", "a.diacraft", "a.drawio"] {
            saved("file.save_as", to(&dir, name), false, here);
            saved("file.save", json!({}), false, here);
            saved("file.save", json!({}), true, here);
        }
    }
    // The command says the same.
    leave_unconfirmed(&folder);
    assert_eq!(run(&mut s, "file.save", json!({}))["flushed"], false);
    confirm(&folder);
}

/// The write of a save is behind the gate of the job that makes it: one that was stopped before it began leaves the file, the drawing and the session as they were, and says so.
#[test]
fn a_save_whose_job_was_stopped_writes_nothing_and_is_told_to_no_session() {
    let dir = Dir::new();
    let mut s = edited_vsdx(&dir);
    let (before, status) = (snapshot(&s), run(&mut s, "file.status", json!({})));
    let gate = Arc::new(WriteGate::default());
    let job = s.begin_save("file.save", &json!({})).unwrap();
    let (stopped, made) = apart(|| {
        gate.around(|| {
            let mut made = job.make().unwrap();
            assert!(gate.shut(), "no write is under way");
            (made.write(), made)
        })
    })
    .0;
    let refused = stopped.unwrap_err().to_string();
    assert!(refused.contains("the drawing could not be saved: the writing was stopped"), "{refused}");
    assert_eq!((dir.read("a.vsdx"), dir.files()), (vsdx_drawing(), vec!["a.vsdx".to_owned()]), "the old file, and no other beside it");
    let refused = s.finish_save(made).unwrap_err().to_string();
    assert!(refused.contains("the file was not written, so there is no save to finish"), "{refused}");
    assert_eq!((snapshot(&s), run(&mut s, "file.status", json!({}))), (before, status));
    assert!(s.is_dirty(), "the drawing is unsaved");
    // The gate is the job's own: the next save is written.
    beside(&mut s, "file.save", &json!({}), |_| {}).unwrap();
    assert_eq!((boxes_in(&dir.path("a.vsdx")), s.is_dirty()), (boxes(&s), false));
}

/// The folders that automation may write are in force where the file is written: a link put at the name meanwhile is refused there, and what it leads to is not written.
#[test]
#[cfg(unix)]
fn the_roots_of_the_request_are_in_force_on_the_other_thread() {
    use diacraft_engine::file_access::{AutomationRoots, confine_automation};

    let (inside, outside) = (Dir::new(), Dir::new());
    let root = std::path::PathBuf::from(inside.path(""));
    let roots = AutomationRoots::new(&[&root], &[&root]).unwrap().unwrap();
    let theirs = outside.write("theirs.vsdx", b"theirs");
    let mut s = made(&inside);
    let params = to(&inside, "a.vsdx");
    let job = confine_automation(Some(&roots), || s.begin_save("file.save_as", &params)).unwrap();
    std::os::unix::fs::symlink(&theirs, inside.path("a.vsdx")).unwrap();
    let refused = made_and_written(job).err().expect("the link is refused").to_string();
    assert!(refused.contains("the drawing could not be saved"), "{refused}");
    assert_eq!(outside.read("theirs.vsdx"), b"theirs");
    assert!(std::fs::symlink_metadata(inside.path("a.vsdx")).unwrap().file_type().is_symlink(), "the link was not replaced");
    let refused = confine_automation(Some(&roots), || s.begin_save("file.save_as", &to(&outside, "b.vsdx"))).err().unwrap().to_string();
    assert!(refused.contains("the drawing could not be saved"), "{refused}");
}

/// The last call is the request's too, though the window makes it in a frame of its own: a file of My Shapes is written, and the copy of a stencil opened, within the folders the request may reach.
#[test]
#[cfg(unix)]
fn the_roots_of_the_request_are_in_force_in_the_last_call() {
    use diacraft_engine::file_access::{AutomationRoots, confine_automation};
    use diacraft_engine::prefs::DesktopStore;

    let (inside, outside) = (Dir::new(), Dir::new());
    let root = std::path::PathBuf::from(inside.path(""));
    let roots = AutomationRoots::new(&[&root], &[&root]).unwrap().unwrap();
    let theirs = {
        let mut other = new_stencil();
        run(&mut other, "stencil.save_as", json!({ "stencil": "file-1", "path": outside.path("Theirs.vssx") }));
        outside.read("Theirs.vssx")
    };
    let mut s = new_stencil();
    s.set_my_shapes_store(Arc::new(DesktopStore::new(root)));
    let mut finished = |params: Value, link: &str, before_the_write: bool| {
        let put_a_link = || {
            let _ = std::fs::remove_file(inside.path(link));
            std::os::unix::fs::symlink(outside.path("Theirs.vssx"), inside.path(link)).unwrap();
        };
        let job = confine_automation(Some(&roots), || s.begin_save("stencil.save_as", &params)).unwrap();
        if before_the_write {
            put_a_link();
        }
        let made = made_and_written(job).unwrap();
        if !before_the_write {
            put_a_link();
        }
        let before = snapshot(&s);
        let refused = s.finish_save(made).unwrap_err().to_string();
        assert_eq!(snapshot(&s), before, "{refused}");
        assert_eq!(outside.read("Theirs.vssx"), theirs, "{refused}");
        refused
    };
    let refused = finished(json!({ "stencil": "file-1", "my_shapes": "Mine.vssx" }), "Mine.vssx", true);
    assert!(refused.contains("the stencil could not be saved"), "{refused}");
    let copy = json!({ "stencil": "basic", "path": inside.path("Copy.vssx") });
    let refused = finished(copy, "Copy.vssx", false);
    assert!(refused.contains("--automation-read-root"), "the stencil outside is not opened: {refused}");
}

#[test]
fn a_file_of_my_shapes_is_written_by_the_last_call() {
    let store = Arc::new(MemoryStore::new());
    let mut s = new_stencil();
    s.set_my_shapes_store(store.clone());
    let job = s.begin_save("stencil.save_as", &json!({ "stencil": "file-1", "my_shapes": "Mine" })).unwrap();
    let made = made_and_written(job).unwrap();
    assert!(store.list().unwrap().is_empty(), "the store is the session's");
    let answer = s.finish_save(made).unwrap();
    assert_eq!((answer["dirty"].as_bool(), store.list().unwrap().len()), (Some(false), 1), "{answer}");
}

// ------------------------------------------------------------------------------------------------------------------------------- what is refused

#[test]
fn what_can_be_told_before_a_file_is_made_is_refused_by_the_first_call_in_the_words_of_the_command() {
    let dir = Dir::new();
    let mut s = made(&dir);
    let cases = [
        ("file.save", json!({})),
        ("file.save", json!({ "path": "x" })),
        ("file.save_as", json!({})),
        ("file.save_as", to(&dir, "a.txt")),
        ("file.save_as", to(&dir, "a.fodg")),
        ("file.save_as", json!({ "path": dir.path("a.vsdx"), "page": 1 })),
        ("file.save_as", json!({ "path": dir.path("a.bpmn"), "page": 1 })),
        ("file.check_compatibility", json!({})),
        ("stencil.save", json!({ "stencil": "basic" })),
        ("stencil.save_as", json!({ "stencil": "basic", "path": dir.path("a.vsdx") })),
    ];
    let before = snapshot(&s);
    for (command, params) in cases {
        let words = s.execute(command, &params).unwrap_err().to_string();
        assert_eq!(s.begin_save(command, &params).err().map(|e| e.to_string()), Some(words), "{command} {params}");
    }
    for command in ["edit.undo", "file.export", "no.such"] {
        assert!(matches!(s.begin_save(command, &json!({})).err(), Some(EngineError::UnknownCommand(_))), "{command}");
    }
    assert_eq!((snapshot(&s), dir.files()), (before, Vec::new()));
    // The clock the tests hold is the one the save records.
    beside(&mut s, "file.save_as", &to(&dir, "a.vsdx"), |_| {}).unwrap();
    assert_eq!(s.now(), Some(PINNED));
}
