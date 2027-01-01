use super::*;

use diacraft_render::print::Orientation::{Landscape, Portrait};

#[test]
fn a_size_gives_its_paper_and_the_way_it_is_held() {
    for ((width, height), want) in [
        ((14.6, 6.1), (None, Landscape)),
        ((6.1, 14.6), (None, Portrait)),
        ((6.0, 6.0), (None, Portrait)),
        ((11.71, 8.27), (None, Landscape)),
        ((7.0, 10.0), (None, Portrait)),
        ((353.0 / 25.4, 250.0 / 25.4), (Some(42), Landscape)),
    ] {
        assert_eq!(paper_of(width, height), want, "{width} by {height}");
    }
}
