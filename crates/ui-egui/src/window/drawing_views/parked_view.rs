//! The state of a view that is not in front: the seven fields of [`UiState`] a view has of its own, and its five boxes.

use std::collections::HashMap;
use std::sync::Arc;

use egui::Rect;

use super::ViewBoxes;
use crate::canvas::picture::{PictureSource, Pictures};
use crate::canvas::view::View;
use crate::edit::EditState;
use crate::state::{CanvasReport, UiState};

/// The state of a view that is not in front: the seven fields of [`UiState`] a view has of its own, and its five boxes.
pub(crate) struct ParkedView {
    pub(super) page: Option<u32>,
    pub(super) views: HashMap<u32, View>,
    canvas_rect: Option<Rect>,
    tab_scrolled_to: Option<u32>,
    report: CanvasReport,
    pub(super) pictures: Pictures,
    pub(super) edit: EditState,
    boxes: ViewBoxes,
}

impl ParkedView {
    /// The state of a view opened from the one in front: the same page, the zoom and middle every page has there, the same boxes, nothing selected, and pictures of its own.
    pub(super) fn opened_like(ui: &UiState, source: &Arc<PictureSource>) -> ParkedView {
        ParkedView {
            page: ui.page,
            views: ui.views.clone(),
            canvas_rect: ui.canvas_rect,
            tab_scrolled_to: None,
            report: CanvasReport::default(),
            pictures: Pictures::from_source(Arc::clone(source)),
            edit: EditState::default(),
            boxes: ViewBoxes::of(ui),
        }
    }

    /// The boxes of this view.
    pub(super) fn boxes(&self) -> ViewBoxes {
        self.boxes
    }

    /// Gives this view the boxes `boxes`.
    pub(super) fn set_boxes(&mut self, boxes: ViewBoxes) {
        self.boxes = boxes;
    }

    /// Swaps this view's state with the window's seven fields and five boxes.
    pub(super) fn swap_with(&mut self, ui: &mut UiState) {
        std::mem::swap(&mut ui.page, &mut self.page);
        std::mem::swap(&mut ui.views, &mut self.views);
        std::mem::swap(&mut ui.canvas_rect, &mut self.canvas_rect);
        std::mem::swap(&mut ui.tab_scrolled_to, &mut self.tab_scrolled_to);
        std::mem::swap(&mut ui.report, &mut self.report);
        std::mem::swap(&mut ui.pictures, &mut self.pictures);
        std::mem::swap(&mut ui.edit, &mut self.edit);
        let held = ViewBoxes::of(ui);
        std::mem::replace(&mut self.boxes, held).put_in(ui);
    }
}
