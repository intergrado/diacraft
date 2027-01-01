use super::*;

/// The most a number is (`format.shape`'s own limit).
const MAX_NUMBER: u8 = 45;

/// A piece of a picture as numbers: whether it is solid (2), hollow (1) or open (0), and the corners of its outline, a disc's and a square's by centre and half.
type Plain = (u8, Vec<(f64, f64)>);

/// How many units of a mark's size the farthest of its points lies behind the tip: what a picture of it must leave room for.
fn reach(art: &Art) -> f32 {
    let far = |points: &[At]| points.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    art.pieces
        .iter()
        .map(|piece| match piece {
            Piece::Open(points) => far(points),
            Piece::Solid(form) | Piece::Ring(form) => match form {
                Form::Poly(points) => far(points),
                Form::Disc(x, r) | Form::Square(x, r) => x + r,
                Form::Outline(outline) => far(&flat(outline)),
            },
            Piece::Bent(outline) => far(&flat(outline)),
        })
        .fold(0.0, f32::max)
}

/// Every number from 1 to 45 has art, 0 and anything past 45 has none, and each name is its own: a menu of the 46 rows tells them apart.
#[test]
fn every_line_end_has_a_name_and_a_picture_and_the_names_differ() {
    assert!(art(0).is_none() && art(46).is_none() && art(254).is_none());
    for n in 1..=MAX_NUMBER {
        assert!(art(n).is_some(), "no art for {n}");
    }
    assert_eq!(NAMES.len(), usize::from(MAX_NUMBER) + 1);
    let mut names: Vec<&str> = NAMES.to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), NAMES.len(), "two numbers share a name");
    assert_eq!(NAMES[0], "None");
}

/// A picture leaves room for itself: no mark reaches more than 6 units back (the disc and a long diamond are the longest), and the shaft stops within the mark.
#[test]
fn no_picture_reaches_further_back_than_the_room_a_menu_row_gives() {
    for n in 1..=MAX_NUMBER {
        let Some(a) = art(n) else { continue };
        let r = reach(&a);
        assert!(r > 0.0 && r <= 6.0 + 1e-6, "{n} reaches {r}");
        assert!(a.stop() <= r + 1e-6, "{n}: the shaft stops at {} and the mark ends at {r}", a.stop());
    }
}

/// Every shape a [`paint`] of line end `number` made, with `fill` for the closed part of a hollow mark.
fn painted(number: u8, fill: Color32) -> Vec<Shape> {
    let art = art(number).expect("a picture");
    let ctx = egui::Context::default();
    let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
        paint(ui.painter(), pos2(60.0, 20.0), -1.0, 4.0, &art, crate::theme::Tokens::light().stencil_ink, fill);
    });
    out.textures_delta.clear();
    out.shapes.into_iter().map(|clipped| clipped.shape).collect()
}

/// How many shapes are painted in this colour as a fill: polygons, meshes, rectangles and circles.
fn filled_with(shapes: &[Shape], colour: Color32) -> usize {
    shapes
        .iter()
        .filter(|s| match s {
            Shape::Path(p) => p.fill == colour,
            Shape::Rect(r) => r.fill == colour,
            Shape::Circle(c) => c.fill == colour,
            Shape::Mesh(m) => !m.vertices.is_empty() && m.vertices.iter().all(|v| v.color == colour),
            _ => false,
        })
        .count()
}

/// The picture of a hollow mark paints its closed part with the fill it is given (the theme's tile fill, transparent in both themes) before its outline; a solid mark is
/// ink and an open one has no closed part, so neither takes it.
#[test]
fn the_closed_part_of_a_hollow_marks_picture_takes_the_fill_it_is_given_and_a_solid_or_open_one_does_not() {
    let (green, clear) = (crate::theme::Tokens::light().accent, crate::theme::Tokens::light().stencil_fill);
    assert!(green.a() > 0 && clear.a() == 0 && green != crate::theme::Tokens::light().stencil_ink, "the tokens the test relies on");
    let hollow = [14, 15, 16, 17, 18, 19, 20, 21, 22, 29, 30, 31, 32, 33, 34, 40, 41];
    for number in hollow {
        let shapes = painted(number, green);
        assert!(filled_with(&shapes, green) >= 1, "number {number}: the closed part is painted");
        // An outline that turns back on itself (19) is cut into lines and a dot, one shape of several.
        let outline = shapes.iter().position(|s| {
            matches!(s, Shape::Vec(_))
                || matches!(s, Shape::Path(p) if p.closed && p.fill == clear)
                || matches!(s, Shape::Rect(r) if r.fill == clear && r.stroke.width > 0.0)
                || matches!(s, Shape::Circle(c) if c.fill == clear && c.stroke.width > 0.0)
        });
        let first_fill = shapes.iter().position(|s| filled_with(std::slice::from_ref(s), green) == 1);
        assert!(first_fill < outline, "number {number}: the fill comes before the first outline");
        assert_eq!(filled_with(&painted(number, clear), green), 0);
    }
    for number in [2, 4, 5, 10, 11, 13, 39, 1, 3, 12, 24, 43] {
        assert_eq!(filled_with(&painted(number, green), green), 0, "number {number} has no hollow part");
    }
}

/// The menu's picture of every number is the page's mark: the same pieces in the same order, each of the same kind and outline, and the same stop.
#[test]
fn every_picture_of_a_line_end_has_the_pieces_and_the_stop_the_page_draws() {
    use diacraft_render::{LineEndForm as PageForm, LineEndPaint as Paint, LineEndPiece as PagePiece};
    for number in 1..=MAX_NUMBER {
        let menu = art(number).expect("a picture");
        let page = diacraft_render::line_end_art(i64::from(number)).expect("a page mark");
        let stop = f64::from(menu.stop());
        assert!((stop - page.stop).abs() < 1.0e-6, "{number}: stops at {stop} in the menu and {} on the page", page.stop);
        let at = |p: &At| (f64::from(p.0), f64::from(p.1));
        let shown: Vec<Plain> = menu
            .pieces
            .iter()
            .map(|piece| {
                let (kind, form) = match piece {
                    Piece::Open(points) => return (0, points.iter().map(at).collect()),
                    Piece::Bent(outline) => return (0, flat(outline).iter().map(at).collect()),
                    Piece::Ring(form) => (1, form),
                    Piece::Solid(form) => (2, form),
                };
                let corners = match form {
                    Form::Poly(points) => points.iter().map(at).collect(),
                    Form::Disc(x, r) | Form::Square(x, r) => vec![(f64::from(*x), f64::from(*r))],
                    Form::Outline(outline) => flat(outline).iter().map(at).collect(),
                };
                (kind, corners)
            })
            .collect();
        let drawn: Vec<Plain> = page
            .pieces
            .iter()
            .map(|piece| match piece {
                PagePiece::Open(points) => (0, points.clone()),
                PagePiece::Bent(outline) => (0, flat(outline).iter().map(|p| (f64::from(p.0), f64::from(p.1))).collect()),
                PagePiece::Closed(form, paint) => {
                    let corners = match form {
                        PageForm::Poly(points) => points.clone(),
                        PageForm::Disc(x, r) | PageForm::Square(x, r) => vec![(*x, *r)],
                        PageForm::Outline(outline) => flat(outline).iter().map(|p| (f64::from(p.0), f64::from(p.1))).collect(),
                    };
                    (if *paint == Paint::Ring { 1 } else { 2 }, corners)
                }
            })
            .collect();
        let near = |a: &(f64, f64), b: &(f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) < 1.0e-6;
        let alike = shown.len() == drawn.len()
            && shown.iter().zip(&drawn).all(|(a, b)| a.0 == b.0 && a.1.len() == b.1.len() && a.1.iter().zip(&b.1).all(|(p, q)| near(p, q)));
        assert!(alike, "{number}: {shown:?} in the menu and {drawn:?} on the page");
    }
}

/// The area painted in `colour`: of the triangles of a mesh and of convex polygons.
fn filled_area(shapes: &[Shape], colour: Color32) -> f32 {
    let area = |p: &[Pos2]| (0..p.len()).map(|i| p[i].x * p[(i + 1) % p.len()].y - p[(i + 1) % p.len()].x * p[i].y).sum::<f32>().abs() / 2.0;
    shapes
        .iter()
        .map(|shape| match shape {
            Shape::Vec(inner) => filled_area(inner, colour),
            Shape::Mesh(mesh) => mesh
                .indices
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|t| t.iter().all(|&i| mesh.vertices[i as usize].color == colour))
                .map(|t| area(&[mesh.vertices[t[0] as usize].pos, mesh.vertices[t[1] as usize].pos, mesh.vertices[t[2] as usize].pos]))
                .sum(),
            Shape::Path(path) if path.fill == colour => area(&path.points),
            _ => 0.0,
        })
        .sum()
}

/// The pictures of the marks with arcs: no stroke goes far past the points it is drawn through, however sharp its turn at the tip is (7, 8 and 19), and a filled or a
/// hollow one is painted inside its outline alone, though its sides curve in (8, 19).
#[test]
fn the_pictures_with_arcs_have_no_spike_and_fill_their_outline_alone() {
    use crate::window::widgets::closed_outline::tests::{overshoot, reach};
    let green = Color32::from_rgb(0, 200, 0);
    let ink = crate::theme::Tokens::light().stencil_ink;
    for number in [5, 6, 7, 8, 17, 18, 19] {
        let shapes = painted(number, green);
        let drawn = shapes.iter().map(overshoot).fold(0.0, f32::max);
        assert!(drawn <= reach(1.3), "{number}: a stroke goes {drawn} points beyond its box");
        let outline = diacraft_geom::line_end_outline(i64::from(number)).expect("an outline");
        if !outline.closed {
            continue;
        }
        let points: Vec<Pos2> = outline.points(0.002).iter().map(|p| pos2(p.x as f32 * 4.0, p.y as f32 * 4.0)).collect();
        let inside = (0..points.len())
            .map(|i| points[i].x * points[(i + 1) % points.len()].y - points[(i + 1) % points.len()].x * points[i].y)
            .sum::<f32>()
            .abs()
            / 2.0;
        let filled = filled_area(&shapes, if (17..=19).contains(&number) { green } else { ink });
        assert!((filled - inside).abs() < 0.02 * inside, "{number}: {filled} painted where the outline holds {inside}");
    }
}

/// Whether the shape strokes a line in `ink`.
fn stroked_in(shape: &Shape, ink: Color32) -> bool {
    match shape {
        Shape::Path(p) => p.stroke.width > 0.0 && p.stroke.color == egui::epaint::ColorMode::Solid(ink),
        Shape::Vec(inner) => inner.iter().any(|s| stroked_in(s, ink)),
        _ => false,
    }
}

/// The painter smooths the edge of a stroke and not the edge of a mesh: a solid mark that is cut into triangles has its outline stroked over its fill.
#[test]
fn a_solid_picture_with_arcs_has_a_smoothed_edge() {
    let ink = crate::theme::Tokens::light().stencil_ink;
    for number in [5, 6, 8] {
        let shapes = painted(number, Color32::TRANSPARENT);
        assert!(shapes.iter().any(|shape| stroked_in(shape, ink)), "{number}: the edge of the fill is left jagged");
    }
}
