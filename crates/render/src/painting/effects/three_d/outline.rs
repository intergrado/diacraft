//! The outlines of a solid beside the one it is built from: the line drawn round a bevelled one, and the contour (`shape-effects.md`).
//!
//! A bevel slopes in from the outline of the fill or the picture, so the line is no part of a bevelled solid: at a corner the line's outline is an
//! arc half the line wide, which a wider bevel turns inside out. The line is painted on the solid as on a flat shape, half of it outside, and what
//! the solid casts goes round both. The width of a bevel still counts from the outer edge of the line (`build_under`).

use craft_effects::Bevel;
use diacraft_color::Rgba;
use kurbo::BezPath;

use crate::cells::style::LineLook;
use crate::frames::frame::Frame;
use crate::frames::limits::{MAX_STROKE_PX, WORK_PER_SILHOUETTE_ELEMENT};
use crate::frames::skips::SkipKind;
use crate::painting::effects::Silhouette;
use crate::painting::effects::bevel;
use crate::painting::target::Target;

use super::carried::Carried;
use super::{EVERYWHERE, FrontArt, POINTS, Site, Solid, SolidLook, TextMove, build};

impl<T: Target> Frame<'_, '_, '_, T> {
    /// The solid of `outline` as `look` has it when `line`, which was left off that outline of a fill or a picture, is drawn round it: half of the line's weight lies outside the outline and
    /// is taken off the width of each bevel (`bevel::under_line`), and the face over the bevel comes as much nearer the shape's plane as the bevel lost of its height, so that no wall stands
    /// between the plane and the foot of what is left. A line that shows nothing takes nothing off. The text of `moved` goes to the front face where it then stands.
    pub(super) fn build_under(
        &self,
        look: &SolidLook,
        line: Option<&LineLook>,
        outline: &BezPath,
        (site, moved): (&Site, &mut TextMove),
    ) -> Result<Solid, String> {
        let shown =
            line.filter(|line| line.gradient.as_ref().map_or(line.color.a > 0, |gradient| gradient.stops.iter().any(|stop| stop.color.a > 0)));
        // No wider than it is drawn (`prepare_line`).
        let off = shown.map_or(0.0, |line| line.weight.min(MAX_STROKE_PX / self.px_per_inch.max(1.0e-9)) * POINTS / 2.0);
        let cut = |edge: Option<Bevel>| edge.map(|edge| bevel::under_line(edge, off));
        let (top, bottom) = (cut(look.top), cut(look.bottom));
        let lost = |whole: Option<Bevel>, left: Option<Bevel>| whole.zip(left).map_or(0.0, |(whole, left)| (whole.height - left.height) / POINTS);
        let under = SolidLook { front: look.front - lost(look.top, top), back: look.back + lost(look.bottom, bottom), top, bottom, ..look.clone() };
        moved.place = under.place(site)?;
        build(&under, outline, site, &moved.place)
    }

    /// The faces of `solid` and the line drawn on it, made one outline. The line's path is carried to the plane it stands on and stroked there
    /// at its weight on paper. `None` where the outline cannot be made, which is said.
    pub(super) fn with_line(&mut self, solid: &Solid, art: &FrontArt<'_, '_>, line: &LineLook, who: &dyn Fn() -> String) -> Option<BezPath> {
        let (plane, warp) = solid.line_plane();
        let at = art.sc.placed(plane * art.sc.to_paper);
        // In perspective the plane is seen at an angle; a line of too many points to carry follows the straight map of the face.
        let along = warp.and_then(|warp| Carried::of(warp, art.sc.to_paper, at.to_paper, art));
        let stroke = along.as_ref().map_or(art.stroke_local, |c| &c.stroke);
        let cx = self.cx;
        let ready = {
            let _quiet = cx.quietly();
            self.prepare_line(line, stroke, (at.to_paper, at.page_scale()), (EVERYWHERE, None), who)?
        };
        let marks = self.silhouette(&at, None, (art.fill, &BezPath::new()), Some((line, &ready)), EVERYWHERE);
        let elements = marks.elements().saturating_add(solid.outline.elements().len());
        if !self.charge((elements as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return None;
        }
        let mut all = marks;
        all.add_fill(solid.outline.clone(), false);
        let made = all.united().filter(|path| !path.is_empty());
        if made.is_none() {
            cx.note(SkipKind::Bevel, || format!("{}: a line, left out of what its bevel casts: its outline could not be made one", who()));
        }
        made
    }

    /// The band round the solid's outline: its colour, its size and the outline made one. `None` where there is no contour, or its outline cannot be
    /// made one, which is said.
    pub(super) fn contour_of(&mut self, solid: &Solid, who: &dyn Fn() -> String) -> Option<(Rgba, f64, BezPath)> {
        let (colour, size) = solid.contour_look?;
        // With a line it is made one already.
        if let Some(with_line) = &solid.with_line {
            return Some((colour, size, with_line.clone()));
        }
        // The union of the faces is a second pass over them.
        if !self.charge((solid.outline.elements().len() as u64).saturating_mul(WORK_PER_SILHOUETTE_ELEMENT), who) {
            return None;
        }
        let mut faces = Silhouette::default();
        faces.add_fill(solid.outline.clone(), false);
        let outline = faces.united().filter(|path| !path.is_empty());
        if outline.is_none() {
            self.cx.note(SkipKind::Bevel, || format!("{}: a contour, left out: its outline could not be made one", who()));
        }
        outline.map(|path| (colour, size, path))
    }
}
