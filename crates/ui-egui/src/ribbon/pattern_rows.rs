//! The patterns at the end of the ribbon's lists of dashes and of line ends: Home, Line, **Dashes**, **Begin Arrow** and **End Arrow** offer what the Format Shape pane's lists offer
//! (`stencils/pattern_offers.rs`). The rows are `menu.<control>.pattern.<pattern>`.

use egui::Ui;

use super::controls::{self, Cx};
use super::spec::Ctl;
use crate::app::DiacraftApp;
use crate::features::format::Mix;
use crate::stencils::PatternUse;

/// The menu of `control` as a list of patterns: the kind it takes, the key of `format.shape` that puts one on, and the item its rows stand before, for a menu whose last row is no choice.
fn list_of(control: &Ctl) -> Option<(PatternUse, &'static str, Option<&'static str>)> {
    match control.id {
        "LinePatternGallery" => Some((PatternUse::Line, "line_pattern_master", Some("LineDashesMore"))),
        "BeginArrowMenu" => Some((PatternUse::End, "begin_arrow_master", None)),
        "EndArrowMenu" => Some((PatternUse::End, "end_arrow_master", None)),
        _ => None,
    }
}

/// Draws the items of the menu of `control`, and the patterns it offers in their place among them.
pub(super) fn with_items(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, control: &Ctl) {
    let list = list_of(control);
    for item in control.items {
        if let Some((kind, key, Some(before))) = list
            && item.id == before
        {
            rows(app, ui, cx, control, (kind, key));
        }
        controls::menu_row(app, ui, cx, item);
    }
    if let Some((kind, key, None)) = list {
        rows(app, ui, cx, control, (kind, key));
    }
}

fn rows(app: &mut DiacraftApp, ui: &mut Ui, cx: Cx, control: &Ctl, (kind, key): (PatternUse, &'static str)) {
    let offers = app.pattern_offers(kind);
    if offers.is_empty() {
        return;
    }
    ui.separator();
    let worn = match app.pattern_worn(key) {
        Mix::One(name) => name,
        _ => None,
    };
    for offer in &offers {
        let name = format!("menu.{}.pattern.{}", control.id, offer.element());
        let row = app.pattern_row(ui, &cx.t, name.clone(), offer, offer.is_worn(worn.as_deref()));
        app.keytips_row(&name, row.id, true);
        if row.pressed {
            app.run_ribbon_params(ui.ctx(), "format.shape", &offer.params(key));
            controls::chosen(app, ui);
        }
    }
}
