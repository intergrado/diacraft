use super::*;

use Orientation::{Landscape, Portrait};

#[test]
fn a_size_is_the_paper_it_is_within_a_pixel_of() {
    for ((width, height), want) in [
        ((850.0, 1100.0), (Some(1), Portrait)),
        ((1100.0, 850.0), (Some(1), Landscape)),
        ((851.0, 1099.0), (Some(1), Portrait)),
        ((851.1, 1100.0), (None, Portrait)),
        ((827.0, 1169.0), (Some(9), Portrait)),
        ((1169.29, 826.77), (Some(9), Landscape)),
        ((1169.0, 1654.0), (Some(8), Portrait)),
        ((413.0, 583.0), (Some(70), Portrait)),
        ((1100.0, 1700.0), (Some(3), Portrait)),
        ((850.0, 1400.0), (Some(5), Portrait)),
        ((3400.0, 4400.0), (Some(26), Portrait)),
        // JIS B4, and the ISO B4 that is no envelope.
        ((1011.81, 1433.07), (Some(12), Portrait)),
        ((1390.0, 980.0), (Some(42), Landscape)),
        ((984.25, 1389.76), (Some(42), Portrait)),
        ((1600.0, 900.0), (None, Landscape)),
        ((3300.0, 4681.0), (None, Portrait)),
        ((f64::NAN, 1100.0), (None, Portrait)),
        ((f64::INFINITY, 850.0), (None, Landscape)),
    ] {
        assert_eq!(printer_paper(width, height), want, "{width} by {height}");
    }
}

/// Every code is one that a page can print on.
#[test]
fn each_paper_of_the_first_list_is_in_the_table() {
    for ((width, height), kind) in FIRST {
        let paper = diacraft_render::print::paper(kind).expect("a paper of the table");
        assert!((paper.width * 100.0 - width).abs() < 26.0 && (paper.height * 100.0 - height).abs() < 51.0, "{kind}");
    }
}
