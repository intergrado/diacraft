use diacraft_engine::snap::{Axis, GridCells};

use super::*;

#[test]
fn the_lines_of_an_axis_fall_at_the_origin_plus_whole_pitches() {
    let lines: Vec<f64> = marks(Marks { pitch: 0.5, origin: 0.25 }, 0.0, 2.0).map(|m| m.1).collect();
    assert_eq!(lines, vec![0.25, 0.75, 1.25, 1.75]);
    // Far along a page, the lines of a part of it are found without counting from its edge.
    let far: Vec<i64> = marks(Marks { pitch: 0.01, origin: 0.0 }, 290.0, 290.05).map(|m| m.0).collect();
    assert_eq!(far, vec![29_000, 29_001, 29_002, 29_003, 29_004, 29_005]);
}

/// A line one device pixel wide fills the pixel it is centred on, and shares itself between the two it straddles, never three.
#[test]
fn a_line_covers_one_device_pixel_or_shares_one_between_two() {
    let covered = |at: f64| line_pixels(at).unwrap();
    assert_eq!(covered(10.5), [(10, 1.0), (11, 0.0)], "centred on pixel 10");
    let [(a, sa), (b, sb)] = covered(11.0);
    assert_eq!((a, b), (10, 11));
    assert!((sa - 0.5).abs() < 1e-6 && (sb - 0.5).abs() < 1e-6, "between 10 and 11: half each");
    let [(_, sa), (_, sb)] = covered(10.8);
    assert!((sa - 0.7).abs() < 1e-5 && (sb - 0.3).abs() < 1e-5 && (sa + sb - 1.0).abs() < 1e-6);
    // At the left of the screen too.
    assert_eq!(covered(-0.5), [(-1, 1.0), (0, 0.0)]);
    for hostile in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.0e300] {
        assert!(line_pixels(hostile).is_none());
    }
    // The shares darken the paper by what one pixel would: two pixels of 218 made half as opaque add up to the 37 levels of one.
    let t = Tokens::light();
    let drop = |share: f32| 255.0 - (f32::from(t.grid_share(0, share).r()) + 255.0 * (1.0 - share));
    assert!((drop(0.5) * 2.0 - 37.0).abs() <= 2.0, "{}", drop(0.5));
    assert!((drop(0.3) + drop(0.7) - 37.0).abs() <= 2.0);
}

/// The meshes of one painted line: one quad a covered pixel, the width of one device pixel, at both scalings.
#[test]
fn a_painted_line_is_one_device_pixel_wide_at_any_scaling() {
    for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
        let t = Tokens::light();
        let mut mesh = Mesh::default();
        add_line(&mut mesh, 100.5, (0.0, 50.0), ppp, &t, 0, false);
        assert_eq!(mesh.vertices.len(), 4, "{ppp}: one pixel, one quad");
        let xs: Vec<f32> = mesh.vertices.iter().map(|v| v.pos.x).collect();
        let width = xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
        assert!((width * ppp - 1.0).abs() < 1e-4, "{ppp}: {width} points is one device pixel");
        let mut shared = Mesh::default();
        add_line(&mut shared, 100.0, (0.0, 50.0), ppp, &t, 0, true);
        assert_eq!(shared.vertices.len(), 8, "{ppp}: between two pixels, two quads");
        assert!(shared.vertices.iter().all(|v| v.color.a() < 255 && v.color.a() > 100), "half each: {:?}", shared.vertices[0].color);
    }
}

#[test]
fn a_ruler_tick_is_the_pitch_the_ruler_draws_at_the_zoom_in_paper_inches() {
    // A new US drawing's page, in fractional inches, whose ruler halves from the inch. The default density is Fine (32), whose ticks are at least 3 points apart.
    let inches = page(Unit::InchFine, 32.0);
    assert_eq!(ruler_tick(&inches, 96.0, 1.0, true), Some(1.0 / 32.0));
    assert_eq!(ruler_tick(&inches, 48.0, 1.0, true), Some(1.0 / 16.0));
    assert_eq!(ruler_tick(&inches, 24.0, 1.0, false), Some(1.0 / 8.0));
    // The ticks the ruler draws are that far apart.
    let axis = RulerAxis { unit: Unit::InchFine, drawing_scale: 1.0, origin: 0.0 };
    let ticks = ruler_ticks(axis, 48.0, inches.ruler_density.0, 1.0, 0.0, 2.0);
    assert!(ticks.windows(2).all(|t| (t[1].paper - t[0].paper - 1.0 / 16.0).abs() < 1e-12), "{ticks:?}");
    // A ruler in millimetres steps by 1, 2 and 5: at 96 points to an inch a millimetre is 3.78 points, no whole number of pixels, so what is left under the 10 mm between
    // two numbers is the middle, 5 mm. A page drawn at 1:2 (a drawing inch is half a paper inch) has its ticks a sixteenth of a drawing inch apart, a thirty-second of a
    // paper inch.
    let mm = page(Unit::Millimetre, 32.0);
    assert!((ruler_tick(&mm, 96.0, 1.0, true).unwrap() - 5.0 / 25.4).abs() < 1e-12, "{:?}", ruler_tick(&mm, 96.0, 1.0, true));
    let scaled = PageSettings { drawing_scale: 0.5, ..page(Unit::InchFine, 32.0) };
    assert_eq!(ruler_tick(&scaled, 96.0, 1.0, true), Some(1.0 / 32.0));
    // No zoom, no ruler.
    assert_eq!(ruler_tick(&inches, 0.0, 1.0, true), None);
    assert_eq!(ruler_tick(&inches, f64::NAN, 1.0, true), None);
}

/// A ruler in fractional inches or miles (`IN_F`, `MI_F`) counts in halves and their doublings, and feet and inches in halves of
/// its inches; one in decimal inches, miles, feet or yards in tenths, 1, 2 and 5 times a power of ten, as the reference's ruler on a decimal-inch page read (0.5, 0.2, 0.1, 0.05 and 0.02 in).
/// An arrow key's step is the smallest distance of two ticks as the ruler draws them.
#[test]
fn a_ruler_tick_is_the_smallest_distance_of_two_drawn_ticks() {
    // Decimal inches at 100 %: ticks 0.2 in apart, and none half way between two numbers.
    let decimal = page(Unit::Inch, 32.0);
    assert!((ruler_tick(&decimal, 96.0, 1.0, true).unwrap() - 0.2).abs() < 1e-12, "{:?}", ruler_tick(&decimal, 96.0, 1.0, true));
    for unit in [Unit::Inch, Unit::InchFine, Unit::Millimetre, Unit::FeetInches] {
        for density in [8.0, 16.0, 32.0] {
            for points_per_inch in [24.0, 48.0, 96.0, 144.0, 192.0, 384.0, 768.0] {
                for scaling in [1.0, 1.25, 2.0] {
                    let ticks = ruler_ticks(axis(unit, 1.0, 0.0), points_per_inch, density, scaling, 0.0, 30.0);
                    let drawn = ticks.windows(2).map(|t| t[1].paper - t[0].paper).fold(f64::INFINITY, f64::min);
                    let step = ruler_tick(&page(unit, density), points_per_inch, scaling, true).unwrap();
                    assert!((drawn - step).abs() < 1e-9, "{unit:?} {density} {points_per_inch} {scaling}: ticks {drawn} apart, step {step}");
                }
            }
        }
    }
}

#[test]
fn fractional_rulers_count_in_eighths_and_decimal_rulers_in_tenths() {
    let at = |unit: Unit| page(unit, 32.0);
    let near = |a: Option<f64>, b: f64| a.is_some_and(|a| (a - b).abs() < 1e-12);
    assert!(near(ruler_tick(&at(Unit::InchFine), 96.0, 1.0, true), 1.0 / 32.0));
    // At 96 points the ticks are 0.2 in apart.
    for (points_per_inch, tick) in [(96.0, 0.2), (384.0, 0.05), (48.0, 0.5)] {
        let got = ruler_tick(&at(Unit::Inch), points_per_inch, 1.0, true);
        assert!(near(got, tick), "{points_per_inch}: {got:?}");
    }
    for unit in [Unit::InchFine, Unit::MileFine, Unit::FeetInches] {
        assert!(counts_in_halves(unit), "{unit:?}");
    }
    for unit in [Unit::Inch, Unit::Mile, Unit::Foot, Unit::Yard, Unit::Millimetre] {
        assert!(!counts_in_halves(unit), "{unit:?}");
    }
}

#[test]
fn a_ruler_density_the_rules_do_not_name_reads_as_normal() {
    assert_eq!(ruler_tick(&page(Unit::InchFine, 20.0), 96.0, 1.0, true), ruler_tick(&page(Unit::InchFine, 16.0), 96.0, 1.0, true));
}

#[test]
fn marks_are_capped_and_survive_hostile_numbers() {
    assert_eq!(marks(Marks { pitch: 1e-12, origin: 0.0 }, 0.0, 1e9).count(), MAX_MARKS);
    // A pitch that is not a number reads as the base pitch; an origin that is not a number leaves nothing to count from.
    assert_eq!(marks(Marks { pitch: f64::NAN, origin: 0.0 }, 0.0, 10.0).count(), 81);
    assert_eq!(marks(Marks { pitch: 1.0, origin: f64::NAN }, 0.0, 10.0).count(), 0);
    assert_eq!(marks(Marks { pitch: 1.0, origin: 0.0 }, f64::NAN, 3.0).count(), 4);
}

/// The ticks from the zero to the next number of a ruler in `unit` at the drawing scale `scale`, `ppi` points to a paper inch and `density`: how many whole `every` steps
/// each stands from the zero, and its length in eighteenths.
fn between(unit: Unit, scale: f64, ppi: f64, density: f64, every: f64) -> Vec<(i64, i64)> {
    let zero = axis(unit, scale, 0.0);
    let ticks = ruler_ticks(zero, ppi, density, 1.0, 0.0, 2000.0 / ppi);
    let mut taken = Vec::new();
    for tick in &ticks {
        let steps = tick.paper / (scale * inches_per(zero)) / every;
        assert!((steps - steps.round()).abs() < 1.0e-6, "{unit:?} {ppi} {density}: a tick at {steps} steps");
        taken.push((steps.round() as i64, eighteenths(tick)));
        if taken.len() > 1 && tick.label.is_some() {
            break;
        }
    }
    taken
}

/// The places of the ticks between two numbers and their lengths. The units of 1, 2 and 5 go by rank as inches do, a step that is not
/// drawn counting too; no tick stands in the middle where no drawn step reaches it; where half of the numbers' distance is no step of the ladder (5 ft, 500 mm) the
/// middle has 11 and the first step under the numbers 9.
#[test]
fn every_row_of_the_table_has_its_ticks_in_their_places_and_lengths() {
    // The unit, the drawing scale, the points to a paper inch, the density, the step of the ticks and the lengths between two numbers.
    let rows = [
        (Unit::Inch, 1.0, 96.0, 32.0, 0.2, &[9, 9, 9, 9][..]),
        (Unit::Inch, 1.0, 144.0, 32.0, 0.2, &[9, 9, 9, 9]),
        (Unit::Inch, 1.0, 192.0, 32.0, 0.1, &[6, 9, 6, 9, 11, 9, 6, 9, 6]),
        (Unit::Foot, 1.0, 96.0, 32.0, 0.02, &[6, 6, 6, 6, 11, 6, 6, 6, 6]),
        (Unit::Millimetre, 0.02, 96.0, 32.0, 250.0, &[11]),
        (Unit::Millimetre, 1.0, 76.8, 32.0, 1.0, &[6, 9, 6, 9, 11, 9, 6, 9, 6]),
        (Unit::InchFine, 1.0, 9.6, 32.0, 0.5, &[6, 9, 6, 9, 11, 9, 6, 9, 6]),
        (Unit::FeetInches, 1.0 / 48.0, 48.0, 32.0, 3.0, &[4, 6, 4, 9, 4, 6, 4, 9, 4, 11, 4, 9, 4, 6, 4, 9, 4, 6, 4]),
        (Unit::FeetInches, 1.0 / 48.0, 96.0, 32.0, 3.0, &[6, 9, 6, 11, 6, 9, 6]),
        (Unit::FeetInches, 1.0 / 48.0, 96.0, 16.0, 3.0, &[6, 9, 6, 11, 6, 9, 6]),
        (Unit::FeetInches, 1.0 / 48.0, 96.0, 8.0, 6.0, &[9, 11, 9]),
        (Unit::FeetInches, 1.0 / 48.0, 192.0, 32.0, 1.0, &[6, 6, 9, 6, 6, 11, 6, 6, 9, 6, 6]),
        (Unit::Inch, 1.0, 96.0, 8.0, 0.2, &[9, 9, 9, 9]),
    ];
    for (unit, scale, ppi, density, every, lengths) in rows {
        let next = i64::try_from(lengths.len()).unwrap() + 1;
        let want: Vec<(i64, i64)> =
            (0..=next).map(|k| (k, if k == 0 || k == next { 18 } else { lengths[usize::try_from(k - 1).unwrap()] })).collect();
        assert_eq!(between(unit, scale, ppi, density, every), want, "{unit:?} at scale {scale}, {ppi} points to an inch, density {density}");
    }
}

/// At steps of whole feet a number has no inches, at steps of inches it has them.
#[test]
fn a_number_at_whole_feet_has_no_inches() {
    let words = |scale: f64, ppi: f64, lo: f64, hi: f64| -> Vec<String> {
        labelled(&ruler_ticks(axis(Unit::FeetInches, scale, 0.0), ppi, 32.0, 1.0, lo, hi)).into_iter().map(|(l, _)| l).collect()
    };
    // 1/4 in to 1 ft at 100 %: numbers every 2 ft, a quarter inch of paper to a foot.
    assert_eq!(words(1.0 / 48.0, 96.0, -0.5, 1.0), ["-2'", "0'", "2'", "4'"]);
    // At 50 % they stand every 5 ft.
    assert!(words(1.0 / 48.0, 48.0, -6.0, 0.0).contains(&"-20'".to_owned()), "{:?}", words(1.0 / 48.0, 48.0, -6.0, 0.0));
    // At steps of inches as before.
    assert_eq!(words(1.0, 96.0, 0.0, 12.0), ["0\"", "0' 3\"", "0' 6\"", "0' 9\"", "1' 0\""]);
}

/// The labels of the ticks, with where each falls.
fn labelled(ticks: &[Tick]) -> Vec<(String, f64)> {
    ticks.iter().filter_map(|t| t.label.clone().map(|l| (l, t.paper))).collect()
}

fn axis(unit: Unit, drawing_scale: f64, origin: f64) -> RulerAxis {
    RulerAxis { unit, drawing_scale, origin }
}

#[test]
fn a_ruler_with_an_origin_reads_whole_numbers_counted_from_it() {
    // The first ruler laid its ticks from the page's edge and printed the origin away from each: with zero 0.37 inch along, 0.63, 1.63.
    // At 96 points to the inch, a number every inch (a page in fractional inches, as a new US drawing is).
    let ticks = ruler_ticks(axis(Unit::InchFine, 1.0, 0.37), 96.0, 32.0, 1.0, 0.0, 4.0);
    let labels = labelled(&ticks);
    let words: Vec<&str> = labels.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(words, ["0", "1", "2", "3"], "from the ruler's zero, whole inches: {words:?}");
    for (n, (_, paper)) in labels.iter().enumerate() {
        assert!((paper - (0.37 + n as f64)).abs() < 1e-9, "the number {n} falls {paper} inches along");
    }
    // Behind zero the numbers are negative whole inches.
    let behind = ruler_ticks(axis(Unit::InchFine, 1.0, 3.2), 96.0, 32.0, 1.0, 0.0, 4.0);
    assert_eq!(labelled(&behind).iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), ["-3", "-2", "-1", "0"]);
}

#[test]
fn a_page_in_millimetres_counts_millimetres_and_not_inches() {
    // 1 mm is 1/25.4 inch. Zero 1 inch along; at 96 points to the inch a millimetre is 3.78 points: a number every 10 mm, the first that is 30 pixels long, and a tick
    // half way, every 5 mm.
    let ticks = ruler_ticks(axis(Unit::Millimetre, 1.0, 1.0), 96.0, 32.0, 1.0, 0.0, 6.0);
    let labels = labelled(&ticks);
    let words: Vec<&str> = labels.iter().map(|(l, _)| l.as_str()).collect();
    let tens: Vec<String> = (-2..=12).map(|n| (n * 10).to_string()).collect();
    assert_eq!(words, tens, "{words:?}");
    let at = |word: &str| labels.iter().find(|(l, _)| l == word).map(|(_, p)| *p).unwrap();
    assert!((at("0") - 1.0).abs() < 1e-9 && (at("20") - (1.0 + 20.0 / 25.4)).abs() < 1e-9, "20 mm along from zero, not 20 inches");
    // The ticks between are 5 mm apart.
    let paper: Vec<f64> = ticks.iter().map(|t| t.paper).collect();
    assert!((paper[1] - paper[0] - 5.0 / 25.4).abs() < 1e-9);
    // Every number is whole.
    assert!(words.iter().all(|w| w.parse::<i64>().is_ok()), "{words:?}");
}

#[test]
fn the_ruler_measures_at_the_drawing_scale() {
    // In feet, with zero 12 drawing inches along, a point 36 drawing inches along reads 2 feet (the origin taken off, then the
    // unit): ignoring the origin gives 3 and ignoring the unit gives 24. With a page scaled 1 inch of paper to 12 of drawing it is
    // 3 inches along the paper.
    let scale = 1.0 / 12.0;
    let ticks = ruler_ticks(axis(Unit::Foot, scale, 12.0), 96.0, 32.0, 1.0, 0.0, 1.0);
    let labels = labelled(&ticks);
    let at = |word: &str| labels.iter().find(|(l, _)| l == word).map(|(_, p)| *p).unwrap();
    // 2 feet past zero is 12 + 24 = 36 drawing inches, 36 / 12 = 3 paper inches.
    assert!((at("0") - 1.0).abs() < 1e-9, "zero is 12 drawing inches, 1 inch of paper: {}", at("0"));
    let two = ruler_ticks(axis(Unit::Foot, scale, 12.0), 96.0, 32.0, 1.0, 0.0, 4.0);
    let found = labelled(&two).into_iter().find(|(l, _)| l == "2").map(|(_, p)| p).unwrap();
    assert!((found - 3.0).abs() < 1e-9, "2 ft along from zero is 3 inches of paper: {found}");
}

#[test]
fn numbers_are_whole_at_every_zoom_in_every_unit_that_has_a_unit_step() {
    for unit in [Unit::Inch, Unit::Foot, Unit::Millimetre, Unit::Centimetre, Unit::Metre, Unit::Point] {
        for points_per_inch in [4.0, 24.0, 96.0, 384.0] {
            let ticks = ruler_ticks(axis(unit, 1.0, 0.37), points_per_inch, 32.0, 1.0, 0.0, 30.0);
            for (label, _) in labelled(&ticks) {
                let n: f64 = label.parse().unwrap();
                assert!(label.len() <= 10, "{unit:?} at {points_per_inch}: {label}");
                // Zoomed in far enough that a unit is wide, a ruler may number halves, quarters or tenths; never a long decimal.
                assert!(label.split('.').nth(1).is_none_or(|d| d.len() <= 3), "{unit:?} at {points_per_inch}: {label} ({n})");
            }
        }
    }
    // At the usual zoom the numbers of a new drawing's ruler, in fractional inches, are all whole.
    let usual = labelled(&ruler_ticks(axis(Unit::InchFine, 1.0, 0.37), 96.0, 32.0, 1.0, 0.0, 30.0));
    assert!(usual.iter().all(|(l, _)| l.parse::<i64>().is_ok()));
}

#[test]
fn a_ruler_survives_hostile_numbers() {
    let hostile = [f64::NAN, f64::INFINITY, -1.0, 0.0, 1.0e300];
    for a in hostile {
        for b in hostile {
            let _ = ruler_ticks(axis(Unit::Inch, a, b), a, b, a, a, b);
            let _ = ruler_ticks(axis(Unit::Millimetre, b, a), 96.0, 32.0, b, a, b);
        }
    }
    assert!(ruler_ticks(axis(Unit::Inch, 1.0, 0.0), 96.0, 32.0, 1.0, 0.0, 1.0e12).len() <= MAX_MARKS);
    assert!(ruler_ticks(axis(Unit::Inch, 1.0, 0.0), 0.0, 32.0, 1.0, 0.0, 4.0).is_empty());
}

#[test]
fn ruler_numbers_are_short() {
    assert_eq!(ruler_label(0.0), "0");
    assert_eq!(ruler_label(-0.0004), "0");
    assert_eq!(ruler_label(2.0), "2");
    assert_eq!(ruler_label(0.5), "0.5");
    assert_eq!(ruler_label(0.125), "0.125");
    assert_eq!(ruler_label(-1.25), "-1.25");
}

/// On an unscaled page a ruler in decimal miles or kilometres has ticks a few millionths of the unit apart. Each number written must
/// differ from the others and stand where the tick it names falls.
#[test]
fn a_ruler_in_decimal_miles_or_kilometres_writes_numbers_that_differ() {
    for unit in [Unit::Mile, Unit::Kilometre] {
        let per_unit = diacraft_engine::lengths::inches_per_unit(diacraft_engine::lengths::ruler_unit(unit));
        // The numbers of a part of a unit stand 192 points apart and more, so eight inches hold three.
        let found = labelled(&ruler_ticks(axis(unit, 1.0, 0.0), 96.0, 32.0, 1.0, 0.0, 8.0));
        let words: Vec<&str> = found.iter().map(|(l, _)| l.as_str()).collect();
        assert!(words.len() >= 3, "{unit:?}: {words:?}");
        let mut distinct = words.clone();
        distinct.sort_unstable();
        distinct.dedup();
        assert_eq!(distinct.len(), words.len(), "{unit:?}: {words:?}");
        for (word, paper) in &found {
            let read: f64 = word.parse().unwrap();
            assert!((read - paper / per_unit).abs() * per_unit < 1.0e-3, "{unit:?}: {word} at {paper} inches");
        }
    }
}

/// A page's settings in `unit` with both rulers at `density` (32 Fine, 16 Normal, 8 Coarse).
fn page(unit: Unit, density: f64) -> PageSettings {
    PageSettings { ruler_unit: unit, ruler_density: (density, density), ..PageSettings::default() }
}

/// The distances between the numbers along the paper, in the ruler's unit of an inch (`per_inch` units to one paper inch).
fn number_steps(ticks: &[Tick], per_inch: f64) -> Vec<f64> {
    let at: Vec<f64> = labelled(ticks).into_iter().map(|(_, paper)| paper).collect();
    at.windows(2).map(|w| (w[1] - w[0]) * per_inch).collect()
}

/// In inches the ticks are the finest binary part of an inch that leaves 3 pixels (Fine), 6 (Normal) or 12 (Coarse) between them, so they halve with each
/// doubling of the zoom.
#[test]
fn an_inch_ruler_ticks_at_the_finest_binary_part_its_density_leaves_room_for() {
    for (density, parts) in [(32.0, [16.0, 32.0, 64.0, 128.0]), (16.0, [8.0, 16.0, 32.0, 64.0]), (8.0, [4.0, 8.0, 16.0, 32.0])] {
        for (percent, part) in [50.0, 100.0, 200.0, 400.0].into_iter().zip(parts) {
            let ppi = percent * 0.96;
            let tick = ruler_tick(&page(Unit::InchFine, density), ppi, 1.0, true);
            assert_eq!(tick, Some(1.0 / part), "density {density} at {percent}%");
            // And one hair below the zoom, as a view's scale may be, the ticks are the same.
            assert_eq!(
                ruler_tick(&page(Unit::InchFine, density), ppi * (1.0 - 1e-12), 1.0, true),
                Some(1.0 / part),
                "density {density} at {percent}%"
            );
        }
    }
}

/// Between the doublings of the zoom a tick stands a whole number of pixels from the next, so a coarser part is drawn where the finer one would not.
#[test]
fn an_inch_ruler_at_other_zooms_and_at_a_drawing_scale_follows_the_same_rule() {
    for (density, percent, tick) in
        [(32.0, 75.0, 0.125), (32.0, 150.0, 0.0625), (32.0, 80.0, 0.25), (32.0, 25.0, 0.125), (32.0, 10.0, 0.5), (8.0, 25.0, 0.5)]
    {
        assert_eq!(ruler_tick(&page(Unit::InchFine, density), percent * 0.96, 1.0, true), Some(tick), "density {density} at {percent}%");
    }
    // 1 in to 2 in: a tick every sixteenth of a drawn inch, 3 points.
    let half = PageSettings { drawing_scale: 0.5, ..page(Unit::InchFine, 32.0) };
    assert_eq!(ruler_tick(&half, 96.0, 1.0, true), Some(1.0 / 32.0));
}

/// Numbers stand at every inch up to 200 %, at every half inch at 400 % and at every quarter at 800 %.
#[test]
fn an_inch_ruler_numbers_every_inch_up_to_200_percent_and_every_half_inch_at_400() {
    for density in [32.0, 16.0, 8.0] {
        for (percent, step) in [(50.0, 1.0), (100.0, 1.0), (150.0, 1.0), (200.0, 1.0), (300.0, 1.0), (400.0, 0.5), (800.0, 0.25)] {
            let ticks = ruler_ticks(axis(Unit::InchFine, 1.0, 0.0), percent * 0.96, density, 1.0, 0.0, 4.0);
            let steps = number_steps(&ticks, 1.0);
            assert!(!steps.is_empty() && steps.iter().all(|s| (s - step).abs() < 1e-9), "density {density} at {percent}%: {steps:?}");
        }
    }
    let half = ruler_ticks(axis(Unit::InchFine, 1.0, 0.0), 384.0, 32.0, 1.0, 0.0, 2.0);
    let words: Vec<String> = labelled(&half).into_iter().map(|(l, _)| l).collect();
    assert_eq!(words, ["0", "0.5", "1", "1.5", "2"]);
}

/// The shares of the ruler's thickness of the first `take` ticks from the zero, in eighteenths.
fn shares(unit: Unit, points_per_inch: f64, take: usize) -> Vec<i64> {
    let ticks = ruler_ticks(axis(unit, 1.0, 0.0), points_per_inch, 32.0, 1.0, 0.0, 8.0);
    ticks.iter().take(take).map(eighteenths).collect()
}

fn eighteenths(tick: &Tick) -> i64 {
    (f64::from(tick.share) * 18.0).round() as i64
}

/// A tick is as long as its rank under the numbers: at a number the whole thickness, the half between two numbers 11 eighteenths, the quarter 9, the eighth 6,
/// the sixteenth 4 and every finer one 2; on a ruler in 1, 2 and 5 the same, its ladder being 5, 2, 1, 0.5, 0.2 and on.
#[test]
fn a_tick_between_two_numbers_is_as_long_as_its_rank() {
    // 100 %: numbers every inch, ticks every thirty-second.
    let inch = shares(Unit::InchFine, 96.0, 33);
    let by = |k: usize| match k {
        0 | 32 => 18,
        16 => 11,
        8 | 24 => 9,
        4 | 12 | 20 | 28 => 6,
        k if k % 2 == 0 => 4,
        _ => 2,
    };
    assert_eq!(inch, (0..=32).map(by).collect::<Vec<i64>>());
    // 200 %: ticks every sixty-fourth.
    let double = shares(Unit::InchFine, 192.0, 65);
    assert_eq!((double[32], double[16], double[8], double[4], double[2], double[1]), (11, 9, 6, 4, 2, 2));
    // Feet and inches at 100 %, numbers every 3 in: the whole inches between are the longest, then the halves, the quarters and on.
    let feet = shares(Unit::FeetInches, 96.0, 97);
    assert_eq!((feet[0], feet[96]), (18, 18), "a number at 0 and at 3 in");
    assert_eq!((feet[32], feet[64], feet[16], feet[8], feet[4], feet[2], feet[1]), (11, 11, 9, 6, 4, 2, 2));
    // Millimetres at 80 %: ticks of 1 mm with a number every ten, the 5 the longest, then the 2, 4, 6 and 8, then the odd ones.
    assert_eq!(shares(Unit::Millimetre, 76.8, 11), [18, 6, 9, 6, 9, 11, 9, 6, 9, 6, 18]);
    // Decimal inches at 100 %: ticks of 0.2, which are the second run under the numbers, and no tick in the middle, which none of them reaches.
    assert_eq!(shares(Unit::Inch, 96.0, 6), [18, 9, 9, 9, 9, 18]);
}

/// The millimetres step by 1, 2 and 5: the window draws the engine's ticks and numbers, at the display's own pixels.
#[test]
fn a_millimetre_ruler_draws_the_ticks_and_numbers_of_its_zoom_and_display() {
    // The display's scaling, the zoom, the ticks' distance, the numbers' distance, and the step of an arrow key, which is the ticks' distance.
    let table = [
        (1.0, 50.0, 10.0, 20.0, 10.0),
        (1.0, 80.0, 1.0, 10.0, 1.0),
        (1.0, 100.0, 5.0, 10.0, 5.0),
        (1.0, 200.0, 2.5, 5.0, 2.5),
        (1.0, 400.0, 0.2, 2.0, 0.2),
        (1.0, 800.0, 0.1, 1.0, 0.1),
        (1.25, 150.0, 1.0, 5.0, 1.0),
        (2.0, 100.0, 2.0, 10.0, 2.0),
    ];
    for (scaling, percent, pitch, step, key) in table {
        let ppi = percent * 0.96;
        let taken = ruler_tick(&page(Unit::Millimetre, 32.0), ppi, scaling, true).unwrap() * 25.4;
        assert!((taken - key).abs() < 1e-9, "{percent}% at {scaling}: a key step of {taken} mm");
        let ticks = ruler_ticks(axis(Unit::Millimetre, 1.0, 0.0), ppi, 32.0, scaling, 0.0, 8.0);
        let first = (ticks[1].paper - ticks[0].paper) * 25.4;
        assert!((first - pitch).abs() < 1e-9, "{percent}% at {scaling}: a tick every {first} mm");
        let steps = number_steps(&ticks, 25.4);
        assert!(
            !steps.is_empty() && steps.iter().all(|s| (s - step).abs() < 1e-9),
            "{percent}% at {scaling}: numbers {step} mm apart, not {steps:?}"
        );
    }
}

/// Feet and inches tick in halves of an inch and, at a drawing scale of a quarter inch to a foot, in what the scale leaves room for; millimetres at 1 to 100 too.
#[test]
fn a_ruler_at_a_drawing_scale_ticks_and_numbers_what_has_room() {
    let feet = axis(Unit::FeetInches, 1.0, 0.0);
    let ticks = ruler_ticks(feet, 96.0, 16.0, 1.0, 0.0, 2.0);
    assert!((ticks[1].paper - ticks[0].paper - 1.0 / 16.0).abs() < 1e-12);
    assert!(number_steps(&ticks, 1.0).iter().all(|s| (s - 3.0).abs() < 1e-9));
    // 1/4 in = 1 ft: a drawing inch is 1/48 paper inch, 2 points, so 6 points are 3 in and the next step is 3 in; 30 points are 15 in, so the numbers stand every 2 ft.
    let quarter = ruler_ticks(axis(Unit::FeetInches, 1.0 / 48.0, 0.0), 96.0, 16.0, 1.0, 0.0, 11.0);
    assert!((quarter[1].paper - quarter[0].paper - 3.0 / 48.0).abs() < 1e-12, "{quarter:?}");
    assert!(number_steps(&quarter, 48.0).iter().all(|s| (s - 24.0).abs() < 1e-9), "{:?}", number_steps(&quarter, 48.0));
    let hundred = ruler_ticks(axis(Unit::Millimetre, 0.01, 0.0), 96.0, 16.0, 1.0, 0.0, 8.0);
    assert!((hundred[1].paper - hundred[0].paper - 500.0 / 25.4 / 100.0).abs() < 1e-12);
    assert!(number_steps(&hundred, 2540.0).iter().all(|s| (s - 1000.0).abs() < 1e-6), "{:?}", number_steps(&hundred, 2540.0));
}

/// Feet and inches number every 6 in at 50 %, every 3 in at 100 %, every inch at 200 % and every half inch at 400 %, whatever the density, written as feet and inches.
#[test]
fn a_ruler_in_feet_and_inches_numbers_the_first_step_at_least_192_points_long() {
    for density in [32.0, 16.0, 8.0] {
        for (percent, step) in [(25.0, 12.0), (50.0, 6.0), (100.0, 3.0), (200.0, 1.0), (400.0, 0.5), (800.0, 0.25)] {
            let ticks = ruler_ticks(axis(Unit::FeetInches, 1.0, 0.0), percent * 0.96, density, 1.0, 0.0, 24.0);
            let steps = number_steps(&ticks, 1.0);
            assert!(!steps.is_empty() && steps.iter().all(|s| (s - step).abs() < 1e-9), "density {density} at {percent}%: {steps:?}");
        }
    }
    let words = |points_per_inch: f64, origin: f64, hi: f64| -> Vec<String> {
        labelled(&ruler_ticks(axis(Unit::FeetInches, 1.0, origin), points_per_inch, 32.0, 1.0, 0.0, hi)).into_iter().map(|(l, _)| l).collect()
    };
    assert_eq!(words(384.0, 0.0, 1.0), ["0\"", "0' 0.5\"", "0' 1\""]);
    assert_eq!(words(96.0, 0.0, 12.0), ["0\"", "0' 3\"", "0' 6\"", "0' 9\"", "1' 0\""]);
    assert_eq!(words(96.0, 3.0, 6.0), ["-0' 3\"", "0\"", "0' 3\""]);
}

/// The ticks the window's ruler draws are the places a press of an arrow key can take, as the engine works them out, over densities, zooms,
/// displays, units and drawing scales.
#[test]
fn the_ticks_the_ruler_draws_are_the_places_a_press_of_an_arrow_key_takes() {
    let units =
        [Unit::InchFine, Unit::MileFine, Unit::FeetInches, Unit::Inch, Unit::Foot, Unit::Millimetre, Unit::Metre, Unit::Point, Unit::ElapsedWeek];
    for unit in units {
        for density in [32.0, 16.0, 8.0, 20.0] {
            for percent in [10.0, 25.0, 50.0, 90.0, 100.0, 133.0, 200.0, 400.0, 1600.0] {
                for (scale, scaling) in [(1.0, 1.0), (0.5, 1.25), (1.0 / 48.0, 2.0), (4.0, 3.0)] {
                    let zoom = percent * 0.96;
                    let drawn = ruler_tick(&PageSettings { drawing_scale: scale, ..page(unit, density) }, zoom, scaling, true);
                    let cells = GridCells { ruler_unit: unit, ruler_density: (density, density), ..GridCells::default() };
                    let taken = cells.ruler(Axis::X, 1.0 / scale, zoom, scaling).unwrap();
                    let same = drawn.is_some_and(|a| (a - taken.pitch).abs() <= 1.0e-12 * a.max(taken.pitch));
                    assert!(same, "{unit:?} {density} {percent}% {scale} at {scaling}: drawn {drawn:?}, taken {taken:?}");
                    for tick in ruler_ticks(axis(unit, scale, 0.0), zoom, density, scaling, 0.0, 40.0 * taken.pitch) {
                        let on = (tick.paper / taken.pitch - (tick.paper / taken.pitch).round()).abs() < 1.0e-6;
                        assert!(on, "{unit:?} {density} {percent}% {scale} at {scaling}: {tick:?} {taken:?}");
                    }
                }
            }
        }
    }
}

/// A zero moved along the page counts from itself, the numbers behind it negative, and the ticks keep their ranks on both sides of it.
#[test]
fn a_moved_zero_counts_both_ways_from_itself() {
    let ticks = ruler_ticks(axis(Unit::InchFine, 1.0, 2.5), 96.0, 32.0, 1.0, 0.0, 4.0);
    let labels = labelled(&ticks);
    assert_eq!(labels.iter().map(|(l, _)| l.as_str()).collect::<Vec<_>>(), ["-2", "-1", "0", "1"]);
    for (n, (_, paper)) in labels.iter().enumerate() {
        assert!((paper - (0.5 + n as f64)).abs() < 1e-9, "{paper}");
    }
    let at = |paper: f64| ticks.iter().find(|t| (t.paper - paper).abs() < 1e-9).map(eighteenths);
    assert_eq!((at(2.0), at(3.0), at(1.0)), (Some(11), Some(11), Some(11)), "a half inch each side of a number");
    assert_eq!((at(2.25), at(2.75)), (Some(9), Some(9)), "a quarter inch each side of the zero");
}

/// A number never touches the next, whatever the unit, zoom, density and drawing scale.
#[test]
fn a_ruler_number_never_touches_the_next() {
    let units = [Unit::InchFine, Unit::Inch, Unit::FeetInches, Unit::Foot, Unit::Yard, Unit::Millimetre, Unit::Centimetre, Unit::Metre, Unit::Point];
    for unit in units {
        for scale in [1.0, 0.5, 0.01, 4.0] {
            for percent in [10.0, 25.0, 50.0, 75.0, 100.0, 150.0, 200.0, 400.0, 1600.0] {
                for density in [32.0, 16.0, 8.0] {
                    let ticks = ruler_ticks(axis(unit, scale, 1.0), percent * 0.96, density, 1.0, -2.0, 12.0);
                    let numbers = labelled(&ticks);
                    for pair in numbers.windows(2) {
                        let ((word, here), (_, next)) = (&pair[0], &pair[1]);
                        let apart = (next - here) * percent * 0.96;
                        assert!(
                            apart >= word.len() as f64 * 5.5 + 2.0,
                            "{unit:?} {scale} {percent}% {density}: {word} is {apart} points before the next"
                        );
                    }
                }
            }
        }
    }
}

/// The runs of ticks under the numbers of a ruler, in every unit, at zooms from a sixteen thousandth of a point to a unit to sixteen million, at each density and display: each run that a tick falls on is a
/// whole number of ticks, 1 at least, under the distance of the numbers and dividing it, the coarsest first and the ticks themselves last (where half of the distance is no step of the ladder it comes first,
/// and it is the coarsest). The numbers written stand a whole number of the engine's steps apart, however wide they are.
#[test]
fn the_runs_of_ticks_divide_the_distance_of_the_numbers_at_every_zoom() {
    let divides = |part: f64, whole: f64| (whole / part - (whole / part).round()).abs() <= 1.0e-6 * (whole / part) && whole / part > 1.0 - 1.0e-6;
    for (unit, zoom) in Unit::ALL.into_iter().flat_map(|unit| (-112..=192_i32).map(move |zoom| (unit, zoom))) {
        let ppu = (f64::from(zoom) / 8.0).exp2();
        for (density, scaling) in [8.0, 16.0, 32.0].into_iter().flat_map(|density| [1.0, 1.25, 2.0, 3.0].map(|scaling| (density, scaling))) {
            let Some(steps) = ruler_steps(unit, density, ppu, scaling) else { continue };
            for largest in [1.0, 5_000.0, 1.0e9] {
                let number = written_step(unit, steps, ppu, (-largest, largest));
                let runs = runs_under(unit, steps.tick, number);
                let what = || format!("{unit:?} at {ppu} points, density {density}, display {scaling}: {steps:?}, numbers {number} apart, {runs:?}");
                assert!(number.is_finite() && number >= steps.number && divides(steps.number, number) && divides(steps.tick, number), "{}", what());
                let apart = (number / steps.tick).round() as i64;
                let held: Vec<i64> = runs.iter().copied().flatten().collect();
                assert!(held.iter().all(|run| *run >= 1 && *run < apart && apart % run == 0), "{}", what());
                assert!(held.is_sorted_by(|a, b| a > b), "{}", what());
                assert!(apart == 1 || held.last() == Some(&1), "{}", what());
            }
        }
    }
}

/// The longest tick between two numbers ends a point short of the numbers' glyphs, or has no length, however deep they reach into the ruler. Under glyphs of the
/// ruler's font it is no shorter than that.
#[test]
fn the_longest_tick_between_two_numbers_ends_a_point_short_of_the_glyphs() {
    for depth in (0..=24 * 1_024_u16).map(|part| f32::from(part) / 1_024.0) {
        let longest = RANK_SHARES[0] * between_length(depth);
        let clear = RULER_THICKNESS - depth - longest;
        assert!(longest == 0.0 || clear > CLEAR_OF_NUMBERS - 1.0e-5, "{longest} under glyphs of {depth}");
        assert!(depth < 8.0 || longest == 0.0 || clear < CLEAR_OF_NUMBERS + 1.0e-5, "{longest} under glyphs of {depth}: shorter than it need be");
    }
}

/// Half of the distance of two numbers is a step of the ruler's ladder but for 5, 50 and so on, whose half is none: over every distance that numbers can have, in tens on a decimal ruler, in whole
/// units and feet on one counted in halves, and in the parts of a unit and of a foot, which all have their half.
#[test]
fn half_of_every_distance_is_a_step_of_the_ladder_but_for_the_fives() {
    for (power, (first, has_half)) in (-9..=15).flat_map(|power| [(1, true), (2, true), (5, false)].map(|of| (power, of))) {
        let number: f64 = format!("{first}e{power}").parse().unwrap();
        for unit in [Unit::Millimetre, Unit::Inch, Unit::Foot, Unit::Mile] {
            assert_eq!(half_is_a_step(unit, number), has_half, "{number:e} {unit:?}");
        }
        if power >= 0 {
            assert_eq!(half_is_a_step(Unit::InchFine, number), has_half, "{number:e} in");
            assert_eq!(half_is_a_step(Unit::MileFine, number), has_half, "{number:e} mi");
            assert_eq!(half_is_a_step(Unit::FeetInches, 12.0 * number), has_half, "{number:e} ft");
        }
    }
    for part in (-20..=0).map(|power| 2f64.powi(power)).chain([3.0, 6.0]) {
        assert!(half_is_a_step(Unit::FeetInches, part), "{part} in of a foot");
        assert!(part > 1.0 || half_is_a_step(Unit::InchFine, part), "{part} of an inch");
    }
}
