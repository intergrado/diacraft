use super::*;

#[test]
fn the_rows_of_a_print_scale_say_it_again() {
    for (scale, paper, texts) in [
        (2.0, (850.0, 1100.0), ["2", "850 1100"]),
        (0.1, (1169.0, 826.77), ["0.1", "1169 826.77"]),
        (0.001, (1.0, 1_000_000.0), ["0.001", "1 1000000"]),
        (1_000.0, (850.5, 1100.0), ["1000", "850.5 1100"]),
    ] {
        let print = PrintScale { scale, paper };
        let rows = print.rows();
        assert_eq!(rows.clone().map(|(name, _)| name), [PRINT_SCALE_ROW, PRINT_PAPER_ROW]);
        assert_eq!(rows.map(|(_, text)| text), texts);
        assert_eq!(PrintScale::from_rows(texts[0], texts[1]), Some(print));
        assert!((print.zoom() * scale - 1.0).abs() < 1e-12);
    }
}

#[test]
fn texts_that_no_file_may_hold_say_no_print_scale() {
    for scale in ["", "two", "0", "-2", "NaN", "inf", "1000.1", "0.0009", " 2"] {
        assert_eq!(PrintScale::from_rows(scale, "850 1100"), None, "the scale {scale:?}");
    }
    for paper in ["", "850", "850 ", " 1100", "850x1100", "850 1100 1", "0 1100", "850 -1", "NaN 1100", "850 inf", "850 1000001"] {
        assert_eq!(PrintScale::from_rows("2", paper), None, "the paper {paper:?}");
    }
}

#[test]
fn a_scale_that_a_file_says_as_1_is_none() {
    let at = |scale: f64| PrintScale { scale, paper: (850.0, 1100.0) }.is_one();
    assert_eq!([1.0, 1.000_04, 0.999_96].map(at), [true; 3]);
    assert_eq!([1.000_1, 0.999, 2.0].map(at), [false; 3]);
}
