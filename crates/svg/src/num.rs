//! Numbers and colours as an SVG file writes them.

use std::fmt::Write as _;

use diacraft_color::Rgba;

/// A number with at most `places` decimals and no trailing zeros; 0 for one that is not a number.
pub(crate) fn num(v: f64, places: usize) -> String {
    if !v.is_finite() {
        return "0".to_owned();
    }
    let mut s = format!("{v:.places$}");
    if s.contains('.') {
        while s.ends_with('0') {
            s.pop();
        }
        if s.ends_with('.') {
            s.pop();
        }
    }
    if s == "-0" { "0".to_owned() } else { s }
}

/// A coordinate or a length: thousandths of an output unit.
pub(crate) fn coord(v: f64) -> String {
    num(v, 3)
}

/// A transform entry: millionths, so that a turn of a long text line does not drift.
pub(crate) fn entry(v: f64) -> String {
    num(v, 6)
}

/// `matrix(a b c d e f)` for the six coefficients of an affine map.
pub(crate) fn matrix(coeffs: [f64; 6]) -> String {
    let mut s = String::from("matrix(");
    for (i, c) in coeffs.iter().enumerate() {
        if i > 0 {
            s.push(' ');
        }
        s.push_str(&entry(*c));
    }
    s.push(')');
    s
}

/// `#rrggbb`.
pub(crate) fn hex(c: Rgba) -> String {
    let mut s = String::with_capacity(7);
    let _ = write!(s, "#{:02x}{:02x}{:02x}", c.r, c.g, c.b); // Writing to a String does not fail.
    s
}

/// An opacity from an alpha byte: `None` for a fully opaque colour, which needs no attribute.
pub(crate) fn opacity(alpha: u8) -> Option<String> {
    (alpha != 255).then(|| num(f64::from(alpha) / 255.0, 4))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/svg/src/num/tests.rs"]
mod tests;
