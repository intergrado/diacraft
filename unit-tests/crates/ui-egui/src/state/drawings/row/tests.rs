use diacraft_testkit_base::rng::SplitMix;

use super::*;

#[test]
fn every_tab_is_as_wide_as_its_name_from_96_to_180_points() {
    let fit = fit_row(&[10.0, 130.0, 500.0], 1000.0);
    assert_eq!(fit.widths, [96.0, 130.0, 180.0]);
    assert!(!fit.scrolls);
}

#[test]
fn a_full_row_cuts_the_widest_first_until_it_fits() {
    let fit = fit_row(&[180.0, 180.0, 100.0], 400.0);
    assert_eq!(fit.widths, [150.0, 150.0, 100.0]);
    assert!(!fit.scrolls);
}

#[test]
fn a_row_too_full_at_the_narrowest_scrolls() {
    let fit = fit_row(&[180.0, 120.0, 100.0], 287.0);
    assert_eq!(fit.widths, [96.0, 96.0, 96.0]);
    assert!(fit.scrolls);
    assert!(!fit_row(&[180.0, 120.0, 100.0], 288.0).scrolls, "three narrowest tabs fit 288 points");
}

#[test]
fn widths_stay_from_96_to_180_points_and_fit_the_room_or_the_row_scrolls() {
    let mut rng = SplitMix(1);
    for turn in 0..2000 {
        let natural: Vec<f32> = (0..rng.below(12)).map(|_| rng.below(400) as f32 + 0.25).collect();
        let room = rng.below(2000) as f32 + 0.5;
        let fit = fit_row(&natural, room);
        let context = format!("turn {turn}: {natural:?} in {room}");
        assert_eq!(fit.widths.len(), natural.len(), "{context}");
        assert!(fit.widths.iter().all(|w| (96.0..=180.0).contains(w)), "{context}");
        assert_eq!(fit.scrolls, natural.len() as f64 * 96.0 > f64::from(room), "{context}");
        let taken: f64 = fit.widths.iter().map(|w| f64::from(*w)).sum();
        assert!(fit.scrolls || taken <= f64::from(room), "{context}");
        let clamped: Vec<f32> = natural.iter().map(|w| w.clamp(96.0, 180.0)).collect();
        if clamped.iter().map(|w| f64::from(*w)).sum::<f64>() <= f64::from(room) {
            assert_eq!(fit.widths, clamped, "a row that has room cuts nothing; {context}");
        }
        for (i, wanted) in natural.iter().enumerate() {
            for (j, other) in natural.iter().enumerate() {
                assert!(wanted > other || fit.widths[i] <= fit.widths[j], "a wider name never gets a narrower tab; {context}");
            }
        }
    }
}

#[test]
fn an_empty_row_has_no_tabs_and_does_not_scroll() {
    for room in [500.0, 0.0, -5.0, f32::NAN, f32::INFINITY] {
        let fit = fit_row(&[], room);
        assert!(fit.widths.is_empty(), "{room}");
        assert!(!fit.scrolls, "{room}");
    }
}

#[test]
fn a_room_of_nothing_scrolls_with_every_tab_at_its_narrowest() {
    for room in [0.0, -100.0] {
        let fit = fit_row(&[130.0, 180.0], room);
        assert_eq!(fit.widths, [96.0, 96.0], "{room}");
        assert!(fit.scrolls, "{room}");
    }
}

#[test]
fn a_room_that_is_not_a_number_counts_as_96_points() {
    for room in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let one = fit_row(&[130.0], room);
        assert_eq!(one.widths, [96.0], "{room}");
        assert!(!one.scrolls, "one narrowest tab fits 96 points: {room}");
        assert!(fit_row(&[130.0, 130.0], room).scrolls, "{room}");
    }
}

#[test]
fn names_that_are_not_finite_wide_count_as_96_points() {
    let fit = fit_row(&[f32::NAN, f32::INFINITY, f32::NEG_INFINITY, 150.0], 1000.0);
    assert_eq!(fit.widths, [96.0, 96.0, 96.0, 150.0]);
}

#[test]
fn a_row_that_scrolls_keeps_room_for_the_all_tabs_button() {
    assert_eq!(tabs_room(300.0, false), 300.0);
    assert_eq!(tabs_room(300.0, true), 272.0);
    assert_eq!(tabs_room(10.0, true), 0.0);
    assert_eq!(tabs_room(-5.0, false), 0.0);
    assert_eq!(tabs_room(f32::NAN, true), 68.0);
}

#[test]
fn a_dragged_drawing_lands_after_the_others_whose_middle_is_left_of_the_pointer() {
    let middles = [50.0, 150.0, 250.0];
    assert_eq!(drop_place(&middles, 0, 200.0), 1);
    assert_eq!(drop_place(&middles, 0, 300.0), 2);
    assert_eq!(drop_place(&middles, 0, 0.0), 0);
    assert_eq!(drop_place(&middles, 2, 100.0), 1);
    assert_eq!(drop_place(&middles, 2, 1000.0), 2);
    assert_eq!(drop_place(&middles, 1, f32::NAN), 0);
}

#[test]
fn a_dragged_drawing_never_lands_past_the_row() {
    let middles = [50.0, 150.0, 250.0];
    assert_eq!(drop_place(&middles, 99, f32::INFINITY), 3);
    assert_eq!(drop_place(&[], 0, 100.0), 0);
    assert_eq!(drop_place(&[f32::NAN, f32::NAN], 0, 100.0), 0);
}
