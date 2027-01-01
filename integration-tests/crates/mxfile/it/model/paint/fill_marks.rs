//! A fill of marks: `fillStyle` without `sketch=1` opens as a fill pattern whose ground is empty, and a `User` row keeps
//! the keys for a save.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, vtx, warning};

const ROW: &str = "drawio_fill_style";

fn read(keys: &str) -> diacraft_mxfile::Read {
    read_cells(&vtx("s", "1", &format!("fillColor=#336699;{keys}"), 0.0, 0.0, 100.0, 60.0))
}

/// `keys` open as the pattern `pattern` in the fill's color over an empty ground, and none of them is named as a key that was not read.
fn marks(keys: &str, pattern: f64) {
    let read = read(keys);
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FillPattern"), Some(pattern), "{keys}");
    assert_eq!(s.t("FillForegnd").as_deref(), Some("#336699"), "{keys}: the marks have the fill color");
    assert_eq!(s.o("FillBkgndTrans"), Some(1.0), "{keys}: the ground is empty");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()), "{keys}");
}

#[test]
fn hatch_is_lines_that_rise_to_the_right() {
    marks("fillStyle=hatch", 2.0);
    marks("fillStyle=hatch;strokeWidth=3", 2.0);
}

#[test]
fn a_hatch_takes_its_direction_gap_and_weight_from_the_keys() {
    marks("fillStyle=hatch;hachureAngle=45;hachureGap=8", 5.0);
    marks("fillStyle=hatch;hachureAngle=0", 19.0);
    marks("fillStyle=hatch;hachureAngle=90;hachureGap=10", 7.0);
    marks("fillStyle=hatch;hachureAngle=60;hachureGap=6", 5.0);
    marks("fillStyle=hatch;hachureAngle=170;hachureGap=8", 6.0);
    marks("fillStyle=hatch;hachureGap=3", 22.0);
    marks("fillStyle=hatch;fillWeight=3", 16.0);
}

#[test]
fn a_key_of_no_number_or_of_none_or_less_counts_as_no_key() {
    for keys in ["fillStyle=hatch;hachureGap=auto;fillWeight=-1", "fillStyle=hatch;hachureGap=0;hachureAngle=wide", "fillStyle=hatch;fillWeight=0"] {
        marks(keys, 2.0);
    }
}

#[test]
fn cross_hatch_is_lines_both_ways() {
    marks("fillStyle=cross-hatch", 4.0);
    marks("fillStyle=cross-hatch;hachureAngle=0;hachureGap=10", 3.0);
    marks("fillStyle=cross-hatch;hachureAngle=90;hachureGap=5", 23.0);
}

#[test]
fn dashed_is_drawn_as_hatch() {
    marks("fillStyle=dashed", 2.0);
    marks("fillStyle=dashed;hachureAngle=0;hachureGap=8", 6.0);
}

#[test]
fn dots_are_a_stipple_by_the_share_of_the_ground_they_cover() {
    marks("fillStyle=dots", 11.0);
    marks("fillStyle=dots;fillWeight=3;hachureGap=6", 11.0);
    marks("fillStyle=dots;fillWeight=4;hachureGap=5", 9.0);
    marks("fillStyle=dots;fillWeight=1.4;hachureGap=4", 12.0);
    marks("fillStyle=dots;fillWeight=2.7;hachureGap=4", 10.0);
    marks("fillStyle=dots;fillWeight=9;hachureGap=4", 8.0);
}

#[test]
fn zigzag_is_drawn_as_hatch() {
    marks("fillStyle=zigzag", 2.0);
    marks("fillStyle=zigzag;hachureGap=3", 22.0);
}

#[test]
fn zigzag_line_is_drawn_as_hatch() {
    marks("fillStyle=zigzag-line", 2.0);
    marks("fillStyle=zigzag-line;hachureAngle=45;hachureGap=6", 5.0);
}

#[test]
fn any_other_word_is_a_solid_fill_with_no_row() {
    for word in ["solid", "auto", "madeup"] {
        let read = read(&format!("fillStyle={word}"));
        let shape = only(&read);
        let s = S(&shape);
        assert_eq!(s.o("FillPattern"), Some(1.0), "{word}");
        assert!(!s.has("FillBkgndTrans"), "{word}");
        assert_eq!(s.user().get(ROW), None, "{word}");
        assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()), "{word}: the key is read");
    }
}

#[test]
fn a_key_that_tunes_no_marks_is_ignored() {
    let read = read("fillStyle=solid;hachureGap=4;fillWeight=1");
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (2, vec!["fillWeight 1".to_owned(), "hachureGap 1".to_owned()]));
}

#[test]
fn a_gradient_wins_over_the_marks() {
    let read = read("fillStyle=hatch;gradientColor=#FFFFFF");
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FillPattern"), Some(1.0));
    assert_eq!(s.o("FillGradientEnabled"), Some(1.0));
    assert!(!s.has("FillBkgndTrans"));
    assert_eq!(s.user().get(ROW), None);
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (0, Vec::new()));
}

#[test]
fn a_sketch_keeps_the_fill_solid_and_the_keys_tune_the_sketch() {
    let read = read("fillStyle=hatch;hachureGap=4;sketch=1");
    let shape = only(&read);
    let s = S(&shape);
    assert_eq!(s.o("FillPattern"), Some(1.0));
    assert!(!s.has("FillBkgndTrans"));
    assert_eq!(s.user().get(ROW), None);
    assert_eq!(warning(&read, "drawio_effect_dropped").0, 1);
    assert_eq!(warning(&read, "drawio_style_keys_ignored"), (2, vec!["fillStyle 1".to_owned(), "hachureGap 1".to_owned()]));
}

#[test]
fn the_marks_have_the_opacity_of_the_fill_and_no_fill_has_none() {
    let read = read("fillStyle=hatch;fillOpacity=40");
    let shape = only(&read);
    assert_eq!(S(&shape).o("FillForegndTrans"), Some(0.6));

    let none = read_cells(&vtx("s", "1", "fillColor=none;fillStyle=hatch", 0.0, 0.0, 100.0, 60.0));
    let shape = only(&none);
    let s = S(&shape);
    assert_eq!(s.o("FillPattern"), Some(0.0));
    assert_eq!(s.user().get(ROW), None);
}

#[test]
fn the_row_keeps_the_keys_in_their_order_with_numbers_and_auto_alone() {
    for (keys, row) in [
        ("fillStyle=dashed", "fillStyle=dashed"),
        ("fillStyle=hatch;hachureAngle=45;hachureGap=8", "fillStyle=hatch;hachureGap=8;hachureAngle=45"),
        ("fillStyle=cross-hatch;fillWeight=1.50;hachureGap=auto", "fillStyle=cross-hatch;hachureGap=auto;fillWeight=1.50"),
        ("fillStyle=hatch;hachureGap=abc;hachureAngle=-5", "fillStyle=hatch;hachureAngle=-5"),
    ] {
        let read = read(keys);
        let shape = only(&read);
        assert_eq!(S(&shape).user().get(ROW).map(String::as_str), Some(row), "{keys}");
    }
}
