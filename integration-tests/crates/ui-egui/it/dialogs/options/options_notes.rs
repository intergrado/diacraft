//! File, Options, Advanced: a short note stands under the box it is about (the page's rows), one sentence or two and no longer than
//! 160 characters, inside the page's width. A row whose name says all has none, and the two Freeform sliders say theirs in a ScreenTip, so that the page fits the dialog's room. At the
//! page's foot one line says which settings are kept.

use diacraft_engine::Session;
use diacraft_ui_egui::DiacraftApp;
use egui::accesskit::{Role, Toggled};
use egui::os::OperatingSystem;
use egui::{Event, Key, KeyboardShortcut, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2, Rect, TouchPhase, pos2, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, elements_named, fast_window_at_with, move_to, press, run_command, window};

/// The rows from the top of the page down. The row of the Mac's KeyTips is drawn on a Mac desktop alone.
const ROWS: [Row; 16] = [
    Row {
        controls: &["options.partial"],
        note: Some(("options.note.partial", "A net, Area Select and Lasso Select also take shapes they only touch.")),
    },
    Row { controls: &["options.enterEndsText"], note: Some(("options.note.enterEndsText", "On, Shift+Enter starts a new line.")) },
    Row { controls: &["options.min_gap"], note: Some(("options.note.min_gap", "Doubling (Ctrl+Alt+K) puts no point closer to another than this.")) },
    Row {
        controls: &["options.enableAutoConnect"],
        note: Some((
            "options.note.enableAutoConnect",
            "Off, no drawing shows AutoConnect arrows, and the AutoConnect box of the View tab is grayed out.",
        )),
    },
    Row { controls: &["options.freeformPrecision", "options.freeformPrecision.value"], note: None },
    Row { controls: &["options.freeformSmoothing", "options.freeformSmoothing.value"], note: None },
    Row { controls: &["options.zoomWithWheel"], note: None },
    Row {
        controls: &["options.shapesTips"],
        note: Some(("options.note.shapesTips", "A shape in the Shapes window shows its name under the pointer.")),
    },
    Row { controls: &["options.otherTips"], note: Some(("options.note.otherTips", "The tips of the status bar, the panes and the page tabs.")) },
    Row { controls: &["options.tipKeys"], note: None },
    Row { controls: &["options.showActionTags"], note: None },
    Row {
        controls: &["options.transitions"],
        note: Some((
            "options.note.transitions",
            "Shapes glide when a layout moves them, and so does the view from Pan & Zoom, unless your system asks for less motion.",
        )),
    },
    Row {
        controls: &["options.recentCount", "options.recentCount.less", "options.recentCount.more"],
        note: Some(("options.note.recentCount", "0 to 50. 0 shows none; the list is kept.")),
    },
    Row { controls: &["options.newScreen"], note: Some(("options.note.newScreen", "On, DiaCraft starts on Home. Takes effect at the next start.")) },
    Row {
        controls: &["options.macKeyTips.off", "options.macKeyTips.option", "options.macKeyTips.shift_option"],
        note: Some(("options.note.macKeyTips", "What shows the letters over the ribbon. Esc or the same tap hides them.")),
    },
    Row {
        controls: &["options.developerMode"],
        note: Some((
            "options.note.developerMode",
            "Adds Show ShapeSheet to right-click menus, and Name, Sort key, Move Up and Move Down to Define Shape Data. The Developer tab's box is in Customize Ribbon.",
        )),
    },
];

/// The line at the page's foot.
const FOOT: (&str, &str) = ("options.note.foot", "Kept with your settings, unless a note says otherwise.");

/// Where a check box's words start, from the left of its row.
const WORDS_AT: f32 = 26.0;

/// The two desktops the page is drawn for.
const DESKTOPS: [OperatingSystem; 2] = [OperatingSystem::Nix, OperatingSystem::Mac];

/// A row of the page: the names of its controls, and the note under them with its words. A row whose name says all has none.
struct Row {
    controls: &'static [&'static str],
    note: Option<(&'static str, &'static str)>,
}

fn rows_on(os: OperatingSystem) -> impl Iterator<Item = &'static Row> {
    ROWS.iter().filter(move |row| os == OperatingSystem::Mac || !row.controls.iter().any(|name| name.starts_with("options.macKeyTips")))
}

/// The names of the notes a desktop of `os` draws, from the top down.
fn notes_on(os: OperatingSystem) -> Vec<&'static str> {
    rows_on(os).filter_map(|row| row.note.map(|(name, _)| name)).chain([FOOT.0]).collect()
}

/// A window of `size` on a desktop of `os` with File, Options, Advanced open.
fn advanced(size: [f32; 2], os: OperatingSystem) -> Window {
    let mut w = window(DiacraftApp::new(Session::new(), None), size);
    w.ctx.set_os(os);
    w.rest();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    w
}

fn rect(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The rectangle that holds every control of the row.
fn around(w: &Window, names: &[&str]) -> Rect {
    names.iter().map(|name| rect(w, name)).fold(Rect::NOTHING, Rect::union)
}

/// The note's words on a desktop of `w`: the doubling key is written as the system writes it, which off a Mac is as the table has it.
fn written(w: &Window, os: OperatingSystem, words: &str) -> String {
    if os != OperatingSystem::Mac {
        return words.to_owned();
    }
    words.replace("Ctrl+Alt+K", &w.ctx.format_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::ALT, Key::K)))
}

/// The words of the label that stands at `at`.
fn words_at(w: &Window, at: Rect) -> String {
    w.root()
        .children_recursive()
        .filter(|node| node.accesskit_node().role() == Role::Label)
        .find(|node| (node.rect().min - at.min).length() < 1.0 && (node.rect().max - at.max).length() < 1.0)
        .and_then(|node| node.accesskit_node().value())
        .unwrap_or_else(|| panic!("no words stand at {at:?}"))
}

/// Turns the wheel over the page to its foot.
fn scroll_to_the_foot(w: &mut Window) {
    let over = pos2(rect(w, "options.partial").center().x, rect(w, "options.ok").top() - 40.0);
    move_to(w, over);
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, -4000.0),
        phase: TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

/// Each row's note starts under its row and ends above the next one, where the box's words start; a row whose name says all has none, and no one paragraph holds them all.
#[test]
fn each_note_stands_under_its_own_row_and_above_the_next() {
    for os in DESKTOPS {
        let w = advanced([1280.0, 900.0], os);
        let words_left = rect(&w, "options.partial").left() + WORDS_AT;
        let mut bottom = f32::NEG_INFINITY;
        for row in rows_on(os) {
            let controls = around(&w, row.controls);
            assert!(controls.top() >= bottom - 0.5, "{os:?} {:?} starts at {} under what ends at {bottom}", row.controls, controls.top());
            bottom = controls.bottom();
            if let Some((name, _)) = row.note {
                let note = rect(&w, name);
                assert!(note.top() >= bottom - 0.5, "{os:?} {name} {note:?} starts above the end of its row, {bottom}");
                assert!((note.left() - words_left).abs() < 1.0, "{os:?} {name} {note:?} is not indented to {words_left}");
                bottom = note.bottom();
            }
        }
        let foot = rect(&w, FOOT.0);
        assert!(foot.top() >= bottom - 0.5, "{os:?} the foot {foot:?} starts above {bottom}");
        let drawn: Vec<String> = elements_named(&w, "options.note").into_iter().map(|(name, ..)| name).collect();
        assert_eq!(drawn, notes_on(os), "{os:?}");
    }
}

/// No note of the page is a paragraph: each has 160 characters at most and two sentences at most, and says what its row's note says.
#[test]
fn no_note_is_longer_than_160_characters_or_two_sentences() {
    for os in DESKTOPS {
        let w = advanced([1280.0, 900.0], os);
        for (name, at, _) in elements_named(&w, "options.note") {
            let words = words_at(&w, at);
            let count = words.chars().count();
            assert!(count <= 160, "{os:?} {name} has {count} characters: {words}");
            let sentences = words.split(". ").count();
            assert!(sentences <= 2, "{os:?} {name} has {sentences} sentences: {words}");
        }
        for (name, words) in rows_on(os).filter_map(|row| row.note).chain([FOOT]) {
            assert_eq!(words_at(&w, rect(&w, name)), written(&w, os, words), "{os:?} {name}");
        }
    }
}

/// In a small window and in a large one every note lies inside the page's width, and the page scrolls to its last row.
#[test]
fn every_note_lies_inside_the_page_and_the_page_scrolls_to_its_last_row() {
    for size in [[480.0_f32, 360.0], [1280.0, 900.0]] {
        for os in DESKTOPS {
            let mut w = advanced(size, os);
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(size[0], size[1]));
            let page = rect(&w, "options.partial");
            assert!(screen.contains_rect(rect(&w, "options.ok")), "{size:?} {os:?}");
            assert!(page.left() >= screen.left() && page.right() <= screen.right(), "{size:?} {os:?} {page:?}");
            for name in notes_on(os) {
                let note = rect(&w, name);
                assert!(note.left() >= page.left() - 0.5 && note.right() <= page.right() + 0.5, "{size:?} {os:?} {name}: {note:?} in {page:?}");
            }
            scroll_to_the_foot(&mut w);
            let (last, foot, ok) = (rect(&w, "options.developerMode"), rect(&w, FOOT.0), rect(&w, "options.ok"));
            assert!(last.bottom() <= foot.top() && foot.bottom() <= ok.top(), "{size:?} {os:?} {last:?} {foot:?} {ok:?}");
            press(&mut w, "options.developerMode");
            let ticked = w.get_by_label("Run in developer mode").accesskit_node().toggled();
            assert_eq!(ticked, Some(Toggled::True), "{size:?} {os:?}: the last row can be pressed");
            assert_eq!(w.state().ui_panics(), 0);
        }
    }
}

/// The pages' room grows with the window, to 760 points at most. A Mac has the most rows, more than that room holds: its last row is reached by scrolling in a window 900 points high
/// as in one 600 points high.
#[test]
fn the_last_row_of_a_mac_page_is_reached_in_a_window_of_600_and_of_900_points() {
    for height in [600.0_f32, 900.0] {
        let mut w = advanced([1280.0, height], OperatingSystem::Mac);
        let below = rect(&w, "options.developerMode").top() >= rect(&w, "options.ok").top();
        assert!(below, "{height}: the last row starts below the pages' room");
        scroll_to_the_foot(&mut w);
        press(&mut w, "options.developerMode");
        let ticked = w.get_by_label("Run in developer mode").accesskit_node().toggled();
        assert_eq!(ticked, Some(Toggled::True), "{height}: the last row can be pressed");
    }
}

/// The page in both looks, on Linux and on a Mac, at its top and at its foot, wide and narrow. With `OPTIONS_PAGE_SHOTS` set to a folder the frames are painted there for a
/// person to look at.
#[test]
fn the_page_and_its_notes_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("OPTIONS_PAGE_SHOTS").map(std::path::PathBuf::from);
    for size in [[1280.0_f32, 900.0], [480.0, 360.0]] {
        for theme in ["light", "dark"] {
            for (os, desktop) in [(OperatingSystem::Nix, "linux"), (OperatingSystem::Mac, "mac")] {
                let textures = Textures::default();
                let mut w = fast_window_at_with(DiacraftApp::new(Session::new(), None), size, 1.0, textures.clone());
                w.ctx.set_os(os);
                w.rest();
                run_command(&mut w, "window.theme", json!({"theme": theme}));
                run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
                assert!(rect(&w, "options.note.partial").height() > 0.0);
                let file = |part: &str| format!("advanced-{desktop}-{theme}-{}-{part}.png", size[0]);
                if let Some(dir) = &shots {
                    std::fs::create_dir_all(dir).unwrap();
                    save_png(&dir.join(file("top")), paint(&w, &textures));
                }
                scroll_to_the_foot(&mut w);
                assert!(rect(&w, FOOT.0).bottom() <= rect(&w, "options.ok").top());
                if let Some(dir) = &shots {
                    save_png(&dir.join(file("foot")), paint(&w, &textures));
                }
                assert_eq!(w.state().ui_panics(), 0);
            }
        }
    }
}
