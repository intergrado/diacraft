//! The open text box shows Arabic and Hebrew with no face for them in the window's interface fonts, as a browser's window has none on its first
//! pass: its letters are the renderer's picture of the shape, drawn with the faces every build carries, and egui's own letters are never seen.

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{click_at, key};
use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, as_shipped, fast_window_with, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The pixels of the open box's text block in the window's picture, as `(dark pixels, all pixels)`, for a text box that holds `text`.
fn block_picture(text: &str) -> (usize, Vec<[u8; 3]>) {
    let textures = Textures::default();
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w: Window = fast_window_with(app, WIDE, textures.clone());
    as_shipped(&w);
    w.rest();
    run_command(&mut w, "view.zoom", json!({"percent": 100}));
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    w.state_mut().execute("text.box", &json!({"page": page, "x": 3.0, "y": 6.0, "width": 3.0, "height": 1.0, "text": text})).unwrap();
    w.rest();
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    w.rest();
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text box is open");
    let area = w.state().edited_text_area().expect("the box has been drawn");
    let (width, height, frame) = paint(&w, &textures);
    let (left, right) = (area.left().max(0.0) as usize, (area.right().max(0.0) as usize).min(width));
    let (top, bottom) = (area.top().max(0.0) as usize, (area.bottom().max(0.0) as usize).min(height));
    let mut pixels = Vec::new();
    for y in top..bottom {
        for x in left..right {
            let px = frame[y * width + x];
            pixels.push([(px[0] * 255.0) as u8, (px[1] * 255.0) as u8, (px[2] * 255.0) as u8]);
        }
    }
    let dark = pixels.iter().filter(|p| p.iter().map(|c| u32::from(*c)).sum::<u32>() < 300).count();
    (dark, pixels)
}

/// The picture of the open box for `letters` of which no face has one: each is a box, and spaces stay spaces.
fn boxes_in_place_of(letters: impl Iterator<Item = char>) -> Vec<[u8; 3]> {
    let text: String = letters.map(|c| if c.is_whitespace() { c } else { '\u{D55C}' }).collect();
    block_picture(&text).1
}

/// Arabic and Hebrew are drawn in the open box as letters: it has ink that an empty box lacks, and it is not the picture of boxes set as the same
/// words, neither in the order of the text nor in the order a row of right-to-left words is seen in.
#[test]
fn the_open_text_box_draws_arabic_and_hebrew_letters_not_boxes() {
    let (empty, _) = block_picture(" ");
    // Any letter no face has is the same box, which the comparisons below rest on.
    assert!(block_picture("\u{D55C}\u{D55C}").1 == block_picture("\u{AE00}\u{AE00}").1, "two letters no face has are drawn as different boxes");
    for text in ["\u{645}\u{631}\u{62D}\u{628}\u{627} \u{5E9}\u{5DC}\u{5D5}\u{5DD}", "\u{5E9}\u{5DC}\u{5D5}\u{5DD} \u{5E2}\u{5D5}\u{5DC}\u{5DD}"] {
        let (dark, letters) = block_picture(text);
        assert!(dark > empty + 30, "{text}: the open box shows no ink for its letters ({dark} dark pixels, {empty} in an empty box)");
        assert!(letters != boxes_in_place_of(text.chars()), "{text}: the open box shows the boxes of letters no face has");
        assert!(letters != boxes_in_place_of(text.chars().rev()), "{text}: the open box shows the boxes of letters no face has, from right to left");
    }
}
