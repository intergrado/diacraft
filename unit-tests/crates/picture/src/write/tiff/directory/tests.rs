//! The numbers of a directory.

use super::{place, ten_thousandths};
use crate::PictureError;

#[test]
#[cfg(target_pointer_width = "64")]
fn a_file_past_4_gib_is_refused_in_words() {
    let last = usize::try_from(u32::MAX).unwrap();
    assert_eq!(place(last), Ok(u32::MAX));
    let why = "the picture is too large for a TIFF, which holds at most 4 GiB".to_owned();
    assert_eq!(place(last + 1), Err(PictureError::Refused(why)));
}

#[test]
fn a_resolution_is_kept_to_a_ten_thousandth() {
    assert_eq!(ten_thousandths(72.5), 725_000);
    assert_eq!(ten_thousandths(65_535.0), 655_350_000);
}
