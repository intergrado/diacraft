use super::GradientKind;

#[test]
fn top_is_4_and_bottom_is_5() {
    assert_eq!(GradientKind::Radial.dir_at("top"), Some(4));
    assert_eq!(GradientKind::Radial.dir_at("bottom"), Some(5));
    assert_eq!(GradientKind::origin_of(4), "top");
    assert_eq!(GradientKind::origin_of(5), "bottom");
    // The rectangular layouts have no middle of an edge.
    assert_eq!((GradientKind::Rectangular.dir_at("top"), GradientKind::Rectangular.dir_at("bottom")), (None, None));
}

#[test]
fn every_origin_of_a_radial_and_a_rectangular_layout_is_its_own_again() {
    for dir in 1..=12 {
        let kind = GradientKind::of_dir(dir);
        assert_eq!(kind.dir_at(GradientKind::origin_of(dir)), Some(dir), "direction {dir}");
    }
}
