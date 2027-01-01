use super::super::tests::figure;
use crate::stencils::tests::ink::{Ink, SCALINGS, marks};

/// Where a mark begins, where it ends and how much ink it has.
type Mark = (usize, usize, f32);

/// The rows of marks that the tile of `id` has beside its outlines on a screen of `scaling`, each as its marks from left to right, and the ink of the outlines under them.
fn rows(id: &str, scaling: f32) -> (Vec<Vec<Mark>>, f32) {
    let mut bare = figure(id);
    bare.accents.written = None;
    let (with, without) = (Ink::of_tile(figure(id), scaling, 0.0), Ink::of_tile(bare, scaling, 0.0));
    let under = with.pixels.iter().zip(&without.pixels).filter(|(with, without)| *with - *without > 0.02).map(|(_, without)| without).sum();
    let ink = Ink { side: with.side, pixels: with.pixels.iter().zip(&without.pixels).map(|(with, without)| with - without).collect() };
    let row = |(from, to, _): &Mark| marks(&ink.columns(*from, *to));
    (marks(&ink.rows(0, ink.side)).iter().map(row).collect(), under)
}

#[test]
fn a_calendar_has_rows_of_day_marks_under_its_bar() {
    for scaling in SCALINGS {
        let (rows, under) = rows("ui-controls.calendar", scaling);
        assert_eq!(rows.len(), 4, "scaling {scaling}: {rows:.2?}");
        for row in &rows {
            assert_eq!(row.len(), 7, "scaling {scaling}: {row:.2?}");
            assert!(row.iter().all(|mark| (mark.2 / row[0].2 - 1.0).abs() <= 0.1), "scaling {scaling}: {row:.2?}");
        }
        assert!(under < 0.05, "scaling {scaling}: {under} of the frame and the bar under the marks");
    }
}

#[test]
fn a_directory_has_short_level_lines() {
    for scaling in SCALINGS {
        let (rows, under) = rows("residential-equipment.panel-directory", scaling);
        assert_eq!(rows.len(), 5, "scaling {scaling}: {rows:.2?}");
        // Each is one stroke, longer than it is high, and shorter than the sheet is wide, which is 0.6 of its height.
        let wide = (20.0 * scaling) as usize;
        assert!(
            rows.iter().all(|row| matches!(row.as_slice(), [(from, to, _)] if to - from > 4 && to - from < wide)),
            "scaling {scaling}: {rows:.2?}"
        );
        assert!(under < 0.05, "scaling {scaling}: {under} of the frame under the lines");
    }
}

#[test]
fn a_frame_with_a_few_words_has_no_marks_for_them() {
    for id in ["process", "uml-class.class", "charting.grid", "c4.boundary", "crows-foot.entity"] {
        assert_eq!(figure(id).accents.written, None, "{id}");
    }
}
