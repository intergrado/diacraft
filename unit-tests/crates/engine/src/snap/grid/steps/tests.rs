use super::*;

const FINE: f64 = 32.0;
const NORMAL: f64 = 16.0;
const COARSE: f64 = 8.0;

/// The tick and the numbers of a ruler in `unit` at `percent` (96 points to a paper inch at 100) on a display of `scaling`, `per_inch` units to an inch.
fn steps(unit: Unit, per_inch: f64, density: f64, percent: f64, scaling: f64) -> RulerSteps {
    ruler_steps(unit, density, 96.0 * percent / 100.0 / per_inch, scaling).unwrap()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1.0e-9 * b.abs().max(1.0)
}

/// In fractional inches a tick is drawn where its ticks stand a whole number of pixels apart, give or take a fortieth, and the density's
/// least distance; the numbers stand at every inch from 30 pixels to an inch on, below 400 %.
#[test]
fn an_inch_ruler_draws_the_finest_binary_part_that_falls_on_whole_pixels() {
    let table = [
        (25.0, [8.0, 4.0, 2.0], 2.0),
        (50.0, [16.0, 8.0, 4.0], 1.0),
        (75.0, [8.0, 8.0, 4.0], 1.0),
        (80.0, [4.0, 4.0, 4.0], 1.0),
        (90.0, [8.0, 8.0, 4.0], 1.0),
        (100.0, [32.0, 16.0, 8.0], 1.0),
        (110.0, [8.0, 8.0, 8.0], 1.0),
        (125.0, [8.0, 8.0, 8.0], 1.0),
        (150.0, [16.0, 16.0, 8.0], 1.0),
        (200.0, [64.0, 32.0, 16.0], 1.0),
        (300.0, [32.0, 32.0, 16.0], 1.0),
        (400.0, [128.0, 64.0, 32.0], 0.5),
    ];
    for (percent, parts, number) in table {
        for (density, part) in [FINE, NORMAL, COARSE].into_iter().zip(parts) {
            let got = steps(Unit::InchFine, 1.0, density, percent, 1.0);
            assert!(near(got.tick, 1.0 / part), "{percent}% {density}: {got:?}");
            assert!(near(got.number, number), "{percent}% {density}: {got:?}");
        }
    }
}

/// A ruler in decimal inches numbers the first of 1, 2 and 5 whole inches that is 30 pixels long, and a part of an inch only where one is at least 192
/// points long; it draws the finest such step under half of that distance which divides it and falls on whole pixels, at the display's own pixels.
#[test]
fn a_ruler_in_decimal_inches_numbers_30_pixels_apart_and_parts_only_from_192_points() {
    let table = [
        (
            1.0,
            [
                (25.0, 0.5, 2.0),
                (50.0, 0.5, 1.0),
                (75.0, 0.5, 1.0),
                (100.0, 0.2, 1.0),
                (150.0, 0.2, 1.0),
                (200.0, 0.1, 1.0),
                (400.0, 0.05, 0.5),
                (800.0, 0.02, 0.5),
            ],
        ),
        (
            1.25,
            [
                (25.0, 0.1, 1.0),
                (50.0, 0.05, 1.0),
                (75.0, 0.1, 1.0),
                (100.0, 0.05, 1.0),
                (150.0, 0.05, 1.0),
                (200.0, 0.05, 1.0),
                (400.0, 0.05, 0.5),
                (800.0, 0.02, 0.5),
            ],
        ),
    ];
    for (scaling, rows) in table {
        for (percent, tick, number) in rows {
            let got = steps(Unit::Inch, 1.0, FINE, percent, scaling);
            assert!(near(got.tick, tick) && near(got.number, number), "{percent}% at {scaling}: {got:?}");
        }
    }
}

/// A metric page numbers 30 pixels apart; a finer tick is drawn only where it divides the numbers' distance and falls on whole pixels, and else the tick
/// is the middle between two numbers.
#[test]
fn a_millimetre_ruler_has_its_middle_and_what_falls_on_whole_pixels_under_it() {
    let table = [
        (
            1.0,
            [
                (50.0, 10.0, 20.0),
                (80.0, 1.0, 10.0),
                (90.0, 5.0, 10.0),
                (100.0, 5.0, 10.0),
                (106.0, 1.0, 10.0),
                (150.0, 5.0, 10.0),
                (200.0, 2.5, 5.0),
                (400.0, 0.2, 2.0),
            ],
        ),
        (
            1.25,
            [
                (25.0, 5.0, 50.0),
                (50.0, 5.0, 20.0),
                (75.0, 2.0, 10.0),
                (100.0, 5.0, 10.0),
                (150.0, 1.0, 5.0),
                (200.0, 2.5, 5.0),
                (400.0, 1.0, 2.0),
                (800.0, 0.5, 1.0),
            ],
        ),
        // Ours: the least distance is twice as large on a display of 2 pixels to a point, and a number of three digits never touches the next.
        (
            2.0,
            [
                (25.0, 10.0, 50.0),
                (50.0, 5.0, 20.0),
                (75.0, 5.0, 10.0),
                (100.0, 2.0, 10.0),
                (150.0, 2.5, 5.0),
                (200.0, 1.0, 5.0),
                (400.0, 0.2, 2.0),
                (800.0, 0.1, 1.0),
            ],
        ),
    ];
    for (scaling, rows) in table {
        for (percent, tick, number) in rows {
            let got = steps(Unit::Millimetre, 25.4, FINE, percent, scaling);
            assert!(near(got.tick, tick) && near(got.number, number), "{percent}% at {scaling}: {got:?}");
        }
    }
    let got = steps(Unit::Millimetre, 25.4, FINE, 800.0, 1.0);
    assert!(near(got.tick, 0.1) && near(got.number, 1.0), "{got:?}");
}

/// Feet and inches number every 6 in at 50 %, every 3 in at 100 %, every inch at 200 % and every half inch at 400 %, and tick under them in binary parts.
#[test]
fn a_ruler_in_feet_and_inches_ticks_under_its_numbers() {
    for (percent, density, tick, number) in [
        (50.0, FINE, 1.0 / 16.0, 6.0),
        (50.0, COARSE, 0.25, 6.0),
        (100.0, FINE, 1.0 / 32.0, 3.0),
        (200.0, FINE, 1.0 / 64.0, 1.0),
        (400.0, FINE, 1.0 / 128.0, 0.5),
    ] {
        let got = steps(Unit::FeetInches, 1.0, density, percent, 1.0);
        assert!(near(got.tick, tick) && near(got.number, number), "{percent}% {density}: {got:?}");
    }
}

/// The least distance is 3, 6 or 12 pixels of the screen, twice that from a display scaling of 2 and three times from 3.
#[test]
fn the_least_distance_is_in_pixels_of_the_screen_and_grows_at_two_and_three() {
    for (density, scaling, least) in [
        (FINE, 1.0, 3.0),
        (FINE, 1.25, 3.0),
        (FINE, 1.75, 3.0),
        (FINE, 2.0, 6.0),
        (FINE, 2.5, 6.0),
        (FINE, 3.0, 9.0),
        (FINE, 4.0, 9.0),
        (NORMAL, 2.0, 12.0),
        (20.0, 1.0, 6.0),
    ] {
        assert!(near(ruler_least_pixels(density, scaling), least), "{density} at {scaling}");
    }
}

/// Every step drawn divides the distance of two numbers, whatever the unit, density, zoom and display.
#[test]
fn every_drawn_step_divides_the_distance_of_two_numbers() {
    let units = [
        (Unit::InchFine, 1.0),
        (Unit::MileFine, 1.0 / 63_360.0),
        (Unit::FeetInches, 1.0),
        (Unit::Inch, 1.0),
        (Unit::Foot, 1.0 / 12.0),
        (Unit::Millimetre, 25.4),
    ];
    for (unit, per_inch) in units {
        for density in [FINE, NORMAL, COARSE] {
            for scaling in [1.0, 1.25, 1.5, 2.0, 3.0] {
                for tenth in 1..400 {
                    let got = steps(unit, per_inch, density, f64::from(tenth) * 10.0, scaling);
                    let times = got.number / got.tick;
                    assert!(
                        times >= 1.0 - 1.0e-9 && (times - times.round()).abs() <= 1.0e-6 * times,
                        "{unit:?} {density} {tenth} {scaling}: {got:?}"
                    );
                }
            }
        }
    }
}

/// The numbers and the ticks of each row of the table. A number stands at whole units from 30 pixels on, and at a part of a unit only
/// where one is at least 192 points long.
#[test]
fn every_row_of_the_table_has_its_numbers_and_ticks() {
    // The unit, the points to a unit, the density, the distance of the numbers and of the ticks.
    let table = [
        (Unit::InchFine, 48.0, FINE, 1.0, 1.0 / 16.0),
        (Unit::InchFine, 384.0, FINE, 0.5, 1.0 / 128.0),
        (Unit::Inch, 96.0, FINE, 1.0, 0.2),
        (Unit::Inch, 144.0, FINE, 1.0, 0.2),
        (Unit::Inch, 192.0, FINE, 1.0, 0.1),
        (Unit::Foot, 1152.0, FINE, 0.2, 0.02),
        (Unit::Millimetre, 96.0 / 25.4 / 50.0, FINE, 500.0, 250.0),
        (Unit::FeetInches, 1.0, FINE, 60.0, 3.0),
        (Unit::FeetInches, 2.0, FINE, 24.0, 3.0),
        (Unit::FeetInches, 2.0, NORMAL, 24.0, 3.0),
        (Unit::FeetInches, 2.0, COARSE, 24.0, 6.0),
        (Unit::FeetInches, 4.0, FINE, 12.0, 1.0),
        (Unit::FeetInches, 96.0, FINE, 3.0, 1.0 / 32.0),
    ];
    for (unit, points_per_unit, density, number, tick) in table {
        let got = ruler_steps(unit, density, points_per_unit, 1.0).unwrap();
        assert!(near(got.number, number) && near(got.tick, tick), "{unit:?} {points_per_unit} {density}: {got:?}");
    }
}

/// Whole units are numbered from 30 pixels on, a part of a unit from 192 points on.
#[test]
fn whole_units_are_numbered_from_30_pixels_on_and_parts_from_192_points_on() {
    for (unit, points_per_unit, number) in [
        (Unit::Inch, 30.2, 1.0),
        (Unit::Inch, 28.3, 2.0),
        (Unit::Inch, 24.0, 2.0),
        (Unit::InchFine, 230.0, 1.0),
        (Unit::InchFine, 383.0, 1.0),
        (Unit::InchFine, 384.0, 0.5),
        (Unit::Foot, 230.0, 1.0),
        (Unit::Foot, 960.0, 0.2),
        (Unit::Foot, 1920.0, 0.1),
    ] {
        let got = ruler_steps(unit, FINE, points_per_unit, 1.0).unwrap();
        assert!(near(got.number, number), "{unit:?} {points_per_unit}: {got:?}");
    }
}

/// Far out, where the numbers are 5, 10, 20 and 50 units apart and more, the numbers are 1, 2 or 5 whole units (feet) apart and every step of the ticks
/// divides the distance of two of them (2 in does not divide 5).
#[test]
fn far_out_the_numbers_are_on_the_ladder_of_one_two_and_five_and_every_tick_divides_them() {
    for (unit, whole) in [(Unit::InchFine, 1.0), (Unit::MileFine, 1.0), (Unit::FeetInches, 12.0), (Unit::Inch, 1.0)] {
        for points_per_unit in [0.3, 0.6, 1.0, 1.44, 1.9, 2.9, 4.8, 6.7, 9.6, 19.2] {
            for density in [FINE, NORMAL, COARSE] {
                for scaling in [1.0, 1.25, 2.0] {
                    let got = ruler_steps(unit, density, points_per_unit, scaling).unwrap();
                    let units = got.number / whole;
                    let mantissa = units / 10f64.powf(units.log10().floor());
                    let on_ladder = [1.0, 2.0, 5.0].iter().any(|m| near(mantissa, *m));
                    assert!(units >= 1.0 && on_ladder, "{unit:?} {points_per_unit} {density} {scaling}: {got:?}");
                    let times = got.number / got.tick;
                    assert!(
                        (times - times.round()).abs() <= 1.0e-6 * times && times >= 1.0 - 1.0e-9,
                        "{unit:?} {points_per_unit} {density} {scaling}: {got:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn numbers_that_make_no_ruler_give_none_and_a_scaling_that_is_no_number_reads_as_one() {
    for points_per_unit in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(ruler_steps(Unit::InchFine, FINE, points_per_unit, 1.0), None, "{points_per_unit}");
    }
    for scaling in [0.0, -2.0, f64::NAN, f64::INFINITY] {
        assert_eq!(ruler_steps(Unit::Millimetre, FINE, 3.78, scaling), ruler_steps(Unit::Millimetre, FINE, 3.78, 1.0), "{scaling}");
    }
    for points_per_unit in [1.0e-12, 1.0e12, 1.0e300] {
        for unit in [Unit::InchFine, Unit::FeetInches, Unit::Millimetre] {
            let got = ruler_steps(unit, FINE, points_per_unit, 1.0);
            assert!(got.is_none_or(|s| s.tick > 0.0 && s.number.is_finite()), "{unit:?} {points_per_unit}: {got:?}");
        }
    }
}

/// The smallest of 1, 2 and 5 times a power of ten that is at least a number: that number itself when it is one, and 1 for what is not above 0.
#[test]
fn the_ladder_climbs_one_two_and_five_times_a_power_of_ten() {
    for (x, step) in [(1.0, 1.0), (1.1, 2.0), (2.0, 2.0), (3.0, 5.0), (7.0, 10.0), (0.3, 0.5), (120.0, 200.0), (0.02, 0.02)] {
        assert!((ladder_at_least(x) - step).abs() < step * 1e-9, "{x}: {}", ladder_at_least(x));
    }
    for x in [0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert!((ladder_at_least(x) - 1.0).abs() < 1e-12, "{x}");
    }
}

/// Past an inch a ruler in feet and inches climbs 3 and 6 in, then whole feet by 1, 2 and 5 times ten.
#[test]
fn the_ladder_of_feet_and_inches_climbs_binary_parts_three_six_and_whole_feet() {
    for (least, step) in [(0.2, 0.25), (1.0, 1.0), (1.5, 3.0), (4.0, 6.0), (7.0, 12.0), (13.0, 24.0), (30.0, 60.0), (100.0, 120.0), (121.0, 240.0)] {
        assert!((feet_ladder_at_least(least) - step).abs() < 1e-12, "{least}: {}", feet_ladder_at_least(least));
    }
    assert!((binary_at_least(3.0 / 96.0) - 1.0 / 32.0).abs() < 1e-15);
}

/// A number of the room of three digits, a sign and its decimals.
#[test]
fn the_room_of_a_number_grows_with_its_digits_decimals_and_sign() {
    for (step, digits, negative, room) in [(1.0, 1, false, 22.0), (20.0, 4, false, 28.0), (0.5, 1, false, 34.0), (0.05, 2, true, 46.0)] {
        assert!(near(ruler_number_room(step, digits, negative), room), "{step} {digits} {negative}: {}", ruler_number_room(step, digits, negative));
    }
}

/// Numbers of every size an `f64` has, seven to a power of ten.
fn numbers_of_every_size() -> impl Iterator<Item = f64> {
    (-323..=308).flat_map(|power| {
        [1.0, 1.999_999_999, 2.0, 3.0, 5.000_000_001, 7.0, 9.999_999_999_999_998].map(|m| format!("{m}e{power}").parse::<f64>().unwrap())
    })
}

/// The powers of ten that the ladder goes by are the library's to a part in 10^12, and the logarithm of a power of ten is on the right side of a whole number or within a hair of it.
#[test]
fn a_step_of_the_ladder_is_the_smallest_that_reaches_a_number_of_any_size() {
    let rungs: Vec<f64> =
        (-9..=16).flat_map(|power| [1, 2, 5].map(|m| format!("{m}e{power}").parse::<f64>().unwrap())).filter(|rung| *rung <= 1.0e16).collect();
    assert_eq!(rungs.len(), 76);
    for x in numbers_of_every_size().filter(|x| x.is_finite() && *x > 0.0) {
        let wanted = rungs.iter().copied().find(|rung| *rung * (1.0 + 1.0e-9) >= x).unwrap_or(1.0e16);
        let step = ladder_at_least(x);
        assert!((step - wanted).abs() <= 1.0e-12 * wanted, "{x:e}: {step:e} and not {wanted:e}");
    }
}

/// The step a search goes on by is larger than the last, for every step a ruler can have, so that no search stands still and no press of an arrow key goes nowhere. The ladder in 1, 2 and 5
/// ends at 10^16 of a unit, where the next step is the last one again.
#[test]
fn the_next_step_of_every_ladder_is_larger_up_to_its_end() {
    for (unit, first, end) in
        [(Unit::InchFine, 2f64.powi(-20), 2f64.powi(60)), (Unit::Millimetre, 1.0e-9, 1.0e16), (Unit::FeetInches, 2f64.powi(-20), 1.2e17)]
    {
        let mut step = first;
        let mut steps = 0;
        while step < end * (1.0 - SLACK) {
            let next = next_ruler_step(unit, step);
            assert!(next.is_finite() && next > 1.19 * step && next < 3.01 * step, "{unit:?} {step:e}: {next:e}");
            let number = next_number_step(unit, step);
            assert!(number >= next && (is_multiple(number, step) || number >= end * (1.0 - SLACK)), "{unit:?} {step:e}: {number:e}");
            step = next;
            steps += 1;
        }
        assert!((70..=90).contains(&steps), "{unit:?}: {steps}");
    }
    assert!(near(next_ruler_step(Unit::Millimetre, 1.0e16), 1.0e16) && near(next_number_step(Unit::Millimetre, 1.0e16), 1.0e16));
}

/// At a zoom of any size a ruler has steps that are finite and above 0, its tick divides the distance of its numbers, and from a billionth of a point to a unit up to a thousand million the
/// search for the numbers ends because their room is found and not because it is stopped.
#[test]
fn a_ruler_at_a_zoom_of_any_size_has_steps_above_zero() {
    for points_per_unit in numbers_of_every_size().filter(|points| points.is_finite() && *points > 0.0) {
        for unit in [Unit::InchFine, Unit::FeetInches, Unit::Millimetre, Unit::Inch] {
            for (density, scaling) in [(FINE, 1.0), (NORMAL, 1.25), (COARSE, 3.0), (f64::NAN, 5.0e-324), (FINE, f64::MAX)] {
                let got = ruler_steps(unit, density, points_per_unit, scaling).unwrap();
                let told = format!("{unit:?} {density} {points_per_unit:e} {scaling:e}: {got:?}");
                assert!([got.tick, got.number].iter().all(|step| step.is_finite() && *step > 0.0), "{told}");
                assert!(got.tick <= got.number && is_multiple(got.number, got.tick), "{told}");
                if unit != Unit::FeetInches && (1.0e-9..=1.0e9).contains(&points_per_unit) {
                    assert!(got.number * points_per_unit >= ruler_number_room(got.number, FEWEST_DIGITS, false), "{told}");
                }
            }
        }
    }
}
