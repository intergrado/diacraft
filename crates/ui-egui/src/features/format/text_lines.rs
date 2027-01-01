//! What the underline and the strikethrough of the selection are, each as the flag of the single line and the flag of the double one.

use super::Mix;
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The underline of the selection: the characters selected in the text box that is open, else each shape's first run. A single line beside a
    /// double one is mixed.
    pub(crate) fn underline_mix(&self) -> Mix<(bool, bool)> {
        if let Some((_, range)) = &self.ui.format.range {
            let mixed = range.mixed.underline || range.mixed.double_underline;
            return if mixed { Mix::Mixed } else { Mix::One((range.look.underline, range.look.double_underline)) };
        }
        self.next_or_selection_view().map_or(Mix::Nothing, |v| v.mix(|l| (l.underline, l.double_underline)))
    }

    /// The strikethrough of the selection, as [`DiacraftApp::underline_mix`].
    pub(crate) fn strike_mix(&self) -> Mix<(bool, bool)> {
        if let Some((_, range)) = &self.ui.format.range {
            let mixed = range.mixed.strike || range.mixed.double_strike;
            return if mixed { Mix::Mixed } else { Mix::One((range.look.strike, range.look.double_strike)) };
        }
        self.next_or_selection_view().map_or(Mix::Nothing, |v| v.mix(|l| (l.strike, l.double_strike)))
    }
}
