//! What is said in words of the selection: the fields the status bar gives of one shape or of the one guide selected, and how many shapes and guides are selected
//! together.

use diacraft_i18n::{filled, tl, tn};
use diacraft_units::Unit;

use super::{angle_text, drags, three_decimal};
use crate::app::DiacraftApp;
use crate::panes::measure::regional;
use crate::window::status_menu::StatusItem;

/// The room between two fields of the status bar's summary.
pub(crate) const FIELD_GAP: &str = "   ";

impl DiacraftApp {
    /// What the status bar says of the selection, the fields of [`Self::selection_fields`] in one line. `None` with nothing to say.
    pub fn selection_summary(&self) -> Option<String> {
        Some(self.selection_fields()?.into_iter().map(|(_, words)| words).collect::<Vec<_>>().join(FIELD_GAP))
    }

    /// What the status bar says of the one selected shape: its width, height and angle, or of a 1-D shape its length and
    /// angle, the size it is being dragged to while a handle is; or the place of the one guide selected, or where a
    /// dragged pin lands. Each field comes with the item of the status bar's menu that shows it, `None` for one that is no item. `None` with nothing
    /// selected, or several shapes.
    pub(crate) fn selection_fields(&self) -> Option<Vec<(Option<StatusItem>, String)>> {
        if let Some(words) = self.guide_summary() {
            return Some(vec![(None, words)]);
        }
        // Shapes and guides selected together say no size.
        if !self.ui.edit.guides.is_empty() {
            return None;
        }
        // A selection too large to frame each of its shapes says how many it holds.
        if self.is_large_selection() {
            let count = self.ui.edit.selection().len();
            // i18n: The status bar: how many shapes are selected. {n}: the number.
            let words = tn!(u64::try_from(count).unwrap_or(u64::MAX), "{n} shape selected", "{n} shapes selected");
            return Some(vec![(None, words)]);
        }
        // A pin dragged: where it lands.
        if let Some(words) = self.pin_words() {
            return Some(vec![(None, words)]);
        }
        let item = self.single()?;
        let moving = self.ui.edit.gesture.as_ref().filter(|g| g.active);
        let (lo, hi) = match moving {
            Some(g) => match &g.mode {
                drags::gesture::Mode::Resize { handle, basis, .. } => {
                    // The size along the shape's own axes, and the frame starts at (0, 0), so the size is the corner to corner distance.
                    let (lo, hi) = g.new_frame(*handle, *basis);
                    ((0.0, 0.0), (hi.0 - lo.0, hi.1 - lo.1))
                }
                _ => item.frame,
            },
            None => item.frame,
        };
        // While the rotation handle is dragged the status bar shows the angle the shape would be turned to.
        let angle = match moving.map(|g| &g.mode) {
            Some(drags::gesture::Mode::Rotate { pin, grab, start, .. }) => {
                let cx = self.cx_of(self.ui.page?)?;
                moving.map_or(item.degrees, |g| g.turn_to(&cx, *pin, *grab, *start))
            }
            _ => self.live_degrees(item.id, item.degrees),
        };
        let degrees = if angle.abs() < 0.05 { 0.0 } else { angle.rem_euclid(360.0) };
        // i18n: The status bar: how far the selected shape is turned. {angle}: with its unit.
        let angle = (Some(StatusItem::Angle), filled(tl!("Angle: {angle}"), &[("angle", &regional(angle_text(degrees)))]));
        if let Some(length) = self.selected_length() {
            // i18n: The status bar: the length of the selected line. {length}: with its unit.
            let length = filled(tl!("Length: {length}"), &[("length", &length)]);
            return Some(vec![(Some(StatusItem::Length), length), angle]);
        }
        // i18n: The status bar: the width of the selected shape. {width}: with its unit.
        let width = filled(tl!("Width: {width}"), &[("width", &self.size_words(hi.0 - lo.0))]);
        // i18n: The status bar: the height of the selected shape. {height}: with its unit.
        let height = filled(tl!("Height: {height}"), &[("height", &self.size_words(hi.1 - lo.1))]);
        Some(vec![(Some(StatusItem::Width), width), (Some(StatusItem::Height), height), angle])
    }

    /// The distance between the ends of the one selected shape, as the status bar writes it, when that shape is one-dimensional.
    pub(crate) fn selected_length(&self) -> Option<String> {
        let (begin, end) = self.live_ends()?;
        Some(self.size_words((end.0 - begin.0).hypot(end.1 - begin.1)))
    }

    /// A length of `paper` inches on the page shown, as the status bar writes it: in the page's measurement units, feet and
    /// inches in decimal feet as the snap labels count them, at the drawing's scale as Size & Position counts them, with up to three
    /// decimals and no trailing zeros, inches written "in".
    pub(in crate::edit) fn size_words(&self, paper: f64) -> String {
        let settings = self.ui.page.and_then(|page| self.page_settings_now(page)).unwrap_or_default();
        let unit = match settings.ruler_unit {
            Unit::FeetInches => Unit::Foot,
            unit => unit,
        };
        let name = match unit {
            Unit::Inch | Unit::InchFine => "in".to_owned(),
            _ => diacraft_engine::lengths::short_name(unit),
        };
        let value = regional(three_decimal(unit.from_internal(paper / settings.drawing_scale)));
        if name.is_empty() { value } else { format!("{value} {name}") }
    }

    /// What the status bar says of the one guide selected: which way it runs and where it is, or where a guide point is, as the ruler reads it. With several
    /// selected it says nothing of them: no number of selected items is shown.
    fn guide_summary(&self) -> Option<String> {
        let page = self.ui.page?;
        let id = self.ui.edit.guide()?;
        if !self.ui.edit.selection.is_empty() {
            return None;
        }
        let cx = self.cx_of(page)?;
        if let Some(point) = self.selected_point(page) {
            // i18n: The status bar: where the selected guide point is. {at}: its two readings, each with its unit.
            return drags::guides::point_words(&cx, point.at).map(|at| filled(tl!("Guide point at {at}"), &[("at", &at)]));
        }
        let line = self.kept_page(page)?.guides.iter().find(|g| g.id == id).copied()?;
        let s = &cx.settings;
        let upright = line.axis == diacraft_engine::snap::Axis::X;
        let origin = if upright { s.ruler_origin.0 } else { s.ruler_origin.1 };
        let unit = diacraft_engine::lengths::ruler_unit(s.ruler_unit);
        let value = (line.at / s.drawing_scale - origin) / diacraft_engine::lengths::inches_per_unit(unit);
        if !value.is_finite() {
            return None;
        }
        let (at, unit) = (crate::canvas::grid::ruler_label(value), diacraft_engine::lengths::short_name(unit));
        let form = if upright {
            // i18n: The status bar: where the selected upright guide is. {at}: the ruler's reading; {unit}: the short name of its unit.
            tl!("Vertical guide at {at} {unit}")
        } else {
            // i18n: The status bar: where the selected level guide is. {at}: the ruler's reading; {unit}: the short name of its unit.
            tl!("Horizontal guide at {at} {unit}")
        };
        Some(filled(form, &[("at", &at), ("unit", &unit)]))
    }
}

/// The words that say how many shapes and guides are selected together: "1 shape and 3 guides are selected".
pub(crate) fn mixed_words(shapes: usize, guides: usize) -> String {
    let count = |n: usize| u64::try_from(n).unwrap_or(u64::MAX);
    let shapes = tn!(count(shapes), "{n} shape", "{n} shapes");
    let guides = tn!(count(guides), "{n} guide", "{n} guides");
    // i18n: {shapes}: "1 shape"; {guides}: "3 guides".
    filled(tl!("{shapes} and {guides} are selected"), &[("shapes", &shapes), ("guides", &guides)])
}
