//! What the output options card of one picture type holds of the person's choices.

use diacraft_picture::{Choices, Common, RasterFormat, SizeUnit};

/// The choices on the card of one type. The boxes' text is the card's; these are the values that OK takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Chosen {
    /// The type's own lists (`diacraft_picture::Choices`).
    pub(super) choices: Choices,
    /// The turn, the flips and the background color.
    pub(super) common: Common,
    /// The see-through color's box, and its swatch: the swatch keeps its color while the box is clear.
    pub(super) see_through: bool,
    pub(super) see_through_color: [u8; 3],
    pub(super) resolution: Pick,
    pub(super) size: Pick,
    /// The custom resolution and size OK last took, in pixels to the inch and in `unit`.
    pub(super) custom_resolution: Option<(f64, f64)>,
    pub(super) custom_size: Option<(f64, f64)>,
    /// What a custom size counts.
    pub(super) unit: SizeUnit,
}

/// Which of the four choices of a resolution or a size is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pick {
    Screen,
    Printer,
    Source,
    Custom,
}

impl Chosen {
    /// The first state of the card of `format`: the screen's resolution, the source's size, on white.
    pub(super) fn first(format: RasterFormat) -> Chosen {
        Chosen {
            choices: Choices::first(format),
            common: Common::default(),
            see_through: false,
            see_through_color: [255; 3],
            resolution: Pick::Screen,
            size: Pick::Source,
            custom_resolution: None,
            custom_size: None,
            unit: SizeUnit::Inches,
        }
    }

    /// The see-through color a picture is written with: the swatch's where the box is ticked and the type can show it.
    pub(super) fn see_through_written(&self) -> Option<[u8; 3]> {
        let color = self.see_through.then_some(self.see_through_color)?;
        let offered = matches!(self.choices, Choices::Png(_) | Choices::Gif(_));
        (offered && self.choices.check_see_through(Some(color)).is_ok()).then_some(color)
    }

    /// Whether the box is ticked for a color the type cannot show, which the card says.
    pub(super) fn see_through_cannot_show(&self) -> bool {
        self.see_through && self.choices.check_see_through(Some(self.see_through_color)).is_err()
    }
}
