//! A desktop or control Open, with the test host holding the actual read until a later frame, a dropped file that waits for its turn behind a question, and a close that waits for a name.

use diacraft_engine::Session;
use diacraft_ui_egui::{ControlReply, DiacraftApp, DocumentOpens};
use serde_json::Value;

use super::*;
use crate::support::send;

fn finish_after_controls(desktop: Option<&DocumentOpens>, commands: &[(&str, Value)], revision_delta: u64) -> (Window, Option<ControlReply>) {
    let _memory = Memory::on();
    let host = Page::new();
    let (tx, rx) = channel();
    let mut w = egui_kittest::Harness::builder().with_size([900.0, 600.0]).build_eframe(|cc| {
        let app = DiacraftApp::new(Session::new(), Some(rx))
            .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
            .with_file_host(host.clone());
        match desktop {
            Some(opens) => app.with_document_opens(opens.clone(), &cc.egui_ctx),
            None => app,
        }
    });
    run_command(&mut w, "file.new", json!({}));
    let path = place("incoming.vsdx");
    memfs::put(&path, fixture::two_pages_vsdx(), Keep::Once).unwrap();
    let open_reply = if let Some(opens) = desktop {
        opens.push(&path);
        None
    } else {
        Some(send(&tx, "engine.execute", json!({"command": "file.open", "params": {"path": path}})))
    };
    w.step();
    assert!(w.state().opening_now().is_some() && w.state().is_modal_open());
    let revision = w.state().session().revision();
    let answers: Vec<_> = commands.iter().map(|(id, params)| send(&tx, "engine.execute", json!({"command": id, "params": params}))).collect();
    w.step();
    for answer in answers {
        answer.try_recv().expect("the control command was answered").expect("the command succeeded on the outgoing drawing");
    }
    assert!(w.state().opening_now().is_some(), "the read is still pending after the control replies");
    assert_eq!(w.state().session().revision(), revision + revision_delta, "the outgoing redraw revision");
    w.rest();
    assert!(w.state().opening_now().is_none());
    assert_eq!(host.released.lock().unwrap().as_slice(), [path], "the input file is released once");
    (w, open_reply.map(|answer| answer.try_recv().unwrap()))
}

#[test]
fn a_control_edit_acknowledged_during_a_desktop_open_stays_in_its_tab() {
    let opens = DocumentOpens::default();
    let (mut w, _) = finish_after_controls(Some(&opens), &[("page.rename", json!({"id": 1, "name": "Acknowledged edit"}))], 1);
    assert_eq!(page_names(&w), ["One", "Two"], "the file is open");
    assert!(w.state().open_error().is_none() && !w.state().prompt_open());
    run_command(&mut w, "window.showView", json!({"view": 1}));
    assert_eq!(page_names(&w), ["Acknowledged edit"], "beside the drawing with the edit");
    assert!(w.state().is_dirty());
}

/// The same edit while a program's `file.open` is read: the file was to take the drawing's place, so it is not opened, and the edit is kept.
#[test]
fn a_control_edit_acknowledged_during_a_program_s_open_keeps_the_drawing_in_front() {
    let (w, reply) = finish_after_controls(None, &[("page.rename", json!({"id": 1, "name": "Acknowledged edit"}))], 1);
    assert_eq!(page_names(&w), ["Acknowledged edit"]);
    assert!(w.state().is_dirty());
    let said = w.state().open_error().unwrap().to_owned();
    assert!(said.starts_with("The drawing changed while incoming.vsdx was opening."), "{said}");
    assert_eq!(reply.unwrap().unwrap_err(), said);
}

#[test]
fn a_persisted_view_change_without_a_redraw_revision_is_kept_and_the_opener_gets_the_error() {
    // A blank drawing starts with the grid off, so the change is to show it.
    let (mut w, reply) = finish_after_controls(None, &[("window.settings.set", json!({"grid": true}))], 0);
    assert_eq!(page_names(&w), ["Page-1"]);
    assert_eq!(w.state_mut().execute("window.settings", &json!({})).unwrap()["grid"], true);
    assert!(w.state().is_dirty());
    assert_eq!(Some(reply.unwrap().unwrap_err().as_str()), w.state().open_error());
}

#[test]
fn open_replaces_the_same_document_after_no_edit_a_no_op_or_an_edit_undone() {
    for (commands, revision_delta) in [
        (vec![], 0),
        // The grid as a blank drawing has it (off): a no-op.
        (vec![("window.settings.set", json!({"grid": false})), ("document.inspect", json!({}))], 0),
        (vec![("page.rename", json!({"id": 1, "name": "Temporary"})), ("edit.undo", json!({}))], 2),
    ] {
        let (w, reply) = finish_after_controls(None, &commands, revision_delta);
        assert!(reply.unwrap().is_ok());
        assert_eq!(page_names(&w), ["One", "Two"]);
        assert!(w.state().open_error().is_none());
    }
}

/// A file waits behind a question about a close: the window asks for no frame while the question is open, and the answer gives the file its turn with no other input.
#[test]
fn a_drop_that_waits_behind_a_question_asks_for_no_frame_and_opens_after_the_answer() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    page.drops.lock().unwrap().push(("a.png".to_owned(), engine_png()));
    page.drops.lock().unwrap().push(("b.vsdx".to_owned(), fixture::two_pages_vsdx()));
    // The window is closed in the frame that places the picture, before the drawing has its turn.
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    for _ in 0..10 {
        w.step();
    }
    assert!(w.state().prompt_open(), "the drawing has changes: the question is up, and the second file waits");
    for step in 0..50 {
        w.step();
        let delay = w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay);
        assert_ne!(delay, Some(Duration::ZERO), "step {step}: the window asks for a frame at once while it waits for the answer");
    }
    assert!(w.state().session_numbered(2).is_none());
    press(&mut w, "prompt.cancel");
    // A file opens in more frames in a row than `rest` allows: a frame is stepped only while the window asks for one itself.
    for _ in 0..100 {
        if w.output().viewport_output.get(&ViewportId::ROOT).map(|v| v.repaint_delay) != Some(Duration::ZERO) {
            break;
        }
        w.step();
    }
    assert_eq!(w.state().window_title(), "b.vsdx - DiaCraft", "the second had its turn");
    assert_eq!(memfs::entries(), 0);
}

/// An Open beside a drawing with changes asks nothing, so no chosen file is held for an answer.
#[test]
fn an_open_beside_a_drawing_with_changes_leaves_no_file_in_memory() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    page.will_pick("beside.vsdx", fixture::two_pages_vsdx());
    open_dialog(&mut w);
    assert!(!w.state().prompt_open() && w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(page_names(&w), ["One", "Two"]);
    assert!(w.state().session_numbered(1).is_some_and(Session::is_dirty), "the drawing with changes is open behind it");
    assert_eq!((memfs::entries(), memfs::bytes_held()), (0, 0));
    assert_eq!(page.released.lock().unwrap().len(), 1);
}

/// A close saves first, finds the drawing's file changed, and is sent to Save As: it waits for the window's own card for a name, and Cancel there calls it off.
#[test]
fn a_close_that_is_sent_to_save_as_waits_for_the_name_card() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with_a_save_to_hand_over(&page);
    let own = w.state().session().path().unwrap().to_path_buf();
    memfs::put(&own, fixture::demo_vsdx(), Keep::Held).unwrap();
    let close_and_save_as = |w: &mut Window| {
        file_close(w);
        press(w, "prompt.save");
        w.rest();
        press(w, "changed.save_as");
        w.rest();
        assert!(w.state().name_card_open());
    };
    close_and_save_as(&mut w);
    press(&mut w, "name_card.cancel");
    w.rest();
    assert_eq!(page_names(&w)[0], "Keep these edits");
    assert!(w.state().is_dirty() && page.delivered().is_empty(), "nothing was saved, and nothing closed");

    close_and_save_as(&mut w);
    press(&mut w, "name_card.name");
    key(&mut w, Key::A, ctrl());
    w.input_mut().events.push(Event::Text("kept.vsdx".to_owned()));
    w.rest();
    press(&mut w, "name_card.save");
    w.rest();
    assert_eq!(page.delivered_names(), ["kept.vsdx"]);
    assert!(page_names(&w).first().is_none_or(|name| name != "Keep these edits"), "the drawing closed once it was handed over");
}
