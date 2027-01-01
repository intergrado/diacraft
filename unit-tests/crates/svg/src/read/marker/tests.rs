use super::*;
use diacraft_container::xml::El;

const FRAME: Frame = Frame { width: 200.0, height: 100.0, font_size: 16.0 };

fn marker(attributes: &[(&str, &str)]) -> Result<Option<Marker>, ReadError> {
    let attrs = attributes.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect();
    let el = El { name: "marker".to_owned(), attrs, children: Vec::new() };
    Marker::read(&el, FRAME)
}

fn read(attributes: &[(&str, &str)]) -> Marker {
    marker(attributes).unwrap_or_else(|e| panic!("{attributes:?}: {e:?}")).unwrap_or_else(|| panic!("{attributes:?}: draws nothing"))
}

#[track_caller]
fn at(got: Point, want: (f64, f64)) {
    assert!((got.x - want.0).abs() < 1e-9 && (got.y - want.1).abs() < 1e-9, "{got:?}, wanted {want:?}");
}

#[test]
fn a_marker_is_three_by_three_of_the_line_width_with_its_reference_at_the_origin() {
    let m = read(&[]);
    assert!((m.scale(4.0) - 4.0).abs() < 1e-12);
    at(m.placement(Point::new(10.0, 20.0), 0.0, m.scale(4.0)) * Point::new(1.0, 1.0), (14.0, 24.0));
}

#[test]
fn a_view_box_is_fitted_into_the_tile_and_the_reference_point_stands_on_the_vertex() {
    let m = read(&[("viewBox", "0 0 10 10"), ("markerWidth", "6"), ("markerHeight", "6"), ("refX", "10"), ("refY", "5")]);
    let placement = m.placement(Point::new(100.0, 50.0), 0.0, m.scale(2.0));
    at(placement * Point::new(10.0, 5.0), (100.0, 50.0));
    at(placement * Point::new(0.0, 0.0), (88.0, 44.0));
}

#[test]
fn a_marker_in_user_space_is_not_scaled_by_the_line() {
    assert!((read(&[("markerUnits", "userSpaceOnUse")]).scale(9.0) - 1.0).abs() < 1e-12);
}

#[test]
fn the_keywords_of_a_reference_point_are_of_the_view_box() {
    let m = read(&[("viewBox", "0 0 10 8"), ("refX", "center"), ("refY", "bottom")]);
    at(m.placement(Point::ZERO, 0.0, 1.0) * Point::new(5.0, 8.0), (0.0, 0.0));
}

#[test]
fn a_tile_or_a_view_box_of_no_size_draws_nothing() {
    for attributes in [[("markerWidth", "0")], [("markerHeight", "0")], [("viewBox", "0 0 0 8")], [("viewBox", "0 0 8 0")]] {
        assert!(matches!(marker(&attributes), Ok(None)), "{attributes:?}");
    }
}

#[test]
fn what_cannot_be_read_is_refused() {
    for attributes in [[("markerWidth", "-1")], [("markerWidth", "wide")], [("markerUnits", "inches")], [("orient", "north")], [("refX", "nine")]] {
        assert!(matches!(marker(&attributes), Err(ReadError::Malformed { .. })), "{attributes:?}");
    }
}
