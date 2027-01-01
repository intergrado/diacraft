//! Which line patterns are a dash, and the marks and gaps they stand for.

use diacraft_color::Rgba;
use kurbo::{Circle, Rect, Shape as _};

use super::super::tests::tile;
use super::*;

/// A part that strokes the level lines `marks` (each from and to, in the tile's units) at the height `y`.
fn lines(y: f64, marks: &[(f64, f64)]) -> Part {
    let mut stroke = BezPath::new();
    for &(a, b) in marks {
        stroke.move_to((a, y));
        stroke.line_to((b, y));
    }
    Part { fill: BezPath::new(), fill_colour: None, stroke, stroke_colour: Some(Rgba::BLACK), weight: 0.01, cap: 0 }
}

/// A part that fills the box from `a` to `b` in `colour`.
fn cover_of(colour: Rgba, (a, b): (f64, f64)) -> Part {
    let fill = Rect::new(a, -1.0, b, 2.0).to_path(0.1);
    Part { fill, fill_colour: Some(colour), stroke: BezPath::new(), stroke_colour: None, weight: 0.0, cap: 0 }
}

/// A part that fills discs of the radius `radius` round the places `middles`.
fn discs(radius: f64, middles: &[(f64, f64)]) -> Part {
    let mut fill = BezPath::new();
    middles.iter().for_each(|&middle| fill.extend(Circle::new(middle, radius).to_path(1.0e-4)));
    Part { fill, fill_colour: Some(Rgba::BLACK), stroke: BezPath::new(), stroke_colour: None, weight: 0.0, cap: 0 }
}

/// The marks and gaps of a tile 10 long and 1 high that holds `parts`, in hundredths of its length.
fn list(parts: Vec<Part>, along: Along) -> Option<Vec<f64>> {
    let mut t = tile(10.0, 1.0);
    t.parts = parts;
    shares(&t, along).map(|list| list.into_iter().map(|n| (n * 100.0).round()).collect())
}

#[test]
fn level_marks_in_the_middle_are_a_dash_that_starts_with_a_mark() {
    assert_eq!(list(vec![lines(0.5, &[(0.0, 6.0)])], Along::Bent), Some(vec![60.0, 40.0]));
    // A mark that ends at the tile's end goes on in the next tile's first, and a gap at both ends is one gap.
    assert_eq!(list(vec![lines(0.5, &[(0.0, 2.0), (4.0, 5.0), (7.0, 10.0)])], Along::Bent), Some(vec![50.0, 20.0, 10.0, 20.0]));
    assert_eq!(list(vec![lines(0.5, &[(1.0, 2.0), (4.0, 9.0)])], Along::Tiled), Some(vec![10.0, 20.0, 50.0, 20.0]));
    // Marks of several shapes, in any order, and two that meet.
    assert_eq!(list(vec![lines(0.5, &[(6.0, 7.0)]), lines(0.5, &[(3.0, 0.0), (3.0, 4.0)])], Along::Bent), Some(vec![40.0, 20.0, 10.0, 30.0]));
}

#[test]
fn a_plain_line_and_a_line_with_marks_across_it_are_no_dash() {
    assert_eq!(list(vec![lines(0.5, &[(0.0, 10.0)])], Along::Bent), None, "no gap");
    assert_eq!(list(vec![lines(0.5, &[(0.0, 6.0)]), lines(0.9, &[(0.0, 6.0)])], Along::Bent), None, "a second line beside it");
    let mut tick = lines(0.5, &[(0.0, 6.0)]);
    tick.stroke.move_to((3.0, 0.0));
    tick.stroke.line_to((3.0, 1.0));
    assert_eq!(list(vec![tick], Along::Bent), None, "a mark across it");
    let mut wave = lines(0.5, &[(0.0, 6.0)]);
    wave.stroke.quad_to((7.0, 2.0), (8.0, 0.5));
    assert_eq!(list(vec![wave], Along::Bent), None, "a curve");
    assert_eq!(list(vec![cover_of(Rgba::BLACK, (0.0, 6.0))], Along::Bent), None, "a filled mark");
    assert_eq!(list(Vec::new(), Along::Bent), None, "nothing");
}

#[test]
fn marks_on_top_of_a_line_are_a_dash_where_white_hides_the_line_in_every_gap() {
    let white = Rgba::rgb(255, 255, 255);
    let marks = || lines(0.5, &[(0.0, 4.0), (5.0, 8.0)]);
    assert_eq!(list(vec![marks(), cover_of(white, (4.0, 5.0)), cover_of(white, (8.0, 10.0))], Along::OnTop), Some(vec![40.0, 10.0, 30.0, 20.0]));
    assert_eq!(list(vec![marks()], Along::OnTop), None, "the line shows in the gaps");
    assert_eq!(list(vec![marks(), cover_of(white, (4.0, 5.0))], Along::OnTop), None, "it shows in the last gap");
    assert_eq!(list(vec![marks(), cover_of(Rgba::BLACK, (4.0, 5.0)), cover_of(white, (8.0, 10.0))], Along::OnTop), None, "a black box is a mark");
}

/// A part that fills a half disc of the radius `radius` about `middle`, flat on the line through it, round to the side `side` (1 to the right, -1 to the left).
fn half_discs(radius: f64, middles: &[(f64, f64, f64)]) -> Part {
    let mut fill = BezPath::new();
    for &(x, y, side) in middles {
        for step in 0..=16 {
            let turn = f64::from(step - 8) / 16.0 * std::f64::consts::PI;
            let at = (x + side * radius * turn.cos(), y + radius * turn.sin());
            if step == 0 {
                fill.move_to(at);
            } else {
                fill.line_to(at);
            }
        }
        fill.close_path();
    }
    Part { fill, fill_colour: Some(Rgba::BLACK), stroke: BezPath::new(), stroke_colour: None, weight: 0.0, cap: 0 }
}

#[test]
fn half_a_disc_at_each_end_of_the_tile_is_half_a_dot_and_the_two_are_one_dot() {
    let ends = half_discs(0.5, &[(0.0, 0.5, 1.0), (10.0, 0.5, -1.0)]);
    assert_eq!(list(vec![ends, discs(0.5, &[(5.0, 0.5)])], Along::Bent), Some(vec![0.0, 50.0, 0.0, 50.0]));
    let inside = half_discs(0.5, &[(3.0, 0.5, 1.0)]);
    assert_eq!(list(vec![inside, discs(0.5, &[(7.0, 0.5)])], Along::Bent), None, "half a disc inside the tile is another mark");
}

#[test]
fn a_disc_as_high_as_the_tile_is_a_mark_of_no_length() {
    assert_eq!(list(vec![discs(0.5, &[(2.0, 0.5), (7.0, 0.5)])], Along::Bent), Some(vec![0.0, 50.0, 0.0, 50.0]));
    assert_eq!(list(vec![lines(0.5, &[(1.0, 6.0)]), discs(0.5, &[(8.0, 0.5)])], Along::Bent), Some(vec![50.0, 20.0, 0.0, 30.0]));
}

#[test]
fn a_disc_of_another_size_or_place_and_a_square_are_marks_of_their_own() {
    assert_eq!(list(vec![discs(0.4, &[(2.0, 0.5)])], Along::Bent), None, "a smaller one");
    assert_eq!(list(vec![discs(0.5, &[(2.0, 0.7)])], Along::Bent), None, "one that is out of the middle");
    let square = Part { fill: Rect::new(2.0, 0.0, 3.0, 1.0).to_path(0.1), ..discs(0.5, &[]) };
    assert_eq!(list(vec![square], Along::Bent), None, "a square");
    assert_eq!(list(vec![discs(0.5, &[(2.0, 0.5)])], Along::OnTop), None, "the line shows beside a dot on top of it");
}

/// A mark that stands out of the tile meets those of the next copy: what they cover together is one mark.
#[test]
fn marks_that_meet_those_of_the_next_copy_are_one_with_them() {
    let marks = |marks: &[(f64, f64)]| list(vec![lines(0.5, marks)], Along::Bent);
    assert_eq!(marks(&[(-2.0, 1.0), (5.0, 11.0)]), Some(vec![60.0, 40.0]), "one past each end");
    assert_eq!(marks(&[(0.0, 1.0), (2.0, 3.0), (5.0, 12.5)]), Some(vec![80.0, 20.0]), "the last one goes over the first and meets the second");
    assert_eq!(marks(&[(0.0, 2.0), (3.0, 4.0), (6.0, 11.0)]), Some(vec![60.0, 10.0, 10.0, 20.0]), "it ends within the first");
    assert_eq!(marks(&[(0.0, 2.0), (15.0, 16.0)]), Some(vec![20.0, 30.0, 10.0, 40.0]), "one that begins in the next tile");
}

/// A document with a line pattern master of `flags` whose piece is one level mark over the first half of its tile.
fn half_doc(flags: u32) -> diacraft_doc::Document {
    use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
    let mut line = ShapeBuilder::new(5)
        .cell("PinX", "0")
        .cell("PinY", "0")
        .cell("Width", "0.5")
        .cell("Height", "0.2")
        .cell("LocPinX", "0")
        .cell("LocPinY", "0")
        .cell("FillPattern", "0")
        .cell("LinePattern", "1")
        .cell("LineColor", "#000000")
        .cell("LineCap", "1")
        .cell("LineWeight", "0");
    for (i, (kind, x, y)) in [("MoveTo", 0.0, 0.1), ("LineTo", 0.25, 0.1)].into_iter().enumerate() {
        let row = diacraft_doc::RowKey::Ix(u32::try_from(i).unwrap());
        line = line.row_type("Geometry", Some(0), row.clone(), kind).row_cell("Geometry", Some(0), row.clone(), "X", &x.to_string()).row_cell(
            "Geometry",
            Some(0),
            row,
            "Y",
            &y.to_string(),
        );
    }
    let master = MasterBuilder::new().name("Half").cell("PageWidth", "0.5").cell("PageHeight", "0.2").shape(line);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new()).build();
    if let Some(master) = doc.masters.get_mut(0) {
        std::sync::Arc::make_mut(master).pattern_flags = Some(flags);
    }
    doc
}

#[test]
fn a_line_pattern_stretched_over_the_whole_line_is_no_dash() {
    let stretched = PatternDashes::of(&half_doc(33), 1).and_then(|dashes| dashes.on_line(0.02, 1.0));
    assert_eq!(stretched, None, "a stretched line pattern is no dash");
    assert!(PatternDashes::of(&half_doc(1), 1).is_some(), "a bent half mark still is a dash");
}

/// A mark as long as the tile, or longer, and marks that fill it together leave no gap: the pattern is a plain line.
#[test]
fn marks_that_leave_no_gap_on_a_line_are_no_dash() {
    for marks in [&[(0.0, 2.0), (5.0, 30.0)][..], &[(-3.0, 7.0)], &[(0.0, 4.0), (5.0, 15.0)]] {
        assert_eq!(list(vec![lines(0.5, marks)], Along::Bent), None, "{marks:?}");
    }
}

/// Every three marks at the eighths of a tile, the last up to two tiles long, and the second in its tile or the next: the list is what the marks of all copies cover of one tile, eighth by eighth
/// from where a mark begins, and there is none where they cover all of it.
#[test]
fn the_dashes_are_what_the_marks_of_all_copies_cover() {
    let (mut dashes, mut solid) = (0, 0);
    for case in 0..7 * 7 * 8 * 8 * 24 * 2_u32 {
        let (a, b, c, d, e, moved) = (case % 7, case / 7 % 7, case / 49 % 8, case / 392 % 8, case / 3_136 % 24, case / 75_264);
        // The first mark begins at 0 and ends at `a`, the second goes from `b` to `c`, and the third from `d` to `e`.
        if !(a < b && b <= c && c < d && d <= e && e <= d + 16) {
            continue;
        }
        let marks = [(0, a), (b, c), (d, e)];
        let covered: Vec<bool> =
            (0..8).map(|part| marks.iter().any(|m| (0..3).any(|copy| m.0 <= part + 8 * copy && part + 8 * copy < m.1))).collect();
        let at = |n: u32| f64::from(n);
        let mut t = tile(8.0, 1.0);
        t.parts = vec![lines(0.5, &[(0.0, at(a)), (at(b + 8 * moved), at(c + 8 * moved)), (at(d), at(e))])];
        let Some(list) = shares(&t, Along::Bent) else {
            assert!(covered.iter().all(|part| *part), "{marks:?}");
            solid += 1;
            continue;
        };
        let drawn: Vec<bool> = list.iter().enumerate().flat_map(|(at, long)| vec![at % 2 == 0; (long * 8.0).round() as usize]).collect();
        let is_same = (0..8).any(|by| (0..8).all(|part| drawn.get(part) == covered.get((part + by) % 8)));
        assert!(drawn.len() == 8 && is_same, "{marks:?}: {list:?}");
        dashes += 1;
    }
    assert!(dashes > 1_000 && solid > 100, "{dashes} dashes, {solid} solid");
}
