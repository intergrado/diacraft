//! Where the parts of a row of page tabs lie: the tabs, the All menu and the button that adds a page, each right after the one before while the tabs fit. When they do not, the tabs scroll and
//! the two others stay at the right end.

use diacraft_engine::doc::Document;
use diacraft_engine::shown;
use diacraft_i18n::tl;
use egui::{Rect, Ui, pos2, vec2};

use super::{ADD_W, ALL_W, GROUP_GAP, NAME_CHARS, ROW_H, TAB_GAP, TAB_MAX_W, strip_width, tab_order};
use crate::window::theme::{self, size};
use crate::window::widgets::text_width;

/// A row laid out for a drawing.
pub(super) struct RowLayout {
    /// Each page in the order of the tabs, with its name as its tab shows it.
    pub(super) pages: Vec<(u32, String)>,
    pub(super) widths: Vec<f32>,
    /// How many of the pages are not backgrounds: they come first (`tab_order`).
    pub(super) foreground: usize,
    pub(super) tabs: Rect,
    pub(super) all: Rect,
    pub(super) add: Rect,
}

impl RowLayout {
    /// The parts of the row `row` for the pages of `doc`.
    pub(super) fn of(ui: &Ui, doc: Option<&Document>, row: Rect) -> RowLayout {
        let pages: Vec<(u32, String)> =
            doc.map(|d| tab_order(d).into_iter().map(|(id, name)| (id, shown(name, NAME_CHARS))).collect()).unwrap_or_default();
        let foreground = doc.map_or(0, |d| d.pages.iter().filter(|p| !p.background).count());
        let font = theme::font(size::BAR);
        let widths: Vec<f32> = pages.iter().map(|(_, n)| (text_width(ui, n, &font) + 26.0).min(TAB_MAX_W)).collect();
        // The word of All, with the room before it and that of the arrow after it.
        let all_width = (text_width(ui, tl!("All"), &font) + 27.0).max(ALL_W);
        let room = (row.width() - 16.0 - all_width - ADD_W - 10.0).max(0.0);
        let tabs = Rect::from_min_size(pos2(row.left() + 8.0, row.top()), vec2(strip_width(&widths, foreground).min(room), row.height()));
        let all = Rect::from_min_size(pos2(tabs.right() + 6.0, row.top() + 2.0), vec2(all_width, ROW_H - 4.0));
        let add = Rect::from_min_size(pos2(all.right() + 4.0, row.top() + 2.0), vec2(ADD_W, ROW_H - 4.0));
        RowLayout { pages, widths, foreground, tabs, all, add }
    }

    /// How long the strip of tabs is.
    pub(super) fn strip_width(&self) -> f32 {
        strip_width(&self.widths, self.foreground)
    }

    /// The place of each tab in the strip `strip`. The tabs of background pages are set apart from the others by a gap, whose middle is the second answer where there are both.
    pub(super) fn tab_rects(&self, strip: Rect) -> (Vec<Rect>, Option<f32>) {
        let mut x = strip.left();
        let set_apart = self.foreground > 0 && self.foreground < self.widths.len();
        let place = |(index, width): (usize, &f32)| {
            let r = Rect::from_min_size(pos2(x, strip.top() + 3.0), vec2(*width, strip.height() - 3.0));
            x += width + TAB_GAP;
            if set_apart && index + 1 == self.foreground {
                x += GROUP_GAP;
            }
            r
        };
        let rects: Vec<Rect> = self.widths.iter().enumerate().map(place).collect();
        let last = self.foreground.checked_sub(1).and_then(|last| rects.get(last));
        let line = last.zip(rects.get(self.foreground)).map(|(last, first)| (last.right() + first.left()) / 2.0);
        (rects, line)
    }
}
