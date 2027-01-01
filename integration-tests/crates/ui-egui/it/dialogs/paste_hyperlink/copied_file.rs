//! Paste as Hyperlink of a file copied in the system's file manager, and the links of a page in the window
//! (`docs/commands/clipboard.md`, "The links of a page"): the page's right-click menu lists them, and Link opens the Hyperlinks dialog on them. The clipboard is the tests' own.

use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::system_clipboard::Platform;
use egui::{Event, Key, Modifiers, PointerButton};
use serde_json::{Value, json};

use super::paste_hyperlink::{both, document, enabled, hit, links, open_paste_menu, paste_as_hyperlink, says, session, top, undo_steps};
use crate::edit::clipboard::clipboard_shapes::{Host, Shared, key_event, select, send, settle, window};
use crate::edit::text::editing::at;
use crate::support::{Rest, Window, press, run_command};

const LIST: &str = "text/uri-list";

/// Windows' `DROPFILES` block of `paths`: a header that says where the names start and that they are UTF-16, the names each ended by a zero, and a zero more.
fn drop_files(paths: &[&str]) -> Vec<u8> {
    let mut out = Vec::new();
    for word in [20_u32, 0, 0, 0, 1] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    for path in paths {
        out.extend(path.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
    }
    out.extend_from_slice(&[0, 0]);
    out
}

/// A window with rectangles 1 and 2 and nothing selected, whose clipboard is `platform`'s and holds `offered`.
fn with_files(platform: Platform, offered: &[(&str, &[u8])]) -> (Window, Shared) {
    let desk = Shared::default();
    desk.lock().unwrap().platform = Some(platform);
    desk.lock().unwrap().other_program_puts(offered);
    (window(session(true, None), 1, &desk, false), desk)
}

/// The undo step that would be taken back next.
fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

/// A right click on the page at (`x`, `y`) in inches.
fn right_click(w: &mut Window, (x, y): (f64, f64)) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        w.input_mut().events.push(Event::PointerMoved(pos));
        w.step();
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn dialog(w: &Window) -> Value {
    w.state().window_state()["hyperlinks"].clone()
}

/// A file copied on each system, with a blank, the signs of an address and a letter outside ASCII in its path. The item is live though the menu reads nothing, the page gets one row whose
/// address and description are the path as the system writes it, in one step of its name, and no shape is made. The file is not looked at: no such file is there.
#[test]
fn a_copied_file_is_a_link_of_the_page() {
    let names = b"my plan.txt";
    let linux = "/home/a/my plan #1 50% \u{fc}ber.txt";
    let mac = "/Users/a/Pl\u{e4}ne/my plan #1 50%.txt";
    let windows = r"C:\Users\a\my plan #1 50% \u{fc}.txt".replace(r"\u{fc}", "\u{fc}");
    let share = r"\\server\plans\a b.txt";
    for (platform, name, bytes, path) in [
        (Platform::Unix, LIST, b"file:///home/a/my%20plan%20%231%2050%25%20%C3%BCber.txt\r\n".to_vec(), linux),
        (Platform::Unix, "x-special/gnome-copied-files", b"copy\nfile:///home/a/my%20plan%20%231%2050%25%20%C3%BCber.txt".to_vec(), linux),
        (Platform::Mac, LIST, b"file:///Users/a/Pl%C3%A4ne/my%20plan%20%231%2050%25.txt".to_vec(), mac),
        (Platform::Windows, "CF_HDROP", drop_files(&[&windows]), windows.as_str()),
        (Platform::Windows, "CF_HDROP", drop_files(&[share]), share),
    ] {
        let mut offered: Vec<(&str, &[u8])> = vec![(name, &bytes)];
        if platform != Platform::Windows {
            // A file manager puts the names beside the list as text.
            offered.push(("text/plain;charset=utf-8", names));
        }
        let (mut w, desk) = with_files(platform, &offered);
        let (before, steps) = (document(&w), undo_steps(&w));
        open_paste_menu(&mut w);
        assert!(enabled(&w, "menu.PasteAsHyperlink"), "{platform:?}: {:?}", w.state().command_enabled("window.pasteAsHyperlink"));
        assert!(desk.lock().unwrap().formats_read.is_empty(), "the menu reads no content");
        hit(&mut w, "menu.PasteAsHyperlink");
        assert_eq!(links(&mut w, None), [both(path)], "{platform:?}: {:?}", w.state().notice());
        assert_eq!(document(&w).page(1).unwrap().shapes, before.page(1).unwrap().shapes, "no shape is made or changed");
        assert!(says(&w, "The link was added to the page"), "{:?}", w.state().notice());
        assert_eq!((undo_steps(&w), next_undo(&w).as_deref()), (steps + 1, Some("Paste as Hyperlink")));
        assert_eq!(format!("{:?}", desk.lock().unwrap().formats_read), "[FirstFile]", "the list alone was read, and no picture of it");
        w.state_mut().execute("edit.undo", &json!({})).unwrap();
        assert_eq!(document(&w), before, "one undo takes it back");
    }
}

/// Of several files the first gives the link, however many there are.
#[test]
fn of_several_files_the_first_is_linked() {
    let list: String = std::iter::once("# a comment\r\n".to_owned()).chain((1..=100).map(|n| format!("file:///home/a/l{n}.txt\r\n"))).collect();
    let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, list.as_bytes())]);
    paste_as_hyperlink(&mut w);
    assert_eq!(links(&mut w, None), [both("/home/a/l1.txt")]);
    let (mut w, _desk) = with_files(Platform::Windows, &[("CF_HDROP", &drop_files(&[r"C:\l2.txt", r"C:\l1.txt"]))]);
    paste_as_hyperlink(&mut w);
    assert_eq!(links(&mut w, None), [both(r"C:\l2.txt")]);
}

/// With shapes selected each gets the row, in one step, and the page none. They stay selected.
#[test]
fn a_copied_file_is_a_link_of_each_shape_selected() {
    let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, b"file:///home/a/l1.txt")]);
    let steps = undo_steps(&w);
    select(&mut w, &[1, 2]);
    paste_as_hyperlink(&mut w);
    for id in [1, 2] {
        assert_eq!(links(&mut w, Some(id)), [both("/home/a/l1.txt")], "shape {id}: {:?}", w.state().notice());
    }
    assert!(links(&mut w, None).is_empty(), "the page gets none");
    assert_eq!((top(&w), w.state().selection().to_vec()), (vec![1, 2], vec![1, 2]));
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref()), (steps + 1, Some("Paste as Hyperlink")), "one step for both");
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    assert!(links(&mut w, Some(1)).is_empty() && links(&mut w, Some(2)).is_empty());
}

/// A shape whose layer is locked while the clipboard is read is left out, and the status bar names it with why. When it is the one shape selected nothing changes: the link does not go on the
/// page in its place.
#[test]
fn a_shape_on_a_locked_layer_is_left_out_and_the_status_bar_names_it() {
    for (selected, linked) in [(vec![1, 2], 1), (vec![2], 0)] {
        let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, b"file:///home/a/l1.txt")]);
        w.state_mut().execute("shape.rename", &json!({"id": 2, "name": "Plan"})).unwrap();
        w.state_mut().execute("layer.add", &json!({"name": "Frozen"})).unwrap();
        w.state_mut().execute("layer.assign", &json!({"ids": [2], "layers": ["Frozen"]})).unwrap();
        select(&mut w, &selected);
        w.state_mut().execute("window.pasteAsHyperlink", &json!({})).unwrap();
        w.state_mut().execute("layer.set", &json!({"layer": "Frozen", "lock": true})).unwrap();
        settle(&mut w);
        assert_eq!([Some(1), Some(2), None].map(|on| links(&mut w, on).len()), [linked, 0, 0], "{selected:?}: {:?}", w.state().notice());
        assert!(says(&w, "Frozen") && says(&w, "locked"), "{selected:?}: {:?}", w.state().notice());
    }
}

/// A name with a line break, a list that names nothing a link can go to, and a path past what a link holds are refused in words, with nothing changed.
#[test]
fn a_file_that_cannot_be_linked_is_refused_in_words() {
    let long = format!("file:///home/{}", "a".repeat(32_000));
    for (list, words) in [
        ("file:///home/a/two%0Alines.txt", "holds a line break, a control character or an invisible mark"),
        ("file:///home/a/%E2%80%AEtxt.exe", "holds a line break, a control character or an invisible mark"),
        ("trash:///old.txt", "names no file a link can go to"),
        ("file:///.file/id=6571367.2773272", "names no file a link can go to"),
        (long.as_str(), "is longer than 4096 characters"),
    ] {
        let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, list.as_bytes())]);
        let (before, steps) = (document(&w), undo_steps(&w));
        paste_as_hyperlink(&mut w);
        assert!(says(&w, words), "{words}: {:?}", w.state().notice());
        assert_eq!((document(&w), undo_steps(&w)), (before, steps), "{words}");
    }
}

/// The page's own links in its right-click menu: with none, **Hyperlink...** is grey as before. With one the menu lists it by name, a choice says where a file is and opens nothing, and
/// **Edit Hyperlinks...** opens the dialog on the page's list, where the link is changed and taken away, each in one step. A background page and a selection have links of their own.
#[test]
fn the_links_of_a_page_are_listed_followed_edited_and_removed_in_the_window() {
    let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, b"file:///home/a/l1.txt")]);
    right_click(&mut w, (9.0, 2.0));
    assert!(!enabled(&w, "menu.CanvasHyperlink"), "a page with no link has nothing to edit");
    assert!(w.state().command_enabled("window.hyperlinks").is_err());
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    w.rest();
    paste_as_hyperlink(&mut w);
    right_click(&mut w, (9.0, 2.0));
    let top_of = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not in the menu")).rect.top();
    assert!(top_of(&w, "menu.Link.Row_1") < top_of(&w, "menu.CanvasHyperlink"), "the link, then Edit Hyperlinks...");
    press(&mut w, "menu.Link.Row_1");
    w.rest();
    assert!(says(&w, "/home/a/l1.txt") && says(&w, "opens no file"), "it says where the link goes: {:?}", w.state().notice());
    right_click(&mut w, (9.0, 2.0));
    press(&mut w, "menu.CanvasHyperlink");
    w.rest();
    let open = dialog(&w);
    assert_eq!((&open["id"], &open["ids"], &open["page"], &open["adding"]), (&Value::Null, &json!([]), &json!(1), &json!(false)), "{open}");
    assert_eq!((&open["rows"][0]["address"], open["rows"].as_array().unwrap().len()), (&json!("/home/a/l1.txt"), 1));
    // Changed: the description, in one step of the dialog's name.
    let steps = undo_steps(&w);
    press(&mut w, "links.description");
    send(&mut w, key_event(Key::A, Modifiers::COMMAND, false));
    send(&mut w, Event::Text("The plan".to_owned()));
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!(links(&mut w, None), [["/home/a/l1.txt".to_owned(), "The plan".to_owned()]]);
    assert_eq!((undo_steps(&w), next_undo(&w).as_deref()), (steps + 1, Some("Insert Hyperlinks")));
    // The dialog opens by the command and its key too, and Delete and OK take the last link away. The page has none then, so the menu is as it was.
    assert!(w.state().command_enabled("window.hyperlinks").is_ok());
    run_command(&mut w, "window.hyperlinks", json!({}));
    press(&mut w, "links.delete");
    press(&mut w, "links.ok");
    w.rest();
    assert!(links(&mut w, None).is_empty() && dialog(&w).is_null());
    assert!(w.state().command_enabled("window.hyperlinks").is_err());
    right_click(&mut w, (9.0, 2.0));
    assert!(w.state().element("menu.Link.Row_1").is_none() && !enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... is grey again");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    w.rest();
    w.state_mut().execute("edit.undo", &json!({})).unwrap();
    assert_eq!(links(&mut w, None).len(), 1, "a removed link is put back by one undo");
}

/// A page with two links and a rectangle with one. Ctrl+K with nothing selected opens the dialog on the page's two; one deleted and OK leaves one, in one step, and the rectangle keeps its
/// own, which Ctrl+K shows with the rectangle selected.
#[test]
fn ctrl_k_opens_the_links_of_the_page_or_of_the_shape_selected() {
    let (mut w, _desk) = with_files(Platform::Unix, &[]);
    w.state_mut().execute("hyperlink.set", &json!({"page": 1, "links": [{"address": "/a"}, {"address": "/b"}]})).unwrap();
    w.state_mut().execute("hyperlink.set", &json!({"id": 1, "links": [{"address": "/c"}]})).unwrap();
    w.rest();
    let addresses = |w: &Window| -> Vec<String> {
        let rows = dialog(w)["rows"].as_array().cloned().unwrap_or_default();
        rows.iter().map(|row| row["address"].as_str().unwrap().to_owned()).collect()
    };
    let steps = undo_steps(&w);
    send(&mut w, key_event(Key::K, Modifiers::COMMAND, false));
    w.rest();
    assert_eq!(addresses(&w), ["/a", "/b"]);
    press(&mut w, "links.delete");
    press(&mut w, "links.ok");
    w.rest();
    assert_eq!((links(&mut w, None).len(), links(&mut w, Some(1)).len(), undo_steps(&w)), (1, 1, steps + 1));
    select(&mut w, &[1]);
    send(&mut w, key_event(Key::K, Modifiers::COMMAND, false));
    w.rest();
    assert_eq!(addresses(&w), ["/c"]);
}

/// Whose links the menu and the dialog show: a shape right-clicked shows its own, a selection keeps Link for the shapes, and a background page on view has its own and not those of the page in
/// front of it.
#[test]
fn a_shape_and_a_background_page_have_links_of_their_own() {
    let (mut w, _desk) = with_files(Platform::Unix, &[(LIST, b"file:///home/a/l1.txt")]);
    paste_as_hyperlink(&mut w);
    right_click(&mut w, (2.0, 6.0));
    assert!(w.state().element("menu.Link.Row_1").is_none(), "the menu of a shape does not list the page's links");
    send(&mut w, key_event(Key::Escape, Modifiers::NONE, false));
    w.rest();
    select(&mut w, &[1]);
    run_command(&mut w, "window.hyperlinks", json!({}));
    assert_eq!((&dialog(&w)["id"], &dialog(&w)["rows"][0]["address"]), (&json!(1), &json!("")), "the shape's list");
    run_command(&mut w, "window.hyperlinks", json!({"close": true}));
    select(&mut w, &[]);
    w.state_mut().execute("page.add", &json!({"name": "Behind", "background": true})).unwrap();
    let behind = document(&w).pages.iter().find(|page| page.background).unwrap().id;
    w.state_mut().execute("page.background", &json!({"page": 1, "background": behind})).unwrap();
    run_command(&mut w, "page.select", json!({"id": behind}));
    settle(&mut w);
    assert!(w.state().command_enabled("window.hyperlinks").is_err(), "the page behind has no link, though the page in front has one");
    paste_as_hyperlink(&mut w);
    let listed = w.state_mut().execute("hyperlink.list", &json!({"page": behind})).unwrap();
    assert_eq!(listed["links"].as_array().unwrap().len(), 1);
    assert_eq!(links(&mut w, None).len(), 1, "the page in front has the one it had");
}

/// A program follows a link of the page on view with no `id`, by the rules of a shape's: it is told where a file is, and nothing is opened.
#[test]
fn a_program_follows_a_link_of_the_page_on_view() {
    let (mut w, _desk) = with_files(Platform::Unix, &[]);
    let list = json!([{"address": "https://example.org/a", "description": "Site"}, {"address": "/home/a/l1.txt"}]);
    w.state_mut().execute("hyperlink.set", &json!({"page": 1, "links": list})).unwrap();
    let go = w.state_mut().execute("window.followLink", &json!({})).unwrap();
    assert_eq!((&go["url"], &go["opened"], &go["id"]), (&json!("https://example.org/a"), &json!(false), &Value::Null));
    let refused = w.state_mut().execute("window.followLink", &json!({"link": "Row_2"})).unwrap_err().to_string();
    assert!(refused.contains("/home/a/l1.txt") && refused.contains("opens no file"), "{refused}");
}

/// Pictures of a page's links as DiaCraft draws them, written to the folder `PASTE_HYPERLINK_DUMP` names, for a person to look at: the open Paste menu with a file copied, what the status bar
/// says, the page's right-click menu and the dialog, in a narrow and a wide window and in each theme. Not a test of anything.
#[test]
#[ignore = "writes pictures of a page's links to PASTE_HYPERLINK_DUMP, for a person to look at"]
fn a_look_at_the_links_of_a_page() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("PASTE_HYPERLINK_DUMP").expect("PASTE_HYPERLINK_DUMP names the folder to write to"));
    for (size, width) in [([700.0_f32, 560.0_f32], "narrow"), ([1280.0, 860.0], "wide")] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let desk = Shared::default();
            desk.lock().unwrap().platform = Some(Platform::Unix);
            desk.lock().unwrap().other_program_puts(&[(LIST, b"file:///home/a/Documents/my%20plan%20%231.txt")]);
            let app = diacraft_ui_egui::DiacraftApp::new(session(true, None), None)
                .with_inline_pictures(bundled_drawer())
                .with_system_clipboard(Box::new(Host(1, desk.clone())));
            let mut w = egui_kittest::Harness::builder().with_size(size).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
                app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
            });
            w.rest();
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{width}-{theme}-{name}.png")), paint(w, &textures));
            open_paste_menu(&mut w);
            shot(&w, "1-paste-menu");
            hit(&mut w, "menu.PasteAsHyperlink");
            shot(&w, "2-link-added");
            right_click(&mut w, (9.0, 2.0));
            shot(&w, "3-page-menu");
            press(&mut w, "menu.CanvasHyperlink");
            w.rest();
            shot(&w, "4-dialog");
        }
    }
}
