//! Copy and Cut of selected label text: the window's text box hands the host's system
//! clipboard the rich forms of the selection beside its plain text, Rich Text Format and HTML on a desktop and HTML in a browser, where egui's own copy gave
//! plain text alone. The events are those a desktop sends for Ctrl+C and Ctrl+X, the clipboard is the tests' own in the place of the system's
//! (`clipboard_shapes.rs`), and what is checked is what it was handed, the box and the drawing. Home > Copy and Cut do the same while characters are selected
//! in the box, from the ribbon's buttons, their KeyTips, a row of the Search box and a program's call.

use std::sync::Arc;

use diacraft_clipboard::{CustomFormat, Format};
use diacraft_engine::Session;
use diacraft_engine::draw::{shown_text_view, text_view};
use diacraft_engine::external::{self, Content, Kind, Read};
use diacraft_engine::formatting::{TextOffers, copy_offers};
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{Platform, cf_html};
use diacraft_ui_egui::{Browser, DiacraftApp, PageHost};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::clipboard::clipboard_shapes::{Host, Puts, Shared, send, settle, shapes};
use crate::edit::text::editing::{click_at, key, type_text};
use crate::files::fixture;
use crate::host::page_host::Page;
use crate::ribbon::keytips::{alt_tap, boxes, typed};
use crate::support::{Rest, TempDir, Window, click, fast_window, run_command};

const TEXT: &str = "text/plain;charset=utf-8";
const RTF: &str = "text/rtf";
const HTML: &str = "text/html";

/// A rectangle (shape 1) holding `Alpha beta`: `Alpha` bold, `beta` red.
fn drawing() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha beta"})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 0, "end": 5, "bold": true})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 6, "end": 10, "color": "#FF0000"})).unwrap();
    s
}

/// A window on `session` whose system clipboard is `desk`, offering the formats of `platform`.
fn window_on(session: Session, desk: &Shared, platform: Platform) -> Window {
    let app = DiacraftApp::new(session, None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Host(1, Arc::clone(desk))))
        .with_copy_platform(platform);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    w
}

/// A Linux window on [`drawing`] with the box of shape 1 open, and its clipboard.
fn opened() -> (Window, Shared) {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    open_box(&mut w, 1);
    (w, desk)
}

/// Opens the text box of shape `id`: all of its characters are selected.
fn open_box(w: &mut Window, id: u32) {
    run_command(w, "window.editText", json!({"id": id}));
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
}

/// Selects the characters `from..to` of the box, as a person does with the keys: to the start, right `from` times, then right with Shift.
fn select_chars(w: &mut Window, from: usize, to: usize) {
    key(w, Key::Home, Modifiers::NONE);
    for _ in 0..from {
        key(w, Key::ArrowRight, Modifiers::NONE);
    }
    for _ in from..to {
        key(w, Key::ArrowRight, Modifiers::SHIFT);
    }
    assert_eq!(w.state().edited_text_selection(), Some((from, to)));
}

/// One frame with `event`, and what the window waits for: what egui was asked to put on the system clipboard in that frame.
fn press(w: &mut Window, event: Event) -> Vec<String> {
    let (copies, _) = send(w, event);
    settle(w);
    copies
}

fn held(desk: &Shared, name: &str) -> Option<Vec<u8>> {
    desk.lock().unwrap().held.get(name).cloned()
}

fn held_text(desk: &Shared, name: &str) -> Option<String> {
    held(desk, name).map(|bytes| String::from_utf8(bytes).unwrap())
}

fn names(desk: &Shared) -> Vec<String> {
    desk.lock().unwrap().held.keys().cloned().collect()
}

/// What the engine offers for the characters `start..end` of shape 1 of the window's drawing as it is stored.
fn offers(w: &Window, start: usize, end: usize) -> TextOffers {
    copy_offers(w.state().session().document().unwrap(), 1, 1, None, start, end).unwrap_or_else(|p| panic!("{}", p.message))
}

fn stored(w: &Window, id: u32) -> String {
    text_view(w.state().session().document().unwrap(), 1, id).unwrap().chars
}

/// The characters DiaCraft's own paste reads from Rich Text Format.
fn rtf_characters(bytes: &[u8]) -> String {
    read_characters(Kind::Rtf, bytes)
}

/// The characters DiaCraft's own paste reads from `bytes` of `kind`.
fn read_characters(kind: Kind, bytes: &[u8]) -> String {
    match external::read(kind, bytes).unwrap() {
        Read::Content(read) => match read.content {
            Content::Text(text) => text.to_string(),
            other => panic!("not text: {other:?}"),
        },
        other => panic!("nothing to paste: {other:?}"),
    }
}

// ---- Copy --------------------------------------------------------------------------------------------------------------------------------

/// Part of a label with a bold run and a red run: the host's clipboard gets the Rich Text Format of those runs and the plain text, and egui none.
/// Nothing is sent to the drawing and the box stays as it was.
#[test]
fn a_copy_of_selected_label_text_hands_the_host_rich_text_beside_plain_text() {
    let (mut w, desk) = opened();
    select_chars(&mut w, 2, 8);
    let before = w.state().session().revision();
    assert!(press(&mut w, Event::Copy).is_empty(), "egui's plain copy would take the clipboard from the item");
    assert_eq!(names(&desk), [HTML, TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("pha be"));
    let rtf = held_text(&desk, RTF).unwrap();
    assert_eq!(Some(rtf.as_str()), offers(&w, 2, 8).rtf.as_deref(), "the engine's rich text of that range");
    assert!(rtf.contains(r"\b pha}"), "the bold run: {rtf}");
    assert!(rtf.contains(r"\red255\green0\blue0;") && rtf.contains(" be}"), "the red run: {rtf}");
    let rich = Format::Custom(CustomFormat::new("Rich Text Format", "public.rtf", "text/rtf").unwrap());
    let html = Format::Custom(CustomFormat::new("HTML Format", "public.html", "text/html").unwrap());
    assert_eq!(desk.lock().unwrap().formats_handed(), [vec![rich, html, Format::Text]], "the rich forms first, rich text before HTML");
    assert_eq!(w.state().session().revision(), before, "a copy sends nothing");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("Alpha beta"), Some((2, 8))));
}

/// A desktop copy offers HTML as well, for a program that reads no Rich Text Format: in Windows' `HTML Format` with its header, and elsewhere as a
/// document that says it is UTF-8. DiaCraft's own paste reads each form back.
#[test]
fn a_desktop_copy_offers_html_in_the_frame_its_system_wants() {
    for platform in [Platform::Windows, Platform::Mac, Platform::Unix] {
        let desk = Shared::default();
        let mut w = window_on(drawing(), &desk, platform);
        open_box(&mut w, 1);
        select_chars(&mut w, 0, 5);
        press(&mut w, Event::Copy);
        let fragment = offers(&w, 0, 5).html.unwrap();
        let got = held(&desk, HTML).unwrap_or_else(|| panic!("{platform:?}: no HTML"));
        let kind = if platform == Platform::Windows { Kind::CfHtml } else { Kind::Html };
        if platform == Platform::Windows {
            assert_eq!(got, cf_html(&fragment), "{platform:?}");
            assert_eq!(got.last(), Some(&0), "a text block of that system ends with a NUL");
        } else {
            let document = String::from_utf8(got.clone()).unwrap();
            assert!(document.starts_with("<html><head><meta http-equiv=\"content-type\" content=\"text/html; charset=utf-8\">"), "{document}");
            assert!(document.contains(&format!("<!--StartFragment-->{fragment}<!--EndFragment-->")), "{document}");
        }
        assert_eq!(read_characters(kind, &got), "Alpha", "{platform:?}");
    }
}

/// Windows' readers of Rich Text Format expect the string to end with a NUL; no other system's do. DiaCraft's own paste reads it with the NUL.
#[test]
fn only_windows_rich_text_ends_with_a_nul() {
    for (platform, nul) in [(Platform::Windows, true), (Platform::Mac, false), (Platform::Unix, false)] {
        let desk = Shared::default();
        let mut w = window_on(drawing(), &desk, platform);
        open_box(&mut w, 1);
        select_chars(&mut w, 0, 5);
        press(&mut w, Event::Copy);
        let mut expected = offers(&w, 0, 5).rtf.unwrap().into_bytes();
        if nul {
            expected.push(0);
        }
        let got = held(&desk, RTF).unwrap();
        assert_eq!(got, expected, "{platform:?}");
        assert_eq!(rtf_characters(&got), "Alpha", "{platform:?}");
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Alpha"), "{platform:?}: the plain text holds no NUL");
    }
}

/// What is typed and not yet sent is what is copied, in the formatting it will have; nothing is sent.
#[test]
fn what_was_typed_and_not_sent_is_copied_without_sending_it() {
    let (mut w, desk) = opened();
    select_chars(&mut w, 0, 5);
    type_text(&mut w, "Omega");
    select_chars(&mut w, 0, 10);
    let before = w.state().session().revision();
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Omega beta"));
    assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), "Omega beta");
    assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before, "Alpha beta"));
}

/// Letters typed at two places are copied and cut with the runs between them as they are, as the drawing will hold them.
#[test]
fn letters_typed_at_two_places_are_copied_with_the_runs_between_them() {
    let (mut w, desk) = opened();
    key(&mut w, Key::Home, Modifiers::NONE);
    type_text(&mut w, "An ");
    key(&mut w, Key::End, Modifiers::NONE);
    type_text(&mut w, "!");
    let mut sent = drawing();
    sent.execute("shape.set_text", &json!({"id": 1, "edits": [{"start": 0, "end": 0, "text": "An "}, {"start": 10, "end": 10, "text": "!"}]}))
        .unwrap();
    let expected = copy_offers(sent.document().unwrap(), 1, 1, None, 0, 14).unwrap_or_else(|p| panic!("{}", p.message));
    for event in [Event::Copy, Event::Cut] {
        select_chars(&mut w, 0, 14);
        press(&mut w, event);
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("An Alpha beta!"));
        assert_eq!(held_text(&desk, RTF), expected.rtf);
    }
    assert_eq!((w.state().edited_text(), stored(&w, 1).as_str()), (Some(""), "Alpha beta"));
}

/// A field in the selection is copied as the value it shows, which the box's own string does not hold.
#[test]
fn a_selection_over_a_field_copies_the_value_it_shows() {
    let dir = TempDir::new("label-copy-field");
    let path = fixture::write(dir.path(), "labelled.vsdx", &fixture::labelled_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let desk = Shared::default();
    let mut w = window_on(session, &desk, Platform::Unix);
    open_box(&mut w, 1);
    assert_eq!(w.state().edited_text(), Some("abcd"), "the field is not among the box's characters");
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("abcd3"), "all selected: the label as it shows");
    assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), "abcd3");
    select_chars(&mut w, 1, 3);
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("bc"), "a selection short of the field's place");
}

/// A character the drawing cannot store (pasted into the box) does not move what is copied: the ends are counted in the characters that are stored.
#[test]
fn a_character_the_drawing_drops_does_not_move_the_selection() {
    let (mut w, desk) = opened();
    key(&mut w, Key::Home, Modifiers::NONE);
    w.input_mut().events.push(Event::Paste("\u{1b}".to_owned()));
    w.step();
    w.rest();
    assert_eq!(w.state().edited_text(), Some("\u{1b}Alpha beta"));
    select_chars(&mut w, 2, 4);
    press(&mut w, Event::Copy);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("lp"));
}

/// A caret with nothing selected, and a selection of characters the drawing drops, write nothing: what was on the clipboard stays.
#[test]
fn nothing_to_copy_writes_nothing() {
    let (mut w, desk) = opened();
    desk.lock().unwrap().other_program_puts_text("kept");
    key(&mut w, Key::Home, Modifiers::NONE);
    assert!(press(&mut w, Event::Copy).is_empty());
    assert!(press(&mut w, Event::Cut).is_empty());
    w.input_mut().events.push(Event::Paste("\u{1b}".to_owned()));
    w.step();
    w.rest();
    select_chars(&mut w, 0, 1);
    assert!(press(&mut w, Event::Copy).is_empty());
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("kept"));
    assert!(desk.lock().unwrap().formats_handed().is_empty(), "the window handed over nothing");
}

// ---- Cut ---------------------------------------------------------------------------------------------------------------------------------

/// A cut writes the offers and takes the selection out of the box; the edit sends the change as one step, which one undo takes back with its formatting.
#[test]
fn a_cut_writes_the_offers_and_takes_the_selection_out_in_one_undo_step() {
    let (mut w, desk) = opened();
    let whole = offers(&w, 0, 10);
    let cut = offers(&w, 0, 6);
    select_chars(&mut w, 0, 6);
    let before = w.state().session().revision();
    assert!(press(&mut w, Event::Cut).is_empty());
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Alpha "));
    assert_eq!(held_text(&desk, RTF), cut.rtf, "the runs as they were before the cut");
    assert_eq!((w.state().edited_text(), w.state().edited_text_selection()), (Some("beta"), Some((0, 0))));
    assert_eq!(w.state().session().revision(), before, "the box holds the change until the edit ends");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before + 1, "beta"));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(stored(&w, 1), "Alpha beta");
    assert_eq!(offers(&w, 0, 10), whole, "and the runs are back");
}

/// A cut in the middle of the label, where the characters around it repeat, copies the run the selection was on.
#[test]
fn a_cut_copies_the_run_the_selection_was_on() {
    let desk = Shared::default();
    let mut session = drawing();
    session.execute("shape.set_text", &json!({"id": 1, "text": "aaaaaa"})).unwrap();
    session.execute("text.format", &json!({"ids": [1], "start": 3, "end": 6, "italic": true})).unwrap();
    let mut w = window_on(session, &desk, Platform::Unix);
    open_box(&mut w, 1);
    let expected = offers(&w, 3, 5);
    select_chars(&mut w, 3, 5);
    press(&mut w, Event::Cut);
    assert_eq!(held_text(&desk, RTF), expected.rtf);
    assert_eq!(w.state().edited_text(), Some("aaaa"));
}

// ---- a label that is one field -------------------------------------------------------------------------------------------------------------

/// Shape 1, a rectangle whose whole label is the page number, and shape 2, one whose whole label is a Shape Data field.
fn one_field_labels() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    for x in [2.0, 6.0] {
        s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0})).unwrap();
    }
    s.execute("text.insert_field", &json!({"id": 1, "category": "page", "field": "page_number"})).unwrap();
    s.execute("shapedata.define", &json!({"id": 2, "fields": [{"name": "Owner", "label": "Owner", "value": "Ann"}]})).unwrap();
    s.execute("text.insert_field", &json!({"id": 2, "category": "shape_data", "field": "Owner"})).unwrap();
    s
}

/// The characters of shape `id` and the values of its fields, as the drawing holds them.
fn label(w: &Window, id: u32) -> String {
    let view = shown_text_view(w.state().session().document().unwrap(), 1, id).unwrap();
    view.chars + &view.fields.iter().map(|field| field.text.as_str()).collect::<String>()
}

/// A label that is one field holds no characters of its own. With the whole of it selected, as the box opens and after Select All, Copy gives the value it shows in every form,
/// and Cut takes the field away in one step of Undo. A caret selects nothing.
#[test]
fn a_label_of_one_field_is_copied_with_its_value() {
    for (id, value) in [(1, "1"), (2, "Ann")] {
        let desk = Shared::default();
        let mut w = window_on(one_field_labels(), &desk, Platform::Unix);
        open_box(&mut w, id);
        assert_eq!(w.state().edited_text(), Some(""), "the field is not among the box's characters");
        let before = w.state().session().revision();
        assert!(press(&mut w, Event::Copy).is_empty());
        assert_eq!(names(&desk), [HTML, TEXT, RTF], "shape {id}: the whole label is selected as the box opens");
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some(value));
        assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), value);
        assert_eq!(w.state().session().revision(), before, "a copy sends nothing");
        assert_eq!(w.state_mut().execute("text.copy", &json!({"id": id})).unwrap()["text"], value);
        // A caret selects nothing: the buttons are greyed, and the keys leave the clipboard and the field alone.
        key(&mut w, Key::Home, Modifiers::NONE);
        desk.lock().unwrap().other_program_puts_text("kept");
        assert!(!enabled(&w, "ribbon.Home.Copy") && !enabled(&w, "ribbon.Home.Cut"), "a caret");
        press(&mut w, Event::Copy);
        press(&mut w, Event::Cut);
        assert_eq!((held_text(&desk, TEXT).as_deref(), label(&w, id).as_str()), (Some("kept"), value));
        // Select All takes the whole of it again, and the ribbon's Copy is live.
        key(&mut w, Key::A, Modifiers::COMMAND);
        assert!(enabled(&w, "ribbon.Home.Copy") && enabled(&w, "ribbon.Home.Cut"), "Select All");
        click_control(&mut w, "ribbon.Home.Copy");
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some(value), "the ribbon's Copy");
        desk.lock().unwrap().held.clear();
        assert!(press(&mut w, Event::Cut).is_empty());
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some(value));
        assert_eq!(rtf_characters(&held(&desk, RTF).unwrap()), value);
        assert_eq!((label(&w, id).as_str(), w.state().session().revision()), ("", before + 1), "the field is gone, in one step");
        assert_eq!(w.state().edited_text(), Some(""), "the box stays open");
        assert!(!enabled(&w, "ribbon.Home.Cut"), "nothing is left to select");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert_eq!(w.state().session().revision(), before + 1, "the end of the edit sends nothing");
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(label(&w, id), value, "one Undo puts the field back");
    }
}

// ---- a box that is no shape yet ------------------------------------------------------------------------------------------------------------

/// A drawing whose root style makes text bold, so that the words of a new text box are bold from the start.
fn bold_by_default() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let root = r#"<StyleSheet ID="0" NameU="No Style" Name="No Style"><Cell N="EnableFillProps" V="1"/><Cell N="EnableLineProps" V="1"/><Cell N="EnableTextProps" V="1"/><Section N="Character"><Row IX="0"><Cell N="Style" V="1"/></Row></Section></StyleSheet>"#;
    let dir = TempDir::new("label-copy-new-box");
    let path = fixture::write(dir.path(), "bold.vsdx", &VsdxBuilder::new().styles(root).page(PageSpec::new(1, "Bold")).build());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    session
}

/// Words copied from a box that is no shape yet take their format with them, read on a copy of the drawing in which the box is made. The drawing is not touched, and Escape
/// with nothing typed leaves no shape and no step.
#[test]
fn words_of_a_new_text_box_keep_their_format() {
    let desk = Shared::default();
    let mut w = window_on(bold_by_default(), &desk, Platform::Unix);
    let before = (shapes(&w), w.state().session().revision());
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 4.0);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!((shapes(&w), w.state().session().revision()), before, "Escape without a word: no shape and no step");
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 4.0, 4.0);
    type_text(&mut w, "Fresh words");
    select_chars(&mut w, 0, 5);
    assert!(press(&mut w, Event::Copy).is_empty(), "egui's plain copy would take the clipboard from the item");
    assert_eq!(names(&desk), [HTML, TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Fresh"));
    let rtf = held_text(&desk, RTF).unwrap();
    assert!(rtf.contains(r"\b Fresh}"), "bold: {rtf}");
    let mut made = bold_by_default();
    let id = made.execute("text.box", &json!({"page": 1, "x": 4.0, "y": 4.0, "text": "Fresh words"})).unwrap()["id"].as_u64().unwrap();
    let as_made = copy_offers(made.document().unwrap(), 1, u32::try_from(id).unwrap(), None, 0, 5).unwrap_or_else(|p| panic!("{}", p.message));
    assert_eq!(Some(rtf.as_str()), as_made.rtf.as_deref(), "as the box once made offers them");
    assert_eq!((shapes(&w), w.state().session().revision()), before, "no shape and no step: the box is not made yet");
    assert!(press(&mut w, Event::Cut).is_empty());
    assert_eq!(held_text(&desk, RTF).as_deref(), Some(rtf.as_str()), "a cut offers what a copy does");
    assert_eq!(w.state().edited_text(), Some(" words"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(w.state().selection(), [1], "the copy read a drawing of its own and gave away no ID");
    assert_eq!(stored(&w, 1), " words");
}

// ---- what stays egui's ---------------------------------------------------------------------------------------------------------------------

/// A new text box whose system clipboard does not take the item: its characters go through egui as plain text, and the host holds nothing.
#[test]
fn a_new_text_box_copies_plain_text_through_egui() {
    let desk = Shared::default();
    desk.lock().unwrap().puts = Puts::Refused;
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 7.0, 3.0);
    type_text(&mut w, "Fresh");
    select_chars(&mut w, 0, 5);
    assert_eq!(press(&mut w, Event::Copy), ["Fresh"]);
    assert_eq!(press(&mut w, Event::Cut), ["Fresh"]);
    assert!(desk.lock().unwrap().held.is_empty());
    assert_eq!(w.state().edited_text(), Some(""));
}

// ---- the browser, no host, and a host that refuses -----------------------------------------------------------------------------------------

/// A browser has no type for Rich Text Format: a window in a page offers the HTML of the same runs beside the plain text.
#[test]
fn in_a_browser_the_rich_form_is_html() {
    let desk = Shared::default();
    let page: Arc<dyn PageHost> = Page::new(Browser::Chromium);
    let app = DiacraftApp::new(drawing(), None)
        .with_inline_pictures(bundled_drawer())
        .with_page_host(page)
        .with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))));
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    select_chars(&mut w, 2, 8);
    press(&mut w, Event::Copy);
    assert_eq!(names(&desk), [HTML, TEXT], "HTML and plain text, and no Rich Text Format");
    assert_eq!(held_text(&desk, HTML), offers(&w, 2, 8).html);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("pha be"));
}

/// With no system clipboard of its own (or one that refuses the item) the window still copies what the label shows, as plain text through egui.
#[test]
fn without_a_host_that_takes_the_item_the_plain_offer_goes_through_egui() {
    let dir = TempDir::new("label-copy-nohost");
    let path = fixture::write(dir.path(), "labelled.vsdx", &fixture::labelled_vsdx());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    let (copies, _) = send(&mut w, Event::Copy);
    assert_eq!(copies, ["abcd3"], "the field's value, which egui's own copy of the box lacks");
    assert_eq!(w.state().notice(), None, "the words arrived: nothing to say");
    let (mut w, desk) = opened();
    desk.lock().unwrap().puts = Puts::Refused;
    select_chars(&mut w, 2, 8);
    let (copies, _) = send(&mut w, Event::Copy);
    assert_eq!(copies, ["pha be"]);
    assert_eq!(w.state().notice(), None, "the words arrived: nothing to say");
}

// ---- the paste after ----------------------------------------------------------------------------------------------------------------------

/// A shape is copied, then words of a label. The system clipboard holds the words now, though DiaCraft wrote it last too: a paste on the drawing
/// pastes the words and not the shape.
#[test]
fn a_paste_after_a_label_copy_takes_the_words_and_not_the_shapes_copied_before() {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    press(&mut w, Event::Copy);
    assert!(held(&desk, "application/x-diacraft-shapes").is_some(), "the shape is on the system clipboard");
    open_box(&mut w, 1);
    select_chars(&mut w, 6, 10);
    press(&mut w, Event::Copy);
    key(&mut w, Key::Escape, Modifiers::NONE);
    // With the shape selected the words would go into it.
    run_command(&mut w, "edit.select", json!({"ids": []}));
    press(&mut w, Event::Paste("beta".to_owned()));
    assert_eq!(shapes(&w), 2, "one new shape");
    let made = *w.state().selection().first().unwrap();
    assert_eq!(stored(&w, made), "beta", "a box of the words copied, not a second rectangle");
}

/// The same while the label's copy is still on its way: the paste asks the system clipboard, which has the copy by the time it answers.
#[test]
fn a_paste_while_the_label_copy_is_on_its_way_asks_the_system_clipboard() {
    let desk = Shared::default();
    let mut w = window_on(drawing(), &desk, Platform::Unix);
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    press(&mut w, Event::Copy);
    open_box(&mut w, 1);
    select_chars(&mut w, 6, 10);
    {
        let mut desk = desk.lock().unwrap();
        desk.puts = Puts::Held;
        desk.hold_reads = true;
    }
    press(&mut w, Event::Copy);
    key(&mut w, Key::Escape, Modifiers::NONE);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let (reads, before) = (desk.lock().unwrap().reads, shapes(&w));
    press(&mut w, Event::Paste("beta".to_owned()));
    assert_eq!((desk.lock().unwrap().reads, shapes(&w)), (reads + 1, before), "it asks, and pastes nothing yet");
    {
        let mut desk = desk.lock().unwrap();
        desk.release_puts(&[true]);
        desk.release_reads();
    }
    settle(&mut w);
    let made = *w.state().selection().first().unwrap();
    assert_eq!((shapes(&w), stored(&w, made).as_str()), (before + 1, "beta"));
}

// ---- what is left out is said --------------------------------------------------------------------------------------------------------------

/// A drawing of one shape (1) with `count` characters `a`, each in a `Character` row of its own.
fn many_formats(count: usize) -> Session {
    let rows: String = (0..count).map(|n| format!(r#"<Row IX="{n}"><Cell N="Size" V="0.1"/></Row>"#)).collect();
    let text: String = (0..count).map(|n| format!(r#"<cp IX="{n}"/>a"#)).collect();
    let many = shape(
        1,
        &[
            fixture::placed(1.0, 1.0, 6.0, 6.0),
            fixture::rectangle(6.0, 6.0),
            format!(r#"<Section N="Character">{rows}</Section><Text>{text}</Text>"#),
        ]
        .concat(),
    );
    let dir = TempDir::new("label-copy-budget");
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Many").shapes(&many)).build();
    let path = fixture::write(dir.path(), "many.vsdx", &bytes);
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    session
}

/// A label of more formats than a rich copy reads: the plain text is copied alone and the status bar says why.
#[test]
fn a_selection_past_the_budget_copies_plain_text_alone_and_says_why() {
    let desk = Shared::default();
    let mut w = window_on(many_formats(4_097), &desk, Platform::Unix);
    open_box(&mut w, 1);
    press(&mut w, Event::Copy);
    assert_eq!(names(&desk), [TEXT]);
    assert_eq!(held_text(&desk, TEXT), Some("a".repeat(4_097)));
    let notice = w.state().notice().unwrap_or_default().to_owned();
    assert!(notice.contains("Only plain text is copied") && notice.contains("4096"), "{notice}");
}

// ---- Home > Copy and Cut while the text is edited --------------------------------------------------------------------------------------------

/// A rectangle (shape 1) holding `A B`, `A` bold.
fn a_b() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "A B"})).unwrap();
    s.execute("text.format", &json!({"ids": [1], "start": 0, "end": 1, "bold": true})).unwrap();
    s
}

/// A Linux window on [`a_b`] with the box of shape 1 open and `A` selected, and its clipboard.
fn first_selected() -> (Window, Shared) {
    let desk = Shared::default();
    let mut w = window_on(a_b(), &desk, Platform::Unix);
    open_box(&mut w, 1);
    select_chars(&mut w, 0, 1);
    (w, desk)
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// A pointer's click on the control called `name`, and what the window waits for.
fn click_control(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    settle(w);
}

fn open_with_selection(w: &Window) -> (Option<&str>, Option<(usize, usize)>) {
    (w.state().edited_text(), w.state().edited_text_selection())
}

/// Home > Copy and Cut are live while characters of the label are selected and greyed with a caret. Paste stays greyed, and so does Copy for draw.io,
/// which leaves the box alone.
#[test]
fn the_ribbons_copy_and_cut_follow_the_selection_in_the_box() {
    let (mut w, _) = first_selected();
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(enabled(&w, name), "{name} with `A` selected");
    }
    assert!(!enabled(&w, "ribbon.Home.PasteMenu.main"), "Paste is the key's");
    assert!(w.state().command_enabled("clipboard.copyDrawio").is_err());
    key(&mut w, Key::End, Modifiers::NONE);
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(!enabled(&w, name), "{name} with a caret");
    }
    for id in ["clipboard.copy", "clipboard.cut"] {
        assert_eq!(w.state().command_enabled(id), Err("no text is selected in the open text box".to_owned()), "{id}");
    }
    select_chars(&mut w, 0, 1);
    assert!(enabled(&w, "ribbon.Home.Copy") && enabled(&w, "ribbon.Home.Cut"), "selected again");
}

/// A click on Home > Copy copies what Ctrl+C copies: Rich Text Format beside the plain text. The box stays open, the selection stays, nothing is sent to the
/// drawing, and the keyboard is the box's again.
#[test]
fn a_click_on_the_ribbons_copy_copies_the_selected_label_text_and_keeps_the_selection() {
    let (mut w, desk) = first_selected();
    let before = w.state().session().revision();
    click_control(&mut w, "ribbon.Home.Copy");
    assert_eq!(names(&desk), [HTML, TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(held_text(&desk, RTF), offers(&w, 0, 1).rtf);
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
    assert_eq!(w.state().session().revision(), before);
    let (mut keys, by_key) = first_selected();
    press(&mut keys, Event::Copy);
    assert_eq!(names(&by_key), names(&desk), "the formats the key's copy writes");
    assert_eq!(held(&by_key, RTF), held(&desk, RTF));
    type_text(&mut w, "Z");
    assert_eq!(w.state().edited_text(), Some("Z B"), "typing replaces what is still selected");
}

/// A click on Home > Cut takes the selected character out of the box, which stays open. The edit sends it as one step of Undo, with the name the step of the
/// key's cut has.
#[test]
fn a_click_on_the_ribbons_cut_takes_the_selected_label_text_out_in_the_keys_own_undo_step() {
    let ended = |cut: &dyn Fn(&mut Window)| {
        let (mut w, desk) = first_selected();
        let (before, rich) = (w.state().session().revision(), offers(&w, 0, 1).rtf);
        cut(&mut w);
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
        assert_eq!(held_text(&desk, RTF), rich);
        assert_eq!(open_with_selection(&w), (Some(" B"), Some((0, 0))), "the box is open, with a caret");
        assert_eq!(w.state().session().revision(), before, "the box holds the change until the edit ends");
        assert!(!enabled(&w, "ribbon.Home.Cut"), "a caret: nothing to cut");
        key(&mut w, Key::Escape, Modifiers::NONE);
        assert_eq!((w.state().session().revision(), stored(&w, 1).as_str()), (before + 1, " B"));
        let step = w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned);
        run_command(&mut w, "edit.undo", json!({}));
        assert_eq!(stored(&w, 1), "A B");
        step
    };
    let by_ribbon = ended(&|w| click_control(w, "ribbon.Home.Cut"));
    let by_key = ended(&|w| {
        press(w, Event::Cut);
    });
    assert!(by_ribbon.is_some());
    assert_eq!(by_ribbon, by_key);
}

/// With a caret both are greyed, and a click on them leaves the box, its text and the clipboard as they were.
#[test]
fn with_a_caret_a_click_on_the_ribbons_copy_or_cut_does_nothing() {
    let (mut w, desk) = first_selected();
    desk.lock().unwrap().other_program_puts_text("kept");
    key(&mut w, Key::End, Modifiers::NONE);
    for name in ["ribbon.Home.Copy", "ribbon.Home.Cut"] {
        assert!(!enabled(&w, name));
        click_control(&mut w, name);
    }
    assert_eq!(w.state().edited_text(), Some("A B"), "the box is open");
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("kept"));
    assert!(desk.lock().unwrap().formats_handed().is_empty());
}

/// A box of the ribbon has had the keyboard meanwhile (the Font list's), so that egui gathered the text box's selection into a caret: Copy still copies
/// the characters that were selected, and they are selected again.
#[test]
fn a_copy_after_the_font_list_had_the_keyboard_takes_the_characters_selected_before() {
    let desk = Shared::default();
    let scan: diacraft_ui_egui::font_list::Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    let app = DiacraftApp::new(a_b(), None)
        .with_inline_pictures(bundled_drawer())
        .with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))))
        .with_copy_platform(Platform::Unix)
        .with_font_scan(scan);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.rest();
    open_box(&mut w, 1);
    select_chars(&mut w, 0, 1);
    click_control(&mut w, "ribbon.Home.Font");
    assert!(w.state().element("font.filter").is_some(), "the Font list is open");
    click_control(&mut w, "ribbon.Home.Copy");
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
}

/// The KeyTips of the two buttons (Alt, H, C and Alt, H, X) do what the buttons do, and are greyed with a caret.
#[test]
fn the_keytips_copy_and_cut_the_selected_label_text() {
    for (letter, code, left) in [("c", Key::C, "A B"), ("x", Key::X, " B")] {
        let (mut w, desk) = first_selected();
        w.ctx.set_os(OperatingSystem::Nix);
        w.rest();
        alt_tap(&mut w);
        typed(&mut w, Key::H, "h");
        let shown = boxes(&w);
        assert!(shown.contains(&("C".to_owned(), true)) && shown.contains(&("X".to_owned(), true)), "{shown:?}");
        typed(&mut w, code, letter);
        settle(&mut w);
        assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"), "Alt, H, {letter}");
        assert_eq!(w.state().edited_text(), Some(left), "Alt, H, {letter}");
    }
    let (mut w, desk) = first_selected();
    w.ctx.set_os(OperatingSystem::Nix);
    key(&mut w, Key::End, Modifiers::NONE);
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    let shown = boxes(&w);
    assert!(shown.contains(&("C".to_owned(), false)) && shown.contains(&("X".to_owned(), false)), "{shown:?}");
    assert!(desk.lock().unwrap().formats_handed().is_empty());
}

/// A row of the Search box runs the same Copy.
#[test]
fn a_copy_run_from_the_search_box_copies_the_selected_label_text() {
    let (mut w, desk) = first_selected();
    let answer = w.state_mut().execute("window.search", &json!({"query": "copy"})).unwrap();
    w.rest();
    let rows = answer["rows"].as_array().unwrap();
    let at = rows.iter().position(|row: &Value| row["id"] == "Copy").unwrap_or_else(|| panic!("no Copy row: {rows:?}"));
    assert_eq!(rows[at]["enabled"], true);
    run_command(&mut w, "window.search", json!({"run": at}));
    settle(&mut w);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
}

/// A program's `clipboard.copy` and `clipboard.cut` act on the selected text as the buttons do, and leave the box open.
#[test]
fn a_programs_copy_and_cut_act_on_the_selected_label_text() {
    let (mut w, desk) = first_selected();
    run_command(&mut w, "clipboard.copy", json!({}));
    settle(&mut w);
    assert_eq!(names(&desk), [HTML, TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("A"));
    assert_eq!(open_with_selection(&w), (Some("A B"), Some((0, 1))));
    run_command(&mut w, "clipboard.cut", json!({}));
    settle(&mut w);
    assert_eq!(w.state().edited_text(), Some(" B"));
}

/// A text box that is no shape yet copies from the ribbon the words its keys copy, in the rich form beside the plain text.
#[test]
fn the_ribbons_copy_of_a_new_text_box_is_the_plain_text_its_key_copies() {
    let desk = Shared::default();
    let mut w = window_on(a_b(), &desk, Platform::Unix);
    run_command(&mut w, "tool.text", json!({}));
    click_at(&mut w, 7.0, 3.0);
    type_text(&mut w, "Fresh");
    select_chars(&mut w, 0, 5);
    click_control(&mut w, "ribbon.Home.Copy");
    assert_eq!(names(&desk), [HTML, TEXT, RTF]);
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Fresh"), "the ribbon's");
    desk.lock().unwrap().held.clear();
    assert!(press(&mut w, Event::Copy).is_empty());
    assert_eq!(held_text(&desk, TEXT).as_deref(), Some("Fresh"), "the key's");
    assert_eq!(w.state().edited_text(), Some("Fresh"));
}

// ---- a paste into the box --------------------------------------------------------------------------------------------------------------------

/// What another program put on the clipboard: rich text and the same words as plain text.
fn offered(desk: &Shared, rtf: &[u8], text: &str) {
    let mut desk = desk.lock().unwrap();
    desk.held.clear();
    desk.held.insert(RTF.to_owned(), rtf.to_vec());
    desk.held.insert(TEXT.to_owned(), text.as_bytes().to_vec());
}

/// Whether the characters `start..end` of shape 1 are bold.
fn bold(w: &Window, start: usize, end: usize) -> bool {
    let doc = w.state().session().document().unwrap();
    diacraft_engine::formatting::look_of_range(doc, 1, &[1], start, end).unwrap_or_else(|p| panic!("{}", p.message)).look.bold
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |history| history.undo_len())
}

/// Words pasted into the open box take the formats that the rich text beside their plain words gives them, as part of the edit: one step of Undo with what was
/// typed, and none of their own.
#[test]
fn a_paste_into_the_open_box_keeps_the_formats_of_its_words_as_part_of_the_edit() {
    let (mut w, desk) = opened();
    key(&mut w, Key::End, Modifiers::NONE);
    offered(&desk, br"{\rtf1 {\b new} words}", "new words");
    let before = steps(&w);
    press(&mut w, Event::Paste("new words".to_owned()));
    w.rest();
    assert_eq!(w.state().edited_text(), Some("Alpha betanew words"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    settle(&mut w);
    assert_eq!(stored(&w, 1), "Alpha betanew words");
    assert!(bold(&w, 10, 13), "the pasted word is bold");
    assert!(!bold(&w, 14, 19), "the other is not");
    assert_eq!(steps(&w), before + 1, "the edit is one step");
}

/// Words without a line end bring the formats of their letters alone: the paragraph the caret is in stays as it was.
#[test]
fn words_without_a_line_end_leave_the_paragraph_at_the_caret_as_it_was() {
    let (mut w, desk) = opened();
    key(&mut w, Key::End, Modifiers::NONE);
    offered(&desk, br"{\rtf1\pard\qr {\b new}}", "new");
    press(&mut w, Event::Paste("new".to_owned()));
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    settle(&mut w);
    let doc = w.state().session().document().unwrap();
    let look = diacraft_engine::formatting::look_of_range(doc, 1, &[1], 0, 13).unwrap_or_else(|p| panic!("{}", p.message));
    assert_eq!(look.look.align.word(), "center", "not the right of the source");
    assert!(bold(&w, 10, 13));
}

/// Words that the clipboard no longer holds as the box took them get no format: the box keeps them plain.
#[test]
fn another_copy_between_the_paste_and_its_read_gives_no_format() {
    let (mut w, desk) = opened();
    key(&mut w, Key::End, Modifiers::NONE);
    offered(&desk, br"{\rtf1 {\b other}}", "other");
    press(&mut w, Event::Paste("new words".to_owned()));
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    settle(&mut w);
    assert_eq!(stored(&w, 1), "Alpha betanew words");
    assert!(!bold(&w, 10, 19));
}

// ---- pictures ------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the box with words selected, after a copy, after a cut, and of the status bar when only plain text is copied, written to the folder
/// `LABEL_COPY_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the text box to LABEL_COPY_SHOTS, for a person to look at"]
fn a_look_at_the_box_after_a_copy_and_a_cut() {
    let dir = std::path::PathBuf::from(std::env::var_os("LABEL_COPY_SHOTS").expect("LABEL_COPY_SHOTS names the folder to write to"));
    for (session, name, from, to) in [(drawing(), "words", 2, 8), (many_formats(4_097), "formats", 0, 4_097)] {
        let textures = crate::stencils::stencils::Textures::default();
        let desk = Shared::default();
        let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, desk)));
        let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let shot = |w: &Window, what: &str| {
            crate::stencils::stencils::save_png(&dir.join(format!("{name}-{what}.png")), crate::stencils::stencils::paint(w, &textures))
        };
        open_box(&mut w, 1);
        if to < 100 {
            select_chars(&mut w, from, to);
        }
        shot(&w, "1-selected");
        press(&mut w, Event::Copy);
        shot(&w, "2-after-copy");
        press(&mut w, Event::Cut);
        shot(&w, "3-after-cut");
    }
}

/// Pictures of the ribbon's Copy and Cut while label text is edited: with `A` selected, after a click on Copy, after a click on Cut, which leaves a caret.
#[test]
#[ignore = "writes pictures of the ribbon over the text box to LABEL_COPY_SHOTS, for a person to look at"]
fn a_look_at_the_ribbon_over_the_text_box() {
    let dir = std::path::PathBuf::from(std::env::var_os("LABEL_COPY_SHOTS").expect("LABEL_COPY_SHOTS names the folder to write to"));
    for (size, name) in [([1280.0, 900.0], "wide"), ([760.0, 700.0], "narrow")] {
        let textures = crate::stencils::stencils::Textures::default();
        let desk = Shared::default();
        let app = DiacraftApp::new(a_b(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, desk)));
        let mut w = crate::support::fast_window_with(app, size, textures.clone());
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        let shot = |w: &Window, what: &str| {
            crate::stencils::stencils::save_png(&dir.join(format!("ribbon-{name}-{what}.png")), crate::stencils::stencils::paint(w, &textures))
        };
        open_box(&mut w, 1);
        select_chars(&mut w, 0, 1);
        shot(&w, "1-selected");
        if name == "wide" {
            click_control(&mut w, "ribbon.Home.Copy");
            shot(&w, "2-after-copy");
            click_control(&mut w, "ribbon.Home.Cut");
            shot(&w, "3-after-cut");
        }
    }
}

/// The labels of the shapes copied are read in a walk of the page, not in a walk from the top of the page for each shape: 2,000 shapes that follow each other visit the page's shapes a few
/// times over, not a thousand times.
#[test]
fn the_labels_of_many_shapes_do_not_walk_the_page_from_its_top_for_each_shape() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    const SHAPES: u32 = 2_000;
    let page = (1..=SHAPES).fold(PageBuilder::new(), |page, id| page.shape(ShapeBuilder::new(id).text("ab")));
    let doc = DocBuilder::new().page(1, page).build();
    let ids: Vec<u32> = (1..=SHAPES).collect();
    diacraft_doc::work::reset();
    let labels = diacraft_ui_egui::clipboard::labels_of(&doc, 1, &ids);
    let visited = diacraft_doc::work::finds_visited();
    assert_eq!(labels.lines().count(), 2_000);
    assert!(visited <= 4 * u64::from(SHAPES), "{visited} shapes were visited to find {SHAPES}");
}
