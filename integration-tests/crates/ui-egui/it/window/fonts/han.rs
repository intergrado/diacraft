//! The Japanese and Chinese faces of the window: behind every other face, in the order of the language shown, and no letter of theirs is a box.

use diacraft_engine::Session;
use diacraft_i18n::Catalogs;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::fonts::strong_family;
use egui::{FontFamily, FontId};
use serde_json::json;

use crate::support::{Rest, Window, window};

const JAPANESE: &str = "Han-Japanese";
const CHINESE: &str = "Han-Chinese";
/// Kana, ideographs and the punctuation of the two languages.
const PAGE_NAME: &str = "\u{65E5}\u{672C}\u{8A9E}\u{306E}\u{30DA}\u{30FC}\u{30B8}\u{3001}\u{3002}\u{300C}\u{9B31}\u{9E9D}\u{300D}";

/// An English window over a drawing whose first page is named in Japanese.
fn page_in_japanese() -> Window {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.rename", &json!({"id": 1, "name": PAGE_NAME})).unwrap();
    let mut w = window(DiacraftApp::new(session, None), [1000.0, 700.0]);
    w.rest();
    w
}

/// A window shown in Simplified Chinese, whose catalog holds no row.
fn chinese_window() -> Window {
    diacraft_i18n::install(Catalogs::from_owned("zh-hans", ""));
    let mut w = window(DiacraftApp::new(Session::new(), None).with_language_override("zh-hans"), [800.0, 500.0]);
    w.rest();
    w
}

/// The names of `family`'s chain from its end, as far as the Japanese and Chinese faces reach.
fn last_two(w: &Window, family: FontFamily) -> Vec<String> {
    let chain = w.ctx.fonts(|f| f.definitions().families.get(&family).cloned().unwrap_or_default());
    chain.iter().rev().take(2).rev().cloned().collect()
}

/// The pixels of the atlas that draw `c` in the window now: a face of its own draws its own form.
fn drawn(w: &Window, c: char) -> Vec<u8> {
    w.ctx.fonts_mut(|fonts| {
        let galley = fonts.layout_no_wrap(c.to_string(), FontId::proportional(32.0), Default::default());
        let glyph = galley.rows[0].glyphs[0];
        let image = fonts.image();
        let [width, _] = image.size;
        let (from, to) = (glyph.uv_rect.min, glyph.uv_rect.max);
        (from[1]..to[1])
            .flat_map(|y| (from[0]..to[0]).map(move |x| (usize::from(x), usize::from(y))))
            .map(|(x, y)| image.pixels[y * width + x].a())
            .collect()
    })
}

#[test]
fn a_japanese_page_name_in_an_english_window_draws_no_box() {
    let w = page_in_japanese();
    for family in [FontFamily::Proportional, strong_family(), FontFamily::Monospace] {
        for c in PAGE_NAME.chars() {
            assert!(w.ctx.fonts_mut(|f| f.has_glyph(&FontId::new(12.0, family.clone()), c)), "{family:?} draws a box for U+{:04X}", u32::from(c));
        }
        assert_eq!(last_two(&w, family.clone()), [JAPANESE, CHINESE], "{family:?}: an English window");
    }
}

#[test]
fn the_same_character_takes_the_chinese_form_in_a_chinese_window() {
    // The two languages write the bone and straight radicals differently.
    let letters = ['\u{9AA8}', '\u{76F4}'];
    let english = page_in_japanese();
    let chinese = chinese_window();
    for family in [FontFamily::Proportional, strong_family(), FontFamily::Monospace] {
        assert_eq!(last_two(&chinese, family.clone()), [CHINESE, JAPANESE], "{family:?}");
    }
    for letter in letters {
        let (japanese_form, chinese_form) = (drawn(&english, letter), drawn(&chinese, letter));
        assert!(!japanese_form.is_empty() && !chinese_form.is_empty(), "U+{:04X} is drawn with no ink", u32::from(letter));
        assert_ne!(japanese_form, chinese_form, "U+{:04X} takes one form in both windows", u32::from(letter));
    }
}

#[test]
fn a_change_of_language_changes_the_order_at_once() {
    let mut w = chinese_window();
    for (code, order) in [("en", [JAPANESE, CHINESE]), ("zh-hans", [CHINESE, JAPANESE])] {
        w.state_mut().execute("window.displayLanguage", &json!({"code": code})).unwrap();
        w.step();
        w.step();
        assert_eq!(last_two(&w, FontFamily::Proportional), order, "after {code}");
    }
}

/// The row of a ribbon control, a menu, a box or the status bar is as tall as the Latin faces make it, so a taller letter would be cut: the
/// ink of the tallest letters stays in the row, and the rows do not grow.
#[test]
fn a_row_of_japanese_or_chinese_letters_is_not_cut_above_or_below() {
    let w = page_in_japanese();
    let letters = "\u{9B31}\u{9E9D}\u{9F62}\u{3071}\u{307A}\u{3010}\u{3011}\u{FF08}\u{FF09}\u{300C}\u{300D}\u{FF47}";
    for family in [FontFamily::Proportional, strong_family(), FontFamily::Monospace] {
        for size in [9.0_f32, 11.0, 12.0, 13.0, 14.0, 18.0, 24.0] {
            let id = FontId::new(size, family.clone());
            let lay = |text: &str| w.ctx.fonts_mut(|f| f.layout_no_wrap(text.to_owned(), id.clone(), Default::default()));
            let (han, latin) = (lay(letters), lay("Ag"));
            assert!((han.size().y - latin.size().y).abs() < 0.5, "{family:?} {size}: the row is {} and not {}", han.size().y, latin.size().y);
            let (ink, row) = (han.mesh_bounds, han.rect);
            assert!(ink.top() >= row.top() - 1.0 && ink.bottom() <= row.bottom() + 1.0, "{family:?} {size}: ink {ink:?} in the row {row:?}");
        }
    }
}

/// A sentence with no spaces breaks between two characters, and no line starts with a full stop, a comma or a closing bracket.
#[test]
fn a_japanese_sentence_wraps_between_characters_and_no_line_starts_with_a_closing_mark() {
    let w = page_in_japanese();
    let sentence = "\u{56F3}\u{5F62}\u{3092}\u{9078}\u{629E}\u{3057}\u{3001}\u{300C}\u{30B3}\u{30D4}\u{30FC}\u{300D}\u{3092}\u{62BC}\u{3057}\u{3066}\
                    \u{304B}\u{3089}\u{3001}\u{5225}\u{306E}\u{30DA}\u{30FC}\u{30B8}\u{FF08}\u{5DE6}\u{FF09}\u{306B}\u{8CBC}\u{308A}\u{4ED8}\u{3051}\u{307E}\u{3059}\u{3002}";
    for width in (30..=240).step_by(7).map(|w| w as f32) {
        let galley = w.ctx.fonts_mut(|f| f.layout(sentence.to_owned(), FontId::proportional(12.0), Default::default(), width));
        let firsts: Vec<char> = galley.rows.iter().filter_map(|row| row.glyphs.first().map(|g| g.chr)).collect();
        assert!(width > 120.0 || galley.rows.len() > 1, "at {width} the sentence does not wrap");
        for first in &firsts {
            assert!(!"\u{3002}\u{3001}\u{FF09}\u{300D}".contains(*first), "at {width} a line starts with {first}");
        }
    }
}
