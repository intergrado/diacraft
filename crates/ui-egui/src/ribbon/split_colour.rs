//! The colour split buttons, on the ribbon and on the text strip: the
//! left part gives the colour on its bar, which is the last picked from that button's palette. The ribbon and the strip each keep their own.

use diacraft_engine::formatting::Rgb;
use egui::Context;
use serde_json::json;

use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::ribbon::controls::{MINI_TAB, ctl_enabled};
use crate::ribbon::palette::default_swatch;
use crate::ribbon::spec::{Ctl, Kind};

/// The colour the left part of each colour split button of one place gives, as a row of its palette sends it (`#rrggbb`, `theme:accent2:40`,
/// `default`, `none`): the last picked from that button's palette in this window, and until then red, yellow and blue.
#[derive(Default)]
pub(crate) struct Picks {
    font: Option<String>,
    fill: Option<String>,
    line: Option<String>,
    /// More Colors... was picked for this key: the colour of the Colors dialog's OK is the pick.
    dialog: Option<&'static str>,
}

impl Picks {
    /// The button of `key` has `value` picked from its palette.
    fn pick(&mut self, key: &str, value: String) {
        let slot = match key {
            "color" => &mut self.font,
            "fill" => &mut self.fill,
            "line" => &mut self.line,
            _ => return,
        };
        *slot = Some(value);
    }

    /// The value the left part of the button of `key` sends.
    fn value(&self, key: &str) -> Option<&str> {
        let (picked, first) = match key {
            "color" => (&self.font, "#ff0000"),
            "fill" => (&self.fill, "#ffff00"),
            "line" => (&self.line, "#0000ff"),
            _ => return None,
        };
        Some(picked.as_deref().unwrap_or(first))
    }

    /// The Colors dialog closed: with `colour` when OK applied it to what `target` names. It is the pick when a palette of this place asked for the
    /// dialog.
    fn dialog_closed(&mut self, target: &str, colour: Option<Rgb>) {
        if self.dialog.take().is_some_and(|key| key == target)
            && let Some(colour) = colour
        {
            self.pick(target, colour.hex());
        }
    }
}

impl DiacraftApp {
    /// The colours of the split buttons drawn under the tab `tab`: the text strip's, or the ribbon's.
    fn picks(&mut self, tab: &str) -> &mut Picks {
        if tab == MINI_TAB { &mut self.ui.mini.picks } else { &mut self.ui.ribbon_picks }
    }

    /// A row of the palette of the split button of `key` was picked, which sends `value`: it is what the left part gives from now.
    pub(crate) fn split_picked(&mut self, tab: &str, key: &str, value: String) {
        self.picks(tab).pick(key, value);
    }

    /// More Colors... was picked from the split button of `key`.
    pub(crate) fn split_picks_from_dialog(&mut self, tab: &str, key: &'static str) {
        self.picks(tab).dialog = Some(key);
    }

    /// The Colors dialog closed: with `colour` when OK applied it to what `target` names.
    pub(crate) fn split_dialog_closed(&mut self, target: &str, colour: Option<Rgb>) {
        self.ui.mini.picks.dialog_closed(target, colour);
        self.ui.ribbon_picks.dialog_closed(target, colour);
    }

    /// What the bar under the colour split button `ctl` shows: the colour its left part gives, with a theme colour as the page's theme answers it. `None` for every other control.
    pub(crate) fn split_bar_colour(&mut self, tab: &str, ctl: &Ctl) -> Option<Mix<Option<Rgb>>> {
        let key = ctl.palette.filter(|_| is_colour_split(ctl))?.key;
        let value = self.picks(tab).value(key)?.to_owned();
        if value == "none" {
            return Some(Mix::One(None));
        }
        if let Some(rgb) = Rgb::parse(&value) {
            return Some(Mix::One(Some(rgb)));
        }
        let colour = self.palette_view().and_then(|view| {
            if value == "default" {
                return default_swatch(&view, key);
            }
            view.columns.iter().flatten().chain(&view.variants).find(|swatch| swatch.pick == value).and_then(|swatch| swatch.colour)
        });
        // A colour the theme cannot answer on this page is drawn as no single colour.
        Some(colour.map_or(Mix::Mixed, |rgb| Mix::One(Some(rgb))))
    }

    /// Runs the left part of the colour split button `ctl`, which gives the colour on its bar. → whether `ctl` was one.
    pub(crate) fn split_press(&mut self, ctx: &Context, tab: &str, ctl: &Ctl) -> bool {
        let Some(palette) = ctl.palette.filter(|_| is_colour_split(ctl)) else { return false };
        if let (Some(command), Some(value)) = (ctl.command, self.picks(tab).value(palette.key).map(str::to_owned)) {
            self.run_ribbon_params(ctx, command, &json!({ palette.key: value }));
        }
        true
    }

    /// Whether the menu of the split button `ctl` has a row to use: an item of its own, or its palette.
    pub(crate) fn split_menu_has_a_row(&self, ctl: &Ctl) -> bool {
        ctl.items.iter().any(|item| ctl_enabled(self, item)) || ctl.palette.is_some() && ctl_enabled(self, ctl)
    }
}

/// Whether `ctl` is a colour split button: a split button whose left part gives a colour.
fn is_colour_split(ctl: &Ctl) -> bool {
    ctl.kind == Kind::Split && ctl.palette.is_some()
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/ribbon/split_colour/tests.rs"]
mod tests;
