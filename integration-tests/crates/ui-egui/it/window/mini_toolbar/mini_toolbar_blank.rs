//! The strip on a blank part of the page, on a shape of a locked layer, and its size: the blank page's Styles
//! set the next shape, a shape on a locked layer is a blank part of the page, and the strip is 66 points high.

use std::time::Duration;

use diacraft_engine::formatting::Rgb;
use egui::{Key, Modifiers};
use serde_json::json;

use crate::canvas::touch::{Hand, later, one_rectangle, settle};
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, elements_named, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::{closed, live, look, right_click, right_click_at, strip, two_rectangles};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The four parts of the two order buttons.
const ORDER: [&str; 4] = ["MiniBringToFront.main", "MiniBringToFront.menu", "MiniSendToBack.main", "MiniSendToBack.menu"];

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn open(w: &mut Window, control: &str) {
    press(w, &format!("ribbon.mini.{control}"));
    w.rest();
}

/// Presses Escape until the menu and the strip are gone.
fn close_all(w: &mut Window) {
    for _ in 0..3 {
        if closed(w) && !egui::Popup::is_any_open(&w.ctx) {
            return;
        }
        key(w, Key::Escape, Modifiers::NONE);
    }
}

/// A shape on a locked layer is not there to be clicked. Its right click is one on the blank page: the blank page's menu, and the strip with Change Shape, Format
/// Painter, Bring to Front and Send to Back greyed and the other nine live.
#[test]
fn a_right_click_on_a_shape_of_a_locked_layer_is_one_on_the_blank_page() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    run_command(&mut w, "layer.add", json!({"name": "Held"}));
    run_command(&mut w, "layer.assign", json!({"ids": [a], "layers": ["Held"]}));
    click_at(&mut w, 3.0, 5.0);
    assert_eq!(w.state().selection(), [a], "picked before the lock");
    run_command(&mut w, "layer.set", json!({"layer": "Held", "lock": true}));
    right_click_at(&mut w, 3.0, 5.0);
    assert!(w.state().element("menu.CanvasGridMenu").is_some(), "the menu of an empty part of the page");
    assert!(!enabled(&w, "menu.CanvasCut"), "with Cut greyed");
    for id in ["ReplaceShape", "FormatPainter"] {
        assert!(!live(&w, id), "{id}");
    }
    assert!(ORDER.iter().all(|part| !live(&w, part)));
    for id in
        ["DrawingToolsMenu", "FontSizeIncrease", "FontSizeDecrease", "Bold", "Italic", "ConnectorTool", "MiniAlignText", "MiniStyles", "MiniAlign"]
    {
        assert!(live(&w, id), "{id} is live");
    }
    assert!(w.state().selection().is_empty());
}

/// On a blank part of the page Styles shows Fill, Line and Font Color live, Effects greyed and no gallery, and Align shows Auto Align live as the ribbon does.
#[test]
fn on_a_blank_part_styles_has_the_three_colour_rows_live_and_no_tiles() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    right_click_at(&mut w, 5.0, 2.0);
    open(&mut w, "MiniStyles");
    for row in ["menu.FillColorGallery", "menu.LineColorGallery", "menu.FontColorGallery"] {
        assert!(enabled(&w, row), "{row} is live");
    }
    assert!(!enabled(&w, "menu.ShapeEffectsMenu"), "Effects waits for a shape");
    assert!(elements_named(&w, "menu.quickstyle.").is_empty(), "no tiles, as on the ribbon");
    close_all(&mut w);
    right_click_at(&mut w, 5.0, 2.0);
    open(&mut w, "MiniAlign");
    assert!(w.state().command_enabled("window.autoAlign").is_ok(), "the ribbon's is live");
    assert!(enabled(&w, "menu.AutoAlign"));
}

/// What Fill, Line and Font Color of the blank page's Styles give is what the next shape drawn takes, and no shape of the page changes.
#[test]
fn the_colours_of_a_blank_parts_styles_are_the_next_shapes() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let before = look(&w, a);
    let picked: Vec<Rgb> = [("FillColorGallery", "fill"), ("LineColorGallery", "line"), ("FontColorGallery", "color")]
        .into_iter()
        .map(|(row, palette)| {
            right_click_at(&mut w, 5.0, 2.0);
            open(&mut w, "MiniStyles");
            press(&mut w, &format!("menu.{row}"));
            w.rest();
            let prefix = format!("palette.{palette}.standard.");
            let (swatch, ..) = elements_named(&w, &prefix).into_iter().next().unwrap_or_else(|| panic!("the colours of {row}"));
            press(&mut w, &swatch);
            w.rest();
            close_all(&mut w);
            Rgb::parse(swatch.rsplit('.').next().unwrap()).unwrap()
        })
        .collect();
    assert_eq!(look(&w, a), before, "no shape of the page changed");
    run_command(&mut w, "tool.rectangle", json!({}));
    drag_with(&mut w, (6.0, 2.0), (8.0, 3.0), Modifiers::NONE);
    let made = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": made, "text": "A"}));
    let next = look(&w, made);
    assert_eq!((next.fill, next.line, next.color), (Some(picked[0]), Some(picked[1]), picked[2]));
}

/// Both strips are 66 points high, with bands of 27.
#[test]
fn both_strips_are_sixty_six_points_high() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    let shapes = strip(&w).expect("the strip of shapes");
    assert!((65.5..66.5).contains(&shapes.height()), "{shapes:?}");
    assert!(w.state().element("ribbon.mini.Bold").is_some_and(|e| (26.5..27.5).contains(&e.rect.height())), "its bands are 27");
    close_all(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    let in_text = w.state().edited_text_caret_rect(5).expect("the box").center();
    right_click(&mut w, in_text);
    let words = strip(&w).expect("the strip of words");
    assert!((65.5..66.5).contains(&words.height()), "{words:?}");
}

/// A finger's strip is as large as a mouse's: bands of 27.
#[test]
fn a_strip_that_comes_after_a_finger_has_bands_of_27_too() {
    let (mut w, _) = one_rectangle();
    let on = at(&w, 5.0, 4.0);
    let tap = |w: &mut Window| {
        let mut hand = Hand::new();
        hand.down(w, 1, on);
        hand.up(w, 1, on);
        settle(w);
    };
    tap(&mut w);
    later(&mut w, Duration::from_secs(2));
    tap(&mut w);
    let finger = strip(&w).expect("the second tap opens the strip");
    assert!(w.state().element("ribbon.mini.Bold").is_some_and(|e| (26.5..27.5).contains(&e.rect.height())), "bands of 27: {finger:?}");
    assert!((65.5..66.5).contains(&finger.height()), "{finger:?}");
}
