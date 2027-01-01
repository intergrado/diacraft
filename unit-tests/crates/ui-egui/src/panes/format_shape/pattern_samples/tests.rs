//! The samples of the line patterns in the Dash type list: the 24 of Custom Line Patterns are told apart, and a longer repeat is longer on its sample.

use diacraft_engine::stencil::{all_masters, builtin_stencil};
use egui::Shape;

use super::*;

/// The line types of Custom Line Patterns; each has a form at half its scale (`2`) and one at double (`x2`).
const LINE_TYPES: [&str; 8] = ["border", "center", "dashdot", "dashed", "divide", "dot", "hidden", "phantom"];

/// The sample of the pattern `short` of Custom Line Patterns.
fn sample(short: &str) -> Marks {
    PatternSamples::default().of(&format!("line-patterns.{short}")).unwrap_or_else(|| panic!("{short} has no sample"))
}

/// The three forms of a line type, from the shortest repeat to the longest.
fn forms(line: &str) -> [String; 3] {
    [format!("{line}2"), line.to_owned(), format!("{line}x2")]
}

/// Whether two samples look alike: as many marks, each within a point of the other's.
fn alike(one: &[(f32, f32)], other: &[(f32, f32)]) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|(a, b)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0)
}

#[test]
fn no_two_of_the_24_custom_line_patterns_have_samples_that_look_alike() {
    let samples: Vec<(String, Marks)> = LINE_TYPES.iter().flat_map(|line| forms(line)).map(|short| (short.clone(), sample(&short))).collect();
    let patterns = builtin_stencil("line-patterns").unwrap().masters().iter().filter(|master| master.id != "line-patterns.pattern-help").count();
    assert_eq!((samples.len(), patterns), (24, 24), "every pattern of the stencil is looked at");
    let mut wrong = Vec::new();
    for (k, (name, marks)) in samples.iter().enumerate() {
        let same = samples.iter().skip(k + 1).filter(|(_, others)| alike(marks, others));
        wrong.extend(same.map(|(other, _)| format!("{name} and {other}: {marks:?}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_repeat_twice_as_long_has_fewer_marks_on_its_sample_and_none_is_cut_off_it() {
    for line in LINE_TYPES {
        let [half, plain, double] = forms(line).map(|short| sample(&short));
        assert!(half.len() > plain.len() && plain.len() > double.len(), "{line}: {} {} {}", half.len(), plain.len(), double.len());
        for marks in [half, plain, double] {
            assert!(marks.len() >= 2, "{line} shows no repeat: {marks:?}");
            assert!(marks.iter().all(|(from, to)| (0.0..=SAMPLE_W).contains(from) && from <= to && *to <= SAMPLE_W), "{line}: {marks:?}");
            assert!(marks.windows(2).all(|pair| pair[1].0 - pair[0].1 >= 0.9), "{line} has a gap that is not seen: {marks:?}");
        }
    }
}

/// The reading of a pattern's piece can leave a dot a rounding of a length. Such a mark is drawn as a dash that nobody sees, so it must be a dot.
#[test]
fn a_mark_of_a_built_in_sample_is_a_dot_or_long_enough_to_be_seen() {
    let mut samples = PatternSamples::default();
    let (mut sampled, mut wrong) = (0, Vec::new());
    // Only a line pattern has a sample, so every built-in master is asked for one.
    for master in all_masters() {
        let Some(marks) = samples.of(master.id) else { continue };
        sampled += 1;
        let unseen = marks.iter().enumerate().filter(|(_, (from, to))| from != to && to - from < 0.3);
        wrong.extend(unseen.map(|(at, (from, to))| format!("{} mark {at}: from {from:e} to {to:e}", master.id)));
    }
    assert!(sampled >= 24, "{sampled} samples");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_sample_is_the_marks_of_a_line_at_one_scale() {
    // A dash of 50 thicknesses, a gap of 25, a dot and a gap of 25: 40 points a repeat, the third cut at the sample's end.
    assert_eq!(*marks(&[50.0, 25.0, 0.0, 25.0]), [(0.0, 20.0), (30.0, 30.0), (40.0, 60.0), (70.0, 70.0), (80.0, 84.0)]);
    assert!(marks(&[]).is_empty());
    assert_eq!(marks(&[1.0e-9, 1.0e-9]).len(), MOST_MARKS, "a line of specks is cut short");
}

/// The shapes that [`paint`] draws for `marks` in `ink`, from a sample whose corner is at a fractional place, on a screen of `scale` pixels to a point.
fn painted(marks: &[(f32, f32)], scale: f32, ink: Color32) -> Vec<Shape> {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(scale);
    ctx.run_ui(egui::RawInput::default(), |_| {}).textures_delta.clear();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint(&painter, Rect::from_min_size(pos2(11.3, 23.7), egui::vec2(SAMPLE_W, 12.5)), marks, ink);
    });
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

#[test]
fn a_dot_square_stands_on_whole_pixels_of_one_size_at_every_scale() {
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let side = dot_square(0.0, 0.0, scale).width();
        let side_pixels = side * scale;
        assert!((side_pixels - side_pixels.round()).abs() < 1.0e-3, "scale {scale}: the side is {side_pixels} pixels");
        assert!(side_pixels >= 1.0, "scale {scale}: the side is {side_pixels} pixels");
        for left in [0.0, 1.3, 11.3, 23.75] {
            for y in [0.0, 23.7, 47.2] {
                let square = dot_square(left, y, scale);
                assert!((square.width() - side).abs() < 1.0e-3, "scale {scale}, at ({left}, {y}): {square:?}");
                assert!((square.height() - side).abs() < 1.0e-3, "scale {scale}, at ({left}, {y}): {square:?}");
                for edge in [square.left(), square.top(), square.right(), square.bottom()] {
                    let pixels = edge * scale;
                    assert!((pixels - pixels.round()).abs() < 1.0e-3, "scale {scale}, at ({left}, {y}): {edge} points is {pixels} pixels");
                }
            }
        }
    }
}

#[test]
fn dots_of_a_sample_are_whole_pixel_squares_of_one_size_at_every_scale() {
    let marks = sample("dot");
    let dots = marks.iter().filter(|(from, to)| from == to).count();
    assert!(dots > 1, "the Dot sample has dots: {marks:?}");
    let ink = Color32::from_rgb(1, 2, 3);
    for scale in [1.0, 1.25, 1.5, 2.0] {
        let shapes = painted(&marks, scale, ink);
        let squares: Vec<&Rect> = shapes
            .iter()
            .filter_map(|shape| match shape {
                Shape::Rect(rect) if rect.fill == ink => Some(&rect.rect),
                _ => None,
            })
            .collect();
        assert_eq!(squares.len(), dots, "scale {scale}: every dot is a square, not a circle");
        let side = squares[0].width();
        for square in &squares {
            assert!((square.width() - side).abs() < 1.0e-3, "scale {scale}: {square:?}");
            assert!((square.height() - side).abs() < 1.0e-3, "scale {scale}: {square:?}");
            for edge in [square.left(), square.top(), square.right(), square.bottom()] {
                let pixels = edge * scale;
                assert!((pixels - pixels.round()).abs() < 1.0e-3, "scale {scale}: {edge} points is {pixels} pixels");
            }
        }
        for shape in &shapes {
            if let Shape::LineSegment { points, .. } = shape {
                let y = points[0].y * scale;
                assert!((y - y.round()).abs() < 1.0e-3, "scale {scale}: a dash's y is {y} pixels");
            }
        }
    }
}

#[test]
fn a_pattern_with_marks_across_its_line_and_a_shape_that_is_no_pattern_have_no_sample_of_dashes() {
    let mut samples = PatternSamples::default();
    for id in ["pe-instruments.pid-pneumatic", "pe-instruments.pid-heat-trace", "pe-instruments.pid-mechanical", "no.such-master"] {
        assert_eq!(samples.of(id), None, "{id}");
    }
}
