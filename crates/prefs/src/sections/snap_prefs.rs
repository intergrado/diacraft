//! `[snap]`: how far each kind of target pulls a shape for the person, in screen pixels.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

/// The most screen pixels a snap strength may be.
pub const MAX_SNAP_STRENGTH: u16 = 999;

/// `[snap]`: the six snap strengths of Snap & Glue, Advanced. They are the person's and hold in every
/// drawing. The window gives them to its session; a command line without a window has the defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SnapPrefs {
    /// Ruler subdivisions (4).
    #[serde(deserialize_with = "pixels")]
    pub ruler: u16,
    /// Grid lines (5).
    #[serde(deserialize_with = "pixels")]
    pub grid: u16,
    /// Guides (10).
    #[serde(deserialize_with = "pixels")]
    pub guides: u16,
    /// Connection points, vertices and handles (10).
    #[serde(deserialize_with = "pixels")]
    pub points: u16,
    /// Shape outlines and where they cross (8).
    #[serde(deserialize_with = "pixels")]
    pub geometry: u16,
    /// Alignment lines, margins, spacings and extension lines (13).
    #[serde(deserialize_with = "pixels")]
    pub extensions: u16,
}

impl SnapPrefs {
    /// Puts back the default of each strength past [`MAX_SNAP_STRENGTH`] (one that was no whole number among them), and says how many.
    pub(super) fn bring_into_range(&mut self) -> Vec<String> {
        let defaults = SnapPrefs::default();
        let mut reset = 0_usize;
        let pairs = [
            (&mut self.ruler, defaults.ruler),
            (&mut self.grid, defaults.grid),
            (&mut self.guides, defaults.guides),
            (&mut self.points, defaults.points),
            (&mut self.geometry, defaults.geometry),
            (&mut self.extensions, defaults.extensions),
        ];
        for (held, default) in pairs {
            if *held > MAX_SNAP_STRENGTH {
                *held = default;
                reset += 1;
            }
        }
        if reset == 0 {
            return Vec::new();
        }
        vec![format!("snap strengths set back to the default: {reset} (a strength is a whole number of screen pixels from 0 to {MAX_SNAP_STRENGTH})")]
    }
}

impl Default for SnapPrefs {
    fn default() -> Self {
        SnapPrefs { ruler: 4, grid: 5, guides: 10, points: 10, geometry: 8, extensions: 13 }
    }
}

/// A strength as a file holds it. A value that is no whole number of pixels is read as one past the range, so that it goes back to its default alone
/// and is told ([`SnapPrefs::bring_into_range`]); the rest of the section stands.
fn pixels<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let held = Value::deserialize(deserializer)?;
    Ok(held.as_u64().and_then(|n| u16::try_from(n).ok()).unwrap_or(u16::MAX))
}
