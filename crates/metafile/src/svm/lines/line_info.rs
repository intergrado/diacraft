//! The line block of a line or polyline: its width, dashes, join and cap.

use crate::model::{Cap, Join, Stroke};

use crate::svm::cursor::Cursor;
use crate::svm::player::hairline;

/// The style that has dashes.
const DASHED: u16 = 2;
/// The most pieces a pattern of dashes may give along a line.
const MOST_PIECES: f64 = 100_000.0;
/// The most dashes and dots one round of a pattern may hold.
const MOST_MARKS: u32 = 1_024;

/// What a line block says.
pub(super) struct LineInfo {
    style: u16,
    width: f64,
    dashes: u16,
    dash_length: f64,
    dots: u16,
    dot_length: f64,
    distance: f64,
    join: Join,
    cap: Cap,
}

impl LineInfo {
    /// Reads the block.
    pub fn read(c: &mut Cursor) -> Option<LineInfo> {
        let (version, mut body) = c.block()?;
        let mut info = LineInfo {
            style: body.u16()?,
            width: f64::from(body.i32()?),
            dashes: 0,
            dash_length: 0.0,
            dots: 0,
            dot_length: 0.0,
            distance: 0.0,
            join: Join::Round,
            cap: Cap::Butt,
        };
        if version >= 2 {
            info.dashes = body.u16()?;
            info.dash_length = f64::from(body.i32()?);
            info.dots = body.u16()?;
            info.dot_length = f64::from(body.i32()?);
            info.distance = f64::from(body.i32()?);
        }
        if version >= 3 {
            info.join = match body.u16()? {
                1 | 3 => Join::Miter,
                0 | 2 => Join::Bevel,
                _ => Join::Round,
            };
        }
        if version >= 4 {
            info.cap = match body.u16()? {
                1 => Cap::Round,
                2 => Cap::Square,
                _ => Cap::Butt,
            };
        }
        if version >= 5 {
            for length in [&mut info.width, &mut info.dash_length, &mut info.dot_length, &mut info.distance] {
                let exact = body.f64()?;
                if exact.is_finite() && (exact - *length).abs() < 1.0 {
                    *length = exact;
                }
            }
        }
        Some(info)
    }

    /// The stroke of a line of this block, `scale` frame pixels to a unit of the header (a map mode changes neither width nor
    /// dashes). `length` gives how long the line is in the frame, asked for dashes only.
    pub fn stroke(&self, color: [u8; 4], scale: f64, length: impl FnOnce() -> f64) -> Stroke {
        let width = if self.width > 1.0 { self.width * scale } else { 1.0 };
        let dashes = if self.style == DASHED { self.pattern(scale, length) } else { Vec::new() };
        Stroke { width, cap: self.cap, join: self.join, dashes, ..hairline(color) }
    }

    /// On and off lengths: `dashes` times a dash and a gap, then `dots` times a dot and a gap. Empty, a solid line, when there is no
    /// gap or no length, and when the line would fall into too many pieces.
    fn pattern(&self, scale: f64, length: impl FnOnce() -> f64) -> Vec<f64> {
        let marks = u32::from(self.dashes) + u32::from(self.dots);
        let round = f64::from(self.dashes) * (self.dash_length + self.distance) + f64::from(self.dots) * (self.dot_length + self.distance);
        let usable = self.distance > 0.0 && self.dash_length >= 0.0 && self.dot_length >= 0.0 && round * scale > 0.0 && marks <= MOST_MARKS;
        if !usable || length() / (round * scale) * f64::from(marks) > MOST_PIECES {
            return Vec::new();
        }
        let dash = (0..self.dashes).flat_map(|_| [self.dash_length * scale, self.distance * scale]);
        let dot = (0..self.dots).flat_map(|_| [self.dot_length * scale, self.distance * scale]);
        dash.chain(dot).collect()
    }
}
