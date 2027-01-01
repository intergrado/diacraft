//! A map mode block: the unit of a picture, or the step a relative map mode adds.

use crate::xf::Xf;

use super::cursor::Cursor;

/// The unit that stands for a step after the ones before it.
const RELATIVE: u16 = 13;

/// A unit, an origin and a scale for each axis. A scale may not be a number: its denominator was 0.
pub(super) struct MapMode {
    pub unit: u16,
    pub origin: [f64; 2],
    pub scale: [f64; 2],
}

impl MapMode {
    /// Reads the block.
    pub fn read(c: &mut Cursor) -> Option<MapMode> {
        let (_, mut body) = c.block()?;
        let unit = body.u16()?;
        let origin = body.point()?;
        let mut scale = [0.0; 2];
        for axis in &mut scale {
            *axis = f64::from(body.i32()?) / f64::from(body.i32()?);
        }
        Some(MapMode { unit, origin, scale })
    }

    /// The pixels of 96 an inch that one unit is: the units of the system's fonts and pixels count as pixels.
    pub fn pixels_per_unit(&self) -> f64 {
        match self.unit {
            0 => 96.0 / 2540.0,
            1 => 96.0 / 254.0,
            2 => 96.0 / 25.4,
            3 => 96.0 / 2.54,
            4 => 0.096,
            5 => 0.96,
            6 => 9.6,
            7 => 96.0,
            8 => 96.0 / 72.0,
            9 => 96.0 / 1440.0,
            _ => 1.0,
        }
    }

    /// The step of a relative map mode: a point p becomes (p + origin) × scale. `None` for another unit and for a scale that is not
    /// finite or 0.
    pub fn step(&self) -> Option<Xf> {
        let [sx, sy] = self.scale;
        if self.unit != RELATIVE || ![sx, sy].iter().all(|s| s.is_finite() && *s != 0.0) {
            return None;
        }
        Some(Xf { a: sx, d: sy, e: self.origin[0] * sx, f: self.origin[1] * sy, ..Xf::IDENTITY })
    }
}
