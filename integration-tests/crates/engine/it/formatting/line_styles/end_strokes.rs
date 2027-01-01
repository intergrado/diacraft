//! The box, the strokes and the picture of DiaCraft's 30 line ends after the strokes are bands or take the line's weight.
//!
//! The picture is read at 200 to the inch on lines of 0.75, 2.25 and 6 points. For a design without a band the new master and the old master with its old
//! weights draw the same pixels. For a design with a band the measure is the ink: the sum of the darkness of the pixels of its place, and the bounding box of
//! the pixels that are not paper.
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss)]

use std::sync::Arc;

use diacraft_doc::Master;
use diacraft_engine::Session;
use diacraft_engine::line_styles::{END_DESIGNS, EndDesign};
use diacraft_render::{Rendered, View};
use serde_json::json;

use crate::{blank_session, run};

const PPI: f64 = 200.0;

/// A page drawn, with its height in inches.
struct Picture {
    frame: Rendered,
    height: f64,
}

/// A rectangle of the page in inches: left, right, bottom and top.
type Rect = (f64, f64, f64, f64);

impl Picture {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a pixel of the page, clamped")]
    fn bounds(&self, rect: Rect) -> (usize, usize, usize, usize) {
        let (w, h) = (self.frame.width as usize, self.frame.height as usize);
        let left = ((rect.0 * PPI).floor().max(0.0) as usize).min(w - 1);
        let right = ((rect.1 * PPI).ceil().max(0.0) as usize).min(w - 1);
        let top = (((self.height - rect.3) * PPI).floor().max(0.0) as usize).min(h - 1);
        let bottom = (((self.height - rect.2) * PPI).ceil().max(0.0) as usize).min(h - 1);
        (left, right, top, bottom)
    }

    /// The pixels of `rect`, in row order.
    fn crop(&self, rect: Rect) -> Vec<[u8; 4]> {
        let (left, right, top, bottom) = self.bounds(rect);
        let w = usize::try_from(self.frame.width).unwrap();
        let mut out = Vec::new();
        for row in top..=bottom {
            for col in left..=right {
                let at = (row * w + col) * 4;
                out.push([
                    self.frame.rgba_premul[at],
                    self.frame.rgba_premul[at + 1],
                    self.frame.rgba_premul[at + 2],
                    self.frame.rgba_premul[at + 3],
                ]);
            }
        }
        out
    }

    /// The ink of `rect`: the sum of the darkness of its pixels, and the box of the pixels that are not paper.
    fn ink(&self, rect: Rect) -> (u64, (usize, usize, usize, usize)) {
        let (left, right, top, bottom) = self.bounds(rect);
        let w = usize::try_from(self.frame.width).unwrap();
        let (mut mass, mut seen) = (0_u64, None::<(usize, usize, usize, usize)>);
        for row in top..=bottom {
            for col in left..=right {
                let at = (row * w + col) * 4;
                let dark = 765_u64
                    - u64::from(self.frame.rgba_premul[at])
                    - u64::from(self.frame.rgba_premul[at + 1])
                    - u64::from(self.frame.rgba_premul[at + 2]);
                mass = mass.saturating_add(dark);
                if dark > 24 {
                    seen = Some(match seen {
                        None => (col, col, row, row),
                        Some((x0, x1, y0, y1)) => (x0.min(col), x1.max(col), y0.min(row), y1.max(row)),
                    });
                }
            }
        }
        (mass, seen.unwrap_or((left, left, top, top)))
    }
}

fn draw(s: &Session) -> Picture {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|page| !page.background).unwrap();
    let height = page.sheet.cell("PageHeight").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    let view = View::fit_page(doc, page.id, PPI).unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_paper(Some(diacraft_color::Rgba::WHITE));
    Picture { frame: renderer.render(doc, page.id, &view), height }
}

/// Where design `i` lies: five columns and six rows, its tip on the line's finish.
fn slot(i: usize) -> (f64, f64) {
    let col = i % 5;
    let row = i / 5;
    (1.9 + f64::from(u32::try_from(col).unwrap()) * 1.85, 7.75 - f64::from(u32::try_from(row).unwrap()) * 1.36)
}

/// The place of design `i`, with its line and its figure, and a little air.
fn place(i: usize) -> Rect {
    let (tip, y) = slot(i);
    (tip - 1.5, tip + 0.05, y - 0.68, y + 0.68)
}

/// The master's shapes and page sheet as 0.3.0 made them, keeping its name and identity.
fn replace_masters_by_old(s: &mut Session) {
    let olds: Vec<(String, Master)> = END_DESIGNS
        .iter()
        .map(|design| {
            let old = diacraft_engine::test_support::line_end_old_master(design.id).unwrap();
            let base = old.raw.get("BaseID").map(str::to_owned).unwrap();
            (base, old)
        })
        .collect();
    s.edit("test: old masters", |doc| {
        for (base, old) in &olds {
            let Some(at) = doc.masters.iter().position(|master| master.raw.get("BaseID") == Some(base.as_str())) else { continue };
            let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
            master.shapes = old.shapes.clone();
            master.sheet = old.sheet.clone();
        }
        Ok(())
    })
    .unwrap();
}

/// A page with all 30 ends at `weight` points, through the old master beside the new one.
fn draw_all(weight: f64, old: bool) -> Picture {
    let mut s = blank_session();
    for (i, design) in END_DESIGNS.iter().enumerate() {
        let (tip, y) = slot(i);
        let made = run(&mut s, "connector.add", json!({"from": {"x": tip - 1.45, "y": y}, "to": {"x": tip, "y": y}}));
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        run(&mut s, "connector.style", json!({"ids": [id], "style": "straight"}));
        run(&mut s, "shape.format", json!({"ids": [id], "begin_arrow": 0, "end_arrow": 0, "line": "#000000"}));
        run(&mut s, "shape.format", json!({"ids": [id], "weight": weight, "end_marker": design.id}));
    }
    if old {
        replace_masters_by_old(&mut s);
    }
    draw(&s)
}

/// Whether `design` has a stroke of another width than the line's own, which becomes a band.
fn has_band(design: &EndDesign) -> bool {
    design.parts.iter().any(|part| part.stroke.is_some_and(|(width, _)| (width - 2.0).abs() > 1.0e-9))
}

#[test]
fn each_of_the_30_ends_draws_like_its_old_master_on_lines_of_075_225_and_6_points() {
    for weight in [0.75, 2.25, 6.0] {
        let new = draw_all(weight, false);
        let old = draw_all(weight, true);
        for (i, design) in END_DESIGNS.iter().enumerate() {
            let rect = place(i);
            if has_band(design) {
                let (new_ink, new_box) = new.ink(rect);
                let (old_ink, old_box) = old.ink(rect);
                assert!(new_ink.abs_diff(old_ink) * 100 <= old_ink * 3, "{} at {weight} pt: ink {new_ink} against old {old_ink}", design.id);
                assert!(new_box.0.abs_diff(old_box.0) <= 2, "{} at {weight} pt: ink box {new_box:?} against old {old_box:?}", design.id);
                assert!(new_box.1.abs_diff(old_box.1) <= 2, "{} at {weight} pt: ink box {new_box:?} against old {old_box:?}", design.id);
                assert!(new_box.2.abs_diff(old_box.2) <= 2, "{} at {weight} pt: ink box {new_box:?} against old {old_box:?}", design.id);
                assert!(new_box.3.abs_diff(old_box.3) <= 2, "{} at {weight} pt: ink box {new_box:?} against old {old_box:?}", design.id);
            } else {
                assert_eq!(new.crop(rect), old.crop(rect), "{} at {weight} pt: the picture of the old master", design.id);
            }
        }
    }
}

#[test]
fn an_old_master_with_a_fiftieth_of_an_inch_of_line_weight_draws_like_todays() {
    let mut s = blank_session();
    let made = run(&mut s, "connector.add", json!({"from": {"x": 2.0, "y": 4.0}, "to": {"x": 7.0, "y": 4.0}}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut s, "shape.format", json!({"ids": [id], "begin_arrow": 0, "end_arrow": 0, "line": "#000000"}));
    run(&mut s, "shape.format", json!({"ids": [id], "weight": 2.25, "end_marker": "kelp-eye"}));
    replace_masters_by_old(&mut s);
    let old = draw(&s);
    let mut today = blank_session();
    let made = run(&mut today, "connector.add", json!({"from": {"x": 2.0, "y": 4.0}, "to": {"x": 7.0, "y": 4.0}}));
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    run(&mut today, "shape.format", json!({"ids": [id], "begin_arrow": 0, "end_arrow": 0, "line": "#000000"}));
    run(&mut today, "shape.format", json!({"ids": [id], "weight": 2.25, "end_marker": "kelp-eye"}));
    let new = draw(&today);
    let rect = (2.0, 7.05, 3.3, 4.7);
    assert_eq!(new.crop(rect), old.crop(rect), "the old master with 0.05 in for a line-weight stroke draws as the new one");
}

#[test]
fn shape_line_styles_still_answers_the_recipes_of_all_30_ends() {
    let mut s = blank_session();
    let list = run(&mut s, "shape.line_styles", json!({}));
    assert_eq!(list, diacraft_engine::line_styles::list());
    let ends = list["line_ends"].as_array().unwrap();
    assert_eq!(ends.len(), 30);
    let gull = ends.iter().find(|end| end["id"] == "gull-fork").unwrap();
    assert_eq!(gull["parts"][1]["width"], 3.0);
    let pebble = ends.iter().find(|end| end["id"] == "pebble-nest").unwrap();
    assert_eq!(pebble["parts"][0]["width"], 1.5);
    let cove = ends.iter().find(|end| end["id"] == "cove-socket").unwrap();
    assert_eq!(cove["parts"][0]["width"], 2.5);
}
