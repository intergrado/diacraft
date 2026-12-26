use kurbo::{BezPath, Circle, Rect, Stroke};

use super::*;

fn path(points: &[(f64, f64)]) -> BezPath {
    let mut out = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 {
            out.move_to(*p);
        } else {
            out.line_to(*p);
        }
    }
    out.close_path();
    out
}

#[test]
fn a_rectangle_on_the_axes_is_one_and_no_other_outline_is() {
    let want = Some(Rect::new(1.0, 2.0, 5.0, 9.0));
    assert_eq!(rectangle(&path(&[(1.0, 2.0), (5.0, 2.0), (5.0, 9.0), (1.0, 9.0)])), want);
    assert_eq!(rectangle(&path(&[(5.0, 9.0), (5.0, 2.0), (1.0, 2.0), (1.0, 9.0), (5.0, 9.0)])), want);
    assert_eq!(rectangle(&path(&[(1.0, 2.0), (5.0, 3.0), (5.0, 9.0), (1.0, 9.0)])), None, "a slanted side");
    assert_eq!(rectangle(&path(&[(1.0, 2.0), (5.0, 2.0), (1.0, 9.0), (5.0, 9.0)])), None, "crossed");
    assert_eq!(rectangle(&path(&[(1.0, 2.0), (5.0, 2.0), (5.0, 9.0)])), None, "a triangle");
    assert_eq!(rectangle(&Circle::new((0.0, 0.0), 4.0).to_path(0.1)), None);
}

#[test]
fn rectangles_cut_each_other_into_one() {
    let a = path(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
    let b = path(&[(5.0, 5.0), (20.0, 5.0), (20.0, 20.0), (5.0, 20.0)]);
    let cut = Cutter::default().cut_of(&[(a.clone(), false), (b, false)]).unwrap();
    assert!(matches!(cut, Cut::Box(r) if r == Rect::new(5.0, 5.0, 10.0, 10.0)), "{cut:?}");
    let far = path(&[(30.0, 30.0), (40.0, 30.0), (40.0, 40.0), (30.0, 40.0)]);
    assert!(matches!(Cutter::default().cut_of(&[(a, false), (far, false)]).unwrap(), Cut::Nothing));
    assert!(matches!(Cutter::default().cut_of(&[(BezPath::new(), false)]).unwrap(), Cut::Nothing), "an empty part cuts all away");
    assert!(matches!(Cutter::default().cut_of(&[]).unwrap(), Cut::Free));
}

#[test]
fn a_round_clip_cuts_a_fill_and_a_line_to_it() {
    let round = Circle::new((0.0, 0.0), 100.0).to_path(0.01);
    let square = path(&[(-200.0, -200.0), (200.0, -200.0), (200.0, 200.0), (-200.0, 200.0)]);
    let mut cutter = Cutter::default();
    let Cut::Outline(outline) = cutter.cut_of(&[(round, false), (square.clone(), false)]).unwrap() else { panic!("an outline") };
    let fill = cutter.fill(&square, false, &outline).unwrap();
    let within = fill.bounding_box();
    assert!((within.width() - 200.0).abs() < 0.5 && (within.height() - 200.0).abs() < 0.5, "{within:?}");
    assert!(fill.winding((90.0, 90.0).into()) == 0, "outside the circle");

    let mut line = BezPath::new();
    line.move_to((-200.0, 0.0));
    line.line_to((200.0, 0.0));
    let cut = cutter.line(&line, &Stroke::new(10.0), &outline).unwrap();
    let within = cut.bounding_box();
    assert!((within.x0 + 100.0).abs() < 0.5 && (within.x1 - 100.0).abs() < 0.5, "{within:?}");
    assert!((within.height() - 10.0).abs() < 0.5, "{within:?}");
    assert!(cut.winding((0.0, 2.0).into()) != 0);
}

#[test]
fn past_the_cap_a_clip_is_refused_in_words() {
    let round = Circle::new((0.0, 0.0), 100.0).to_path(0.01);
    let outline = Outline { path: round.clone(), rule: craft_geom::FillRule::NonZero };
    let mut cutter = Cutter { cuts: MAX_CLIP_CUTS, elements: 0 };
    let why = cutter.fill(&round, false, &outline).unwrap_err();
    assert!(matches!(&why, ExportError::TooLarge(words) if words == "the WMF picture has too many clipped shapes"), "{why:?}");
    let mut cutter = Cutter { cuts: 0, elements: MAX_CLIP_ELEMENTS };
    assert!(cutter.fill(&round, false, &outline).is_err());
}
