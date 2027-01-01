use super::*;

#[test]
fn a_doubling_makes_the_middle_of_every_portion() {
    // Open: N points make 2N + 1, so N + 1 are added: 0 -> 1 -> 3 -> 7.
    assert_eq!([0, 1, 3, 7].map(|n| doubling_adds(false, n)), [1, 2, 4, 8]);
    // Closed: N points have N gaps, so N are added; an empty closed edge gets two.
    assert_eq!([0, 1, 2, 4].map(|n| doubling_adds(true, n)), [2, 1, 2, 4]);
    assert_eq!(doubling_adds(false, u32::MAX), u32::MAX, "no wrap");
}

#[test]
fn the_cap_is_256_points_and_nothing_wraps() {
    assert!(fits(255, 1) && fits(0, 256) && fits(127, 129));
    assert!(!fits(128, 129) && !fits(256, 1) && !fits(u32::MAX, 1) && !fits(1, u32::MAX));
}

#[test]
fn a_generation_is_one_more_than_the_newest_and_never_nought_or_past_255() {
    assert_eq!(next_generation(0), Some(1));
    assert_eq!(next_generation(7), Some(8));
    assert_eq!(next_generation(254), Some(255));
    assert_eq!(next_generation(255), None);
    assert_eq!((1..=255u8).map(|g| next_generation(g - 1).unwrap()).collect::<Vec<_>>(), (1..=255u8).collect::<Vec<_>>());
}

#[test]
fn a_halving_picks_the_newest_generation_and_never_an_original() {
    assert_eq!(newest_generation(&[]), None);
    assert_eq!(newest_generation(&[0, 0, 0]), None, "originals are never newest");
    assert_eq!(newest_generation(&[0, 1, 2, 1]), Some(2));
    assert_eq!(halving_picks(&[0, 1, 2, 1, 2, 0]), [false, false, true, false, true, false]);
    assert_eq!(halving_picks(&[0, 0]), [false, false], "nothing when every point is an original");
    assert_eq!(halving_picks(&[]), Vec::<bool>::new());
    for gens in [[0u8, 0, 3, 3], [255, 0, 1, 255], [1, 1, 1, 1]] {
        let picks = halving_picks(&gens);
        assert!(gens.iter().zip(&picks).all(|(g, p)| !*p || *g > 0), "{gens:?}: an original was picked");
    }
}

#[test]
fn the_middles_of_portions_are_between_their_ends_and_a_closed_gap_may_wrap() {
    assert_eq!(portion_middle(0.0, 2.0), 1.0);
    assert_eq!(portion_middle(3.0, 3.0), 3.0);
    assert_eq!(closed_middle(2.0, 6.0, 10.0), 4.0);
    assert_eq!(closed_middle(8.0, 2.0, 10.0), 0.0, "past the start: 8 to 12 is 10 and back to 0");
    assert_eq!(closed_middle(6.0, 4.0, 10.0), 0.0, "6 to 14 has its middle at 10, which is the start");
    assert_eq!(closed_middle(3.0, 3.0, 10.0), 8.0, "one point's gap is the whole curve");
    for (a, b) in [(0.0, 9.9), (9.9, 0.0), (5.0, 5.0), (0.1, 0.2), (9.0, 1.0)] {
        let m = closed_middle(a, b, 10.0);
        assert!((0.0..10.0).contains(&m), "({a}, {b}) -> {m}");
    }
}

#[test]
fn the_new_places_of_each_kind_of_edge() {
    // Open, no point: its middle. One point in the middle of 2: the middles of both halves. Uneven points 0.8 and 1.2 on a 4 inch edge: 0.4, 1.0 and 2.6.
    assert_eq!(new_places(2.0, false, &[]), [1.0]);
    assert_eq!(new_places(2.0, false, &[1.0]), [0.5, 1.5]);
    let uneven = new_places(4.0, false, &[0.8, 1.2]);
    assert!(uneven.iter().zip([0.4, 1.0, 2.6]).all(|(a, b)| (a - b).abs() < 1.0e-12) && uneven.len() == 3, "{uneven:?}");
    // Closed: none gives its start and halfway round; N give N gaps, the last past the start.
    assert_eq!(new_places(8.0, true, &[]), [0.0, 4.0]);
    assert_eq!(new_places(8.0, true, &[0.0, 4.0]), [2.0, 6.0]);
    assert_eq!(new_places(8.0, true, &[2.0]), [6.0], "a point's gap is the whole curve");
    assert_eq!(new_places(8.0, true, &[0.0, 2.0, 4.0, 6.0]), [1.0, 3.0, 5.0, 7.0]);
    assert_eq!(new_places(8.0, true, &[6.0, 7.0]), [6.5, 2.5], "the last gap runs from 7 past the start to 6: its middle is 2.5 round");
    // The count is what `doubling_adds` says.
    for (closed, alongs) in [(false, vec![]), (false, vec![1.0, 2.0, 3.0]), (true, vec![]), (true, vec![1.0, 5.0, 6.0])] {
        assert_eq!(new_places(10.0, closed, &alongs).len(), doubling_adds(closed, u32::try_from(alongs.len()).unwrap()) as usize);
    }
}

#[test]
fn closing_the_gaps_renumbers_what_stays_and_gives_none_for_what_goes() {
    let removed = [10, 11, 12, 13];
    assert_eq!(close_gaps(&removed, 9), Some(9));
    assert_eq!(close_gaps(&removed, 10), None);
    assert_eq!(close_gaps(&removed, 13), None);
    assert_eq!(close_gaps(&removed, 14), Some(10));
    assert_eq!(close_gaps(&removed, 15), Some(11));
    assert_eq!(close_gaps(&[], 5), Some(5));
    // Over 0 to 15 with those removed, the rows that stay take every number from 0 to 11 once, in order.
    let after: Vec<u32> = (0..16).filter_map(|ix| close_gaps(&removed, ix)).collect();
    assert_eq!(after, (0..12).collect::<Vec<_>>());
    assert_eq!(close_gaps(&[0], 0), None);
    assert_eq!(close_gaps(&[u32::MAX], u32::MAX), None);
}

#[test]
fn a_share_is_written_as_the_masters_write_one() {
    assert_eq!(share_text("Width", 0.0), None);
    assert_eq!(share_text("Width", 1.0).as_deref(), Some("Width"));
    assert_eq!(share_text("Height", 0.75).as_deref(), Some("Height*0.75"));
    assert_eq!(share_text("Width", 1.0 / 3.0).as_deref(), Some("Width*0.333333333"));
    assert_eq!(share_text("Width", 1.0e-12), None, "rounded to nothing is the constant 0");
    for k in [0.1, 0.25, 0.375, 2.0 / 3.0, 0.999_999_999_9] {
        let text = share_text("Width", k).unwrap();
        let back: f64 = text.strip_prefix("Width*").map_or(1.0, |n| n.parse().unwrap());
        assert!((back - k).abs() < 5.0e-10, "{k} -> {text}");
    }
}

fn end(formula: Option<&str>, value: f64) -> EndAxis {
    EndAxis::of_cell(formula, value, false, "Width", 2.0, "Geometry1.X2".to_owned())
}

#[test]
fn two_ends_that_are_shares_give_a_share_two_plain_lengths_a_constant_and_a_control_row_form() {
    // The Rectangle's top: from `Width` to the constant 0, a quarter of the way: 0.75.
    let top = blend(&end(Some("Width"), 2.0), &end(None, 0.0), 0.25, "Width", 2.0);
    assert_eq!((top.formula.as_deref(), top.value), (Some("Width*0.75"), 1.5));
    // Both ends 0 or 1 of the box: a zero share is the constant, a whole one the size's name.
    assert_eq!(blend(&end(Some("Width*0"), 0.0), &end(Some("Width*0"), 0.0), 0.5, "Width", 2.0).formula, None);
    assert_eq!(blend(&end(Some("Width*1"), 2.0), &end(Some("Width"), 2.0), 0.5, "Width", 2.0).formula.as_deref(), Some("Width"));
    // Plain lengths: the length.
    let plain = blend(&end(None, 0.5), &end(None, 1.5), 0.5, "Width", 2.0);
    assert_eq!((plain.formula, plain.value), (None, 1.0));
    // A control at one end: row form, over the cells of the two ends.
    let a = EndAxis::of_cell(None, 0.0, false, "Width", 2.0, "Geometry1.X2".to_owned());
    let b = EndAxis::of_cell(Some("Controls.X1"), 2.0, false, "Width", 2.0, "Geometry1.X3".to_owned());
    let row = blend(&a, &b, 0.5, "Width", 2.0);
    assert_eq!((row.formula.as_deref(), row.value), (Some("Geometry1.X2+(Geometry1.X3-Geometry1.X2)*0.5"), 1.0));
    // Both ends cells of relative rows: inside `Width*(...)`.
    let ra = EndAxis::of_cell(Some("Controls.X1"), 0.0, true, "Width", 2.0, "Geometry1.X2".to_owned());
    let rb = EndAxis::of_cell(Some("Controls.X2"), 0.0, true, "Width", 2.0, "Geometry1.X3".to_owned());
    assert_eq!(blend(&ra, &rb, 0.25, "Width", 2.0).formula.as_deref(), Some("Width*(Geometry1.X2+(Geometry1.X3-Geometry1.X2)*0.25)"));
}

#[test]
fn a_constant_share_of_a_relative_row_is_a_share_and_a_formula_in_one_is_not() {
    let a = EndAxis::of_cell(None, 0.5, true, "Width", 4.0, "Geometry1.X2".to_owned());
    let b = EndAxis::of_cell(None, 1.0, true, "Width", 4.0, "Geometry1.X3".to_owned());
    assert_eq!(blend(&a, &b, 0.5, "Width", 4.0).formula.as_deref(), Some("Width*0.75"));
    let c = EndAxis::of_cell(Some("Geometry1.X1*2"), 1.0, true, "Width", 4.0, "Geometry1.X3".to_owned());
    assert_eq!(c.share, None);
}

#[test]
fn a_polyline_vertex_is_a_share_or_a_plain_length_by_its_constructors_type() {
    let share = EndAxis::of_number(0.25, true, 4.0);
    let plain = EndAxis::of_number(1.0, false, 4.0);
    assert_eq!((share.share, share.value), (Some(0.25), 1.0));
    assert_eq!((plain.share, plain.plain, plain.value), (None, Some(1.0), 1.0));
    assert_eq!(EndAxis::of_number(0.0, false, 4.0).share, Some(0.0), "a plain nought is also the share nought");
}

#[test]
fn the_shared_directions_the_types_and_the_outward_normal() {
    assert_eq!(common_direction(&[]), None);
    assert_eq!(common_direction(&[(0.0, 1.0), (0.0, 1.0)]), Some((0.0, 1.0)));
    assert_eq!(common_direction(&[(0.0, 1.0), (1.0, 0.0)]), None);
    assert_eq!(common_direction(&[(0.0, 0.0), (0.0, 0.0)]), Some((0.0, 0.0)), "all nothing gives nothing");
    assert_eq!(common_kind(&[]), 0.0);
    assert_eq!(common_kind(&[2.0, 2.0]), 2.0);
    assert_eq!(common_kind(&[0.0, 2.0]), 0.0);
    // Counterclockwise: the normal is to the right of the way it goes; clockwise, the left.
    assert_eq!(outward((-1.0, 0.0), 2.0), (0.0, 1.0));
    assert_eq!(outward((-1.0, 0.0), -2.0), (-0.0, -1.0));
}

#[test]
fn a_removed_points_successor_is_the_nearest_then_by_the_other_end_then_the_lower_row() {
    let at = |ix: u32, x: f64| Candidate { ix, place: (x, 1.0), page: (x, 1.0) };
    let cands = [at(0, 1.0), at(4, 1.5), at(5, 0.5)];
    // The point at 1.25 is as near rows 0 and 4: with the other end to the right it goes to row 4, to the left to row 0, with none to weigh the lower row.
    assert_eq!(successor((1.25, 1.0), &cands, Some((5.0, 1.5))).map(|c| c.ix), Some(4));
    assert_eq!(successor((1.25, 1.0), &cands, Some((-3.0, 1.5))).map(|c| c.ix), Some(0));
    assert_eq!(successor((1.25, 1.0), &cands, None).map(|c| c.ix), Some(0));
    // Plainly nearest.
    assert_eq!(successor((1.75, 1.0), &cands, None).map(|c| c.ix), Some(4));
    assert_eq!(successor((0.25, 1.0), &cands, None).map(|c| c.ix), Some(5));
    assert_eq!(successor((1.0, 1.0), &[], None), None);
}

#[test]
fn a_length_is_told_in_millimetres_whole_or_to_a_tenth() {
    assert_eq!(millimetres(3.0 / 25.4), "3");
    assert_eq!(millimetres(0.0625), "1.6");
    assert_eq!(millimetres(0.03125), "0.8");
    assert_eq!(millimetres(0.125), "3.2");
}

#[test]
fn a_new_point_faces_into_the_shape_and_one_of_type_1_out_of_it() {
    let (up, down, along) = ((0.0, 1.0), (0.0, -1.0), (1.0, 0.0));
    for kind in [0.0, 2.0] {
        assert_eq!(new_direction(None, up, kind), down, "type {kind}");
        assert_eq!(new_direction(Some(down), up, kind), down, "type {kind}");
        assert_eq!(new_direction(Some(up), up, kind), down, "the points beside it face out, type {kind}");
    }
    assert_eq!(new_direction(None, up, 1.0), up);
    assert_eq!(new_direction(Some(up), up, 1.0), up);
    // A direction along the edge, none at all, and an edge that encloses nothing.
    assert_eq!(new_direction(Some(along), up, 0.0), along);
    assert_eq!(new_direction(Some((0.0, 0.0)), up, 0.0), (0.0, 0.0));
    assert_eq!(new_direction(Some(up), (0.0, 0.0), 0.0), up);
}
