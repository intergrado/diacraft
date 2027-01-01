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
    // The line stops 0.1 unit nearer the vertex than the Triangle's stop of 1.75, and starts where it did.
    let [shaft] = &lines[..] else { panic!("one line") };
    assert!(near(shaft[0], (0.0, 0.0)) && near(*shaft.last().unwrap(), (1.0 - (1.75 - OVERLAP) * UNIT, 0.0)), "{shaft:?}");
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
        fill_points: Vec::new(),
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

/// Whether `points` lie on the outline with arcs, and the outline is no farther from them than a tile can show.
fn on_outline(points: &[(f64, f64)], outline: &diacraft_geom::LineEndOutline) -> bool {
    let exact = outline.points(1.0e-4);
    let off = |p: (f64, f64)| exact.windows(2).map(|w| segment_distance(p, (w[0].x, w[0].y), (w[1].x, w[1].y))).fold(f64::MAX, f64::min);
    let back = |p: (f64, f64)| {
        let mut ring = points.to_vec();
        if outline.closed {
            ring.extend(points.first().copied());
        }
        ring.windows(2).map(|w| segment_distance(p, w[0], w[1])).fold(f64::MAX, f64::min)
    };
    points.iter().all(|&p| off(p) < 0.003) && exact.iter().all(|q| back((q.x, q.y)) < 0.003)
}

fn segment_distance(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = if dx == 0.0 && dy == 0.0 { 0.0 } else { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0) };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// The tile's mark of every number is the page's: the same pieces in the same order, each of the same kind and outline, and the same stop. A tile draws
/// a disc as a polygon on its circle.
#[test]
fn every_tile_mark_has_the_pieces_and_the_stop_the_page_draws() {
    use diacraft_render::{LineEndForm as Form, LineEndPaint as Paint, LineEndPiece as Page};
    let near = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1.0e-9;
    let same = |a: &[(f64, f64)], b: &[(f64, f64)]| a.len() == b.len() && a.iter().zip(b).all(|(a, b)| near(*a, *b));
    for number in 1..=45u8 {
        let tile = mark(number).expect("a tile mark");
        let page = diacraft_render::line_end_art(i64::from(number)).expect("a page mark");
        assert!((tile.stop - page.stop).abs() < 1.0e-9, "{number}: stops at {} on a tile and {} on the page", tile.stop, page.stop);
        assert_eq!(tile.pieces.len(), page.pieces.len(), "{number}: the number of pieces");
        for (tile, page) in tile.pieces.iter().zip(&page.pieces) {
            let alike = match (tile, page) {
                (Piece::Open(a), Page::Open(b)) => same(a, b),
                (Piece::Open(a), Page::Bent(outline)) => on_outline(a, outline),
                (Piece::Solid(a), Page::Closed(form, Paint::Solid)) | (Piece::Hollow(a), Page::Closed(form, Paint::Ring)) => match form {
                    Form::Poly(b) => same(a, b),
                    Form::Disc(x, r) => a.len() >= 8 && a.iter().all(|p| ((p.0 - x).hypot(p.1) - r).abs() < 1.0e-9),
                    Form::Square(x, r) => same(a, &[(x - r, -r), (x + r, -r), (x + r, *r), (x - r, *r)]),
                    Form::Outline(outline) => on_outline(a, outline),
                },
                _ => false,
            };
            assert!(alike, "{number}: {tile:?} on a tile and {page:?} on the page");
        }
    }
}

/// The figure of a tile with one line that ends in mark `number`, painted with `fill` in the hollow mark at `scale` points to a unit of the figure.
fn painted_tile(number: u8, fill: egui::Color32) -> Vec<egui::Shape> {
    let mut lines = line(&[(0.0, 0.0), (1.0, 0.0)]);
    let decor = decorate(&mut lines, Ends { begin: 0, end: number, pattern: 1 });
    let figure = Figure {
        aspect: (1.0, 1.0),
        areas: Vec::new(),
        fill_points: Vec::new(),
        lines: Vec::new(),
        separate_strokes: false,
        pattern: 1,
        fills: decor.fills,
        marks: decor.strokes,
        accents: crate::stencils::Accents::default(),
    };
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
        let painter = ui.ctx().layer_painter(egui::LayerId::background());
        paint(&painter, &figure, &|p| egui::pos2(p.0 as f32 * 400.0, p.1 as f32 * 400.0), egui::Stroke::new(1.35, egui::Color32::WHITE), fill);
    });
    output.textures_delta.clear();
    output.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

fn filled_area(shapes: &[egui::Shape], colour: egui::Color32) -> f32 {
    let area = |p: &[egui::Pos2]| (0..p.len()).map(|i| p[i].x * p[(i + 1) % p.len()].y - p[(i + 1) % p.len()].x * p[i].y).sum::<f32>().abs() / 2.0;
    shapes
        .iter()
        .map(|shape| match shape {
            egui::Shape::Vec(inner) => filled_area(inner, colour),
            egui::Shape::Mesh(mesh) => mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| t.iter().all(|&i| mesh.vertices[i as usize].color == colour))
                .map(|t| area(&[mesh.vertices[t[0] as usize].pos, mesh.vertices[t[1] as usize].pos, mesh.vertices[t[2] as usize].pos]))
                .sum(),
            egui::Shape::Path(path) if path.fill == colour => area(&path.points),
            _ => 0.0,
        })
        .sum()
}

#[test]
fn a_hollow_mark_with_curved_sides_is_filled_inside_its_outline_alone() {
    let green = egui::Color32::from_rgb(0, 200, 0);
    let mut lines = line(&[(0.0, 0.0), (1.0, 0.0)]);
    let decor = decorate(&mut lines, Ends { begin: 0, end: 19, pattern: 1 });
    let ring: Vec<egui::Pos2> = decor.strokes[0].iter().map(|p| egui::pos2(p.0 as f32 * 400.0, p.1 as f32 * 400.0)).collect();
    let inside =
        (0..ring.len()).map(|i| ring[i].x * ring[(i + 1) % ring.len()].y - ring[(i + 1) % ring.len()].x * ring[i].y).sum::<f32>().abs() / 2.0;
    let filled = filled_area(&painted_tile(19, green), green);
    assert!((filled - inside).abs() < 0.02 * inside, "{filled} painted where the outline holds {inside}");
}

#[test]
fn a_mark_that_turns_back_at_its_tip_has_no_spike() {
    for number in [7, 8, 17, 19] {
        let drawn = painted_tile(number, egui::Color32::TRANSPARENT).iter().map(overshoot).fold(0.0, f32::max);
        assert!(drawn <= reach(1.35), "{number}: a stroke goes {drawn} points beyond its box");
    }
}
