//! A row of a list of patterns, in the Format Shape pane and in the ribbon: what the pattern looks like, and its name.

use egui::{Align2, CornerRadius, Id, Rect, Sense, Ui, pos2, vec2};

use super::PatternUse;
use super::offers::PatternOffer;
use crate::app::DiacraftApp;
use crate::help::ScreenTips as _;
use crate::panes::format_shape::pattern_samples::{self, SAMPLE_W};
use crate::ribbon::controls::elided;
use crate::window::theme::{self, Tokens, size};
use crate::window::widgets;

/// The height of a row and of the picture in it, and the least width of a row.
const ROW_H: f32 = 24.0;
const PICTURE_H: f32 = 18.0;
const LEAST_W: f32 = 160.0;

/// What a press on a row says.
pub(crate) struct PatternRow {
    pub pressed: bool,
    pub id: Id,
}

impl DiacraftApp {
    /// Draws the row of `offer`, recorded as `name`, and marked where the shapes selected have it.
    ///
    /// A built-in line pattern of dashes shows its marks, at the scale of all of them, and any other built-in one its master's figure laid four times along the sample, as the pattern runs along
    /// a line. A pattern of a file or of the drawing shows itself on a line.
    pub(crate) fn pattern_row(&mut self, ui: &mut Ui, t: &Tokens, name: String, offer: &PatternOffer, marked: bool) -> PatternRow {
        let master = &offer.master;
        let width = ui.available_width().max(LEAST_W);
        let (rect, resp) = ui.allocate_exact_size(vec2(width, ROW_H), Sense::click());
        widgets::name_toggle(&resp, true, marked, &master.name);
        if resp.hovered() || marked {
            ui.painter().rect_filled(rect, CornerRadius::same(2), if marked { t.accent_soft } else { t.hover });
        }
        let sample = Rect::from_min_size(pos2(rect.left() + 6.0, rect.top() + 3.0), vec2(SAMPLE_W, PICTURE_H));
        if master.stencil.is_none() {
            let marks = if master.pattern == Some(PatternUse::Line) { self.ui.panes.format.samples.of(&master.id) } else { None };
            if let Some(marks) = &marks {
                pattern_samples::paint(ui.painter(), sample, marks, t.icon_ink);
            } else {
                let art = self.art_of(ui.ctx(), master);
                let step = SAMPLE_W / 4.0;
                for k in 0..4_u8 {
                    let copy = Rect::from_min_size(pos2(sample.left() + step * f32::from(k), sample.top()), vec2(step, sample.height()));
                    crate::stencils::shapes_window::paint_art(ui.painter(), copy, &art, t, true);
                }
            }
        } else {
            self.paint_pattern_picture(ui, sample, offer, t.icon_ink);
        }
        let font = theme::font(size::LABEL);
        let left = sample.right() + 10.0;
        let shown = elided(ui, &master.name, &font, rect.right() - left - 6.0);
        ui.painter().text(pos2(left, rect.center().y), Align2::LEFT_CENTER, &shown, font, t.text);
        self.note(name, rect, true);
        let id = resp.id;
        PatternRow { pressed: resp.screen_tip(&master.name).clicked(), id }
    }
}
