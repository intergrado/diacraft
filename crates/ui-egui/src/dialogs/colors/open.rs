//! The phases of opening the Colors dialog: whether its target can run and the text box it formats.

use diacraft_engine::formatting::Rgb;
use diacraft_engine::{EngineError, Result};

use super::{ColorsDialog, Model, Tab, TextTarget, rgb_to_hsl};
use crate::app::DiacraftApp;
use crate::commands::bad;
use crate::features::format::Mix;
use crate::files::picture_options::PictureColour;
use crate::stencils::shapes_window::icon_editor::Side;

impl DiacraftApp {
    /// Opens the dialog on `held`, the color of a box of Export's output options card: OK gives the color to the card and sends no command.
    pub(crate) fn open_picture_colour_dialog(&mut self, which: PictureColour, held: Rgb) {
        let target = match which {
            PictureColour::Background => "picture_background",
            PictureColour::SeeThrough => "picture_transparent",
        };
        self.ui.colors_dialog = Some(ColorsDialog {
            target,
            command: "",
            tab: Tab::Standard,
            model: Model::Rgb,
            current: Some(held),
            new: held,
            hsl: rgb_to_hsl(held),
            hex: held.hex(),
            error: None,
            text: None,
            theme_slot: None,
            data_graphic: None,
            icon_side: None,
        });
    }

    /// Opens the dialog on the color of the place `slot` of New Theme Colors: OK writes it there and sends no command.
    pub(super) fn open_theme_colour_dialog(&mut self, slot: usize, key: &'static str) -> Result<()> {
        let held = self.theme_colour(slot).ok_or_else(|| {
            bad("window.colorsDialog", "the `theme_` targets are for a colour of the New Theme Colors dialog, which is not open (window.themeColors)")
        })?;
        self.ui.colors_dialog = Some(ColorsDialog {
            target: key,
            command: "",
            tab: Tab::Standard,
            model: Model::Rgb,
            current: Some(held),
            new: held,
            hsl: rgb_to_hsl(held),
            hex: held.hex(),
            error: None,
            text: None,
            theme_slot: Some(slot),
            data_graphic: None,
            icon_side: None,
        });
        Ok(())
    }

    /// Opens the dialog on the color of one button of Edit Icon: OK gives the color to the button and sends no command.
    pub(super) fn open_icon_colour_dialog(&mut self, side: Side) -> Result<()> {
        let held = self.icon_editor_colour(side).ok_or_else(|| {
            bad("window.colorsDialog", "the `icon_` targets are for the two colors of the Edit Icon dialog, which is not open (window.iconEditor)")
        })?;
        let current = held.map(|c| Rgb(c[0], c[1], c[2]));
        let new = current.unwrap_or(Rgb(0, 0, 0));
        self.ui.colors_dialog = Some(ColorsDialog {
            target: if side == Side::Left { "icon_left" } else { "icon_right" },
            command: "",
            tab: Tab::Standard,
            model: Model::Rgb,
            current,
            new,
            hsl: rgb_to_hsl(new),
            hex: new.hex(),
            error: None,
            text: None,
            theme_slot: None,
            data_graphic: None,
            icon_side: Some(side),
        });
        Ok(())
    }

    /// Checks that the command the target sends can run now, and reads the colour the selection has as the Current and the New swatch.
    pub(super) fn colours_target_start(&self, id: &str, command: &'static str, key: &str) -> Result<(Option<Rgb>, Rgb)> {
        // What the target sends must be able to run now: the dialog is no way round a quiet control.
        self.command_enabled(command).map_err(|reason| EngineError::Disabled { cmd: id.to_owned(), reason })?;
        let current = match crate::ribbon::pickers::colour_of(self, key) {
            Mix::One(rgb) => rgb,
            _ => None,
        };
        Ok((current, current.unwrap_or(Rgb(0x1E, 0x6F, 0xD9))))
    }

    /// Takes the text box that was open for the text colour and sends what was typed in it.
    pub(super) fn take_colour_text_target(&mut self, key: &str) -> Option<TextTarget> {
        // A text box that is open: what the colour is for is the characters selected in it (what `format.text` does with the box the same way).
        let text = if key == "color" { self.open_text_selection().map(|open| (open.page, open.id, open.range)) } else { None };
        if text.is_some() {
            self.commit_pending_text();
        }
        text
    }
}
