use std::sync::Arc;

use diacraft_doc::Document;

use super::*;
use crate::stencil::ensure_master;

/// A drawing that holds the built-in master `id`, and the master's number in it.
fn with_master(id: &str) -> (Document, u32) {
    let mut doc = Document::new_blank();
    let master = ensure_master(&mut doc, find_master(id).unwrap()).unwrap();
    (doc, master)
}

/// The marks of the picture of the built-in line pattern `line-patterns.<short>`.
fn marks_of(short: &str) -> Vec<(f64, f64)> {
    let (doc, master) = with_master(&format!("line-patterns.{short}"));
    LinePicture::of(&doc, master).unwrap().marks().to_vec()
}

/// The six patterns of single dashes stand at one scale: dashes of twice the length are twice as long. Catches a scale made for each master, which makes them look alike.
#[test]
fn the_patterns_of_single_dashes_share_one_scale() {
    for (short, long) in [("dashed2", "dashed"), ("dashed", "dashedx2"), ("hidden2", "hidden"), ("hidden", "hiddenx2")] {
        let length = |name: &str| marks_of(name)[0].1 - marks_of(name)[0].0;
        let times = length(long) / length(short);
        assert!((1.9..=2.2).contains(&times), "{long} over {short}: {times}");
    }
}

/// The longest form of a line type shows one repeat and a quarter, and the two shorter forms stand at its scale.
#[test]
fn the_forms_of_a_line_type_stand_at_the_scale_of_the_longest() {
    for (short, apart) in [("dot2", 0.2), ("dot", 0.4), ("dotx2", 0.8)] {
        let marks = marks_of(short);
        assert!((marks[1].0 - marks[0].0 - apart).abs() < 1.0e-6, "{short}: {marks:?}");
        assert!(marks.iter().all(|mark| (mark.1 - mark.0).abs() < 1.0e-9), "{short} is of dots: {marks:?}");
    }
}

/// A line pattern that is not built in shows two repeats and a half.
#[test]
fn a_line_pattern_of_another_program_shows_two_repeats_and_a_half() {
    let (mut doc, master) = with_master("line-patterns.dashed");
    let held = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    held.unique_id = None;
    held.raw = Default::default();
    let marks = LinePicture::of(&doc, master).unwrap().marks().to_vec();
    assert_eq!(marks.len(), 3, "{marks:?}");
    assert!((marks[2].1 - 1.0).abs() < 1.0e-9, "{marks:?}");
}

#[test]
fn a_master_that_is_no_line_pattern_has_no_picture() {
    let (doc, master) = with_master("rectangle");
    assert_eq!(LinePicture::of(&doc, master), None);
}

#[test]
fn a_piece_that_holds_a_run_twice_repeats_the_run() {
    assert_eq!(repeated(&[0.0, 4.0, 0.0, 4.0]), [0.0, 4.0]);
    assert_eq!(repeated(&[3.0, 1.0, 0.0, 1.0]), [3.0, 1.0, 0.0, 1.0]);
}

/// A mark that the end of the picture cuts to a sliver is left out and a dot at the end stays. A repeat of next to no length ends at the most marks: a file's master may hold one.
#[test]
fn the_marks_end_with_the_picture_and_with_the_most_marks() {
    assert_eq!(laid(&[5.0, 5.0], 10.1).len(), 1);
    assert_eq!(laid(&[0.0, 5.0], 10.0).len(), 3);
    assert_eq!(laid(&[0.0, 1.0e-12], 1.0).len(), MOST_MARKS);
}

/// Of the built-in masters that are line patterns, those of Custom Line Patterns show their line, and the signal line whose marks are dashes. The marks of the other signal lines are no dashes:
/// their tiles and icons show their pieces.
#[test]
fn of_the_built_in_line_patterns_those_of_dashes_and_dots_show_their_line() {
    let (mut shown, mut asked) = (Vec::new(), 0);
    let lines = crate::stencil::all_masters().filter(|spec| spec.pattern().is_some_and(|pattern| pattern.word() == "line"));
    for spec in lines {
        asked += 1;
        let (doc, master) = with_master(spec.id);
        if LinePicture::of(&doc, master).is_some() {
            shown.push(spec.id);
        }
    }
    assert!(asked > 27, "{asked} line patterns");
    let (own, others): (Vec<&str>, Vec<&str>) = shown.iter().partition(|id| id.starts_with("line-patterns."));
    assert_eq!(own.len(), 24, "{own:?}");
    assert_eq!(others, ["pe-instruments.pid-electrical-3"]);
}
