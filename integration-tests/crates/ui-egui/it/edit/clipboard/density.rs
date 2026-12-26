//! The pixel density of the pictures a window's Copy puts on the system clipboard: that of the screen the window stands on, for a copy with
//! nothing selected and for a copy of shapes alike. Copy Page as Picture stays at 96 pixels to the inch.

use std::io::Cursor;
use std::sync::Arc;

use diacraft_engine::draw::Raster;
use diacraft_ui_egui::system_clipboard::{dib_v5, tiff_rgba};
use diacraft_ui_egui::{DiacraftApp, render_worker::bundled_drawer};
use egui::Event;
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, drawing, select, send, settle};
use crate::support::{Rest, Window, fast_window_at, run_command};

const PNG: &str = "image/png";
const HTML: &str = "text/html";

/// A window on a display of `ppp` pixels to a point, with the desk as its system clipboard.
fn window_at(ppp: f32, desk: &Shared) -> Window {
    let app =
        DiacraftApp::new(drawing(false), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, Arc::clone(desk))));
    let mut w = fast_window_at(app, [1280.0, 900.0], ppp);
    w.rest();
    w
}

/// The width and height of the PNG the desk holds, and its pixels to the metre.
fn held_png(desk: &Shared) -> (u32, u32, (u32, u32)) {
    let held = desk.lock().unwrap();
    let bytes = held.held.get(PNG).expect("a PNG");
    let reader = png::Decoder::new(Cursor::new(&bytes[..])).read_info().expect("a PNG");
    let info = reader.info();
    let dims = info.pixel_dims.expect("its density");
    (info.width, info.height, (dims.xppu, dims.yppu))
}

fn held_html(desk: &Shared) -> String {
    String::from_utf8(desk.lock().unwrap().held.get(HTML).expect("an HTML document").clone()).unwrap()
}

fn copy(w: &mut Window) {
    send(w, Event::Copy);
    settle(w);
}

/// The window hands over the density of its screen, for a copy of the page and for a copy of shapes.
#[test]
fn a_copy_makes_its_bitmap_at_the_density_of_the_window_s_screen() {
    let mut sizes = Vec::new();
    for selected in [false, true] {
        for ppp in [1.0, 1.25, 2.0] {
            let desk = Shared::default();
            let mut w = window_at(ppp, &desk);
            if selected {
                select(&mut w, &[1]);
            }
            copy(&mut w);
            let (width, height, per_metre) = held_png(&desk);
            let ppi = f64::from(ppp) * 96.0;
            let wanted = if ppp > 1.5 {
                7559
            } else if ppp > 1.0 {
                4724
            } else {
                3780
            };
            assert_eq!(per_metre, (wanted, wanted), "{ppi} pixels to the inch, selected {selected}");
            sizes.push((ppp, width, height));
            // The HTML's picture has its size in CSS pixels, 96 to the inch.
            let css = |px: u32| (f64::from(px) * 96.0 / ppi).round();
            let html = held_html(&desk);
            assert!(html.contains(&format!("width=\"{}\" height=\"{}\"", css(width), css(height))), "{ppp}: {width} by {height}: {html}");
        }
        let at = |ppp: f32| sizes.iter().rev().find(|(p, ..)| (*p - ppp).abs() < 0.01).map(|(_, w, h)| (*w, *h)).unwrap();
        let (one, two) = (at(1.0), at(2.0));
        assert_eq!(two, (2 * one.0, 2 * one.1), "selected {selected}: twice the pixels on a screen twice as dense");
    }
}

/// The whole page's picture is at 96 to the inch on any screen.
#[test]
fn copy_page_as_picture_is_at_96_to_the_inch_on_any_screen() {
    let desk = Shared::default();
    let mut w = window_at(1.25, &desk);
    run_command(&mut w, "window.copyPagePicture", json!({}));
    settle(&mut w);
    // The whole page at 96 to the inch, whatever its paper is.
    let (paper_width, paper_height) = diacraft_render::page_paper_size(w.state().session().document().expect("a drawing"), 1).expect("its page");
    let (width, height, per_metre) = held_png(&desk);
    assert!((f64::from(width) - paper_width * 96.0).abs() <= 1.0 && (f64::from(height) - paper_height * 96.0).abs() <= 1.0, "{width} by {height}");
    assert_eq!(per_metre, (3780, 3780));
}

/// The Windows bitmap and the Mac's TIFF say the density of the bitmap they are made from.
#[test]
fn the_dib_and_the_tiff_say_the_density_of_their_pixels() {
    let raster = Raster { width: 4, height: 2, rgba: vec![255; 32], ppi: 120.0 };
    let dib = dib_v5(&raster, 1_000).unwrap();
    let per_metre = |at: usize| u32::from_le_bytes(dib[at..at + 4].try_into().unwrap());
    assert_eq!((per_metre(24), per_metre(28)), (4724, 4724));
    let tiff = tiff_rgba(&raster, 10_000).unwrap();
    let mut reader = tiff::decoder::Decoder::new(Cursor::new(&tiff)).unwrap();
    let (x, y) = (reader.get_tag(tiff::tags::Tag::XResolution).unwrap(), reader.get_tag(tiff::tags::Tag::YResolution).unwrap());
    for value in [x, y] {
        let tiff::decoder::ifd::Value::Rational(n, d) = value else { panic!("a rational: {value:?}") };
        assert_eq!(f64::from(n) / f64::from(d), 120.0);
    }
}
