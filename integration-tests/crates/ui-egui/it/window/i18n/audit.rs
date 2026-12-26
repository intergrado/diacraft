//! The window's audit in the pseudo language: a window in it, the words a frame painted, and the judge that finds a word drawn without its marks. Each area of the window
//! writes its own test file beside this one.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::Session;
use diacraft_engine::doc::lang;
use diacraft_engine::draw::container::swimlane_style::FLOWCHART_STYLES;
use diacraft_engine::draw::container::{DESIGNS, GALLERY};
use diacraft_engine::draw::decor::{self, Family};
use diacraft_engine::draw::paper::SIZES;
use diacraft_engine::draw::relayout::org_family;
use diacraft_engine::line_styles::{DASH_STYLES, END_DESIGNS};
use diacraft_engine::theme::VARIANT_NAMES;
use diacraft_ui_egui::DiacraftApp;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect, Shape, pos2};
use serde_json::{Value, json};

use crate::support::{Window, input, move_to, stepped_window};

/// Wide enough that no group folds and no tab overflows.
pub(super) const WIDE: [f32; 2] = [2600.0, 1000.0];
/// Narrow enough that groups fold into buttons and tabs go behind a menu.
pub(super) const NARROW: [f32; 2] = [720.0, 900.0];
/// The height of the status bar at the window's foot, whose words are not the ribbon's.
pub(super) const STATUS_BAR: f32 = 40.0;

/// What the audit lets through, and what it found.
pub(super) struct Audit {
    pub(super) exempt: BTreeSet<String>,
    pub(super) descriptions: Vec<String>,
    /// A word drawn without its marks, and where it was first seen.
    pub(super) found: BTreeMap<String, String>,
}

impl Audit {
    pub(super) fn new() -> Audit {
        let mut exempt = engine_names();
        exempt.extend(["Aa", "Abc", "abc", "Learn more", "DiaCraft"].map(str::to_owned));
        Audit { exempt, descriptions: tip_descriptions(), found: BTreeMap::new() }
    }

    /// Judges every text of `texts`, which was seen `at`.
    pub(super) fn judge(&mut self, texts: &[String], at: &str) {
        for text in texts {
            for line in text.lines() {
                let plain = unmarked(line);
                if !has_words(&plain) || self.let_through(&plain, text) {
                    continue;
                }
                self.found.entry(plain).or_insert_with(|| at.to_owned());
            }
        }
    }

    fn let_through(&self, plain: &str, whole: &str) -> bool {
        let trimmed = plain.trim().trim_end_matches([':', '\u{b7}', ' ']);
        if self.exempt.contains(trimmed) || is_shortcut(trimmed) || is_measure(trimmed) || is_drawing_name(trimmed) {
            return true;
        }
        // A name cut to its room ends in an ellipsis: the start of a name is let through.
        if let Some(start) = trimmed.strip_suffix('\u{2026}')
            && self.exempt.iter().any(|name| name.starts_with(start))
        {
            return true;
        }
        self.descriptions.iter().any(|d| d == whole || d == trimmed)
    }
}

/// Every `name` and `label` of `value`, at any depth.
pub(super) fn names_in(value: &Value, names: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            names.extend(map.iter().filter(|(k, _)| matches!(k.as_str(), "name" | "label")).filter_map(|(_, v)| v.as_str().map(str::to_owned)));
            map.values().for_each(|v| names_in(v, names));
        }
        Value::Array(items) => items.iter().for_each(|v| names_in(v, names)),
        _ => {}
    }
}

/// The words the engine's tables give, which the window shows as they are.
pub(super) fn engine_names() -> BTreeSet<String> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut names: BTreeSet<String> = BTreeSet::new();
    // Themes, colour sets and schemes, the org chart's card styles, and the stencils with their masters.
    for (command, params) in [("theme.list", json!({"page": 1})), ("orgchart.styles", json!({})), ("stencil.list", json!({}))] {
        names_in(&session.execute(command, &params).unwrap_or(Value::Null), &mut names);
    }
    names.extend(SIZES.iter().flat_map(|s| [s.name.to_owned(), s.group.to_owned()]));
    names.extend(FLOWCHART_STYLES.iter().map(|s| s.name.to_owned()));
    names.extend(DESIGNS.iter().map(|d| d.name.to_owned()));
    names.extend(GALLERY.iter().map(|s| s.name.to_owned()));
    names.extend([Family::Background, Family::Border].into_iter().flat_map(decor::designs).map(|d| d.name.to_owned()));
    names.extend(org_family::families().into_iter().map(|(_, name)| name.to_owned()));
    // The styles of a data graphic's item that DiaCraft gives a name of its own. The others are looked up.
    names.extend(["Sail Tag", "Estuary Gauge", "Ink Reservoir", "Tidal Orbit", "Harbor Dial"].map(str::to_owned));
    names.extend(DASH_STYLES.iter().map(|s| s.name.to_owned()));
    names.extend(END_DESIGNS.iter().map(|s| s.name.to_owned()));
    names.extend(VARIANT_NAMES.iter().map(|name| (*name).to_owned()));
    // The editing languages are named in English by the engine's table, alone and with their tags.
    for tag in lang::known().iter().filter_map(|t| lang::parse(t).ok()) {
        let name = lang::english_name(&tag);
        names.insert(format!("{name} ({tag})"));
        names.insert(name);
    }
    names
}

/// The descriptions of the tips table, which stay English.
pub(super) fn tip_descriptions() -> Vec<String> {
    let table = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../help/tips.tsv"));
    table.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').nth(1).map(str::to_owned)).collect()
}

/// `text` without what stands between `⟦` and `⟧`, a mark cut in two lines or by an ellipsis included.
pub(super) fn unmarked(text: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    let closes_without_opening = text.find('⟧').is_some_and(|close| text.find('⟦').is_none_or(|open| close < open));
    if closes_without_opening {
        depth = 1;
    }
    for c in text.chars() {
        match c {
            '⟦' => depth += 1,
            '⟧' => depth = depth.saturating_sub(1),
            other if depth == 0 => out.push(other),
            _ => {}
        }
    }
    out
}

/// Two letters in a row make a word.
pub(super) fn has_words(text: &str) -> bool {
    text.as_bytes().windows(2).any(|w| w[0].is_ascii_alphabetic() && w[1].is_ascii_alphabetic())
}

/// A key's name or a chord (`Ctrl+Shift+V`, `(Ctrl+X)`, `F5`, `Del`), which stays as it is.
pub(super) fn is_shortcut(text: &str) -> bool {
    let bare = text.trim_matches(|c| matches!(c, '(' | ')' | ' '));
    bare.split([',', '/']).all(|part| {
        let part = part.trim();
        part.is_empty()
            || part.contains('+')
            || matches!(part, "Del" | "Esc" | "Ins" | "Enter" | "Space" | "Home" | "End")
            || (part.starts_with('F') && part[1..].chars().all(|c| c.is_ascii_digit()))
    })
}

/// A page size, a length or an angle written as numbers and unit symbols (`210 x 297 mm`, `0 deg`).
pub(super) fn is_measure(text: &str) -> bool {
    text.split_whitespace().all(|w| w == "x" || w == "mm" || w == "in" || w == "deg" || w.parse::<f64>().is_ok())
}

/// A drawing's window name (`Drawing1`), which the person or the program gave, alone or as the window's title has it (`*Drawing1 - DiaCraft`).
pub(super) fn is_drawing_name(text: &str) -> bool {
    let name = text.strip_suffix(" - DiaCraft").map_or(text, |title| title.trim_start_matches('*'));
    name.strip_prefix("Drawing").is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// Every text the last frame painted and where, the status bar's among them.
pub(super) fn every_text(w: &Window) -> Vec<(String, Pos2)> {
    fn open(shape: &Shape, into: &mut Vec<(String, Pos2)>) {
        match shape {
            Shape::Vec(inner) => inner.iter().for_each(|s| open(s, into)),
            Shape::Text(t) => into.push((t.galley.text().to_owned(), t.pos)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &w.output().shapes {
        open(&clipped.shape, &mut found);
    }
    found
}

/// Every text the last frame painted and where, but the status bar's and the values of the Font boxes, which are the document's and not the window's words.
pub(super) fn painted(w: &Window) -> Vec<(String, Pos2)> {
    let mut found = every_text(w);
    let foot = w.ctx.content_rect().bottom() - STATUS_BAR;
    let fonts: Vec<Rect> = w.state().elements().iter().filter(|e| e.name.ends_with(".Font")).map(|e| e.rect.expand(2.0)).collect();
    // A Font box shows the name of a font. A dialog may lie over the box: its own words are looked up, and stay.
    found.retain(|(text, at)| at.y < foot && (text.starts_with('⟦') || !fonts.iter().any(|r| r.contains(*at))));
    found
}

pub(super) fn words_of(texts: Vec<(String, Pos2)>) -> Vec<String> {
    texts.into_iter().map(|(t, _)| t).collect()
}

/// The texts painted now that were not painted in `before`, and where.
pub(super) fn new_texts_at(w: &Window, before: &[(String, Pos2)]) -> Vec<(String, Pos2)> {
    beyond(painted(w), before)
}

/// The texts of `now` that are not in `before`, and where.
pub(super) fn beyond(now: Vec<(String, Pos2)>, before: &[(String, Pos2)]) -> Vec<(String, Pos2)> {
    let mut old: BTreeMap<&str, usize> = BTreeMap::new();
    before.iter().for_each(|(t, _)| *old.entry(t.as_str()).or_default() += 1);
    now.into_iter()
        .filter(|(t, _)| match old.get_mut(t.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

/// The texts painted now that were not painted in `before`.
pub(super) fn new_texts(w: &Window, before: &[(String, Pos2)]) -> Vec<String> {
    words_of(new_texts_at(w, before))
}

pub(super) fn frames(w: &mut Window, n: usize) {
    for _ in 0..n {
        w.step();
    }
}

/// Where the pointer is out of the way: low in the page.
pub(super) fn away(w: &mut Window) {
    let size = w.ctx.content_rect().size();
    move_to(w, pos2(size.x / 2.0, size.y - 120.0));
    frames(w, 3);
}

/// Presses Escape until no menu is open, once at least. No more: a press with nothing open clears the selection, which a contextual tab needs.
pub(super) fn escape(w: &mut Window) {
    for _ in 0..4 {
        for pressed in [true, false] {
            input(w, Event::Key { key: Key::Escape, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
        }
        frames(w, 2);
        if !egui::Popup::is_any_open(&w.ctx) {
            break;
        }
    }
}

pub(super) fn right_click(w: &mut Window, pos: Pos2) {
    move_to(w, pos);
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    frames(w, 3);
}

pub(super) fn element(w: &Window, name: &str) -> Option<(Pos2, bool)> {
    w.state().element(name).map(|e| (e.rect.center(), e.enabled))
}

/// A window in the pseudo language on a drawing with a theme, shapes and a connector between two of them.
pub(super) fn pseudo_window(size: [f32; 2]) -> Window {
    let session = diacraft_testkit::fixtures::landscape_session();
    let app = DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = stepped_window(app, size, 0.25);
    frames(&mut w, 3);
    for (command, params) in [
        ("window.displayLanguage", json!({"code": "pseudo"})),
        ("window.developer", json!({"on": true})),
        ("theme.apply", json!({"theme": "tidepool"})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 6.0, "y": 2.0})),
        ("edit.selectAll", json!({})),
    ] {
        // Without the theme or the shapes the galleries that need them stay shut, and nothing in them is judged.
        w.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
        frames(&mut w, 2);
    }
    w
}

/// Fails listing every word drawn without its marks, with where it was seen.
pub(super) fn judged(audit: Audit) {
    let list: Vec<String> = audit.found.iter().map(|(word, at)| format!("{word:?} ({at})")).collect();
    assert!(list.is_empty(), "words drawn outside the lookup:\n{}", list.join("\n"));
}
