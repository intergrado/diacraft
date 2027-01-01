//! The parts in front of a figure: every line of the table finds what it names and hides something, and a cut leaves of an outline what is seen of it and no more.

use std::collections::BTreeSet;

use diacraft_doc::{Cell, Sheet};
use kurbo::Ellipse;

use super::*;
use crate::stencil::meta::Units;
use crate::stencil::{MASTER_SHAPE_ID, build_master_in, find_any, flagged_section, length_formula};

/// The part column of a figure that the master's own shape draws.
const ITSELF: &str = "-";

/// How near an edge a place is on it, in shares of the box: a body goes round a curve in short straight lines.
const NEAR_AN_EDGE: f64 = 5.0e-4;

fn built(id: &str) -> Shape {
    let master = build_master_in(find_any(id).unwrap_or_else(|| panic!("no master {id}")), 1, Units::Us);
    Shape::clone(master.shapes.get(0).unwrap())
}

/// A rectangle in shares of the box, closed.
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    let mut path = BezPath::new();
    path.move_to((x0, y0));
    for to in [(x1, y0), (x1, y1), (x0, y1), (x0, y0)] {
        path.line_to(to);
    }
    path
}

fn layer(run: BezPath) -> Layer {
    Layer { rank: 0, part: ITSELF, section: 0, runs: vec![run] }
}

/// The places of a run, to three decimals.
fn places(run: &[PathSeg]) -> Vec<(f64, f64)> {
    let near = |p: Point| ((p.x * 1.0e3).round() / 1.0e3, (p.y * 1.0e3).round() / 1.0e3);
    run.first().map(|side| near(side.start())).into_iter().chain(run.iter().map(|side| near(side.end()))).collect()
}

fn seen(back: BezPath, fronts: Vec<BezPath>) -> Option<Vec<Vec<(f64, f64)>>> {
    let fronts: Vec<Layer> = fronts.into_iter().map(layer).collect();
    seen_of(&[back], &fronts).map(|runs| runs.iter().map(|run| places(run)).collect())
}

/// Whether a run comes back to its start: a cut leaves open ones.
fn is_whole(run: &BezPath) -> bool {
    let ends = run.segments().next().zip(run.segments().last());
    ends.is_some_and(|(first, last)| first.start().distance(last.end()) < NEAR_AN_EDGE)
}

/// The edges that a part in front hides are asked on the page (`integration-tests/crates/engine/it/stencil/solid_bodies/hidden_edges.rs`): a built master holds the cut outlines.
#[test]
fn every_line_of_the_table_names_a_figure_with_a_whole_part_in_front_of_a_cut_one() {
    let (mut named, mut last) = (BTreeSet::new(), "");
    for figure in figures() {
        let Figure { master, part, order } = figure;
        assert!(last <= master, "the lines are in the order of the ids: {master} after {last}");
        last = master;
        assert!(named.insert((master, part)), "{master} has two lines for {part}");
        let mut shape = built(master);
        let layers = layers_of(figure, &mut shape).unwrap_or_else(|| panic!("{master}: {order:?} is not all there"));
        assert!(layers.last().unwrap().runs.iter().all(is_whole), "{master}: nothing lies in front of the last part");
        let cut: Vec<_> = layers.iter().filter(|layer| !layer.runs.iter().all(is_whole)).collect();
        assert!(!cut.is_empty(), "{master}: no part is hidden");
        for layer in &cut {
            assert_eq!(layer.part, part, "{master}: a part of another shape lies in front alone");
        }
        let host = part_of(&mut shape, part).unwrap();
        for layer in layers.iter().filter(|layer| layer.part == part) {
            let flags = ["NoFill", "NoLine"].map(|name| number(&section_at(&host.sheet, layer.section).unwrap().cells, name));
            assert_eq!(flags, [Some(1.0), Some(0.0)], "{master}: the outline {} is a line alone, and the body a section of its own", layer.section);
        }
    }
}

/// Whether `at` is on none of `sides`.
fn is_far(mut sides: impl Iterator<Item = PathSeg>, at: Point) -> bool {
    sides.all(|side| side.nearest(at, 1.0e-9).distance_sq > NEAR_AN_EDGE * NEAR_AN_EDGE)
}

/// Whether `at` lies inside the closed `run`, and not on its edge.
fn is_inside(run: &BezPath, at: Point) -> bool {
    straight(run).contains(at) && is_far(run.segments(), at)
}

/// Two fills that meet leave a hair between them, in which the paper or a shadow shows: no line is there to cover it any more.
#[test]
fn no_edge_of_a_fill_lies_inside_a_part_of_the_figure() {
    for figure in figures() {
        let mut shape = built(figure.master);
        let layers = layers_of(figure, &mut shape).unwrap();
        let mut filled = 0;
        for name in [figure.part, "Body"] {
            let Some(host) = part_of(&mut shape, name) else { continue };
            for section in
                host.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && number(&section.cells, "NoFill") != Some(1.0))
            {
                filled += 1;
                let runs = outline(section).unwrap_or_else(|| panic!("{}: section {:?} is no outline in shares", figure.master, section.ix));
                for side in runs.iter().flat_map(BezPath::segments) {
                    for at in (1..40).map(|step| side.eval(f64::from(step) / 40.0)) {
                        let part = layers.iter().find(|layer| layer.runs.iter().any(|run| is_whole(run) && is_inside(run, at)));
                        assert!(
                            part.is_none(),
                            "{}: the fill of section {:?} ends inside the part {} at {at:?}",
                            figure.master,
                            section.ix,
                            part.unwrap().section
                        );
                    }
                }
            }
        }
        assert!(filled > 0, "{} has no fill", figure.master);
    }
}

#[test]
fn no_edge_of_a_part_behind_runs_through_a_part_in_front() {
    for figure in figures() {
        let layers = layers_of(figure, &mut built(figure.master)).unwrap();
        for layer in &layers {
            let whole = || in_front_of(&layers, layer).iter().flat_map(|front| &front.runs).filter(|run| is_whole(run));
            for at in layer.runs.iter().flat_map(BezPath::segments).flat_map(|side| (1..40).map(move |step| side.eval(f64::from(step) / 40.0))) {
                let is_under = whole().any(|front| is_inside(front, at));
                assert!(!is_under, "{}: the outline {} runs through a part in front at {at:?}", figure.master, layer.section);
            }
        }
    }
}

#[test]
fn a_card_in_front_hides_the_corner_of_the_card_behind_it() {
    let cut = seen(rect(0.0, 0.3, 0.7, 1.0), vec![rect(0.3, 0.0, 1.0, 0.7)]).unwrap();
    assert_eq!(
        cut,
        [vec![(0.7, 0.7), (0.7, 1.0), (0.0, 1.0), (0.0, 0.3), (0.3, 0.3)]],
        "one line round what is seen, though the outline begins in the middle of it"
    );
}

#[test]
fn a_part_across_the_middle_leaves_two_lines_and_a_part_that_covers_all_leaves_none() {
    let cut = seen(rect(0.0, 0.4, 1.0, 0.6), vec![rect(0.4, 0.0, 0.5, 1.0)]).unwrap();
    assert_eq!(cut, [vec![(0.4, 0.6), (0.0, 0.6), (0.0, 0.4), (0.4, 0.4)], vec![(0.5, 0.4), (1.0, 0.4), (1.0, 0.6), (0.5, 0.6)]]);
    assert_eq!(seen(rect(0.4, 0.4, 0.6, 0.6), vec![rect(0.0, 0.0, 1.0, 1.0)]), Some(Vec::new()));
}

#[test]
fn an_edge_that_two_parts_share_is_drawn_by_the_one_in_front_alone_and_a_part_apart_hides_nothing() {
    let beside = seen(rect(0.0, 0.0, 0.5, 1.0), vec![rect(0.5, 0.0, 1.0, 1.0)]).unwrap();
    assert_eq!(beside, [vec![(0.5, 1.0), (0.0, 1.0), (0.0, 0.0), (0.5, 0.0)]], "side by side");
    let below = seen(rect(0.0, 0.0, 1.0, 1.0), vec![rect(0.2, 0.0, 0.6, 0.5)]).unwrap();
    assert_eq!(
        below,
        [vec![(0.6, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (0.2, 0.0)]],
        "the front stands on the lower edge of the back"
    );
    assert_eq!(seen(rect(0.0, 0.0, 0.4, 1.0), vec![rect(0.5, 0.0, 1.0, 1.0)]), None, "apart");
}

#[test]
fn the_pieces_of_two_fronts_are_both_taken_out() {
    let cut = seen(rect(0.2, 0.0, 1.0, 1.0), vec![rect(0.0, 0.6, 0.4, 0.8), rect(0.0, 0.2, 0.4, 0.4)]).unwrap();
    let round = vec![(0.2, 0.2), (0.2, 0.0), (1.0, 0.0), (1.0, 1.0), (0.2, 1.0), (0.2, 0.8)];
    assert_eq!(cut, [round, vec![(0.2, 0.6), (0.2, 0.4)]], "the way round the three free sides, and the piece between the fronts");
}

#[test]
fn a_cut_close_to_the_end_of_a_side_stands_on_the_edge_all_the_same() {
    let hair = 0.002;
    let cut = seen(rect(0.0, 0.0, 1.0, 1.0), vec![rect(1.0 - hair, -1.0, 2.0, 0.5)]).unwrap();
    assert_eq!(cut, [vec![(1.0, 0.5), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0 - hair, 0.0)]]);
}

/// The arcs are `kurbo`'s own, but for the last digit of the maths library behind them: an oval that is wide, one that is high, a circle, and a small one of the fewest arcs.
#[test]
fn an_oval_has_the_arcs_that_kurbo_makes_of_an_ellipse() {
    for (half, arcs) in [((0.44, 0.39), 7), ((0.26, 0.3), 6), ((0.25, 0.25), 6), ((0.02, 0.01), 4)] {
        let (made, held) = (oval(Point::new(0.5, 0.4), Vec2::from(half)), Ellipse::new((0.5, 0.4), half, 0.0).to_path(NEAR));
        assert_eq!((made.segments().count(), held.segments().count()), (arcs, arcs), "{half:?}");
        for (one, other) in made.segments().zip(held.segments()) {
            let places = |side: PathSeg| (0..=4).map(move |step| side.eval(f64::from(step) / 4.0));
            assert!(places(one).zip(places(other)).all(|(a, b)| a.distance(b) < 1.0e-12), "{half:?}: {one:?} and {other:?}");
        }
    }
}

/// The lines of a round part stay curves.
#[test]
fn an_oval_behind_another_keeps_its_curve() {
    let oval = |x: f64, y: f64| oval(Point::new(x, y), Vec2::new(0.4, 0.3));
    let cut = seen_of(&[oval(0.6, 0.3)], &[layer(oval(0.4, 0.6))]).unwrap();
    assert_eq!(cut.len(), 1);
    assert!(cut[0].iter().all(|side| matches!(side, PathSeg::Cubic(_))));
    for end in [cut[0].first().unwrap().start(), cut[0].last().unwrap().end()] {
        let off = ((end.x - 0.4) / 0.4).hypot((end.y - 0.6) / 0.3) - 1.0;
        assert!(off.abs() < 4.0e-5, "it ends on the front oval: {end:?}");
    }
    for side in &cut[0] {
        let at = side.eval(0.5);
        assert!((((at.x - 0.6) / 0.4).hypot((at.y - 0.3) / 0.3) - 1.0).abs() < 1.0e-3, "on its own oval: {at:?}");
    }
}

/// The faces of one block share their edges, and each keeps its own: a rounding by hand turns the corners of each face.
#[test]
fn parts_with_a_comma_between_them_hide_nothing_of_each_other() {
    let figure = Figure { master: "", part: ITSELF, order: "1,2 4" };
    let layers = layers_of(figure, &mut built("directional-map-3d.factory")).unwrap();
    let sections = |of: &[Layer]| of.iter().map(|layer| layer.section).collect::<Vec<_>>();
    assert_eq!(sections(&layers), [1, 2, 4]);
    assert_eq!(
        layers.iter().map(|layer| sections(in_front_of(&layers, layer))).collect::<Vec<_>>(),
        [vec![4], vec![4], vec![]],
        "the chimney alone lies in front of the roof and the side"
    );
}

#[test]
fn a_cut_outline_takes_the_place_of_the_whole_one_and_keeps_what_hides_it() {
    let side = |of: &str, k: f64| length_formula(&format!("{of}*{k}"), k);
    let made = |ix: u32, x0: f64, y0: f64| {
        let mut section = flagged_section(ix, true);
        for (at, (kind, x, y)) in
            (1..).zip([("MoveTo", x0, y0), ("LineTo", x0 + 0.5, y0), ("LineTo", x0 + 0.5, y0 + 0.5), ("LineTo", x0, y0 + 0.5), ("LineTo", x0, y0)])
        {
            section.rows.push(row(at, Some(kind), vec![("X", side("Width", x)), ("Y", side("Height", y))]));
        }
        section
    };
    let mut back = made(0, 0.1, 0.4);
    put(&mut back.cells, "NoShow", Cell::with_formula("User.One=1", None));
    let mut sheet = Sheet::default();
    sheet.push_section(Arc::new(back));
    sheet.push_section(Arc::new(made(1, 0.3, 0.2)));
    let mut shape = Shape { sheet: Arc::new(sheet), ..Shape::new(MASTER_SHAPE_ID) };
    let layers = layers_of(Figure { master: "", part: ITSELF, order: "0 1" }, &mut shape).unwrap();
    cut(&seen_of(&layers[0].runs, &layers[1..]).unwrap(), 0, &mut shape);
    assert_eq!(shape.sheet.sections.len(), 2);
    for end in ["BeginArrow", "EndArrow"] {
        assert_eq!(shape.sheet.cell(end).and_then(|cell| cell.formula.text()), Some("GUARD(0)"), "a mark would stand at each cut");
    }
    let held = section_at(&shape.sheet, 0).unwrap();
    assert_eq!(["NoFill", "NoLine"].map(|name| number(&held.cells, name)), [Some(1.0), Some(0.0)]);
    assert_eq!(held.cells.get("NoShow").and_then(|cell| cell.formula.text()), Some("User.One=1"));
    let kinds: Vec<_> = held.rows.iter().map(|row| (row.ix, row.row_type.as_deref().unwrap())).collect();
    assert_eq!(kinds, [(Some(1), "RelMoveTo"), (Some(2), "RelLineTo"), (Some(3), "RelLineTo"), (Some(4), "RelLineTo"), (Some(5), "RelLineTo")]);
    let at = |ix: usize| ["X", "Y"].map(|name| number(&held.rows.get(ix).unwrap().cells, name).unwrap());
    assert_eq!([at(0), at(4)], [[0.6, 0.7], [0.3, 0.4]], "the cuts stand on the edge of the front");
    // An outline of which nothing is seen is hidden: a section with no row draws nothing.
    cut(&[], 1, &mut shape);
    let gone = section_at(&shape.sheet, 1).unwrap();
    assert_eq!((gone.rows.len(), number(&gone.cells, "NoShow")), (0, Some(1.0)));
}

#[test]
fn a_master_that_the_table_does_not_name_keeps_its_lines() {
    let spec = find_any("rectangle").unwrap();
    let mut shape = built(spec.id);
    let before = shape.clone();
    assert!(!hide(spec, &mut shape));
    assert_eq!(shape, before);
}
