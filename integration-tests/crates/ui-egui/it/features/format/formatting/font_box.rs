//! The Font box and the Text dialog's face: the scan of the machine's faces off the window's thread, the list and its keys, the face the program
//! carries, and the names shown while the scan goes and when it ends.

use std::sync::Mutex;
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use diacraft_engine::measure::scan_fonts_with;
use diacraft_engine::measure::set_measure_fonts;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_ui_egui::font_list::Scan;
use egui_kittest::kittest::By;

use crate::edit::text::editing::edit_window_with;

use super::*;

/// The families of the machine are found on a thread of their own, never in a frame: the list says it is loading, the window goes on drawing,
/// and the families are there when the scan answers. A family chosen is the shape's font.
#[test]
fn the_font_list_is_found_off_the_windows_thread_and_a_family_chosen_is_the_font() {
    let (release, held) = channel::<()>();
    let held = Mutex::new(held);
    let scan: diacraft_ui_egui::font_list::Scan = Arc::new(move || {
        // Held until the test lets it go, or for twenty seconds.
        let _ = held.lock().map(|rx| rx.recv_timeout(Duration::from_secs(20)));
        vec!["Test Serif".to_owned(), "Test Sans".to_owned(), "Test Mono".to_owned()]
    });
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_font_scan(scan));
    let ids = three_shapes(&mut w);
    assert!(!w.state().fonts_scanning(), "nothing is scanned until the list is wanted");
    let font_box = w.state().element("ribbon.Home.Font").unwrap().rect.center();
    click(&mut w, font_box);
    let frames = w.state().frames();
    for _ in 0..4 {
        w.step();
    }
    assert!(w.state().frames() >= frames + 4, "frames are drawn while the scan is held");
    assert!(w.state().fonts_scanning(), "the scan is going");
    assert!(w.state().element("font.loading").is_some(), "and the list says so");
    assert!(w.state().element("font.item.Test Sans").is_none());
    release.send(()).unwrap();
    w.rest();
    assert!(w.state().element("font.loading").is_none());
    let items = elements_named(&w, "font.item.");
    let names: Vec<&str> = items.iter().map(|(n, ..)| n.as_str()).collect();
    // The shapes' cells name no face, so `shape.formatting` names the face they are drawn in: with none shared with the engine, that is the bundled
    // default, `Ubuntu`. The machine's list lacks it: the list holds it first, as it holds any face the shapes have that the machine lacks, and then the
    // families found, sorted. (The name is pinned here and not read back from the engine or the window: a name that changed would not fail a test that
    // computed it.)
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Ubuntu"), "the face the shapes are drawn in is named");
    assert_eq!(w.state().font_mix(), Mix::One(Some("Ubuntu".to_owned())), "the Font box names it");
    assert_eq!(names, ["font.item.Ubuntu", "font.item.Test Mono", "font.item.Test Sans", "font.item.Test Serif"], "sorted, as found");
    // Typing narrows the list.
    type_text(&mut w, "serif");
    assert_eq!(elements_named(&w, "font.item.").len(), 1);
    hit(&mut w, "font.item.Test Serif");
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Test Serif"));
    assert_eq!(w.state().font_mix(), Mix::One(Some("Test Serif".to_owned())));
    // Opened again, the list is there at once, and a name typed that no font has is taken as it is.
    hit(&mut w, "ribbon.Home.Font");
    assert_eq!(elements_named(&w, "font.item.").len(), 3, "the scan is not made again");
    type_text(&mut w, "Nowhere Display");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Nowhere Display"));
}

/// Page Down and Page Up move by a page every time in the Font box's list of many families.
#[test]
fn page_down_and_page_up_move_by_a_page_in_the_font_list() {
    let scan: Scan = Arc::new(|| (0..100).map(|n| format!("Face {n:03}")).chain(["Ubuntu".to_owned()]).collect());
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_font_scan(scan));
    let _ids = three_shapes(&mut w);
    hit(&mut w, "ribbon.Home.Font");
    w.rest();
    key(&mut w, Key::Tab, Modifiers::NONE);
    let focused = |w: &Window| -> String {
        w.query_all(By::new().predicate(|node| node.is_focused())).next().and_then(|node| node.accesskit_node().label()).unwrap_or_default()
    };
    assert_eq!(focused(&w), "Face 000");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    let first = focused(&w);
    let step = first.strip_prefix("Face ").and_then(|n| n.parse::<usize>().ok()).expect("a face name");
    assert!(step > 1, "a page down moves more than one row: {first}");
    key(&mut w, Key::PageDown, Modifiers::NONE);
    assert_eq!(focused(&w), format!("Face {:03}", step * 2), "the next page down moves as far as the first");
    key(&mut w, Key::PageUp, Modifiers::NONE);
    assert_eq!(focused(&w), first, "a page up comes back a page");
}

/// The desktop programs carry the handwriting face (`hand-drawn.md`), so a scan that reads nothing from the machine finds it, the
/// Font box lists it under its own name, and a shape set in it holds that name.
#[test]
fn the_font_box_lists_the_handwriting_face_the_program_carries_and_a_shape_takes_it() {
    let scan: Scan = Arc::new(|| FontDb::bundled().families());
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_font_scan(scan));
    let ids = three_shapes(&mut w);
    hit(&mut w, "ribbon.Home.Font");
    w.rest();
    let listed: Vec<String> = elements_named(&w, "font.item.").into_iter().map(|(name, ..)| name).collect();
    assert!(listed.iter().any(|name| name == "font.item.Caveat"), "{listed:?}");
    hit(&mut w, "font.item.Caveat");
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Caveat"));
}

/// Faces of known names for a scan to find. The default of the set is `Liberation Sans` (`FontDb::default_family`: it comes before the other face), which is
/// not the bundled default, so a Font box that has read the set names something else than one that has not.
fn found_faces() -> FontDb {
    let mut db = FontDb::empty();
    for family in ["Ashlar", "Liberation Sans"] {
        assert_eq!(db.add_font_data(SynthFont::new(family).ascii(500).build()).added, 1, "{family}");
    }
    db
}

/// What the Text dialog's face box shows now.
fn dialog_face(w: &Window) -> String {
    w.get_by_label("Font face").value().unwrap_or_default()
}

/// Whether the last frame asked for another within 200 ms.
fn repaint_soon(w: &Window) -> bool {
    let delay = w.output().viewport_output.get(&egui::ViewportId::ROOT).map(|v| v.repaint_delay);
    delay.is_some_and(|d| d <= Duration::from_millis(200))
}

/// **The Font box names the face the shapes are drawn in, and reads it again when the scan of the machine's faces ends**. The scan is held:
/// the box (and the Text dialog's face box) name the bundled default, and the window asks for a frame every tenth of a second. The scan is let go, and with no
/// edit, no click and no change of selection, only frames, both boxes name the default of the faces the scan found; the window stops asking.
#[test]
fn the_font_box_names_the_bundled_face_while_the_scan_goes_and_the_scanned_one_when_it_ends() {
    let (release, gate) = channel::<()>();
    let gate = Mutex::new(gate);
    let fonts = scan_fonts_with(move || {
        // Held until the test lets it go, or for twenty seconds.
        let _ = gate.lock().map(|rx| rx.recv_timeout(Duration::from_secs(20)));
        found_faces()
    });
    // The list of the Text dialog is found by a scan of its own, which answers at once: it is about the list and not about the face.
    let list: Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_font_watch(fonts.clone()).with_font_scan(list));
    let ids = three_shapes(&mut w);
    assert!(!fonts.is_ready(), "the scan is held");
    assert_eq!(w.state().font_mix(), Mix::One(Some("Ubuntu".to_owned())), "while the scan goes the box names the bundled default");
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    assert_eq!(dialog_face(&w), "Ubuntu", "and the Text dialog's face box, which is not blank");
    // The picture of the page asks for a frame once the view has stood still (`REST_AFTER`, by the window's clock, which the test moves): let that pass first, so
    // that what is left to ask for is the scan's.
    w.advance(Duration::from_secs(2));
    w.rest();
    w.step();
    assert!(repaint_soon(&w), "the window asks for a frame while the scan goes");
    for _ in 0..4 {
        w.step();
    }
    assert!(!fonts.is_ready() && w.state().font_mix() == Mix::One(Some("Ubuntu".to_owned())), "frames alone do not change it while the scan is held");
    let revision = w.state().session().revision();
    release.send(()).unwrap();
    // Only frames from here on: the first to find the scan over takes its answer.
    let start = Instant::now();
    while !fonts.is_ready() {
        assert!(start.elapsed() < Duration::from_secs(30), "the scan was let go and no frame took its answer");
        w.step();
        std::thread::sleep(Duration::from_millis(2));
    }
    w.rest();
    assert_eq!(w.state().session().revision(), revision, "nothing was edited");
    assert_eq!(w.state().font_mix(), Mix::One(Some("Liberation Sans".to_owned())), "the box names the default of the faces the scan found");
    assert_eq!(dialog_face(&w), "Liberation Sans", "and so does the Text dialog's face box");
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Liberation Sans"), "the engine names the same face");
    w.advance(Duration::from_secs(2));
    w.rest();
    w.step();
    assert!(!repaint_soon(&w), "the window stops asking when the scan is over");
    set_measure_fonts(None);
}

/// The Text dialog's Font tab names the face the shapes are drawn in and does not narrow its list to it; OK with the name untouched sends nothing (the name
/// shown is not a choice); a face typed replaces the name (the box is selected when it takes the keyboard) and narrows the list; a face chosen is the shapes'.
#[test]
fn the_text_dialog_names_the_drawn_face_lists_every_face_and_what_is_typed_replaces_the_name() {
    let scan: Scan = Arc::new(|| vec!["Test Serif".to_owned(), "Test Sans".to_owned(), "Test Mono".to_owned()]);
    let mut w = edit_window_with(WIDE, |app: DiacraftApp| app.with_font_scan(scan));
    let ids = three_shapes(&mut w);
    let revision = w.state().session().revision();
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    assert_eq!(dialog_face(&w), "Ubuntu", "the face box names the face the shapes are drawn in");
    assert_eq!(elements_named(&w, "textdialog.font.item.").len(), 3, "the list is not narrowed to that face (no family found has it in its name)");
    hit(&mut w, "textdialog.ok");
    assert!(w.state().window_state()["textDialog"].is_null(), "OK closes the dialog");
    assert_eq!(w.state().session().revision(), revision, "the name shown was not chosen, so OK sends nothing");
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    hit(&mut w, "textdialog.font");
    type_text(&mut w, "serif");
    assert_eq!(dialog_face(&w), "serif", "what is typed replaces the name");
    assert_eq!(elements_named(&w, "textdialog.font.item.").len(), 1, "and narrows the list");
    hit(&mut w, "textdialog.font.item.Test Serif");
    assert_eq!(dialog_face(&w), "Test Serif");
    hit(&mut w, "textdialog.ok");
    assert_eq!(w.state().session().revision(), revision + 1);
    assert_eq!(look(&w, ids[2]).font.as_deref(), Some("Test Serif"));
}
