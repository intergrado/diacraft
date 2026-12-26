//! Letters of the automatic colour: black on a light ground and white on a dark one, and the one colour a ground of two colours or a see-through one counts as.

use crate::Rgba;

/// The most light a ground has, as a share of white's (relative luminance), for its letters to be white.
const MOST_LIGHT_UNDER_WHITE: f64 = 88.0 / 255.0;

/// The one ground that has black letters though it has less light than that: the fill LibreOffice gives a new shape.
const LIGHT_BY_NAME: Rgba = Rgba::rgb(0x72, 0x9f, 0xcf);

/// The colour of automatic letters on `ground`, whose alpha is not looked at.
#[must_use]
pub fn letters_on(ground: Rgba) -> Rgba {
    let ground = ground.with_alpha(u8::MAX);
    if ground != LIGHT_BY_NAME && ground.luminance() <= MOST_LIGHT_UNDER_WHITE { Rgba::WHITE } else { Rgba::BLACK }
}

/// The colour halfway between `a` and `b`, each byte rounded half up: what a gradient from one to the other, or the lines of a hatch in one on the other, counts as.
#[must_use]
pub fn middle_of(a: Rgba, b: Rgba) -> Rgba {
    let half = |a: u8, b: u8| a.max(b) - a.abs_diff(b) / 2;
    Rgba::rgb(half(a.r, b.r), half(a.g, b.g), half(a.b, b.b))
}

/// What `colour` counts as where the share `opacity` of it covers white paper, the fraction of each byte dropped. A share that is not a number is a whole one.
#[must_use]
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the share is held to 0 to 1, so the result lies from 0 to 255")]
pub fn over_white(colour: Rgba, opacity: f64) -> Rgba {
    let share = if opacity.is_nan() { 1.0 } else { opacity.clamp(0.0, 1.0) };
    // Counted from white down, so that white stays white whatever the share, and with room for a share that is a hair off its decimal number.
    let mixed = |c: u8| (255.0 - f64::from(255 - c) * share + 1e-9).floor().clamp(0.0, 255.0) as u8;
    Rgba::rgb(mixed(colour.r), mixed(colour.g), mixed(colour.b))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/color/src/automatic/tests.rs"]
mod tests;
