//! Kani proofs of where a colour stands on the wheel (`Tone::hue`), by which the tiles tell the colours of a figure apart: from 0 up to 1, never on 1, and in the sixth of its strongest channel.

use super::{HUED, Tone};

/// In place of `f64::rem_euclid`, whose remainder Kani lets be any number: the remainder by 1 of a number under 1 either way, which is itself, or itself and 1 where it is below 0. The proofs fail
/// for a number that is not under 1 either way.
fn remainder_by_one(x: f64, by: f64) -> f64 {
    assert!(by == 1.0 && x > -1.0 && x < 1.0);
    if x < 0.0 { x + 1.0 } else { x }
}

/// The greatest and the least channel of `tone`.
fn ends(tone: Tone) -> (u8, u8) {
    (tone.r.max(tone.g).max(tone.b), tone.r.min(tone.g).min(tone.b))
}

/// `hue` of `tone`: none for a grey, whose strongest and weakest channels lie under [`HUED`] apart, and else a place from 0 up to 1. → what it gave.
fn hue_law(tone: Tone) -> Option<f64> {
    let (most, least) = ends(tone);
    let got = tone.hue();
    assert!(got.is_some() == (most - least >= HUED));
    if let Some(at) = got {
        assert!((0.0..1.0).contains(&at));
    }
    got
}

/// Red: the last sixth of the wheel and the first, before 0 where there is more blue than green and from 0 on where there is not.
#[kani::proof]
#[kani::stub(f64::rem_euclid, remainder_by_one)]
fn a_red_stands_in_the_last_sixth_of_the_wheel_or_the_first() {
    let tone = Tone { r: kani::any(), g: kani::any(), b: kani::any() };
    kani::assume(tone.r >= tone.g && tone.r >= tone.b);
    let got = hue_law(tone);
    if let Some(at) = got {
        assert!(if tone.g >= tone.b { at <= 1.0 / 6.0 } else { at >= 5.0 / 6.0 });
    }
    kani::cover!(got == Some(0.0), "red itself");
    kani::cover!(got.is_some() & (tone.b > tone.g), "a red just under the end of the wheel");
    kani::cover!(got.is_none() & (tone.r == 255), "a light grey");
}

/// Green: from a sixth to a half.
#[kani::proof]
#[kani::stub(f64::rem_euclid, remainder_by_one)]
fn a_green_stands_from_a_sixth_of_the_wheel_to_a_half() {
    let tone = Tone { r: kani::any(), g: kani::any(), b: kani::any() };
    kani::assume(tone.g > tone.r && tone.g >= tone.b);
    let got = hue_law(tone);
    if let Some(at) = got {
        assert!(at >= 1.0 / 6.0 && at <= 0.5);
        assert!((at <= 1.0 / 3.0) | (tone.b > tone.r));
    }
    kani::cover!(got == Some(0.5), "a colour of as much blue as green");
    kani::cover!(got.is_none(), "a grey");
}

/// Blue: from a half to five sixths.
#[kani::proof]
#[kani::stub(f64::rem_euclid, remainder_by_one)]
fn a_blue_stands_from_a_half_of_the_wheel_to_five_sixths() {
    let tone = Tone { r: kani::any(), g: kani::any(), b: kani::any() };
    kani::assume(tone.b > tone.r && tone.b > tone.g);
    let got = hue_law(tone);
    if let Some(at) = got {
        assert!(at >= 0.5 && at <= 5.0 / 6.0);
        assert!((at <= 2.0 / 3.0) | (tone.r > tone.g));
    }
    kani::cover!(got.is_some() & (tone.r > tone.g), "a purple");
    kani::cover!(got.is_none(), "a grey");
}
