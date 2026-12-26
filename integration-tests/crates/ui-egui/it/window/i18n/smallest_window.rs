//! The window at the smallest size it has, 480 by 320 points, in each language it is offered in: the File view, Options, Page Setup, the Text dialog, Format Shape, the ribbon, the status bar,
//! the list of Undo and More Shapes with a folder open in a folder, light and dark. The pictures are for a person to look at. Beside them stands a list of the words that are cut: by an
//! ellipsis, by the edge of what they stand in, or in the middle of a word where a line ends, and of those that run past the control they stand on.

use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Rect, Shape, vec2};
use serde_json::json;

use super::audit::{escape, right_click};
use crate::edit::text::editing::shape_ids;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_at_with, press, run_command};

macro_rules! looks {
    ($($name:ident $code:literal,)*) => {
        $(
            #[test]
            #[ignore = "writes pictures of the window in a language to LANGUAGE_SHOTS, for a person to look at"]
            fn $name() {
                look($code);
            }
        )*
    };
}

looks! {
    a_look_at_the_smallest_window_in_english "en",
    a_look_at_the_smallest_window_in_danish "da",
    a_look_at_the_smallest_window_in_german "de",
    a_look_at_the_smallest_window_in_spanish "es",
    a_look_at_the_smallest_window_in_french "fr",
    a_look_at_the_smallest_window_in_italian "it",
    a_look_at_the_smallest_window_in_japanese "ja",
    a_look_at_the_smallest_window_in_portuguese "pt-br",
    a_look_at_the_smallest_window_in_swedish "sv",
    a_look_at_the_smallest_window_in_chinese "zh-hans",
}

/// The least size the program gives its window.
const SMALLEST: [f32; 2] = [480.0, 320.0];
/// As narrow, and high enough that nothing of a dialog is scrolled away.
const HIGH: [f32; 2] = [480.0, 1500.0];

/// The pixels of a picture to a point.
const PIXELS: f32 = 1.5;

/// The languages the window is offered in.
const LANGUAGES: [&str; 10] = ["en", "da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"];

/// The tabs of the ribbon that a drawing always has.
const RIBBON_TABS: [&str; 9] = ["Insert", "Draw", "Design", "Data", "Process", "Review", "View", "Help", "Home"];

/// A part of the window: its name, and what shows it.
type Part = (String, fn(&mut Window, &str), &'static str);

/// A window in the language `code` on a drawing with some steps to take back, among them those a shape's look and its text make.
fn window_in(code: &str, textures: &Textures) -> Window {
    let app =
        DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer()).with_language_override(code);
    let mut w = fast_window_at_with(app, SMALLEST, PIXELS, textures.clone());
    w.rest();
    for (command, params) in [
        ("theme.apply", json!({"theme": "tidepool"})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 4.0})),
    ] {
        run_command(&mut w, command, params);
    }
    let ids = shape_ids(&w);
    for (command, params) in [
        ("connector.add", json!({"from": {"id": ids[0]}, "to": {"id": ids[1]}})),
        ("shape.set_text", json!({"id": ids[0], "text": "Pump"})),
        ("page.rename", json!({"id": 1, "name": "Plan"})),
        ("edit.select", json!({"ids": [ids[0]]})),
        ("format.gradient", json!({"on": true})),
        ("format.shadow", json!({"preset": "bottom"})),
    ] {
        run_command(&mut w, command, params);
    }
    w.rest();
    w
}

fn parts() -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let mut add = |name: &str, show: fn(&mut Window, &str), what: &'static [&'static str]| {
        parts.extend(what.iter().map(|what| (format!("{name}-{}", what.to_lowercase().replace(' ', "-")), show, *what)));
    };
    add("file", |w, page| run_command(w, "window.backstage", json!({"page": page})), &["Home", "New", "Open", "Info", "Print"]);
    add(
        "options",
        |w, tab| run_command(w, "window.options", json!({"tab": tab})),
        &["General", "Proofing", "Save", "Language", "Advanced", "Customize Ribbon", "Quick Access Toolbar"],
    );
    add(
        "page-setup",
        |w, tab| run_command(w, "window.pageSetup", json!({"tab": tab})),
        &["Print Setup", "Page Size", "Drawing Scale", "Page Properties", "Layout and Routing", "Alt Text"],
    );
    add(
        "text",
        |w, tab| run_command(w, "window.textDialog", json!({"tab": tab})),
        &["Font", "Character", "Paragraph", "Text Block", "Tabs", "Bullets"],
    );
    add("format-shape", format_shape, &["Fill & Line", "Effects"]);
    add("undo", |w, _| run_command(w, "window.undoList", json!({})), &["list"]);
    add("shapes", folders, &["folders"]);
    add("status-bar", status_menu, &["menu"]);
    add("ribbon", |w, tab| run_command(w, "window.tab", json!({"tab": tab})), &RIBBON_TABS);
    parts
}

fn format_shape(w: &mut Window, tab: &str) {
    run_command(w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    run_command(w, "format.options", json!({"tab": tab}));
}

/// More Shapes with a folder open in a folder. A narrow window has the strip of the Shapes window in place of its pane.
fn folders(w: &mut Window, _: &str) {
    let more = if w.state().element("shapes.more").is_some() { "shapes.more" } else { "shapes.stripMore" };
    for name in [more, "shapes.category.Business", "shapes.category.Business Process"] {
        press(w, name);
        w.rest();
    }
}

fn status_menu(w: &mut Window, _: &str) {
    let foot = w.ctx.content_rect().left_bottom() + vec2(60.0, -8.0);
    right_click(w, foot);
}

/// Shuts what a part opened.
fn shut(w: &mut Window) {
    escape(w);
    for (command, params) in [
        ("window.options", json!({"close": true})),
        ("window.pageSetup", json!({"close": true})),
        ("window.textDialog", json!({"close": true})),
        ("window.pane", json!({"pane": "format_shape", "shown": false})),
        ("window.backstage", json!({"page": "close"})),
    ] {
        // One that is not open says so: nothing is to be shut then.
        let _ = w.state_mut().execute(command, &params);
    }
    w.rest();
    escape(w);
    w.rest();
}

/// The words of the frame that a person cannot read whole, each with what cuts it.
fn cut_words(w: &Window) -> BTreeSet<(&'static str, String)> {
    let mut found = BTreeSet::new();
    let screen = w.ctx.content_rect();
    let controls: Vec<Rect> = w.state().elements().iter().map(|control| control.rect).collect();
    for clipped in &w.output().shapes {
        judge(&clipped.shape, clipped.clip_rect.intersect(screen), &controls, &mut found);
    }
    found
}

fn judge(shape: &Shape, clip: Rect, controls: &[Rect], found: &mut BTreeSet<(&'static str, String)>) {
    let text = match shape {
        Shape::Vec(inner) => return inner.iter().for_each(|shape| judge(shape, clip, controls, found)),
        Shape::Text(text) => text,
        _ => return,
    };
    let at = text.galley.rect.translate(text.pos.to_vec2());
    if !at.intersects(clip) || text.galley.text().trim().is_empty() {
        return;
    }
    let words = || text.galley.text().to_owned();
    if text.galley.elided || text.galley.text().ends_with('\u{2026}') {
        found.insert(("ellipsis", words()));
    }
    if at.right() > clip.right() + 1.0 || at.left() < clip.left() - 1.0 {
        found.insert(("edge", words()));
    }
    // The smallest control under the first letter is the one the words stand on.
    let first = at.left_center() + vec2(1.0, 0.0);
    let on = controls.iter().filter(|control| control.contains(first)).min_by(|a, b| a.area().total_cmp(&b.area()));
    if on.is_some_and(|control| at.right() > control.right() + 1.0) {
        found.insert(("past", words()));
    }
    // A line that ends inside a word, with no hyphen. The scripts of Japanese and Chinese break anywhere.
    let letter = |c: char| c.is_alphabetic() && u32::from(c) < 0x2E80;
    let broken = text.galley.rows.windows(2).any(|pair| {
        let (Some(end), Some(start)) = (pair[0].glyphs.last(), pair[1].glyphs.first()) else { return false };
        !pair[0].ends_with_newline && letter(end.chr) && letter(start.chr)
    });
    if broken {
        found.insert(("broken", words()));
    }
}

/// The words with letters that something's edge cuts or that a line breaks inside a word. The numbers of the rulers run over the window's edge in every language.
fn cut_or_broken(w: &Window) -> Vec<String> {
    let cut = cut_words(w).into_iter().filter(|(how, words)| matches!(*how, "edge" | "broken") && words.chars().any(char::is_alphabetic));
    cut.map(|(_, words)| words).collect()
}

/// Where the frame drew the words `words` inside `room`.
fn words_in(w: &Window, words: &str, room: Rect) -> Option<Rect> {
    fn find(shape: &Shape, words: &str, room: Rect) -> Option<Rect> {
        match shape {
            Shape::Vec(inner) => inner.iter().find_map(|shape| find(shape, words, room)),
            Shape::Text(text) if text.galley.text() == words => {
                Some(text.galley.rect.translate(text.pos.to_vec2())).filter(|at| room.contains(at.left_center() + vec2(1.0, 0.0)))
            }
            _ => None,
        }
    }
    w.output().shapes.iter().find_map(|clipped| find(&clipped.shape, words, room))
}

/// The button that lists every page has room for its word and for the arrow behind it in each language.
#[test]
fn the_word_of_the_button_of_all_pages_ends_before_its_arrow() {
    for code in LANGUAGES {
        let w = window_in(code, &Textures::default());
        let button = w.state().element("page-tabs.all").expect("the button is drawn").rect;
        let word = words_in(&w, diacraft_i18n::text("All"), button).unwrap_or_else(|| panic!("{code}: the button has its word"));
        // The arrow is five points wide, ten from the button's end.
        assert!(word.right() <= button.right() - 13.0, "{code}: {word:?} runs into the arrow of {button:?}");
    }
}

/// The button of the Print page holds its words in each language.
#[test]
fn the_words_of_the_print_button_stand_inside_it() {
    for code in LANGUAGES {
        let mut w = window_in(code, &Textures::default());
        run_command(&mut w, "window.backstage", json!({"page": "Print"}));
        w.rest();
        let button = w.state().element("print.start").expect("the button is drawn").rect;
        let words = words_in(&w, diacraft_i18n::text("Save as PDF"), button).unwrap_or_else(|| panic!("{code}: the words begin outside {button:?}"));
        assert!(button.shrink(4.0).contains_rect(words), "{code}: {words:?} in {button:?}");
    }
}

/// Every control of the Fill & Line tab stands inside the narrow pane and shows its word whole, also with a gradient, whose two buttons are the widest row.
#[test]
fn no_field_of_a_gradient_fill_is_pushed_past_the_edge_of_the_window() {
    for code in LANGUAGES {
        let mut w = window_in(code, &Textures::default());
        w.set_size(vec2(HIGH[0], HIGH[1]));
        w.rest();
        format_shape(&mut w, "Fill & Line");
        w.rest();
        let edge = w.ctx.content_rect().right();
        let past: Vec<String> = w
            .state()
            .elements()
            .iter()
            .filter(|control| control.name.starts_with("pane.format.") && control.rect.right() > edge + 0.5)
            .map(|control| format!("{} ends at {}", control.name, control.rect.right()))
            .collect();
        assert!(w.state().element("pane.format.fill.gradient.remove").is_some(), "{code}: the fill is a gradient");
        assert!(past.is_empty(), "{code}: the window ends at {edge}: {past:#?}");
        assert_eq!(cut_or_broken(&w), Vec::<String>::new(), "{code}");
    }
}

/// Each tab of the ribbon has room for all of its groups in the smallest window, folded where they must be.
#[test]
fn every_group_of_the_ribbon_has_room_in_the_smallest_window() {
    for code in LANGUAGES {
        let mut w = window_in(code, &Textures::default());
        for tab in RIBBON_TABS {
            run_command(&mut w, "window.tab", json!({"tab": tab}));
            w.rest();
            assert_eq!(cut_or_broken(&w), Vec::<String>::new(), "{code}, {tab}");
            let edge = w.ctx.content_rect().right();
            let prefix = format!("ribbon.{tab}.");
            let past: Vec<String> =
                w.state().elements().iter().filter(|c| c.name.starts_with(&prefix) && c.rect.right() > edge).map(|c| c.name.clone()).collect();
            assert!(past.is_empty(), "{code}, {tab}: {past:#?}");
        }
    }
}

/// Pictures of every part in the language `code`, and the list of its cut words, in the folder that `LANGUAGE_SHOTS` names.
fn look(code: &str) {
    let dir: PathBuf = Path::new(&std::env::var_os("LANGUAGE_SHOTS").expect("LANGUAGE_SHOTS names the folder to write to")).join(code);
    std::fs::create_dir_all(&dir).unwrap();
    let mut list = std::fs::File::create(dir.join("cut.tsv")).unwrap();
    let textures = Textures::default();
    let mut w = window_in(code, &textures);
    for (name, show, what) in parts() {
        for (size, room) in [(SMALLEST, "small"), (HIGH, "high")] {
            w.set_size(vec2(size[0], size[1]));
            // What was open before may have taken the selection away, and the Text dialog and Format Shape need one.
            let shape = shape_ids(&w)[0];
            run_command(&mut w, "edit.select", json!({"ids": [shape]}));
            w.rest();
            show(&mut w, what);
            w.rest();
            for (how, words) in cut_words(&w) {
                writeln!(list, "{name}\t{room}\t{how}\t{}", words.replace(['\n', '\t'], " ")).unwrap();
            }
            save_png(&dir.join(format!("{name}-{room}-light.png")), paint(&w, &textures));
            if room == "small" {
                theme(&mut w, "dark");
                save_png(&dir.join(format!("{name}-{room}-dark.png")), paint(&w, &textures));
                theme(&mut w, "light");
            }
            shut(&mut w);
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

fn theme(w: &mut Window, theme: &str) {
    run_command(w, "window.theme", json!({"theme": theme}));
    w.rest();
}
