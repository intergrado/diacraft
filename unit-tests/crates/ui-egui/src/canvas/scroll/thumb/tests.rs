use super::*;

fn near(found: f32, wanted: f32) -> bool {
    (found - wanted).abs() < 0.001
}

#[test]
fn the_thumb_is_the_share_of_the_range_in_view_and_stands_where_the_view_is() {
    let axis = Axis::of((-8.5, 10.0), (0.0, 8.5), 8.5);
    let thumb = Thumb::of(&axis, 255.0);
    assert!(near(thumb.length, 100.0) && thumb.at == 0.0, "{thumb:?}");
    let end = Axis::of((7.0, 10.0), (0.0, 8.5), 8.5);
    let thumb = Thumb::of(&end, 255.0);
    assert!(near(thumb.at + thumb.length, 255.0), "{thumb:?}");
    assert!((thumb.fraction_at(thumb.at) - 1.0).abs() < 1e-6);
    assert_eq!(thumb.fraction_at(-50.0), 0.0);
}

#[test]
fn a_thumb_is_never_shorter_than_twenty_points_nor_longer_than_its_track() {
    let tiny = Axis::of((0.0, 0.01), (-1000.0, 1000.0), 1.0);
    assert_eq!(Thumb::of(&tiny, 300.0).length, 20.0);
    assert_eq!(Thumb::of(&tiny, 8.0).length, 8.0, "a track shorter than the least thumb");
    let gone = Thumb::of(&tiny, f32::NAN);
    assert_eq!((gone.at, gone.length, gone.free), (0.0, 0.0, 0.0));
    assert_eq!(gone.fraction_at(5.0), 0.0);
}
