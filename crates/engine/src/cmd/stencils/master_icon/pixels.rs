//! The picture of an icon as the commands write it: 32 rows of 32 colors, each `#RRGGBB`, `#RRGGBBAA` or null for a clear pixel.

use serde_json::{Value, json};

use crate::error::{Result, bad};

/// The side of the picture, in pixels.
const SIDE: usize = 32;

/// The words of a picture of the wrong size.
const NOT_32: &str = crate::said!("An icon is 32 rows of 32 colors.");

/// The pixels `value` writes: red, green, blue and straight alpha, the rows from the top, a clear pixel all zero.
pub(super) fn parse(value: Option<&Value>, cmd: &str) -> Result<Vec<u8>> {
    let rows = value.and_then(Value::as_array).filter(|rows| rows.len() == SIDE).ok_or_else(|| bad(cmd, NOT_32))?;
    let mut rgba = Vec::with_capacity(SIDE * SIDE * 4);
    for (y, row) in rows.iter().enumerate() {
        let row = row.as_array().filter(|row| row.len() == SIDE).ok_or_else(|| bad(cmd, NOT_32))?;
        for (x, colour) in row.iter().enumerate() {
            let pixel = one(colour).ok_or_else(|| {
                let (row, column) = (y + 1, x + 1);
                bad(cmd, format!(crate::said!("An icon is 32 rows of 32 colors. The color in row {row}, column {column} cannot be read: give #RRGGBB, #RRGGBBAA or null."), row = row, column = column))
            })?;
            rgba.extend_from_slice(&pixel);
        }
    }
    Ok(rgba)
}

/// The pixels of [`parse`] as rows of colors.
pub(super) fn rows(rgba: &[u8]) -> Value {
    let rows = rgba.as_chunks::<{ SIDE * 4 }>().0.iter();
    Value::Array(rows.map(|row| Value::Array(row.as_chunks::<4>().0.iter().map(colour).collect())).collect())
}

/// One pixel written: null when clear.
fn colour(&[red, green, blue, alpha]: &[u8; 4]) -> Value {
    match alpha {
        0 => Value::Null,
        255 => json!(format!("#{red:02X}{green:02X}{blue:02X}")),
        _ => json!(format!("#{red:02X}{green:02X}{blue:02X}{alpha:02X}")),
    }
}

/// The pixel one entry writes, `None` for an entry that is no color.
fn one(value: &Value) -> Option<[u8; 4]> {
    match value {
        Value::Null => Some([0; 4]),
        Value::String(text) => hex(text),
        _ => None,
    }
}

/// The pixel of `#RRGGBB` or `#RRGGBBAA`.
fn hex(text: &str) -> Option<[u8; 4]> {
    let digits = text.strip_prefix('#')?;
    if !matches!(digits.len(), 6 | 8) || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    let alpha = if digits.len() == 8 { part(6)? } else { u8::MAX };
    if alpha == 0 {
        return Some([0; 4]);
    }
    Some([part(0)?, part(2)?, part(4)?, alpha])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/cmd/stencils/master_icon/pixels/tests.rs"]
mod tests;
