//! The preview of a drag of a mark of Edit Points (`points.rs`): the outline the release would make and the box round it, which the engine works out
//! from the numbers the release sends.

use diacraft_engine::draw::pen::vertices::{self as engine, Draft};
use egui::{Painter, Pos2, Shape, Stroke};

use super::marks::{is_ellipse, paint_control, paint_point, paint_vertex, row_of};
use super::{PREVIEW_ROWS, PointsMode};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::drags::gesture::{Gesture, Mode};
use crate::edit::geom::P;
use crate::edit::scene::{Kind, Scene};
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// Paints the drag of a mark: the outline the release would make, and the mark where it comes to.
    pub(in crate::edit) fn paint_points_gesture(&self, painter: &Painter, t: &Tokens, cx: &Cx, gesture: &Gesture) {
        let Mode::Points(mode) = &gesture.mode else { return };
        if !gesture.active {
            return;
        }
        for run in self.points_outline(cx, gesture).unwrap_or_default() {
            let line: Vec<Pos2> = run.iter().map(|p| cx.screen_at(*p)).filter(|p| p.x.is_finite() && p.y.is_finite()).collect();
            if line.len() >= 2 {
                painter.add(Shape::line(line, Stroke::new(1.75, t.edit_line)));
            }
        }
        crate::edit::overlay::paint::paint_marks(painter, t, cx, &gesture.landing.marks);
        let Some(to) = gesture.landing.vertex else { return };
        let at = cx.screen_at(to);
        match *mode {
            PointsMode::Vertex { .. } => paint_vertex(painter, t, at, true, true),
            PointsMode::Point { section, row, .. } => {
                let ellipse = self.points_listing().and_then(|l| row_of(l, section, row)).is_some_and(is_ellipse);
                paint_point(painter, t, at, ellipse, true, true);
            }
            PointsMode::Bend { .. } => paint_control(painter, t, at, false, true),
            PointsMode::Eccentricity { .. } | PointsMode::Add { .. } => {}
        }
    }

    /// The corners on the page of the box the release of `gesture` would give the shape whose mark it drags, which stands for the selection's box while the drag is on. `None` where the
    /// box stays as it is (no drag of a mark, no preview past `PREVIEW_ROWS` rows, `LockCalcWH`, paths whose box does not change) and for a shape that shows no box (a line, `NoAlignBox`).
    pub(in crate::edit) fn dragged_box(&self, cx: &Cx, scene: &Scene, gesture: &Gesture) -> Option<[P; 4]> {
        let (id, draft) = self.preview_draft(gesture)?;
        scene.get(id).filter(|item| item.kind != Kind::Connector && !item.no_align_box)?;
        engine::box_after(self.session.document()?, cx.page, id, &draft)
    }

    /// The engine's outline of the drag in progress, in page inches, or none when it would make nothing.
    fn points_outline(&self, cx: &Cx, gesture: &Gesture) -> Option<Vec<Vec<P>>> {
        let (id, draft) = self.preview_draft(gesture)?;
        engine::outline(self.session.document()?, cx.page, id, &draft)
    }

    /// The edit the release of this drag of a mark would make, with the shape it is of: `None` for no drag of a mark, for a press that adds a vertex and past `PREVIEW_ROWS` rows.
    fn preview_draft(&self, gesture: &Gesture) -> Option<(u32, Draft)> {
        let Mode::Points(mode) = &gesture.mode else { return None };
        let listing = self.points_listing()?;
        if listing.sections.iter().map(|s| s.rows.len()).sum::<usize>() > PREVIEW_ROWS {
            return None;
        }
        let draft = match *mode {
            PointsMode::Vertex { section, row, .. } => Draft::Move { section, row, to: gesture.landing.vertex.unwrap_or(gesture.now) },
            PointsMode::Point { section, row, point, .. } => Draft::Point { section, row, point, to: gesture.landing.vertex.unwrap_or(gesture.now) },
            PointsMode::Bend { section, row, .. } => Draft::Bend { section, row, to: gesture.landing.vertex.unwrap_or(gesture.now) },
            PointsMode::Eccentricity { section, row, .. } => {
                let (angle, ratio) = gesture.landing.ecc?;
                Draft::Eccentricity { section, row, angle, ratio }
            }
            PointsMode::Add { .. } => return None,
        };
        Some((*self.ui.edit.selection.first()?, draft))
    }
}
