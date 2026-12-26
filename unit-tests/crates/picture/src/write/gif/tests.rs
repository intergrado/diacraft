//! The sides a GIF holds.

use super::side;
use crate::PictureError;

#[test]
fn a_side_past_65_535_pixels_is_refused_in_words() {
    assert_eq!(side(1), Ok(1));
    assert_eq!(side(65_535), Ok(65_535));
    let why = "a side of a GIF is at most 65,535 pixels, not 65536".to_owned();
    assert_eq!(side(65_536), Err(PictureError::Refused(why)));
}
