//! Kani harnesses of the line height of a paragraph as `SpLine` holds it ([`spline`], [`paste_line`]). Letters of every size and every share in hundredths are held by unit tests.

use super::*;

/// The measure of a paragraph pasted into a room whose lines are `line` high, no run of it with a line height of its own.
fn pasted(line: LineHeight) -> Measure {
    let room = Room { line, ..Room::root(12.0) };
    Measure { room, before: 0.0, mark: None, largest: 0.0, tallest: 0.0, factor: 0.0 }
}

/// [`spline`] of **any** height, no number and the infinite ones too, for letters of any finite size: no line height, or a finite share, negative and no less than a hundredth, also
/// where the share of letters next to no size is past the largest number.
#[kani::proof]
fn a_line_height_is_none_or_a_finite_share() {
    let (height, size): (f64, f64) = (kani::any(), kani::any());
    kani::assume(size.is_finite());
    let got = spline(height, size);
    assert!(got.is_none_or(|line| line.is_finite() & (line <= -0.01)));
    assert!((size > 0.0) | got.is_none());
    kani::cover!(got.is_some_and(|line| line < -1.0), "a line higher than its letters");
    kani::cover!(got.is_none() & (size > 1.0), "the plain line height");
    kani::cover!(got.is_none() & (size > 0.0) & (size < 1.0e-300), "letters of next to no size");
}

/// [`paste_line`] of a line height without a unit, any number of sixteenths up to 15, for letters of any power of two of px from an eighth to 512: that share for every size, and none for no
/// share but the plain 1.2, which is no number of sixteenths.
#[kani::proof]
fn a_line_height_without_a_unit_is_its_own_share_for_letters_of_every_size() {
    let (sixteenths, power): (u8, i8) = (kani::any(), kani::any());
    kani::assume((sixteenths > 0) & (sixteenths < 240) & (-3..=9).contains(&power));
    let share = f64::from(sixteenths) / 16.0;
    let size = f64::from_bits(((1023 + i64::from(power)) as u64) << 52);
    assert!(paste_line(pasted(LineHeight::Share(share)), size, 0.0) == Some(-share));
    kani::cover!((share == 1.5) & (size == 16.0), "one and a half lines");
}

/// [`paste_line`] of a line height in px, any number of sixteenths, for the same letters: the height over the size, held to a hundredth at the least.
#[kani::proof]
fn a_line_height_in_px_is_its_share_of_the_letters() {
    let (sixteenths, power): (u16, i8) = (kani::any(), kani::any());
    kani::assume((-3..=9).contains(&power));
    let height = f64::from(sixteenths) / 16.0;
    let size = f64::from_bits(((1023 + i64::from(power)) as u64) << 52);
    let got = paste_line(pasted(LineHeight::Px(height)), size, 0.0);
    // The share is kept in millionths.
    assert!(got.is_some_and(|line| (-line * size - height).abs() <= size * 0.000_001 || (line == -0.01) & (height < size * 0.010_001)));
    kani::cover!((height == 24.0) & (size == 16.0), "one and a half lines");
    kani::cover!(height == 0.0, "lines of no height");
}
