use super::*;

/// An upright Letter sheet across, with quarter-inch margins: 8.5 for one sheet and 8 for each more.
fn letter() -> SheetWay {
    SheetWay::of(Way { sheet: 8.5, near: 0.25, far: 0.25 }, 1.0, 1.0).unwrap()
}

#[test]
fn sheets_are_counted_as_a_print_cuts_them() {
    let way = letter();
    for (reach, sheets) in [(0.0, 1.0), (8.5, 1.0), (8.500_000_1, 1.0), (8.51, 2.0), (16.5, 2.0), (16.6, 3.0), (24.5, 3.0)] {
        assert_eq!(way.sheets(reach), sheets, "{reach}");
    }
}

#[test]
fn what_a_thing_takes_grows_with_each_sheet_it_reaches_into_and_with_what_the_page_grew_by_for_it() {
    let way = letter();
    let taken = |held, length| way.taken(held, length);
    assert_eq!(taken(None, 24.5), (1.0, 1.0));
    assert_eq!(taken(Some((1.0, 8.5)), 24.5), (1.0, 5.0), "on the first of three: the one from the low end, all three from the high end");
    assert_eq!(taken(Some((9.0, 10.0)), 24.5), (3.0, 3.0), "the middle one, from either end");
    assert_eq!(taken(Some((3.0, 4.0)), 8.5), (1.0, 1.0), "one sheet is all there is");
    // At half the size a sheet holds 17. A page of 8.5 that grew by 16 for a thing at 12 lets the 16 go again without that thing, though a sheet holds both.
    let small = SheetWay::of(Way { sheet: 8.5, near: 0.25, far: 0.25 }, 0.5, 1.0).unwrap();
    assert_eq!((small.sheets(12.75), small.sheets(24.5)), (1.0, 2.0));
    assert_eq!(small.taken(Some((11.25, 12.75)), 24.5).0, 2.0);
    assert_eq!(small.taken(Some((3.0, 5.0)), 24.5).0, 1.0);
}

#[test]
fn a_print_scale_and_a_drawing_scale_make_a_sheet_hold_more_of_the_page() {
    let way = SheetWay::of(Way { sheet: 8.5, near: 0.25, far: 0.25 }, 0.5, 48.0).unwrap();
    assert_eq!((way.step, way.held_by(1.0)), (8.0 * 96.0, 8.5 * 96.0));
    for (sheet, scale) in [(0.5, 1.0), (f64::NAN, 1.0), (8.5, 0.0), (8.5, f64::NAN), (8.5, -1.0)] {
        assert_eq!(SheetWay::of(Way { sheet, near: 0.25, far: 0.25 }, scale, 1.0), None, "a sheet of {sheet} at {scale}");
    }
}

#[test]
fn the_sheets_past_the_last_thing_go_at_either_end() {
    let way = letter();
    // Three sheets, and something on the first, on the middle one and on the last.
    assert_eq!(way.trimmed(24.5, Some((1.0, 2.0)), true), Some((8.5, 0.0)));
    assert_eq!(
        way.trimmed(24.5, Some((10.0, 11.0)), true),
        Some((8.5, -8.0)),
        "one goes at the high end, and one at the low end, which carries the drawing"
    );
    assert_eq!(way.trimmed(24.5, Some((20.0, 21.0)), true), Some((8.5, -16.0)));
    // A page that cannot be carried keeps those at the low end.
    assert_eq!(way.trimmed(24.5, Some((10.0, 11.0)), false), Some((16.5, 0.0)));
    assert_eq!(way.trimmed(24.5, Some((20.0, 21.0)), false), None);
    // Something on each end holds what is between, and a page of one sheet keeps it.
    assert_eq!(way.trimmed(24.5, Some((1.0, 21.0)), true), None);
    assert_eq!(way.trimmed(8.5, None, true), None);
    assert_eq!(way.trimmed(5.0, None, true), None, "a page smaller than its sheet");
    assert_eq!(way.trimmed(24.5, None, true), Some((8.5, 0.0)), "nothing on the page: one sheet, carried nowhere");
}

#[test]
fn a_length_that_is_no_count_of_sheets_ends_as_whole_sheets() {
    let way = letter();
    // 17 wide by hand: a print takes a third sheet for its last half inch.
    assert_eq!(way.trimmed(17.0, Some((1.0, 2.0)), true), Some((8.5, 0.0)));
    // 20 that grew by a sheet ends as three whole sheets while something stands on its third sheet, and is one sheet when nothing is past the first.
    assert_eq!(way.trimmed(28.0, Some((1.0, 19.0)), true), Some((24.5, 0.0)));
    assert_eq!(way.trimmed(28.0, Some((1.0, 2.0)), true), Some((8.5, 0.0)));
    // The rounding of a size that a file holds takes no further sheet, and so none goes for it.
    assert_eq!(way.trimmed(8.501, None, true), None);
    assert_eq!(way.trimmed(16.501, Some((1.0, 12.0)), true), None);
}

#[test]
fn a_page_of_another_size_is_made_the_whole_sheets_that_hold_what_stands_on_it() {
    let way = letter();
    assert!(way.is_whole(8.5) && way.is_whole(16.501) && !way.is_whole(12.0));
    // What stands on the second sheet alone takes the page to one sheet and is carried down to it; what stands left of the page adds one before it.
    assert_eq!(way.fitted(Some((10.6, 11.8)), true), (8.5, -8.0));
    assert_eq!(way.fitted(Some((1.4, 11.8)), true), (16.5, 0.0));
    assert_eq!(way.fitted(Some((-1.55, -0.35)), true), (8.5, 8.0));
    assert_eq!(way.fitted(None, true), (8.5, 0.0));
    // A page that cannot be carried keeps its first sheet.
    assert_eq!(way.fitted(Some((10.6, 11.8)), false), (16.5, 0.0));
}

/// Everything that stands on a page, from every place of a grid to every other, on sheets of three kinds, carried or not: the page made whole sheets, and the one that lost its empty sheets, hold it,
/// they are whole sheets, and a second look finds nothing to do.
#[test]
fn whole_sheets_hold_what_stands_on_them_and_a_second_look_changes_nothing() {
    const HAIR: f64 = 1.0e-5;
    let (metric, bare) = (Way { sheet: 210.0, near: 10.0, far: 6.0 }, Way { sheet: 11.0, near: 0.0, far: 0.0 });
    let ways = [letter(), SheetWay::of(metric, 0.5, 0.1).unwrap(), SheetWay::of(bare, 1.0, 12.0).unwrap()];
    for (way, carries) in ways.into_iter().flat_map(|way| [(way, true), (way, false)]) {
        let place = |n: i32| f64::from(n) * way.step / 8.0;
        for (low, high) in (-20..=32).flat_map(|low| (low..=40).map(move |high| (place(low), place(high)))) {
            let said = format!("{way:?} from {low} to {high}, carried {carries}");
            let (length, by) = way.fitted(Some((low, high)), carries);
            assert!(way.is_whole(length) && high + by <= length + way.slack + HAIR, "{said}: {length} and {by}");
            assert!(if carries { low + by >= -HAIR } else { by == 0.0 }, "{said}: {length} and {by}");
            if carries {
                let (again, more) = way.fitted(Some((low + by, high + by)), true);
                assert!((again - length).abs() <= HAIR && more.abs() <= HAIR, "{said}: {length} and then {again}, carried by {more}");
            }
            let page = way.held_by(6.0);
            if low < 0.0 || high > page {
                continue;
            }
            let Some((left, by)) = way.trimmed(page, Some((low, high)), carries) else { continue };
            assert!(left < page && by <= 0.0 && low + by >= -HAIR && high + by <= left + HAIR, "{said}: {left} is left, carried by {by}");
            assert_eq!(way.trimmed(left, Some((low + by, high + by)), carries), None, "{said}: a second look takes another sheet of {left}");
        }
    }
}
