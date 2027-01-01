//! What a picture may hold.

use diacraft_picture::{MAX_SIDE, PictureError, Pixels};

/// The words of a refusal.
fn refused<T: std::fmt::Debug>(result: Result<T, PictureError>) -> String {
    match result {
        Err(PictureError::Refused(why)) => why,
        other => panic!("not refused: {other:?}"),
    }
}

#[test]
fn a_picture_keeps_what_it_is_given() {
    let pixels = Pixels::new(2, 1, vec![1, 2, 3, 4, 5, 6, 7, 8], (96.0, 120.0)).unwrap();
    assert_eq!((pixels.width(), pixels.height(), pixels.ppi()), (2, 1, (96.0, 120.0)));
    assert_eq!(pixels.rgba(), [1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn a_picture_with_the_wrong_number_of_bytes_is_refused() {
    let short = refused(Pixels::new(2, 2, vec![0; 15], (96.0, 96.0)));
    assert_eq!(short, "a picture of 2 by 2 pixels takes 16 bytes, not 15");
    let long = refused(Pixels::new(1, 1, vec![0; 8], (96.0, 96.0)));
    assert_eq!(long, "a picture of 1 by 1 pixels takes 4 bytes, not 8");
}

#[test]
fn a_side_is_1_to_16384_pixels() {
    for (width, height) in [(0, 1), (1, 0), (MAX_SIDE + 1, 1), (1, MAX_SIDE + 1), (u32::MAX, u32::MAX)] {
        let why = refused(Pixels::check_size(width, height));
        assert_eq!(why, format!("a side of a picture is 1 to 16,384 pixels, not {width} by {height}"));
    }
    assert_eq!(Pixels::check_size(MAX_SIDE, 1).unwrap(), 65_536);
    assert_eq!(refused(Pixels::new(0, 0, Vec::new(), (96.0, 96.0))), "a side of a picture is 1 to 16,384 pixels, not 0 by 0");
}

#[test]
fn a_picture_holds_at_most_64_million_pixels() {
    assert_eq!(Pixels::check_size(8_192, 8_192).unwrap(), 256 * 1024 * 1024);
    assert_eq!(refused(Pixels::check_size(8_193, 8_192)), "a picture holds at most 67,108,864 pixels, not 8193 by 8192");
    assert!(Pixels::check_size(16_384, 4_096).is_ok());
    assert_eq!(refused(Pixels::check_size(16_384, 4_097)), "a picture holds at most 67,108,864 pixels, not 16384 by 4097");
}

#[test]
fn a_resolution_is_1_to_65535_pixels_to_the_inch() {
    for bad in [0.0, 0.5, -1.0, 65_536.0, f64::NAN, f64::INFINITY] {
        for ppi in [(bad, 96.0), (96.0, bad)] {
            let why = refused(Pixels::new(1, 1, vec![0; 4], ppi));
            assert_eq!(why, "a resolution is 1 to 65,535 pixels to the inch");
        }
    }
    assert!(Pixels::new(1, 1, vec![0; 4], (1.0, 65_535.0)).is_ok());
}
