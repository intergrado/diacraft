use super::*;
use diacraft_render::{Gradient, GradientKind, GradientStop};
use kurbo::{Cap, PathEl, Point};

fn gradient() -> Paint {
    Paint::Gradient(Gradient {
        kind: GradientKind::Linear { start: Point::new(0.0, 0.0), end: Point::new(1.0, 0.0) },
        stops: vec![
            GradientStop { offset: 0.0, color: Rgba { r: 255, g: 0, b: 0, a: 255 } },
            GradientStop { offset: 1.0, color: Rgba { r: 0, g: 0, b: 255, a: 255 } },
        ],
    })
}

#[test]
fn an_empty_path_leaves_no_gradient_in_the_file() {
    let mut target = SvgTarget::new(Affine::IDENTITY, (10.0, 10.0), TextMode::AsText, 1_000_000);
    target.fill(&BezPath::new(), &gradient(), false);
    target.stroke(&BezPath::new(), &Stroke::new(1.0), &gradient());
    let (svg, ..) = target.finish_with(None, None).expect("a file");
    assert!(!svg.contains("linearGradient"), "{svg}");
}

/// A closed piece of one point, a curve whose points are all one, and two lines onto their own start.
fn nowhere() -> Vec<PathEl> {
    let p = Point::new;
    vec![
        PathEl::MoveTo(p(2.0, 8.0)),
        PathEl::ClosePath,
        PathEl::MoveTo(p(4.0, 8.0)),
        PathEl::CurveTo(p(4.0, 8.0), p(4.0, 8.0), p(4.0, 8.0)),
        PathEl::MoveTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
        PathEl::LineTo(p(6.0, 8.0)),
    ]
}

/// A closed triangle, then, after its `ClosePath` and with no `MoveTo`, a line back onto its start, then the pieces that go nowhere.
fn with_pieces() -> BezPath {
    let mut elements = drawn();
    elements.push(PathEl::LineTo(Point::new(1.0, 1.0)));
    elements.extend(nowhere());
    BezPath::from_vec(elements)
}

fn drawn() -> Vec<PathEl> {
    let p = Point::new;
    vec![PathEl::MoveTo(p(1.0, 1.0)), PathEl::LineTo(p(5.0, 1.0)), PathEl::LineTo(p(5.0, 4.0)), PathEl::ClosePath]
}

/// The file of a round stroke of `path`, inside a blur if `blurred`.
fn stroked(path: &BezPath, blurred: bool) -> String {
    let mut target = SvgTarget::new(Affine::IDENTITY, (10.0, 10.0), TextMode::AsText, 1_000_000);
    let pen = Stroke::new(1.0).with_caps(Cap::Round);
    let black = Paint::Solid(Rgba { r: 0, g: 0, b: 0, a: 255 });
    if blurred {
        target.push_blur(0.5);
    }
    target.stroke(path, &pen, &black);
    if blurred {
        target.pop_blur();
    }
    target.finish_with(None, None).expect("a file").0
}

#[test]
fn a_stroke_writes_no_piece_of_no_length_and_its_blur_box_does_not_grow() {
    for blurred in [false, true] {
        let only = stroked(&BezPath::from_vec(nowhere()), blurred);
        assert!(!only.contains("<path"), "a dot: {only}");
        assert_eq!(stroked(&with_pieces(), blurred), stroked(&BezPath::from_vec(drawn()), blurred), "blurred {blurred}");
    }
}
