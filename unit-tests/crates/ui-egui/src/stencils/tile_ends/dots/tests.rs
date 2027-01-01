use egui::{Color32, vec2};

use super::super::pattern::{dashes, patterned};
use super::*;
use crate::stencils::Figure;
use crate::stencils::render_agreement::every_builtin_master;
use crate::stencils::tests::ink::{Ink, SCALINGS, marks};

/// The two pens a tile's broken lines have.
const PENS: [f32; 2] = [1.35, 0.7];
/// The patterns whose marks are dots alone, with the gaps 5, 3, 9 and 2.
const DOTTED: [u8; 4] = [3, 10, 17, 23];
/// Where a row begins, in points: a tile stands anywhere between two pixels.
const SHIFTS: [f32; 5] = [6.0, 6.17, 6.4, 6.63, 6.88];

/// What is uneven in a row's `marks`: a mark a tenth stronger or weaker than the first, or one that stands nearer to its neighbour or farther from it than the first two do.
fn uneven(marks: &[(usize, usize, f32)]) -> Option<String> {
    let [first, second, ..] = marks else { return Some(format!("{} marks", marks.len())) };
    let strong = |mark: &(usize, usize, f32)| (mark.2 / first.2 - 1.0).abs() <= 0.1;
    let step = second.0 - first.0;
    let is_even = marks.iter().all(strong) && marks.windows(2).all(|pair| pair[1].0 - pair[0].0 == step);
    (!is_even).then(|| format!("{marks:.2?}"))
}

#[test]
fn a_level_and_an_upright_row_of_dots_are_even_on_every_screen() {
    let mut wrong = Vec::new();
    for (scaling, shift) in SCALINGS.iter().flat_map(|scaling| SHIFTS.map(|shift| (*scaling, shift))) {
        for (pen, number) in PENS.iter().flat_map(|pen| DOTTED.map(|number| (*pen, number))) {
            for is_upright in [false, true] {
                let end = |along: f32| if is_upright { pos2(20.3, along) } else { pos2(along, 20.3) };
                let line = vec![end(shift), end(shift + 32.832)];
                let shapes = patterned(vec![line], Stroke::new(pen, Color32::WHITE), dashes(number).unwrap(), scaling);
                let ink = Ink::of(shapes, 45.0, scaling);
                let along = if is_upright { ink.rows(0, ink.side) } else { ink.columns(0, ink.side) };
                let marks = marks(&along);
                wrong.extend(
                    uneven(&marks)
                        .map(|marks| format!("pattern {number}, pen {pen}, scaling {scaling}, from {shift}, upright {is_upright}: {marks}")),
                );
            }
        }
    }
    assert!(wrong.is_empty(), "{} rows are uneven:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_row_that_begins_midway_between_two_pixels_is_even_too() {
    for scaling in SCALINGS {
        for (at, long) in (0..400_u16).flat_map(|at| [(at, 24.3), (at, 27.6)]) {
            let from = 6.0 + f32::from(at) * 0.05;
            let shapes =
                patterned(vec![vec![pos2(from, 20.3), pos2(from + long, 20.3)]], Stroke::new(1.35, Color32::WHITE), dashes(23).unwrap(), scaling);
            let [Shape::Mesh(row)] = shapes.as_slice() else { panic!("{shapes:?}") };
            let places: Vec<f32> = row.vertices.iter().step_by(4).map(|corner| corner.pos.x * scaling).collect();
            let step = places[1] - places[0];
            assert!(places.windows(2).all(|pair| (pair[1] - pair[0] - step).abs() < 0.01), "scaling {scaling}, from {from}, {long} long: {places:?}");
        }
    }
}

#[test]
fn every_dot_between_the_dashes_of_a_line_is_seen_on_every_screen() {
    let mut wrong = Vec::new();
    for (scaling, shift) in SCALINGS.iter().flat_map(|scaling| SHIFTS.map(|shift| (*scaling, shift))) {
        for (pen, number) in PENS.iter().flat_map(|pen| [4_u8, 5, 11, 12, 18].map(|number| (*pen, number))) {
            // Long enough for two rounds at their own size.
            let line = vec![pos2(shift, 20.3), pos2(shift + 80.0, 20.3)];
            let shapes = patterned(vec![line], Stroke::new(pen, Color32::WHITE), dashes(number).unwrap(), scaling);
            let is_dot = |mark: &Shape| match mark {
                Shape::LineSegment { points: [a, b], .. } => (a.distance(*b) - pen).abs() < 0.02 * pen,
                mark => matches!(mark, Shape::Mesh(_)),
            };
            let dots: Vec<Shape> = shapes.into_iter().filter(is_dot).collect();
            let inks: Vec<f32> = dots.iter().map(|dot| Ink::of(vec![dot.clone()], 100.0, scaling).pixels.iter().sum()).collect();
            let whole = (pen * scaling).round().max(1.0).powi(2);
            if inks.is_empty() || inks.iter().any(|ink| (ink / whole - 1.0).abs() > 0.1) {
                wrong.push(format!("pattern {number}, pen {pen}, scaling {scaling}, from {shift}: {inks:.2?}, not {whole} each"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} lines lose a dot:\n{}", wrong.len(), wrong.join("\n"));
}

/// The strength of each dot of `middles`: the ink of the pixels that are nearer to it than to another.
fn strengths(ink: &Ink, middles: &[Pos2], scaling: f32) -> Vec<f32> {
    let mut strengths = vec![0.0; middles.len()];
    for (at, pixel) in ink.pixels.iter().enumerate().filter(|(_, pixel)| **pixel > 0.0) {
        let here = pos2((at % ink.side) as f32 + 0.5, (at / ink.side) as f32 + 0.5) / scaling;
        let nearest = (0..middles.len()).min_by(|a, b| middles[*a].distance(here).total_cmp(&middles[*b].distance(here))).unwrap();
        strengths[nearest] += *pixel;
    }
    strengths
}

#[test]
fn the_dots_of_a_slanted_line_and_of_a_curve_are_as_strong_as_one_another() {
    let arc = |turn: f32| pos2(22.0, 30.0) + vec2(-(turn.cos()), -(turn.sin())) * 16.0;
    let ring: Vec<Pos2> = (0..=48).map(|k| pos2(22.3, 22.1) + egui::Vec2::angled(std::f32::consts::TAU * (k % 48) as f32 / 48.0) * 15.0).collect();
    let lines = [vec![pos2(6.0, 9.0), pos2(35.0, 31.0)], (0..=20).map(|k| arc(k as f32 * 0.13)).collect(), ring];
    for (line, scaling) in lines.iter().flat_map(|line| SCALINGS.map(|scaling| (line, scaling))) {
        for number in DOTTED {
            let shapes = patterned(vec![line.clone()], Stroke::new(1.35, Color32::WHITE), dashes(number).unwrap(), scaling);
            let middle = |shape: &Shape| shape.visual_bounding_rect().center();
            let middles: Vec<Pos2> = shapes.iter().map(middle).collect();
            assert!(middles.len() >= 4, "{} dots", middles.len());
            let strengths = strengths(&Ink::of(shapes, 45.0, scaling), &middles, scaling);
            // A small square that lies across the pixels covers the middles of some more of them, or fewer, as it stands.
            let mean = strengths.iter().sum::<f32>() / strengths.len() as f32;
            assert!(
                strengths.iter().all(|ink| (ink / mean - 1.0).abs() <= 0.2),
                "pattern {number}, scaling {scaling}, {} points: {strengths:.2?}",
                line.len()
            );
            // The same way apart along the line, and so nearly as far apart in the air.
            let apart: Vec<f32> = middles.windows(2).map(|pair| pair[0].distance(pair[1])).collect();
            assert!(apart.iter().all(|one| (one / apart[0] - 1.0).abs() <= 0.1), "pattern {number}, scaling {scaling}: {apart:.2?}");
        }
    }
}

/// The figure of the built-in master `id`.
fn figure(id: &str) -> Figure {
    let masters = every_builtin_master();
    crate::stencils::figure_of(masters.iter().find(|master| master.id == id).unwrap()).unwrap()
}

#[test]
fn the_separators_and_the_line_under_a_member_are_rows_of_even_dots() {
    for id in ["crows-foot.primary-key-separator", "idef1x.primary-key-separator", "uml-database.primary-key-separator", "uml-class.separator"] {
        for (scaling, shift) in SCALINGS.iter().flat_map(|scaling| [0.0, 0.4, 0.77].map(|shift| (*scaling, shift))) {
            let ink = Ink::of_tile(figure(id), scaling, shift);
            let marks = marks(&ink.columns(0, ink.side));
            assert!(marks.len() >= 8 && uneven(&marks).is_none(), "{id}, scaling {scaling}, {shift}: {marks:.2?}");
        }
    }
}

#[test]
fn an_elbow_and_a_ring_with_corners_have_a_dot_on_each_corner() {
    let table = dashes(23).unwrap();
    let pen = Stroke::new(1.35, Color32::WHITE);
    let squares = |line: Vec<Pos2>| -> Vec<Rect> {
        let shapes = patterned(vec![line], pen, table, 1.0);
        let meshes = shapes.iter().map(|shape| if let Shape::Mesh(mesh) = shape { mesh } else { panic!("{shape:?}") });
        meshes.flat_map(|mesh| mesh.vertices.chunks(4).map(|corners| Rect::from_points(&corners.iter().map(|v| v.pos).collect::<Vec<_>>()))).collect()
    };
    let elbow = squares(vec![pos2(3.2, 30.1), pos2(33.0, 30.1), pos2(33.0, 2.0)]);
    let on_corner = elbow.iter().filter(|dot| dot.expand(0.01).contains(pos2(33.0, 30.1))).count();
    assert_eq!(on_corner, 2, "one of either stretch, on one another: {elbow:?}");
    assert!(elbow.iter().all(|dot| dot.size() == vec2(1.0, 1.0)), "{elbow:?}");
    // Between two corners there is a dot on each, and the way from dot to dot is the same but for a pixel.
    for long in [13.0, 17.3, 17.55, 20.6, 28.9] {
        let (left, right) = (pos2(5.4, 31.2), pos2(5.4 + long, 31.2));
        let dots = squares(vec![pos2(5.4, 2.0), left, right, pos2(5.4 + long, 2.0)]);
        let level: Vec<&Rect> = dots.iter().filter(|dot| dot.expand(0.01).y_range().contains(31.2)).collect();
        for corner in [left, right] {
            let on: Vec<&&Rect> = level.iter().filter(|dot| dot.expand(0.01).contains(corner)).collect();
            assert!(matches!(on.as_slice(), [one, other] if one == other), "{long}, one dot on {corner:?}: {level:?}");
        }
        let mut places: Vec<f32> = level.iter().map(|dot| dot.min.x).collect();
        places.sort_by(f32::total_cmp);
        places.dedup();
        let ways: Vec<f32> = places.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(ways.iter().all(|way| *way >= 2.0 && (way - ways[0]).abs() <= 1.0), "{long}: {ways:?}");
    }
}

#[test]
fn a_mark_of_none_and_of_one_weight_is_a_dot_and_a_longer_one_is_none() {
    assert_eq!([0, 1, 3].map(is_dot), [true, true, false]);
    let dotted: Vec<u8> = (2..=23).filter(|number| is_dotted(dashes(*number).unwrap())).collect();
    assert_eq!(dotted, DOTTED);
}
