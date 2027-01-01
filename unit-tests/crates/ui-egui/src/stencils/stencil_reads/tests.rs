use std::path::PathBuf;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use diacraft_engine::Session;
use diacraft_engine::file_access::ScopeHandle;
use egui::Context;

use super::*;

fn chosen(reads: &mut StencilReads, name: &str) -> Option<u32> {
    reads.choose(PathBuf::from(name), ScopeHandle::capture())
}

fn names(reads: &StencilReads) -> Vec<String> {
    reads.rows().into_iter().map(|(_, name)| name).collect()
}

#[test]
fn sixteen_choices_wait_and_no_more_and_one_file_waits_once() {
    let mut reads = StencilReads::default();
    let rows: Vec<Option<u32>> = (1..=16).map(|n| chosen(&mut reads, &format!("s{n}.vssx"))).collect();
    assert!(rows.iter().all(Option::is_some), "{rows:?}");
    assert_eq!(chosen(&mut reads, "s17.vssx"), None, "a seventeenth is turned away");
    assert_eq!(chosen(&mut reads, "s3.vssx"), rows[2], "a file that waits already keeps its row");
    assert_eq!(names(&reads).len(), 16);
    assert_eq!(names(&reads)[0], "s1.vssx", "in the order chosen");
    reads.close(rows[0].unwrap());
    assert_eq!(names(&reads)[0], "s2.vssx");
    assert!(chosen(&mut reads, "s17.vssx").is_some(), "there is room again");
}

#[test]
fn one_file_is_read_at_a_time_and_closed_reads_hold_the_next_back_past_four_threads() {
    let mut reads = StencilReads::default();
    let mut threads = Vec::new();
    for n in 1..=4 {
        let row = chosen(&mut reads, &format!("s{n}.vssx")).unwrap();
        let choice = reads.take_next().expect("its turn");
        let (tx, rx) = channel();
        reads.began(choice, rx);
        assert!(reads.take_next().is_none(), "one at a time");
        // The row is closed; the thread goes on.
        reads.close(row);
        threads.push(tx);
    }
    chosen(&mut reads, "s5.vssx").unwrap();
    assert!(reads.take_next().is_none(), "four threads of closed reads are still at work");
    assert!(reads.is_busy(), "and the fifth waits");
    drop(threads.pop());
    reads.forget_ended();
    assert!(reads.take_next().is_some(), "one has ended");
}

/// The files chosen until a drawing's reading began go into that drawing, with the one that is read, and those chosen since stay with the drawing they were chosen in.
#[test]
fn the_files_chosen_since_a_row_are_parted_from_those_chosen_before_and_can_be_put_back() {
    let mut reads = StencilReads::default();
    assert_eq!((reads.last_row(), reads.split_off_after(0).is_busy()), (0, false), "nothing was chosen");
    for name in ["read.vssx", "waits.vssx"] {
        chosen(&mut reads, name).unwrap();
    }
    let choice = reads.take_next().unwrap();
    let (_thread, done) = channel();
    reads.began(choice, done);
    let last = reads.last_row();
    assert!(!reads.split_off_after(last).is_busy(), "no file was chosen since");
    for name in ["later.vssx", "last.vssx"] {
        chosen(&mut reads, name).unwrap();
    }
    let mut later = reads.split_off_after(last);
    assert_eq!(names(&reads), ["read.vssx", "waits.vssx"]);
    assert_eq!(names(&later), ["later.vssx", "last.vssx"]);
    chosen(&mut later, "newest.vssx").unwrap();
    reads.take_back(later);
    assert_eq!(names(&reads), ["read.vssx", "waits.vssx", "later.vssx", "last.vssx", "newest.vssx"], "no tab was added: they wait as they did");
    let rows: std::collections::BTreeSet<u32> = reads.rows().into_iter().map(|(row, _)| row).collect();
    assert_eq!(rows.len(), 5, "each has a row of its own: {:?}", reads.rows());
}

/// Draws nothing: runs what the window does before every frame until `done`.
fn advance_until(app: &mut DiacraftApp, ctx: &Context, done: impl Fn(&DiacraftApp) -> bool) {
    let started = Instant::now();
    while !done(app) {
        assert!(started.elapsed() < Duration::from_secs(30), "the window did not get there");
        app.advance_stencil_dialog(ctx);
        std::thread::sleep(Duration::from_millis(2));
    }
}

#[test]
fn a_chosen_stencil_is_read_on_a_thread_and_taken_in_a_later_frame() {
    use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};

    let path = std::env::temp_dir().join(format!("diacraft-read-beside-{}.vssx", std::process::id()));
    let cells = r#"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let bytes = VsdxBuilder::new()
        .document_type("application/vnd.ms-visio.stencil.main+xml") // brand-ok: a content type the format defines
        .master(MasterSpec::new(1, "Box").shapes(&shape(5, cells)))
        .build();
    std::fs::write(&path, bytes).unwrap();
    let chosen = path.clone();
    let picker: crate::files::file_open::FilePicker = std::sync::Arc::new(move || Some(chosen.clone()));
    let ctx = Context::default();
    let mut app = DiacraftApp::new(Session::new(), None).with_stencil_picker(picker);
    app.pick_stencil(&ctx);
    advance_until(&mut app, &ctx, |app| !app.stencil_dialog_open());
    assert!(app.reading_stencils() && app.session.stencils().is_empty(), "the file is read beside the window's thread");
    advance_until(&mut app, &ctx, |app| !app.reading_stencils());
    assert_eq!(app.session.stencils().len(), 1);
    assert_eq!(app.notice(), None);
    std::fs::remove_file(path).unwrap();
}
