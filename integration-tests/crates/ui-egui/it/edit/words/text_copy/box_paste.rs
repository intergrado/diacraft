//! A paste into the open shape text in a browser, and the keys that ask for plain words (`docs/commands/clipboard.md`, "Words pasted into the open
//! text"). In a page the window reads what the page's paste event held; Shift+Command+V on a Mac keeps the words plain, and Ctrl+Shift+V elsewhere aligns and
//! pastes nothing. The clipboard is the tests' own in the place of the system's (`clipboard_shapes.rs`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use diacraft_clipboard::Item;
use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use diacraft_engine::formatting::{VAlign, look_of, look_of_range};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::{Listed, OneRead, PasteFormat, PendingAnswer, PendingOffer, Put, Snapshot, Wake};
use diacraft_ui_egui::{Browser, DiacraftApp, PageHost, SystemClipboard};
use egui::os::OperatingSystem;
use egui::{Event, Key, Modifiers, ViewportCommand};
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, key_event, select, send, settle, shapes};
use crate::edit::text::editing::key;
use crate::host::page_host::Page;
use crate::support::{Rest, Window, fast_window, mac_window, run_command};

const TEXT: &str = "text/plain;charset=utf-8";
const RTF: &str = "text/rtf";

/// Ctrl+Shift+V as the harness names it, and Shift+Command+V on a Mac.
const CTRL_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: false, command: true };
const MAC_SHIFT: Modifiers = Modifiers { alt: false, ctrl: false, shift: true, mac_cmd: true, command: true };

/// The tests' clipboard, with a page's side: it raises pastes of its own, one for each time it is told.
struct PageClipboard {
    desk: Host,
    raised: Arc<AtomicBool>,
}

impl SystemClipboard for PageClipboard {
    fn put(&mut self, item: Item, wake: Wake) -> Put {
        self.desk.put(item, wake)
    }

    fn read_shapes(&mut self, trust_own: bool, wake: Wake) -> Option<Box<dyn PendingOffer>> {
        self.desk.read_shapes(trust_own, wake)
    }

    fn lists_formats(&self) -> bool {
        self.desk.lists_formats()
    }

    fn list_formats(&mut self, wake: Wake) -> Option<Box<dyn PendingAnswer<Result<Listed, String>>>> {
        self.desk.list_formats(wake)
    }

    fn read_format(&mut self, format: PasteFormat, snapshot: Option<Snapshot>, wake: Wake) -> Option<Box<dyn PendingAnswer<OneRead>>> {
        self.desk.read_format(format, snapshot, wake)
    }

    fn take_page_paste(&mut self) -> bool {
        self.raised.swap(false, Ordering::SeqCst)
    }
}

/// Shape 1, a rectangle holding `Alpha beta`.
fn drawing() -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    s.execute("shape.set_text", &json!({"id": 1, "text": "Alpha beta"})).unwrap();
    s
}

fn app(desk: &Shared, raised: &Arc<AtomicBool>) -> DiacraftApp {
    let host = PageClipboard { desk: Host(1, Arc::clone(desk)), raised: Arc::clone(raised) };
    DiacraftApp::new(drawing(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(host))
}

/// A window of the browser version, and on a Mac with `mac`.
fn page_window(desk: &Shared, raised: &Arc<AtomicBool>, mac: bool) -> Window {
    let page: Arc<dyn PageHost> = Page::new(Browser::Chromium);
    let app = app(desk, raised).with_page_host(page);
    let mut w = if mac { mac_window(app, [1280.0, 900.0]) } else { fast_window(app, [1280.0, 900.0]) };
    w.rest();
    w
}

/// Opens the text of shape 1 and puts the caret at its end.
fn open_at_the_end(w: &mut Window) {
    run_command(w, "window.editText", json!({"id": 1}));
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
    key(w, Key::End, Modifiers::NONE);
}

/// Another program put the bold word `new` and the word `words` there, as rich text and plain text.
fn offered(desk: &Shared) {
    let mut desk = desk.lock().unwrap();
    desk.other_program_puts(&[(RTF, br"{\rtf1 {\b new} words}"), (TEXT, b"new words")]);
}

/// One frame with `events`, then what the window waits for.
fn frame(w: &mut Window, events: Vec<Event>) {
    for event in events {
        w.input_mut().events.push(event);
    }
    w.step();
    settle(w);
}

/// Closes the box and gives the stored text of shape 1.
fn closed(w: &mut Window) -> String {
    key(w, Key::Escape, Modifiers::NONE);
    settle(w);
    text_view(w.state().session().document().unwrap(), 1, 1).unwrap().chars
}

fn bold(w: &Window) -> bool {
    look_of_range(w.state().session().document().unwrap(), 1, &[1], 10, 13).unwrap_or_else(|p| panic!("{}", p.message)).look.bold
}

fn valign(w: &Window) -> VAlign {
    look_of(w.state().session().document().unwrap(), 1, &[1]).unwrap().remove(0).valign
}

fn formats_read(desk: &Shared) -> Vec<PasteFormat> {
    desk.lock().unwrap().formats_read.clone()
}

#[test]
fn in_a_browser_words_pasted_into_the_open_text_keep_their_look() {
    let (desk, raised) = (Shared::default(), Arc::new(AtomicBool::new(false)));
    let mut w = page_window(&desk, &raised, false);
    open_at_the_end(&mut w);
    offered(&desk);
    frame(&mut w, vec![Event::Paste("new words".to_owned())]);
    assert_eq!(closed(&mut w), "Alpha betanew words");
    assert!(bold(&w), "the pasted word is bold");
}

#[test]
fn in_a_browser_on_a_mac_shift_command_v_pastes_the_plain_words() {
    let (desk, raised) = (Shared::default(), Arc::new(AtomicBool::new(false)));
    let mut w = page_window(&desk, &raised, true);
    open_at_the_end(&mut w);
    offered(&desk);
    frame(&mut w, vec![key_event(Key::V, MAC_SHIFT, false), Event::Paste("new words".to_owned())]);
    assert_eq!(closed(&mut w), "Alpha betanew words");
    assert!(!bold(&w), "the words are plain");
    assert_eq!(formats_read(&desk), [PasteFormat::Text], "read as Unformatted Unicode Text reads them");
}

#[test]
fn on_a_mac_shift_command_v_asks_for_the_plain_words_of_the_open_text() {
    let desk = Shared::default();
    let app = app(&desk, &Arc::new(AtomicBool::new(false))).with_raw_clipboard_keys();
    let mut w = mac_window(app, [1280.0, 900.0]);
    w.rest();
    open_at_the_end(&mut w);
    offered(&desk);
    let (_, sent) = send(&mut w, key_event(Key::V, MAC_SHIFT, false));
    assert!(sent.contains(&ViewportCommand::RequestPaste), "egui is asked to paste into the box: {sent:?}");
    frame(&mut w, vec![Event::Paste("new words".to_owned())]);
    assert_eq!(closed(&mut w), "Alpha betanew words");
    assert!(!bold(&w), "the words are plain");
}

#[test]
fn in_a_browser_ctrl_shift_v_aligns_the_open_text_and_pastes_nothing() {
    let (desk, raised) = (Shared::default(), Arc::new(AtomicBool::new(false)));
    let mut w = page_window(&desk, &raised, false);
    open_at_the_end(&mut w);
    offered(&desk);
    frame(&mut w, vec![key_event(Key::V, CTRL_SHIFT, false), Event::Paste("new words".to_owned())]);
    assert_eq!(w.state().edited_text(), Some("Alpha beta"), "nothing is pasted beside the alignment");
    closed(&mut w);
    assert_eq!(valign(&w), VAlign::Bottom);
}

#[test]
fn in_a_browser_ctrl_shift_v_on_the_drawing_aligns_and_pastes_nothing() {
    let (desk, raised) = (Shared::default(), Arc::new(AtomicBool::new(false)));
    let mut w = page_window(&desk, &raised, false);
    select(&mut w, &[1]);
    offered(&desk);
    // The page raises its paste for the key too.
    raised.store(true, Ordering::SeqCst);
    frame(&mut w, vec![key_event(Key::V, CTRL_SHIFT, false)]);
    assert_eq!(shapes(&w), 1, "no text box was pasted: {:?}", w.state().notice());
    assert_eq!(text_view(w.state().session().document().unwrap(), 1, 1).unwrap().chars, "Alpha beta", "nothing was pasted into the shape");
    assert_eq!(valign(&w), VAlign::Bottom);
}

/// Pictures of the open text in the browser version after a paste with formats and after a plain one, light and dark, written to the folder `BOX_PASTE_SHOTS`
/// names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the open text to BOX_PASTE_SHOTS, for a person to look at"]
fn a_look_at_the_open_text_after_a_paste() {
    let dir = std::path::PathBuf::from(std::env::var_os("BOX_PASTE_SHOTS").expect("BOX_PASTE_SHOTS names the folder to write to"));
    for (theme, name) in [(egui::Theme::Light, "light"), (egui::Theme::Dark, "dark")] {
        for (keys, what) in [(None, "with-look"), (Some(MAC_SHIFT), "plain")] {
            let textures = crate::stencils::stencils::Textures::default();
            let (desk, raised) = (Shared::default(), Arc::new(AtomicBool::new(false)));
            let page: Arc<dyn PageHost> = Page::new(Browser::Chromium);
            let app = app(&desk, &raised).with_page_host(page);
            let mut w = crate::support::fast_window_with(app, [1280.0, 900.0], textures.clone());
            w.ctx.set_os(if keys.is_some() { OperatingSystem::Mac } else { OperatingSystem::Nix });
            w.ctx.set_theme(theme);
            w.rest();
            run_command(&mut w, "view.zoom", json!({"percent": 150}));
            open_at_the_end(&mut w);
            offered(&desk);
            let mut events = Vec::new();
            if let Some(modifiers) = keys {
                events.push(key_event(Key::V, modifiers, false));
            }
            events.push(Event::Paste("new words".to_owned()));
            frame(&mut w, events);
            w.rest();
            crate::stencils::stencils::save_png(&dir.join(format!("open-text-{what}-{name}.png")), crate::stencils::stencils::paint(&w, &textures));
        }
    }
}
