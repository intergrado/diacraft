//! The group "Personalize your copy of DiaCraft" of File, Options, General: a name and initials, empty at first, kept with
//! the person's settings and written into the comments they add. The boxes, their keys, OK and the Comments pane are driven as a person drives them.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App;
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{key, type_text};
use crate::files::saving::ctrl;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, fast_window_at_with, press, run_command, window};

/// A window on a drawing whose settings are in `host`, drawn until it settles.
fn start(host: &Arc<MemoryHost>) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_prefs(profile), [1280.0, 900.0]);
    w.rest();
    w
}

/// The window ends and saves the settings.
fn quit(mut w: Window) {
    w.state_mut().on_exit();
}

fn open_general(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "General"}));
}

/// Puts `text` in the box named `name`, over what it held.
fn fill(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    w.rest();
    key(w, Key::A, ctrl());
    if text.is_empty() {
        key(w, Key::Backspace, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

fn choose(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// Opens General, fills both boxes and chooses OK.
fn give(w: &mut Window, name: &str, initials: &str) {
    open_general(w);
    fill(w, "options.userName", name);
    fill(w, "options.userInitials", initials);
    choose(w, "options.ok");
}

/// Posts `text` as a comment by the Comments pane.
fn post(w: &mut Window, text: &str) {
    run_command(w, "window.newComment", json!({}));
    w.rest();
    type_text(w, text);
    choose(w, "comments.post");
}

/// The author and initials of each comment of the drawing, in the order they were added.
fn authors(w: &mut Window) -> Vec<(String, String)> {
    let list = w.state_mut().execute("comment.list", &json!({})).unwrap();
    let said = |comment: &Value, field: &str| comment[field].as_str().unwrap_or_default().to_owned();
    list["comments"].as_array().unwrap().iter().map(|c| (said(c, "author"), said(c, "initials"))).collect()
}

fn pair(name: &str, initials: &str) -> (String, String) {
    (name.to_owned(), initials.to_owned())
}

/// Every run of text painted in the last frame.
fn painted(w: &Window) -> Vec<String> {
    fn walk(shape: &egui::Shape, into: &mut Vec<String>) {
        match shape {
            egui::Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, into)),
            egui::Shape::Text(text) => into.push(text.galley.text().to_owned()),
            _ => {}
        }
    }
    let mut found = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut found));
    found
}

#[test]
fn with_no_name_given_a_comment_is_by_author_a() {
    let mut w = start(&Arc::default());
    post(&mut w, "one");
    assert_eq!(authors(&mut w), [pair("Author", "A")]);
}

#[test]
fn the_name_typed_on_general_stands_on_new_comments_and_older_ones_keep_their_author() {
    let mut w = start(&Arc::default());
    post(&mut w, "before");
    give(&mut w, "Ada King Lovelace", "");
    assert!(w.state().window_state()["options"].is_null(), "OK closed the dialog");
    post(&mut w, "after");
    assert_eq!(authors(&mut w), [pair("Author", "A"), pair("Ada King Lovelace", "AKL")]);
}

#[test]
fn initials_that_were_typed_are_used() {
    let mut w = start(&Arc::default());
    give(&mut w, "Ada King Lovelace", "al");
    post(&mut w, "one");
    assert_eq!(authors(&mut w), [pair("Ada King Lovelace", "al")]);
}

#[test]
fn the_empty_initials_box_shows_what_the_name_gives() {
    let mut w = start(&Arc::default());
    open_general(&mut w);
    assert!(!painted(&w).iter().any(|t| t == "AKL"));
    fill(&mut w, "options.userName", "Ada King Lovelace");
    w.rest();
    assert!(painted(&w).iter().any(|t| t == "AKL"), "{:?}", painted(&w));
    assert!(painted(&w).iter().any(|t| t == "Your name is written into the comments you add."));
}

#[test]
fn a_name_of_256_characters_is_refused_in_the_engines_words_and_nothing_is_kept() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host);
    open_general(&mut w);
    fill(&mut w, "options.userName", &"n".repeat(256));
    choose(&mut w, "options.ok");
    assert_eq!(w.state().window_state()["options"], json!("General"), "the dialog stays open on General");
    assert!(w.state().element("options.userName.error").is_some());
    assert!(painted(&w).iter().any(|t| t.contains("at most 255 characters")), "{:?}", painted(&w));
    assert_eq!(w.state().session().comment_author(), pair("Author", "A"));
    choose(&mut w, "options.cancel");
    quit(w);
    assert!(!host.config_text().unwrap_or_default().contains("nnnn"));
}

#[test]
fn initials_of_nine_characters_are_refused_with_the_name_box_empty_too() {
    let mut w = start(&Arc::default());
    open_general(&mut w);
    fill(&mut w, "options.userInitials", "ABCDEFGHI");
    choose(&mut w, "options.ok");
    assert_eq!(w.state().window_state()["options"], json!("General"));
    assert!(painted(&w).iter().any(|t| t.contains("at most 8 characters")), "{:?}", painted(&w));
}

#[test]
fn cancel_keeps_no_name() {
    let mut w = start(&Arc::default());
    open_general(&mut w);
    fill(&mut w, "options.userName", "Ada King Lovelace");
    choose(&mut w, "options.cancel");
    post(&mut w, "one");
    assert_eq!(authors(&mut w), [pair("Author", "A")]);
}

#[test]
fn emptying_both_boxes_gives_author_a_again() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host);
    give(&mut w, "Ada King Lovelace", "al");
    give(&mut w, "", "");
    post(&mut w, "one");
    assert_eq!(authors(&mut w), [pair("Author", "A")]);
    quit(w);
    assert!(!host.config_text().unwrap_or_default().contains("Ada"));
}

#[test]
fn the_name_stands_on_the_first_comment_of_the_next_start() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut first = start(&host);
    give(&mut first, "Ada King Lovelace", "");
    quit(first);
    let mut second = start(&host);
    post(&mut second, "one");
    assert_eq!(authors(&mut second), [pair("Ada King Lovelace", "AKL")]);
}

#[test]
fn a_new_drawing_and_an_opened_file_have_the_name() {
    let dir = TempDir::new("options-personal-files");
    let path = dir.file("drawing.diacraft");
    let mut saved = Session::new();
    saved.execute("file.new", &json!({})).unwrap();
    saved.execute("file.save_as", &json!({"path": path.to_str().unwrap()})).unwrap();

    let host: Arc<MemoryHost> = Arc::default();
    let mut first = start(&host);
    give(&mut first, "Ada King Lovelace", "");
    quit(first);

    let mut w = start(&host);
    w.state_mut().execute("file.new", &json!({})).unwrap();
    w.rest();
    assert_eq!(w.state().session().comment_author(), pair("Ada King Lovelace", "AKL"), "a new drawing");
    let ctx = w.ctx.clone();
    w.state_mut().open_path(&ctx, path);
    w.rest();
    assert!(w.state().open_error().is_none(), "{:?}", w.state().open_error());
    assert_eq!(w.state().session().comment_author(), pair("Ada King Lovelace", "AKL"), "an opened file");
}

#[test]
fn a_programs_comment_author_is_for_the_session_and_is_not_kept() {
    let host: Arc<MemoryHost> = Arc::default();
    let mut w = start(&host);
    run_command(&mut w, "comment.author", json!({"name": "Robot Hand", "initials": "RH"}));
    run_command(&mut w, "window.enterEndsText", json!({"on": true}));
    quit(w);
    let text = host.config_text().unwrap_or_default();
    assert!(text.contains("enter_ends_text = true"), "{text}");
    assert!(!text.contains("Robot"), "{text}");
}

#[test]
fn a_settings_file_with_a_name_the_engine_refuses_reads_none_and_says_so() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("schema_version = 1\n\n[interface]\nuser_name = \"Ada\\nLovelace\"\nuser_initials = \"ABCDEFGHI\"\n");
    let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
    for name in ["interface.user_name", "interface.user_initials"] {
        assert_eq!(report.notes.iter().filter(|note| note.contains(name)).count(), 1, "{name}: {:?}", report.notes);
    }
    let session = diacraft_testkit::fixtures::landscape_session();
    let mut w = window(DiacraftApp::new(session, None).with_prefs(profile), [1280.0, 900.0]);
    w.rest();
    post(&mut w, "one");
    assert_eq!(authors(&mut w), [pair("Author", "A")]);
}

/// With `OPTIONS_PERSONAL_SHOTS` set to a folder the frames are painted there for a person to look at.
#[test]
fn the_group_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("OPTIONS_PERSONAL_SHOTS").map(std::path::PathBuf::from);
    for size in [[1600.0_f32, 900.0], [480.0, 600.0]] {
        for theme in ["light", "dark"] {
            let textures = Textures::default();
            let mut w = fast_window_at_with(DiacraftApp::new(Session::new(), None), size, 1.0, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            open_general(&mut w);
            for name in ["options.userName", "options.userInitials"] {
                let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
                assert!(rect.width() > 30.0 && rect.right() <= size[0], "{size:?} {theme} {name}: {rect:?}");
            }
            if let Some(dir) = &shots {
                std::fs::create_dir_all(dir).unwrap();
                save_png(&dir.join(format!("options-personal-{theme}-{}.png", size[0])), paint(&w, &textures));
            }
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}
