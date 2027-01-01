//! The runs of a figure on rows of constant numbers: what a rounding cuts away of a path, and where another path stands beside it.

use super::*;

/// The runs that `rows` draw in the frame they are given in.
fn runs(rows: &[GeomRow]) -> Vec<Run> {
    Run::of_rows(rows, Size::new(4.0, 3.0), Affine::IDENTITY, &mut WorkLeft::new()).expect("there is work left")
}

/// A path of straight lines through `points`.
fn lines(points: &[(f64, f64)]) -> Run {
    let rows: Vec<GeomRow> =
        points.iter().enumerate().map(|(i, &(x, y))| if i == 0 { GeomRow::MoveTo { x, y } } else { GeomRow::LineTo { x, y } }).collect();
    let mut all = runs(&rows);
    assert_eq!(all.len(), 1, "one run");
    all.remove(0)
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Run {
    lines(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1), (x0, y0)])
}

fn circle(x: f64, y: f64, r: f64) -> Run {
    runs(&[GeomRow::Ellipse { x, y, first_x: x + r, first_y: y, second_x: x, second_y: y + r }]).remove(0)
}

fn is_cut(run: &Run, other: &Run) -> bool {
    run.is_cut_at(other, run.reach_in_a_shape(other), &mut WorkLeft::new()).expect("there is work left")
}

fn touch(run: &Run, other: &Run) -> bool {
    run.touches(other, &mut WorkLeft::new()).expect("there is work left")
}

/// The greatest `rndg` of the theme part `bytes`, in EMU.
fn widest_of(bytes: &[u8]) -> f64 {
    let text = String::from_utf8_lossy(bytes);
    let radii = text.split("rndg=\"").skip(1).filter_map(|rest| rest.split('"').next()).filter_map(|n| n.parse::<f64>().ok());
    radii.fold(0.0, f64::max)
}

#[test]
fn no_theme_and_no_scheme_rounds_wider_than_the_radius_the_figures_are_measured_with() {
    let themes = crate::theme::catalogue().iter().map(|theme| widest_of(&theme.theme("theme1.xml").bytes));
    let schemes = crate::theme::offered_schemes().iter().map(|scheme| widest_of(scheme.part_bytes()));
    let widest = themes.chain(schemes).fold(0.0, f64::max) / 914_400.0;
    assert!((widest - WIDEST).abs() < 1.0e-9, "the widest radius of the themes and schemes is {widest} in");
}

#[test]
fn a_rectangle_is_cut_at_its_four_corners_as_far_as_the_radius() {
    let cuts = rect(0.0, 0.0, 4.0, 3.0).cuts;
    assert_eq!(cuts.len(), 4);
    for [before, corner, after] in cuts {
        assert!((before.distance(corner) - WIDEST).abs() < 1.0e-9 && (after.distance(corner) - WIDEST).abs() < 1.0e-9, "{before} {corner} {after}");
    }
}

#[test]
fn a_cut_is_half_of_a_short_side_at_most_and_one_too_small_to_see_is_none() {
    let cuts = rect(0.0, 0.0, 0.1, 3.0).cuts;
    assert_eq!(cuts.len(), 4);
    assert!(cuts.iter().all(|[before, corner, after]| before.distance(*corner) <= 0.05 + 1.0e-9 && after.distance(*corner) <= 0.05 + 1.0e-9));
    assert!(rect(0.0, 0.0, 0.01, 0.01).cuts.is_empty(), "a square of a hundredth of an inch");
}

#[test]
fn an_open_path_is_cut_at_its_inner_corners_and_a_straight_one_nowhere() {
    assert_eq!(lines(&[(0.0, 2.0), (0.0, 0.0), (3.0, 0.0)]).cuts.len(), 1);
    assert!(lines(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]).cuts.is_empty(), "two segments in one line");
}

#[test]
fn an_open_arrowhead_whose_ends_are_close_in_a_small_figure_is_cut_at_its_tip() {
    // Drawn at 1:50: the ends stand 0.04 in apart in the shape and less than a thousandth of an inch on the page.
    let head = [GeomRow::MoveTo { x: 17.0, y: 0.22 }, GeomRow::LineTo { x: 18.0, y: 0.2 }, GeomRow::LineTo { x: 17.0, y: 0.18 }];
    let line = [GeomRow::MoveTo { x: 1.0, y: 0.2 }, GeomRow::LineTo { x: 18.0, y: 0.2 }];
    let small =
        |rows: &[GeomRow]| Run::of_rows(rows, Size::new(19.0, 1.0), Affine::scale(0.02), &mut WorkLeft::new()).expect("there is work left").remove(0);
    let (head, line) = (small(&head), small(&line));
    assert_eq!(head.cuts.len(), 1, "an open path has a corner at its tip alone");
    assert!(head.is_open_corner());
    assert!(is_cut(&head, &line), "the line that ends at the tip");
}

#[test]
fn a_dot_at_the_tip_of_an_arrowhead_stands_there_and_a_line_of_no_length_paints_nothing() {
    let head = lines(&[(0.77, 0.38), (0.62, 0.29), (0.77, 0.23)]);
    let dot = lines(&[(0.6198, 0.29), (0.6202, 0.29)]);
    assert!(is_cut(&head, &dot), "the rounded tip leaves the dot by itself");
    assert!(!is_cut(&head, &lines(&[(0.9, 0.29), (0.9004, 0.29)])), "a dot beside the arrowhead");
    assert!(!dot.has_corner() && dot.cuts.is_empty(), "a dot has no corner of its own");
    assert!(runs(&[GeomRow::MoveTo { x: 1.0, y: 1.0 }, GeomRow::LineTo { x: 1.0, y: 1.0 }]).is_empty(), "a line of no length");
}

#[test]
fn a_path_with_an_arc_is_cut_at_each_of_its_corners_as_the_renderer_rounds_it() {
    let half_round = runs(&[
        GeomRow::MoveTo { x: 0.0, y: 0.0 },
        GeomRow::LineTo { x: 4.0, y: 0.0 },
        GeomRow::LineTo { x: 4.0, y: 1.0 },
        GeomRow::ArcTo { x: 0.0, y: 0.0, bow: 0.5 },
    ])
    .remove(0);
    assert_eq!(half_round.cuts.len(), 3, "{:?}", half_round.cuts);
    assert!(is_cut(&half_round, &lines(&[(0.1, 0.0), (0.1, -1.0)])), "a line that stands beside the corner of the arc and the lower side");
    assert!(half_round.has_corner());
    // An arc that runs on from its line leaves no corner there.
    let capped = runs(&[
        GeomRow::MoveTo { x: 0.0, y: 0.0 },
        GeomRow::LineTo { x: 4.0, y: 0.0 },
        GeomRow::ArcTo { x: 4.0, y: 1.0, bow: 0.5 },
        GeomRow::LineTo { x: 0.0, y: 1.0 },
        GeomRow::LineTo { x: 0.0, y: 0.0 },
    ])
    .remove(0);
    assert_eq!(capped.cuts.len(), 2, "{:?}", capped.cuts);
    assert!(!is_cut(&capped, &lines(&[(4.0, 0.0), (4.0, -1.0)])) && is_cut(&capped, &lines(&[(0.0, 0.0), (0.0, -1.0)])));
}

#[test]
fn a_path_is_cut_at_another_that_stands_beside_its_corner_and_not_at_one_in_the_middle_of_its_side() {
    let body = rect(0.0, 0.0, 4.0, 2.0);
    assert!(is_cut(&body, &rect(0.0, 2.0, 1.5, 2.5)), "a tab at the end of the side");
    assert!(is_cut(&body, &lines(&[(0.1, 2.0), (0.1, 3.0)])), "a line that ends a tenth of an inch from the corner");
    assert!(!is_cut(&body, &lines(&[(0.5, 2.0), (0.5, 3.0)])), "a line that ends half an inch from the corner");
    assert!(!is_cut(&body, &rect(1.0, 2.0, 2.0, 2.5)), "a tab in the middle of the side: the body keeps its corners");
    assert!(is_cut(&rect(1.0, 2.0, 2.0, 2.5), &body), "and the tab stands on the body with two of its own");
    assert!(!is_cut(&body, &rect(0.05, 0.05, 3.95, 1.95)), "a frame inside the corner meets none of its sides");
}

/// The edges of a line that is drawn as an area are rounded by one radius each, which leaves a wedge at every corner of it.
#[test]
fn the_two_edges_of_a_band_as_narrow_as_a_line_meet_and_those_of_a_wider_one_do_not() {
    let body = || rect(0.0, 0.0, 4.0, 2.0);
    let inside = |by: f64| rect(by, by, 4.0 - by, 2.0 - by);
    assert!(!is_cut(&body(), &inside(0.06)), "two outlines, one in the other");
    assert!(!is_cut(&body().into_band(), &inside(0.06)) && !is_cut(&body(), &inside(0.06).into_band()), "one of them is no edge of a band");
    let bands = |by: f64| (body().into_band(), inside(by).into_band());
    for (by, meet) in [(0.01, true), (0.06, true), (0.083, true), (0.084, false), (0.25, false)] {
        let (outer, inner) = bands(by);
        assert_eq!((is_cut(&outer, &inner), is_cut(&inner, &outer)), (meet, meet), "a band {by} in wide");
    }
}

#[test]
fn two_paths_touch_where_a_side_of_one_lies_on_the_other_or_they_cross() {
    assert!(touch(&rect(0.0, 0.0, 2.0, 1.0), &rect(2.0, 0.0, 4.0, 1.0)), "a side of one lies on the other");
    assert!(touch(&rect(0.0, 0.0, 2.0, 2.0), &rect(1.0, 1.0, 3.0, 3.0)), "their sides cross");
    assert!(touch(&rect(0.0, 0.0, 4.0, 1.0), &circle(2.0, 2.0, 1.0)), "a circle stands on a rectangle");
    assert!(!touch(&rect(0.0, 0.0, 1.0, 1.0), &rect(2.0, 0.0, 3.0, 1.0)), "apart");
    assert!(!touch(&rect(0.0, 0.0, 4.0, 3.0), &rect(1.0, 1.0, 3.0, 2.0)), "one stands inside the other and meets none of its sides");
}

#[test]
fn one_outline_drawn_twice_is_told_from_two_paths_that_meet() {
    let twice = |a: &Run, b: &Run| a.is_outline_of(b, &mut WorkLeft::new()).unwrap();
    assert!(twice(&rect(0.0, 0.0, 4.0, 3.0), &lines(&[(4.0, 3.0), (0.0, 3.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0)])), "from another corner");
    assert!(!twice(&rect(0.0, 0.0, 4.0, 3.0), &lines(&[(0.0, 3.0), (0.0, 0.0), (4.0, 0.0), (4.0, 3.0)])), "three of its sides");
}

#[test]
fn an_open_path_with_a_corner_is_told_from_a_closed_one() {
    assert!(lines(&[(0.0, 2.0), (0.0, 0.0), (3.0, 0.0)]).is_open_corner());
    assert!(!rect(0.0, 0.0, 4.0, 3.0).is_open_corner());
    assert!(!lines(&[(0.0, 0.0), (4.0, 3.0)]).is_open_corner());
    assert!(!circle(2.0, 2.0, 1.0).has_corner());
}

#[test]
fn a_figure_past_what_a_command_measures_gives_no_runs() {
    let mut left = WorkLeft::new();
    assert!(left.charge(usize::MAX).is_none());
    assert!(left.hold(usize::MAX).is_none());
    let mut spent = WorkLeft::new();
    while spent.charge(1_000_000).is_some() {}
    while spent.charge(1).is_some() {}
    assert!(Run::of_rows(&[GeomRow::MoveTo { x: 0.0, y: 0.0 }], Size::new(1.0, 1.0), Affine::IDENTITY, &mut spent).is_none());
}

#[test]
fn a_curve_of_any_size_takes_few_steps_and_one_that_no_page_holds_is_its_chord() {
    for (size, most) in [(1.0, 1_000), (1.0e5, 10_000), (1.0e300, 1_000), (f64::INFINITY, 1_000)] {
        let points: usize = runs(&[
            GeomRow::MoveTo { x: 0.0, y: 0.0 },
            GeomRow::RelCubBezTo { x: 1.0, y: 0.0, c1_x: 0.0, c1_y: 1.0, c2_x: 1.0, c2_y: 1.0 },
            GeomRow::RelCubBezTo { x: 0.0, y: 0.0, c1_x: size, c1_y: -size, c2_x: 0.0, c2_y: -size },
        ])
        .iter()
        .map(|run| run.points.len())
        .sum();
        assert!(points <= most, "{points} points for a curve of {size}");
    }
}
