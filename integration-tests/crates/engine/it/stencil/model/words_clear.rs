//! The words of some built-in masters stand clear of the lines of their figure: no line of the figure and no edge of a filled part runs through the box
//! of the ink of a line of words. The measure reads the page as the renderer draws it, with the words hidden.

use std::collections::BTreeSet;

use diacraft_doc::{Owner, Resolver};
use diacraft_engine::Session;
use diacraft_render::export::draw_page;
use diacraft_render::{Node, Op, Recorder, Renderer};
use kurbo::{Affine, BezPath, PathEl, Point, Rect, Shape as _};
use serde_json::json;

use super::text_blocks::family_of;
use super::word_places::{cell, dropped};
use crate::draw::shapes::edit::doc;

/// The masters whose words stood in the lines of their figure, and are kept clear of them.
const CLEAR: [&str; 41] = [
    "banners.date-block-1",
    "charting.horizontal-text-3-d-bar",
    "charting.x-axis-label",
    "charting.y-axis-label",
    "charting.z-axis-label",
    "cloud-status.cancelled-outline",
    "cloud-status.disabled-outline",
    "cloud-status.failed-outline",
    "cloud-status.info-outline",
    "cloud-status.none-outline",
    "cloud-status.pending-outline",
    "cloud-status.running-outline",
    "cloud-status.stopped-outline",
    "cloud-status.success-outline",
    "cloud-status.unknown-outline",
    "cloud-status.update-outline",
    "cloud-status.upgrade-offer-outline",
    "cloud-status.warning-outline",
    "com-ole.com-object",
    "dimensioning-engineering.ordinate-horizontal",
    "dimensioning-engineering.ordinate-vertical",
    "ee-analog-digital-logic.flip-flop",
    "ee-fundamental-items-classic.generic-component",
    "ee-ic-components.driver",
    "ee-ic-components.pwm",
    "ee-transmission-paths.straight-bus",
    "enterprise-application.datastore",
    "hvac-controls-equipment.boiler",
    "hvac-controls-equipment.chiller",
    "hvac-controls-equipment.converter",
    "hvac-controls-equipment.cooling-tower",
    "hvac-controls-equipment.equipment",
    "hvac-controls.wire-note",
    "irrigation.backflow-preventer",
    "irrigation.water-meter",
    "network-3d.legend",
    "pin-marking.pin-2",
    "pin-marking.rounded-triangle-2",
    "pin-marking.star-2",
    "pin-marking.triangle-2",
    "tqm.work-flow-loop-2",
];

/// The ones that show their words without a ground, which hid a part of the figure.
const BARE: [&str; 9] = [
    "hvac-controls-equipment.boiler",
    "hvac-controls-equipment.chiller",
    "hvac-controls-equipment.converter",
    "hvac-controls.wire-note",
    "irrigation.water-meter",
    "pin-marking.pin-2",
    "pin-marking.rounded-triangle-2",
    "pin-marking.star-2",
    "pin-marking.triangle-2",
];

/// The pixels of an inch of the drawing made to be measured.
const DPI: f64 = 96.0;

/// The least room between the ink of the words and a line, beside half the line's own width (inches).
const ROOM: f64 = 0.002;

/// The height of capital letters and digits, in parts of the size of the letters.
const CAPITAL: f64 = 0.68;

/// A line of words: where its ink stands, in the frame of its block, and what takes a point of the page to that frame.
struct Ink {
    shape: u32,
    words: String,
    rect: Rect,
    from_page: Affine,
    ground: bool,
}

/// The members of the shape `id` that show words, with the boxes of their lines.
fn inks(renderer: &mut Renderer, s: &Session, page: u32, id: u32) -> Vec<Ink> {
    let d = doc(s);
    let top = d.find_shape(Owner::Page(page), id).unwrap();
    let resolver = Resolver::new(d);
    let mut out = Vec::new();
    for (at, shape) in family_of(&d.page(page).unwrap().shapes, &top) {
        if cell(&resolver, &at, "HideText").unwrap_or(0.0) != 0.0 {
            continue;
        }
        let Some(text) = renderer.shape_text_at(d, page, &at) else { continue };
        let words: String = text.runs.iter().map(|run| run.text.as_str()).collect();
        if words.trim().is_empty() {
            continue;
        }
        for line in &text.laid.lines {
            let size = line.runs.iter().map(|run| run.size).fold(0.0, f64::max);
            if size <= 0.0 || line.width <= 0.0 {
                continue;
            }
            let rect = Rect::new(line.x, line.baseline, line.x + line.width, line.baseline + CAPITAL * size);
            out.push(Ink { shape: shape.id, words: words.clone(), rect, from_page: text.to_paper.inverse(), ground: text.laid.background.is_some() });
        }
    }
    out
}

/// The paths a list of drawing steps strokes (with the width of the pen) and fills, each moved by the transforms around it.
fn gather(nodes: &[Node], at: Affine, out: &mut Vec<(BezPath, f64)>) {
    for node in nodes {
        match &node.op {
            Op::Stroke { path, stroke, .. } => out.push((at * path.clone(), stroke.width)),
            Op::Fill { path, .. } | Op::FillWithPaintTransform { path, .. } => out.push((at * path.clone(), 0.0)),
            Op::Transform { transform, inner } => gather(inner, at * *transform, out),
            Op::Clip { inner, .. } | Op::Blur { inner, .. } => gather(inner, at, out),
            Op::Masked { content, .. } => gather(content, at, out),
            Op::Image { .. } => {}
        }
    }
}

/// The figure as drawn once the words of every part of the shape `id` are taken off, in the paper inches of the page. `None` where a part refuses new words.
pub(super) fn figure(s: &mut Session, page: u32, id: u32) -> Option<Vec<(BezPath, f64)>> {
    let mut renderer = crate::support::untimed::renderer();
    // A member of an instance may show the words of its master, so what is drawn says which members to empty.
    let words: BTreeSet<u32> = inks(&mut renderer, s, page, id).into_iter().map(|ink| ink.shape).collect();
    for shape in words {
        s.execute("shape.set_text", &json!({"page": page, "id": shape, "text": ""})).ok()?;
    }
    let d = doc(s);
    let mut recorder = Recorder::new(1056, 816, Affine::new([DPI, 0.0, 0.0, -DPI, 0.0, 816.0]));
    draw_page(&mut renderer, d, page, None, &mut recorder).unwrap();
    let mut out = Vec::new();
    gather(&recorder.finish().nodes, Affine::IDENTITY, &mut out);
    Some(out)
}

/// Whether the segment from `a` to `b` has a point inside `rect` (Liang and Barsky).
fn crosses(rect: Rect, a: Point, b: Point) -> bool {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (mut from, mut to) = (0.0_f64, 1.0_f64);
    for (p, q) in [(-dx, a.x - rect.x0), (dx, rect.x1 - a.x), (-dy, a.y - rect.y0), (dy, rect.y1 - a.y)] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else if p < 0.0 {
            from = from.max(q / p);
        } else {
            to = to.min(q / p);
        }
    }
    from <= to
}

/// Whether a line of the figure, `path` drawn with a pen of `width`, runs through the box of `ink` or closer to it than the room kept.
fn through(ink: &Ink, path: &BezPath, width: f64) -> bool {
    let rect = ink.rect.inflate(width / 2.0 + ROOM, width / 2.0 + ROOM);
    let (mut start, mut here, mut found) = (Point::ZERO, Point::ZERO, false);
    kurbo::flatten(ink.from_page * path.clone(), 1e-4, |element| match element {
        PathEl::MoveTo(point) => (start, here) = (point, point),
        PathEl::LineTo(point) => {
            found |= crosses(rect, here, point);
            here = point;
        }
        PathEl::ClosePath => {
            found |= crosses(rect, here, start);
            here = start;
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    found
}

/// The lines of words of the shape `id` that a line of its figure runs through, as its words stand now.
pub(super) fn lines_through(s: &mut Session, page: u32, id: u32) -> Option<Vec<String>> {
    let mut renderer = crate::support::untimed::renderer();
    let inks = inks(&mut renderer, s, page, id);
    let figure = figure(s, page, id)?;
    Some(
        inks.iter()
            .filter(|ink| figure.iter().any(|(path, width)| through(ink, path, *width)))
            .map(|ink| format!("shape {} {:?}", ink.shape, ink.words))
            .collect(),
    )
}

/// The lines of words of the master `id` that a line of its figure runs through, in a drawing of its own.
pub(super) fn struck(id: &str) -> Option<Vec<String>> {
    let (mut s, shape) = dropped(id)?;
    lines_through(&mut s, 1, shape)
}

#[test]
fn the_words_stand_clear_of_the_lines_of_their_figure() {
    let mut wrong = Vec::new();
    for id in CLEAR {
        wrong.extend(struck(id).unwrap().into_iter().map(|said| format!("{id}: a line runs through {said}")));
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn the_words_that_stood_on_a_ground_show_the_figure_without_one() {
    let mut renderer = crate::support::untimed::renderer();
    for id in BARE {
        let (s, shape) = dropped(id).unwrap();
        let inks = inks(&mut renderer, &s, 1, shape);
        assert!(!inks.is_empty(), "{id} shows words");
        assert!(inks.iter().all(|ink| !ink.ground), "{id}: the words hide a part of the figure");
    }
}

#[test]
fn the_letters_of_the_permanent_magnet_are_larger_than_their_line() {
    let (mut s, shape) = dropped("ee-fundamental-items.permanent-magnet").unwrap();
    let mut letters: Vec<(Rect, f64)> = figure(&mut s, 1, shape)
        .unwrap()
        .into_iter()
        .filter(|(_, width)| *width > 0.0)
        .flat_map(|(path, width)| {
            let mut runs: Vec<BezPath> = Vec::new();
            for element in path {
                if matches!(element, PathEl::MoveTo(_)) {
                    runs.push(BezPath::new());
                }
                if let Some(run) = runs.last_mut() {
                    run.push(element);
                }
            }
            runs.into_iter().map(move |run| (run.bounding_box(), width))
        })
        .collect();
    // The two runs furthest to the right are the letters beside the magnet.
    letters.sort_by(|a, b| b.0.x0.total_cmp(&a.0.x0));
    for (letter, width) in letters.into_iter().take(2) {
        assert!(letter.width() >= 2.0 * width, "the letter is {:.3} in wide with a line of {width:.3} in", letter.width());
        assert!(letter.height() >= 4.0 * width, "the letter is {:.3} in high with a line of {width:.3} in", letter.height());
    }
}
