use diacraft_engine::Session;

use super::super::tests::{MASTERS, figure};
use super::*;
use crate::stencils::tests::figure_in_units;
use crate::stencils::tests::ink::{Ink, SCALINGS, SIDE, marks};

/// The sets of dimensions, and whether each runs up the page.
const SETS: [(&str, bool); 6] = [
    ("dimensioning-architectural.horizontal-baseline", false),
    ("dimensioning-architectural.vertical-baseline", true),
    ("dimensioning-engineering.horizontal-baseline", false),
    ("dimensioning-engineering.ordinate-multi-horizontal", false),
    ("dimensioning-engineering.ordinate-multi-vertical", true),
    ("dimensioning-engineering.vertical-baseline", true),
];

/// What the tile of `id` is drawn from.
fn drawn(id: &str) -> Figure {
    *figure(id).accents.simpler.unwrap_or_else(|| panic!("{id} is drawn as it is"))
}

#[test]
fn a_double_line_is_two_level_strokes_with_a_clear_gap() {
    for scaling in SCALINGS {
        let ink = Ink::of_tile(figure("chen.total-participation"), scaling, 0.0);
        // A column in the middle of the line, from the top down.
        let middle = ink.side / 2;
        let strokes = marks(&ink.rows(middle, middle + 1));
        let [upper, lower] = strokes.as_slice() else { panic!("scaling {scaling}: {strokes:?}") };
        assert!((upper.2 / lower.2 - 1.0).abs() <= 0.1 && lower.0 - upper.1 >= 1, "scaling {scaling}: {strokes:?}");
    }
    // One band stays one stroke.
    assert_eq!(figure("chen.link").accents.simpler, None);
}

#[test]
fn the_ticks_of_a_wire_can_be_counted() {
    for (id, count) in [
        ("electrical-telecom.1-wire", 1),
        ("electrical-telecom.2-wire", 2),
        ("electrical-telecom.3-wire", 3),
        ("electrical-telecom.4-wire", 4),
        ("video-surveillance.1-wire", 1),
        ("video-surveillance.2-wire", 2),
        ("video-surveillance.3-wire", 3),
        ("video-surveillance.4-wire", 4),
    ] {
        for scaling in SCALINGS {
            let ink = Ink::of_tile(figure(id), scaling, 0.0);
            // A row of pixels between the line, which is in the middle, and the ends of the ticks, 2.7 points above it.
            let above = ((SIDE / 2.0 - 2.2) * scaling) as usize;
            let ticks = marks(&ink.columns(above, above + 1));
            assert_eq!(ticks.len(), count, "{id}, scaling {scaling}: {ticks:.2?}");
        }
    }
}

#[test]
fn a_long_low_row_shows_three_of_its_pictures() {
    for name in ["meal", "world", "graduation-cap", "money", "two-wheeler", "four-wheeler"] {
        let id = format!("pictogram.{name}");
        let (all, some) = (figure(&id), drawn(&id));
        let outlines = |figure: &Figure| figure.areas.len() + figure.lines.len();
        // Ten in the drawing.
        assert_eq!(outlines(&some) * 10, outlines(&all) * 3, "{id}");
        assert!(some.aspect.1 > 2.5 * all.aspect.1 / all.aspect.0, "{id}: {:?} of {:?}", some.aspect, all.aspect);
    }
    let chain = drawn("embellishments.silt-chain");
    assert_eq!((chain.areas.len(), chain.lines.len()), (3, 0), "three diamonds, and none of the discs at the ends");
    // A row whose pictures are read, one that is upright, and one that is no row of pictures stay as they are.
    for id in ["pictogram.man", "pictogram.star", "building-core.multi-urinal", "warehouse-shipping.roller-shutter", "charting.grid"] {
        assert_eq!(figure(id).accents.simpler, None, "{id}");
    }
}

#[test]
fn a_letter_with_a_tick_is_the_letter_and_the_tick() {
    for id in ["ee-transmission-paths.label", "ee-transmission-paths-classic.label"] {
        let figure = drawn(id);
        let ([word], [tick]) = (figure.accents.words.as_slice(), figure.lines.as_slice()) else { panic!("{id}: {figure:?}") };
        assert_eq!(word.text, "T", "{id}");
        let (from, to) = (tick[0], tick[tick.len() - 1]);
        assert!((from.0 - to.0).abs() > 0.05 && (from.1 - to.1).abs() > 0.05, "{id}: slanted, {tick:?}");
        // The letter is as high as the picture or nearly so, and the tick at its middle is smaller than it is.
        assert!(word.size > 0.9 && crate::edit::geom::distance(from, to) < 1.0, "{id}: {word:?}, {tick:?}");
        // The square of the tile is laid round them both.
        assert_eq!(figure.shown(), ((0.0, 0.0), figure.aspect), "{id}");
    }
}

/// The figure of the built-in master `id` on a page of `units`.
fn figure_on(id: &str, units: &str) -> Figure {
    let master = MASTERS.iter().find(|master| master.id == id).unwrap_or_else(|| panic!("no master {id}"));
    figure_in_units(&mut Session::new(), None, master, units).unwrap_or_else(|| panic!("{id} has no figure"))
}

/// A set of dimensions has one line after its drop, or one leader. Its tile shows it as three, which a person can count at every scaling, and what is dragged is what a drop gives.
#[test]
fn the_tile_of_a_set_of_dimensions_shows_three_of_its_lines_and_a_drop_has_one() {
    for units in ["metric", "us"] {
        for (id, is_upright) in SETS {
            let figure = figure_on(id, units);
            let what = format!("{id} on a {units} page");
            let is_baseline = id.ends_with("-baseline");
            // The extension line at the begin, and for each line that shows its own one, the line and its two ends.
            let lines = |count: usize| if is_baseline { 1 + 4 * count } else { count };
            let tile = figure.accents.simpler.as_deref().unwrap_or_else(|| panic!("{what} is drawn as it drops"));
            assert_eq!((figure.lines.len(), tile.lines.len()), (lines(1), lines(3)), "{what}");
            assert_eq!(tile.shown(), ((0.0, 0.0), tile.aspect), "{what}: the picture is as large as its lines");
            for scaling in SCALINGS {
                let ink = Ink::of_tile(figure_on(id, units), scaling, 0.0);
                // Across the lines of a baseline, a third of the way along them, and across the leaders in the middle of the picture.
                let third = SIDE / 3.0;
                let at = match (is_baseline, is_upright) {
                    (false, _) => SIDE / 2.0,
                    (true, false) => third,
                    (true, true) => SIDE - third,
                };
                let at = (at * scaling) as usize;
                let across = if is_baseline == is_upright { ink.columns(at, at + 1) } else { ink.rows(at, at + 1) };
                let strokes = marks(&across);
                assert_eq!(strokes.len(), 3, "{what}, scaling {scaling}: {strokes:.2?}");
            }
        }
    }
    // The single dimensions are shown as they drop.
    for id in ["dimensioning-engineering.horizontal", "dimensioning-architectural.vertical", "dimensioning-engineering.ordinate-horizontal"] {
        assert_eq!(figure(id).accents.simpler, None, "{id}");
    }
}

#[test]
fn a_simpler_picture_counts_in_what_the_window_keeps() {
    let world = figure("pictogram.world");
    let simpler = world.accents.simpler.as_ref().unwrap().held_bytes();
    let without = Figure { accents: Accents { simpler: None, ..Accents::default() }, ..Figure::default() }.held_bytes();
    assert!(simpler > without && world.held_bytes() > simpler, "{simpler} and {}", world.held_bytes());
}
