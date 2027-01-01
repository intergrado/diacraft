use diacraft_metafile::{Path, Seg};

use super::*;

/// An ellipse as four curves from the right, as metafiles write one.
fn round(cx: f32, cy: f32, rx: f32, ry: f32) -> Path {
    let k = 0.552_284_8;
    let (kx, ky) = (rx * k, ry * k);
    let p = |x: f32, y: f32| [cx + x, cy + y];
    let segs = vec![
        Seg::Move(p(rx, 0.0)),
        Seg::Cubic(p(rx, ky), p(kx, ry), p(0.0, ry)),
        Seg::Cubic(p(-kx, ry), p(-rx, ky), p(-rx, 0.0)),
        Seg::Cubic(p(-rx, -ky), p(-kx, -ry), p(0.0, -ry)),
        Seg::Cubic(p(kx, -ry), p(rx, -ky), p(rx, 0.0)),
        Seg::Close,
    ];
    Path { segs }
}

#[test]
fn four_curves_round_an_ellipse_are_one() {
    let (centre, rx, ry) = ellipse_of(&round(50.0, 30.0, 40.0, 10.0)).unwrap();
    assert!((centre - Point::new(50.0, 30.0)).hypot() < 1.0e-4);
    assert!((rx - 40.0).abs() < 1.0e-3 && (ry - 10.0).abs() < 1.0e-3);
}

#[test]
fn four_curves_that_bulge_or_go_round_twice_are_not() {
    // Pulled to the corners: a rounded square.
    let mut bulging = round(50.0, 30.0, 20.0, 20.0);
    for seg in &mut bulging.segs {
        if let Seg::Cubic(a, b, _) = seg {
            for p in [a, b] {
                *p = [50.0 + (p[0] - 50.0) * 1.2, 30.0 + (p[1] - 30.0) * 1.2];
            }
        }
    }
    assert_eq!(ellipse_of(&bulging), None);
    // There and back along the upper half, twice.
    let whole = round(50.0, 30.0, 20.0, 20.0);
    let [Seg::Move(start), Seg::Cubic(a, b, top), Seg::Cubic(c, d, left), ..] = whole.segs.as_slice() else { panic!("the ellipse") };
    let there_and_back = vec![
        Seg::Move(*start),
        Seg::Cubic(*a, *b, *top),
        Seg::Cubic(*c, *d, *left),
        Seg::Cubic(*d, *c, *top),
        Seg::Cubic(*b, *a, *start),
        Seg::Close,
    ];
    assert_eq!(ellipse_of(&Path { segs: there_and_back }), None);
}

fn map() -> Map {
    Map { x: 2.0, y: 4.0, lengths: 2.0, scale: 1.0 }
}

#[test]
fn a_gradient_is_the_same_share_at_the_same_place() {
    let stops = std::sync::Arc::from([(0.0, [255, 0, 0, 255]), (1.0, [0, 0, 255, 0])]);
    let paint = mf::Paint::Linear(std::sync::Arc::new(mf::LinearPaint { start: [10.0, 0.0], end: [30.0, 20.0], stops }));
    let mut notes = Notes::default();
    let Some(Ink::Linear { normal, offset, stops }) = ink(&paint, &map(), &mut notes) else { panic!("a gradient") };
    // The share half way along is a half, wherever the map puts that point.
    let share = |x: f64, y: f64| normal.dot(Vec2::new(x * 2.0, y * 4.0)) + offset;
    assert!(share(10.0, 0.0).abs() < 1.0e-12 && (share(20.0, 10.0) - 0.5).abs() < 1.0e-12 && (share(30.0, 20.0) - 1.0).abs() < 1.0e-12);
    assert!((stops[1].1.trans - 1.0).abs() < 1.0e-12, "see-through at its end");
    assert_eq!(notes.lines().count(), 0);
    // One of no length is its last colour.
    let flat = std::sync::Arc::from([(0.0, [255, 0, 0, 255]), (1.0, [0, 0, 255, 255])]);
    let paint = mf::Paint::Linear(std::sync::Arc::new(mf::LinearPaint { start: [10.0, 0.0], end: [10.0, 0.0], stops: flat }));
    let Some(Ink::Solid(c)) = ink(&paint, &map(), &mut notes) else { panic!("a colour") };
    assert_eq!((c.rgb.r, c.rgb.b), (0, 255));
}

/// A shape has no fill that follows its outline, so a gradient by its boundary is the radial one nearest to it, as told as that one is.
#[test]
fn a_gradient_by_a_boundary_is_the_nearest_radial_one() {
    let stops: std::sync::Arc<[(f64, [u8; 4])]> = std::sync::Arc::from([(0.0, [255, 0, 0, 255]), (1.0, [0, 0, 255, 255])]);
    let nearest = mf::RadialPaint { center: [5.0, 5.0], basis: [5.0, 0.0, 0.0, 5.0], stops: stops.clone() };
    let boundary = mf::Boundary {
        points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
        colors: vec![[0, 0, 255, 255], [0, 255, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255]],
        nearest: nearest.clone(),
        center_color: [255, 0, 0, 255],
        focus: [0.5, 0.5],
        blend: Some(std::sync::Arc::from([(0.0, 0.0), (1.0, 1.0)])),
    };
    let basis = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
    let paint = mf::Paint::Boundary(std::sync::Arc::new(mf::BoundaryPaint { boundary: std::sync::Arc::new(boundary), basis }));
    assert!(shows(&paint));
    let mut told = Vec::new();
    for paint in [paint, mf::Paint::Radial(std::sync::Arc::new(nearest))] {
        let mut notes = Notes::default();
        let Some(Ink::Radial { stops: made }) = ink(&paint, &map(), &mut notes) else { panic!("a radial gradient") };
        assert_eq!(made.iter().map(|(at, c)| (*at, c.rgb.r, c.rgb.b)).collect::<Vec<_>>(), [(0.0, 255, 0), (1.0, 0, 255)]);
        told.push(notes.lines().collect::<Vec<_>>());
    }
    assert_eq!((told[0].len(), &told[0]), (1, &told[1]));
}

#[test]
fn a_line_is_as_wide_as_the_smaller_way_makes_it_and_its_gradient_is_one_colour() {
    let stops = std::sync::Arc::from([(0.0, [0, 255, 0, 255]), (1.0, [0, 0, 255, 255])]);
    let stroke = mf::Stroke {
        paint: mf::Paint::Linear(std::sync::Arc::new(mf::LinearPaint { start: [0.0, 0.0], end: [1.0, 0.0], stops })),
        width: 3.0,
        cap: mf::Cap::Butt,
        join: mf::Join::Miter,
        miter_limit: 10.0,
        dashes: vec![9.0, 3.0, 3.0, 3.0],
        dash_offset: 0.0,
        dash_caps_inside: false,
    };
    let mut notes = Notes::default();
    let made = line(&stroke, 2, &map(), &mut notes).unwrap();
    // In widths a mark of 3 and three of 1, flat: the nearest of the program's own with four entries is a short dash and a dot.
    assert_eq!((made.width, made.cap, made.pattern), (6.0, 1, 11));
    assert!(matches!(made.ink, Ink::Solid(c) if c.rgb.g == 255));
    assert_eq!(
        notes.lines().collect::<Vec<_>>(),
        ["some dashed lines use the nearest dash pattern (1)", "a line with a gradient has its first color (1)"]
    );
}
