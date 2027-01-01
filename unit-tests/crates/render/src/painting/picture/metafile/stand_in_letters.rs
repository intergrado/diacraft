//! A letter that the text's face lacks comes from another, and bold and slant are made up for each letter by what its own face lacks.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use kurbo::PathEl;

use super::super::*;
use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::Limits;
use crate::lettering::text::Caches;

const EM: f64 = 100.0;
/// The advance of each face's one letter, at 100 units to the em, and the box its glyph is: three quarters of it wide.
const ADVANCE: f64 = 60.0;
const WIDE: f64 = 45.0;
/// Where the two letters stand on the baseline at y = 100.
const FIRST: f64 = 10.0;
const SECOND: f64 = 100.0;
const BASELINE: f64 = 100.0;

/// A stem as made-up bold draws it: the glyph and a line of this width about it.
const BOLD: f64 = EM * EMBOLDEN;

/// What is filled and what is outlined.
#[derive(Default)]
struct Inked {
    fills: Vec<BezPath>,
    strokes: Vec<(BezPath, f64)>,
}

/// One letter as drawn: where its outline starts on the baseline, its width there, how far its top stands to the right of its foot as a
/// share of its height, and the width of the line it is thickened with (0 when it is not).
#[derive(Debug)]
struct Letter {
    foot: f64,
    wide: f64,
    lean: f64,
    thickened: f64,
}

impl Target for Inked {
    fn to_px(&self) -> Affine {
        Affine::IDENTITY
    }
    fn size(&self) -> (f64, f64) {
        (1000.0, 1000.0)
    }
    fn fill(&mut self, path: &BezPath, _: &Paint, _: bool) {
        self.fills.push(path.clone());
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _: Affine) {
        self.fill(path, paint, even_odd);
    }
    fn stroke_with_paint_transform(&mut self, path: &BezPath, stroke: &Stroke, _: &Paint, _: Affine) {
        self.strokes.push((path.clone(), stroke.width));
    }
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {}
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
}

/// The points of each closed outline of a path.
fn outlines(path: &BezPath) -> Vec<Vec<Point>> {
    let mut out: Vec<Vec<Point>> = Vec::new();
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => out.push(vec![p]),
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => out.last_mut().unwrap().push(p),
            PathEl::ClosePath => {}
        }
    }
    out
}

/// The two letters "ab" of `text`, the first from the face of the text ("Quill") and the second from the only face that has it ("Reed"),
/// each face in the style named, for a text that asks for `bold` and `italic`.
fn drawn(faces: [&str; 2], bold: bool, italic: bool, placement: mf::Placement) -> [Letter; 2] {
    let mut fonts = FontDb::empty();
    for (family, style, letter) in [("Quill", faces[0], "a"), ("Reed", faces[1], "b")] {
        assert_eq!(fonts.add_font_data(SynthFont::new(family).styled(style).chars(letter, 600).build()).added, 1);
    }
    let item = mf::TextItem {
        text: "ab".to_owned(),
        font: mf::Font { family: "Quill".into(), bold, italic, underline: false, strike_out: false, symbol: false },
        color: [0, 0, 0, 255],
        size: EM,
        cell: false,
        basis: [1.0, 0.0, 0.0, -1.0],
        placement,
        v_align: mf::VAlign::Baseline,
        background: None,
        underline_color: None,
    };
    let doc = Document::new_blank();
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let mut caches = Caches::default();
    let mut canvas = Inked::default();
    let mut frame = Frame::new(&cx, &mut canvas, &fonts, &mut caches, Limits::default());
    let mut drawing =
        Drawing { report: mf::Report::default(), glyphs: 0, out_of_range: 0, clip_elements: 0, stops: HashMap::new(), halved: HashMap::new() };
    frame.meta_text(&item, Affine::IDENTITY, &mut drawing, &|| "picture".to_owned());
    assert!(drawing.report.is_empty(), "{:?}", drawing.report);
    let stroked: Vec<(Point, f64)> = canvas.strokes.iter().flat_map(|(p, width)| outlines(p).into_iter().map(move |o| (o[0], *width))).collect();
    let mut letters: Vec<Letter> = canvas
        .fills
        .iter()
        .flat_map(outlines)
        .map(|points| {
            let (top, bottom) = points.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p.y), hi.max(p.y)));
            let ends = |y: f64| {
                let at: Vec<f64> = points.iter().filter(|p| (p.y - y).abs() < 0.01).map(|p| p.x).collect();
                at.iter().fold((f64::MAX, f64::MIN), |(lo, hi), x| (lo.min(*x), hi.max(*x)))
            };
            assert!((bottom - BASELINE).abs() < 0.01, "a letter stands on the baseline: {points:?}");
            let (foot, toe) = ends(bottom);
            let lean = (ends(top).0 - foot) / (bottom - top);
            let thickened = stroked.iter().find(|(at, _)| at.distance(points[0]) < 0.01).map_or(0.0, |(_, w)| *w);
            Letter { foot, wide: toe - foot, lean, thickened }
        })
        .collect();
    letters.sort_by(|a, b| a.foot.total_cmp(&b.foot));
    letters.try_into().expect("two letters")
}

fn placed() -> mf::Placement {
    mf::Placement::Origins(vec![[FIRST, BASELINE], [SECOND, BASELINE]])
}

/// The letters stand where the file says whatever is made up for them, and each is as wide at its foot as its glyph.
fn assert_stand(letters: &[Letter; 2], at: [f64; 2], what: &str) {
    for (letter, x) in letters.iter().zip(at) {
        assert!((letter.foot - x).abs() < 0.01 && (letter.wide - WIDE).abs() < 0.01, "{what}: {letters:?}");
    }
}

#[test]
fn a_letter_of_a_stand_in_with_no_bold_is_made_bold_beside_a_bold_face() {
    let letters = drawn(["Bold", "Regular"], true, false, placed());
    assert_eq!(letters[0].thickened, 0.0, "the bold face's letter is as it is: {letters:?}");
    assert!((letters[1].thickened - BOLD).abs() < 0.01, "the stand-in's letter is thickened: {letters:?}");
    assert_stand(&letters, [FIRST, SECOND], "a bold face");
}

#[test]
fn a_letter_of_a_bold_stand_in_is_not_made_bold_twice() {
    let letters = drawn(["Regular", "Bold"], true, false, placed());
    assert!((letters[0].thickened - BOLD).abs() < 0.01, "the letter of the face with no bold is thickened: {letters:?}");
    assert_eq!(letters[1].thickened, 0.0, "the bold stand-in's letter is as it is: {letters:?}");
    assert_stand(&letters, [FIRST, SECOND], "a bold stand-in");
}

#[test]
fn each_letter_leans_by_what_its_own_face_lacks() {
    for (faces, leans) in [(["Italic", "Regular"], [0.0, SLANT]), (["Regular", "Italic"], [SLANT, 0.0])] {
        let letters = drawn(faces, false, true, placed());
        for (letter, lean) in letters.iter().zip(leans) {
            assert!((letter.lean - lean).abs() < 0.001 && letter.thickened == 0.0, "{faces:?}: {letters:?}");
        }
        assert_stand(&letters, [FIRST, SECOND], "italic");
    }
}

#[test]
fn nothing_is_made_up_for_a_text_that_asks_for_neither() {
    for faces in [["Regular", "Bold Italic"], ["Bold Italic", "Regular"]] {
        let letters = drawn(faces, false, false, placed());
        assert!(letters.iter().all(|l| l.lean.abs() < 0.001 && l.thickened == 0.0), "{faces:?}: {letters:?}");
    }
}

/// With no advances in the file, the second letter follows the first by the first face's advance, made up or not.
#[test]
fn what_is_made_up_moves_no_letter() {
    let flow = mf::Placement::Flow { origin: [FIRST, BASELINE], h_align: mf::HAlign::Left };
    let letters = drawn(["Regular", "Regular"], true, true, flow);
    assert!(letters.iter().all(|l| (l.lean - SLANT).abs() < 0.001 && (l.thickened - BOLD).abs() < 0.01), "{letters:?}");
    assert_stand(&letters, [FIRST, FIRST + ADVANCE], "flowed");
}
