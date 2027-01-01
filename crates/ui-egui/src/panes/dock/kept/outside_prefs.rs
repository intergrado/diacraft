//! `[interface.docks.panes.<word>.outside]`: where a window stands beside the program's, as the settings keep it.

use serde::{Deserialize, Serialize};

use super::docks_prefs::{MOST, is_first};

/// The farthest place on the desktop that is read, in its unit: beyond any row of screens.
const DESKTOP: f64 = 200_000.0;
/// The smallest and the largest scale of a screen that is read.
const LEAST_UNIT: f64 = 0.25;
const MOST_UNIT: f64 = 16.0;

/// `[interface.docks.panes.<word>.outside]`: a window in a window of the system beside the program's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct OutsidePrefs {
    /// It stands there, or stood there when it was closed. Else it did once.
    pub now: bool,
    /// Its corner on the desktop, in the unit the system gives its screens in: negative at the left of the first screen or above it. None where the system tells no places.
    #[serde(skip_serializing_if = "is_first")]
    pub at: Option<[f64; 2]>,
    /// How many units of the desktop a point of it is, by the scale of its screen.
    pub unit: f64,
    /// Its size, in points. A pane with AutoFit has no height: it is as high as its rows.
    pub width: f64,
    #[serde(skip_serializing_if = "is_first")]
    pub height: f64,
}

impl OutsidePrefs {
    /// Whether its numbers are a place, a scale and a size.
    pub(super) fn holds(&self) -> bool {
        let near = |number: f64| (-DESKTOP..=DESKTOP).contains(&number);
        let size = (0.0..=MOST).contains(&self.height) && self.width > 0.0 && self.width <= MOST;
        self.at.is_none_or(|[x, y]| near(x) && near(y)) && (LEAST_UNIT..=MOST_UNIT).contains(&self.unit) && size
    }
}
