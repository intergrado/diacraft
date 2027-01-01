use super::*;

#[test]
fn a_dock_that_stands_alone_is_as_wide_as_the_window_lets_it() {
    assert_eq!(widths(1280.0, None), (280.0, 200.0, 460.0), "45% of the window, and at most 460 points");
    assert_eq!(widths(800.0, None), (280.0, 200.0, 360.0));
    assert_eq!(widths(480.0, None), (216.0, 200.0, 216.0));
    assert_eq!(widths(300.0, None), (200.0, 200.0, 200.0), "never under the least");
    assert_eq!(widths(f32::NAN, None), (200.0, 200.0, 200.0));
}

#[test]
fn two_docks_that_face_each_other_leave_the_drawing_its_place() {
    assert_eq!(widths(1280.0, Some(1000.0)), (280.0, 200.0, 460.0), "room for all");
    assert_eq!(widths(1280.0, Some(500.0)), (280.0, 200.0, 350.0), "150 points stay for the drawing");
    assert_eq!(widths(1280.0, Some(100.0)), (200.0, 200.0, 200.0));
}

#[test]
fn a_dock_above_or_below_has_the_heights_of_the_data_window_and_leaves_the_drawing_its_place() {
    assert_eq!(heights(800.0, None), (224.0, 114.0, 400.0), "eight lines, three at least, half the band");
    assert_eq!(heights(410.0, Some(296.0)), (166.0, 114.0, 166.0), "130 points stay for the drawing");
    assert_eq!(heights(244.0, Some(244.0)), (114.0, 114.0, 114.0));
    assert_eq!(heights(100.0, Some(-50.0)), (114.0, 114.0, 114.0), "never under the least");
}

#[test]
fn docks_fold_one_after_the_other_and_only_as_many_as_have_to() {
    assert_eq!(folds(1000.0, 150.0, [200.0, 200.0, 120.0]), [false; 3]);
    assert_eq!(folds(600.0, 150.0, [200.0, 200.0, 120.0]), [true, false, false], "the first folds first");
    assert_eq!(folds(480.0, 150.0, [200.0, 200.0, 120.0]), [true, true, false]);
    assert_eq!(folds(200.0, 150.0, [200.0, 200.0, 120.0]), [true, true, true], "the Shapes window last");
    assert_eq!(folds(300.0, 150.0, [0.0, 200.0, 0.0]), [false, true, false], "a dock that is not there does not fold");
    assert_eq!(folds(f32::NAN, 150.0, [200.0, 0.0, 0.0]), [true, false, false]);
}

/// Docks of any size fold from the first on, one that is no wider than its strip never does, what is left then fits unless every dock is folded that can be, and the last to fold had to.
#[test]
fn docks_of_any_size_fold_from_the_first_on() {
    const SIZES: [f32; 8] = [0.0, 20.0, STRIP, STRIP + 1.0, 114.0, 200.0, 460.0, 1_020.5];
    let sets = (0..SIZES.len().pow(3)).map(|set| [SIZES[set % 8], SIZES[set / 8 % 8], SIZES[set / 64]]);
    for (least, room) in sets.flat_map(|least| (0..=700_u16).map(move |room| (least, f32::from(room) * 4.0))) {
        let folded = folds(room, 130.0, least);
        let taken = |of: [bool; 3]| 130.0 + least.iter().zip(of).map(|(least, folded)| if folded { STRIP } else { *least }).sum::<f32>();
        let can = least.map(|least| least > STRIP);
        let what = || format!("{least:?} in {room}: {folded:?}");
        assert!(folded.iter().zip(can).all(|(folded, can)| !folded || can), "{}", what());
        let last = folded.iter().rposition(|folded| *folded);
        assert!(last.is_none_or(|last| (0..last).all(|at| folded[at] == can[at])), "{}", what());
        assert!(taken(folded) <= room || folded == can, "{}", what());
        let before = std::array::from_fn(|at| folded[at] && Some(at) != last);
        assert!(last.is_none() || taken(before) > room, "{}", what());
    }
}
