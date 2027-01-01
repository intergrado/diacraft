//! A drag of a guide on the drawing area: the press that takes hold of it, where it goes while the button is down, and the one `guide.move` of the release.

use diacraft_engine::snap::Axis;

use super::{Gesture, Landing, Mode, sent};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::geom::P;

impl Mode {
    /// The shapes held to the guide, or to the guide point, that this drag moves.
    pub(in crate::edit) fn held_by_guide(&self) -> Option<&[u32]> {
        match self {
            Mode::Guide { held, .. } | Mode::GuidePoint { held, .. } | Mode::SlantedGuide { held, .. } => Some(held),
            _ => None,
        }
    }
}

impl DiacraftApp {
    /// A press on the line of a guide at `p`, where no shape is: the guide is selected, and a drag moves it. A line that is one of the guides selected moves them all; any other is selected alone.
    pub(super) fn press_on_guide(&mut self, cx: &Cx, p: P) -> Option<Mode> {
        if !self.ensure_snap_page(cx.page) {
            return None;
        }
        let (id, slanted) = self.guide_under(cx, p)?;
        let held = self.session.document().map(|doc| diacraft_engine::snap::hold::followers(doc, cx.page, id)).unwrap_or_default();
        let with: Vec<u32> = if self.ui.edit.guides.contains(&id) {
            self.ui.edit.guides.iter().copied().filter(|other| *other != id).collect()
        } else {
            self.select_guide(cx.page, id);
            Vec::new()
        };
        if let Some(g) = slanted {
            return Some(Mode::SlantedGuide { id, pin: g.pin, angle: g.angle, held, with });
        }
        let line = self.guide_hit(cx, p)?;
        Some(Mode::Guide { id, axis: line.axis, at: line.at, held, with })
    }

    /// Where the guide, or the guide point, that `g` drags goes. A level or upright guide and a guide point snap to the grid within the Grid strength or the
    /// ruler's ticks within the Ruler strength, unless Alt is held; a guide that lies along no axis keeps its own rule.
    pub(super) fn land_guide(&mut self, cx: &Cx, g: &Gesture, out: &mut Landing) {
        out.snap = false;
        let by = (g.now.0 - g.origin.0, g.now.1 - g.origin.1);
        match &g.mode {
            Mode::Guide { axis, at, .. } => {
                out.guide_at = Some(self.guide_snapped(cx, *axis, at + if *axis == Axis::X { by.0 } else { by.1 }, g.alt));
            }
            Mode::SlantedGuide { id, with, .. } if with.is_empty() => {
                let mut marks = Vec::new();
                let at = self.land_place(cx, g.now, g.alt, &[*id], &mut marks);
                out.guide_point = Some((sent(at.0), sent(at.1)));
                out.marks = marks;
            }
            Mode::GuidePoint { at, .. } => out.guide_point = Some(self.guide_point_snapped(cx, (at.0 + by.0, at.1 + by.1), g.alt)),
            Mode::SlantedGuide { pin: at, .. } => out.guide_point = Some((sent(at.0 + by.0), sent(at.1 + by.1))),
            _ => {}
        }
    }

    /// The button came up on the drag of a guide or of a guide point: one `guide.move`, of it alone or of all the guides selected with it.
    pub(super) fn finish_guide_drag(&mut self, cx: &Cx, gesture: &Gesture) {
        match gesture.mode.clone() {
            Mode::Guide { id, axis, at, held, with } => {
                let Some(to) = gesture.landing.guide_at else { return };
                if with.is_empty() {
                    self.finish_guide_move(cx.page, (id, at, to), &held);
                } else {
                    let by = if axis == Axis::X { (to - at, 0.0) } else { (0.0, to - at) };
                    self.finish_guides_move(cx.page, std::iter::once(id).chain(with).collect(), by, &held);
                }
            }
            Mode::GuidePoint { id, at, held, with } | Mode::SlantedGuide { id, pin: at, held, with, .. } => {
                let Some(to) = gesture.landing.guide_point else { return };
                if with.is_empty() {
                    self.finish_point_move(cx.page, id, (at, to), &held);
                } else {
                    self.finish_guides_move(cx.page, std::iter::once(id).chain(with).collect(), (to.0 - at.0, to.1 - at.1), &held);
                }
            }
            _ => {}
        }
    }
}
