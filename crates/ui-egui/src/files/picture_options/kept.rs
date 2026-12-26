//! The choices each picture type keeps until the program ends: never in a file or a setting.

use diacraft_picture::RasterFormat;

use super::chosen::Chosen;

/// The last choices of each type; `None` until a card of the type was taken with OK.
#[derive(Default)]
pub(super) struct Kept {
    png: Option<Chosen>,
    jpeg: Option<Chosen>,
    gif: Option<Chosen>,
    tiff: Option<Chosen>,
    bmp: Option<Chosen>,
}

impl Kept {
    /// What the card of `format` opens with: the type's last choices, else its first state.
    pub(super) fn of(&self, format: RasterFormat) -> Chosen {
        let held = match format {
            RasterFormat::Png => self.png,
            RasterFormat::Jpeg => self.jpeg,
            RasterFormat::Gif => self.gif,
            RasterFormat::Tiff => self.tiff,
            RasterFormat::Bmp => self.bmp,
        };
        held.unwrap_or_else(|| Chosen::first(format))
    }

    /// Keeps `chosen` for its type.
    pub(super) fn keep(&mut self, chosen: Chosen) {
        let held = match chosen.choices.format() {
            RasterFormat::Png => &mut self.png,
            RasterFormat::Jpeg => &mut self.jpeg,
            RasterFormat::Gif => &mut self.gif,
            RasterFormat::Tiff => &mut self.tiff,
            RasterFormat::Bmp => &mut self.bmp,
        };
        *held = Some(chosen);
    }
}
