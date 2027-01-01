//! The bounds of a picture, for every two sides.

use super::{MAX_PIXELS, MAX_SIDE, Pixels};

/// In place of the words of a refusal, which are made with `format!`: the law speaks of which sizes are refused.
#[expect(dead_code, reason = "the stub's stand-in for `format!`: only `kani::stub` names it")]
fn no_text(_: std::fmt::Arguments<'_>) -> String {
    String::new()
}

/// Any two sides: a size passes just when both sides are 1 to 16,384 and the picture holds at most 64 million pixels, and its bytes are then four for each.
#[kani::proof]
#[kani::stub(std::fmt::format, no_text)]
fn a_size_passes_inside_the_bounds_alone_and_its_bytes_are_exact() {
    let (width, height): (u32, u32) = (kani::any(), kani::any());
    let sides = width != 0 && height != 0 && width <= MAX_SIDE && height <= MAX_SIDE;
    let pixels = u64::from(width) * u64::from(height);
    match Pixels::check_size(width, height) {
        Ok(bytes) => {
            assert!(sides && pixels <= MAX_PIXELS && pixels > 0);
            assert!(bytes as u64 == pixels * 4);
        }
        Err(_) => {
            assert!(!sides || pixels > MAX_PIXELS);
        }
    }
    kani::cover!(sides & (pixels == MAX_PIXELS), "the largest picture");
    kani::cover!(sides & (pixels > MAX_PIXELS), "sides that pass and a picture that does not");
    kani::cover!((width == 0) & (height == 1), "no width");
}
