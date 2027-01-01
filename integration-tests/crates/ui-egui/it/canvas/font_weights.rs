//! A text in a variable font stands in the window at the weight it asks for, at two zoom steps and back,
//! in the one picture maker the window keeps.
//!
//! The letters of the made font are boxes, 0.45 of the size wide with nothing set, at the weight 100, and wider by a thousandth of the size
//! for each unit of weight: 0.75 at 400 and 1.05 at 700.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_render::{Rendered, Renderer};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::{Drawer, Job};
use serde_json::json;

use crate::edit::text::editing::at;
use crate::stencils::stencils::{Textures, paint};
use crate::support::{Rest, Window, run_command};

/// A letter's pixel is ink where its light is under this.
const INK: f32 = 0.5;

/// The window's picture maker over the fonts of the test.
struct Drawn(Renderer);

impl Drawer for Drawn {
    fn draw(&mut self, job: &Job) -> Rendered {
        self.0.set_limits(job.limits);
        self.0.set_paper(None);
        self.0.render(&job.doc, job.page, &job.view)
    }
}

/// A letter of 1 inch, its box 3 inches wide and 1.5 high about (`x`, `y`), with `Char.Style` `style` (1 bold).
fn letter(id: u32, x: f64, y: f64, style: &str) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id).cell("FillPattern", "0").cell("LinePattern", "0").text("H");
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", 3.0), ("Height", 1.5), ("LocPinX", 1.5), ("LocPinY", 0.75)] {
        shape = shape.cell(name, &value.to_string());
    }
    for (name, value) in [("Font", "Thin Han"), ("Size", "1"), ("Color", "#000000"), ("Style", style)] {
        shape = shape.row_cell("Character", None, RowKey::Ix(0), name, value);
    }
    shape
}

/// A plain letter about (4, 7) and a bold one about (4, 4), on a page of 8 by 10 inches.
fn drawing() -> Document {
    let page = PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "10");
    DocBuilder::new().page(1, page.shape(letter(1, 4.0, 7.0, "0")).shape(letter(2, 4.0, 4.0, "1"))).build()
}

/// How wide the ink of the letter about (4, `y`) is on the screen, in inches of the page, and the pixels to an inch.
fn across(w: &Window, textures: &Textures, y: f64) -> (f64, f64) {
    let (left, right) = (at(w, 2.6, y), at(w, 5.4, y));
    let per_inch = f64::from(right.x - left.x) / 2.8;
    let (width, _, pixels) = paint(w, textures);
    let row = left.y.round() as usize * width;
    let dark = (left.x.round() as usize..right.x.round() as usize).filter(|x| {
        let [r, g, b, _] = pixels[row + x];
        0.2126 * r + 0.7152 * g + 0.0722 * b < INK
    });
    (dark.count() as f64 / per_inch, per_inch)
}

#[test]
fn a_plain_and_a_bold_letter_stand_at_their_weights_at_two_zooms_and_back() {
    let mut fonts = FontDb::bundled();
    assert_eq!(fonts.add_font_data(SynthFont::new("Thin Han").chars("H", 600).weights(100, 100, 900).build()).added, 1);
    let drawer = Box::new(move || -> Box<dyn Drawer> { Box::new(Drawn(Renderer::with_fonts(fonts))) });
    let app = DiacraftApp::new(Session::with_test_document(drawing()).expect("the drawing"), None).with_inline_pictures(drawer);
    let textures = Textures::default();
    let builder = egui_kittest::Harness::builder().with_size([1400.0, 1000.0]).with_pixels_per_point(1.0).renderer(textures.clone());
    let mut w: Window = builder.build_eframe(|_| app.with_clock(diacraft_ui_egui::clock::Clock::manual()));
    w.rest();
    run_command(&mut w, "view.fitPage", json!({}));
    let mut seen_at = Vec::new();
    for percent in [60, 110, 60] {
        let middle = at(&w, 4.0, 5.5);
        run_command(&mut w, "view.zoom", json!({"percent": percent, "x": middle.x, "y": middle.y}));
        // The picture made while the view moved is made again once the view stands still.
        w.advance(diacraft_ui_egui::canvas::picture::REST_AFTER);
        w.rest();
        let ((plain, per_inch), (bold, _)) = (across(&w, &textures, 7.0), across(&w, &textures, 4.0));
        // Two edges, each within a pixel.
        let near = |seen: f64, want: f64| (seen - want).abs() <= 2.0 / per_inch;
        assert!(near(plain, 0.75) && near(bold, 1.05), "{plain} and {bold} at {percent} %, {per_inch} pixels to an inch");
        seen_at.push(per_inch);
    }
    assert!(seen_at[1] > seen_at[0] * 1.5, "the zoom moved: {seen_at:?}");
}
