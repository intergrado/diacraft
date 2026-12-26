use super::super::tests::{line, near};
use super::super::*;
use super::*;
use crate::window::widgets::closed_outline::tests::{overshoot, reach};

#[test]
fn a_number_that_is_no_mark_has_none_and_a_custom_end_is_drawn_as_number_4() {
    for number in [0, 46, 100, 253, 255] {
        assert_eq!(mark(number), None, "{number}");
    }
    assert_eq!(mark(254), mark(4), "a master used as the end: the plain end, as a page draws it");
}

#[test]
fn a_mark_has_its_tip_on_the_vertex_and_lies_back_along_the_line() {
    let mut lines = line(&[(0.0, 0.0), (1.0, 0.0)]);
    let decor = decorate(&mut lines, Ends { begin: 0, end: 4, pattern: 1 });
    // The triangle: tip on the end, the back 2 units behind it, 1 unit to each side.
    let [(triangle, _)] = &decor.fills[..] else { panic!("one solid mark: {decor:?}") };
    assert!(near(triangle[0], (1.0, 0.0)), "the tip is on the vertex: {triangle:?}");
    assert!(near(triangle[1], (1.0 - 2.0 * UNIT, UNIT)) || near(triangle[1], (1.0 - 2.0 * UNIT, -UNIT)), "{triangle:?}");
    assert_eq!(triangle.first(), triangle.last(), "closed, the first point repeated");
    // The line stops 0.1 unit inside the back of a solid mark, and starts where it did.
    let [shaft] = &lines[..] else { panic!("one line") };
    assert!(near(shaft[0], (0.0, 0.0)) && near(*shaft.last().unwrap(), (1.0 - (2.0 - OVERLAP) * UNIT, 0.0)), "{shaft:?}");
}

#[test]
fn the_end_mark_of_a_zigzag_turns_along_its_last_segment() {
    // A line that runs right and then back left and down: the last segment points down and to the left.
    let mut lines = line(&[(0.0, 0.0), (0.6, 0.2), (0.2, -0.2)]);
    let decor = decorate(&mut lines, Ends { begin: 0, end: 3, pattern: 1 });
    let [head] = &decor.strokes[..] else { panic!("one open mark: {decor:?}") };
    let (tip, middle, wing) = (head[1], head[0], head[2]);
    assert!(near(tip, (0.2, -0.2)), "the tip of an open head is the vertex: {head:?}");
    // The head's body lies back along the last segment, toward (0.6, 0.2): the middle of its two wings is up and to the right of the tip, on that line.
    let centre = ((middle.0 + wing.0) / 2.0, (middle.1 + wing.1) / 2.0);
    let way = sub(centre, tip);
    let (dx, dy) = (0.4_f64, 0.4_f64);
    let along = (dx / dx.hypot(dy), dy / dx.hypot(dy));
    assert!((way.0 / length(way) - along.0).abs() < 1.0e-9 && (way.1 / length(way) - along.1).abs() < 1.0e-9, "{head:?}");
    assert!((length(way) - 2.0 * UNIT).abs() < 1.0e-9, "an open head of number 3 reaches 2 units back: {}", length(way));
    // An open mark leaves the line running on to the vertex.
    assert!(near(*lines[0].last().unwrap(), (0.2, -0.2)), "{:?}", lines[0]);
}

#[test]
fn an_open_line_that_begins_with_one_point_three_times_is_drawn_in_numbers() {
    let line = vec![(0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (1.0, 1.0)];
    let figure = Figure {
        aspect: (1.0, 1.0),
        areas: Vec::new(),
        lines: vec![line],
        separate_strokes: false,
        pattern: 1,
        fills: Vec::new(),
        marks: Vec::new(),
        accents: crate::stencils::Accents::default(),
    };
    let pen = egui::Stroke::new(1.35, egui::Color32::WHITE);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint(&painter, &figure, &|p| egui::pos2(p.0 as f32 * 40.0, p.1 as f32 * 40.0), pen, egui::Color32::TRANSPARENT);
    });
    output.textures_delta.clear();
    let drawn = output.shapes.iter().map(|clipped| overshoot(&clipped.shape)).fold(0.0, f32::max);
    assert!(drawn <= reach(pen.width), "{drawn}");
}
