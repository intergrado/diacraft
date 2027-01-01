//! One spacing box of the two dialogs: its text in the page's ruler unit, the space the page held when it opened, and what OK reads from it.

use diacraft_i18n::tl;
use diacraft_units::Unit;

use super::SpacingDialog;
use crate::canvas::page_drawing::PageSettings;
use crate::panes::measure::{length_text, parse_length};

/// The most characters a spacing box takes: a length with its unit, or a formula.
pub(super) const FIELD_CHARS: usize = 40;

/// The text of one spacing box, and the length it opened with.
pub(crate) struct SpacingBox {
    pub(super) text: String,
    /// The space the page held when the dialog opened, in paper inches.
    held: f64,
    /// The text the box opened with.
    start: String,
    /// The unit the box shows and reads in: the page's ruler unit when the dialog opened.
    unit: Unit,
    /// The page's drawing scale when the dialog opened: paper inches for one drawing inch.
    scale: f64,
}

impl SpacingBox {
    /// A box that opens on `held` paper inches, shown in `unit` at the page's drawing `scale`.
    pub(super) fn new(held: f64, unit: Unit, scale: f64) -> Self {
        let scale = scale_or_one(scale);
        let text = length_text(held / scale, unit);
        Self { start: text.clone(), text, held, unit, scale }
    }

    /// The length the box says, in paper inches: an untouched box gives `held`, and any other text is read in `unit` at the page's scale, a number above 0.
    pub(super) fn value(&self) -> Result<f64, String> {
        if self.text == self.start {
            return Ok(self.held);
        }
        let value = parse_length(&self.text, self.unit)? * self.scale;
        if value.is_finite() && value > 0.0 { Ok(value) } else { Err(tl!("Type a distance above 0.").to_owned()) }
    }
}

impl SpacingDialog {
    /// The dialog on the two spaces `x` and `y` paper inches, shown in `unit` at the page's drawing `scale`.
    pub(super) fn new(x: f64, y: f64, unit: Unit, scale: f64) -> Self {
        Self { horizontal: SpacingBox::new(x, unit, scale), vertical: SpacingBox::new(y, unit, scale), same: (x - y).abs() < 1.0e-9, error: None }
    }

    /// The two spaces the boxes say, in paper inches: Vertical takes Horizontal's while the box is ticked.
    pub(super) fn values(&self) -> Result<(f64, f64), String> {
        let horizontal = self.horizontal.value()?;
        let vertical = if self.same { horizontal } else { self.vertical.value()? };
        Ok((horizontal, vertical))
    }
}

/// The unit and drawing scale a page's spacing boxes show and read in: its ruler unit and scale, or inches at 1:1 when it has no settings.
pub(super) fn page_measure(settings: Option<PageSettings>) -> (Unit, f64) {
    settings.map_or((Unit::Inch, 1.0), |settings| (settings.ruler_unit, scale_or_one(settings.drawing_scale)))
}

/// A drawing scale that is 0, negative or no number counts as 1.
fn scale_or_one(scale: f64) -> f64 {
    if scale.is_finite() && scale > 0.0 { scale } else { 1.0 }
}
