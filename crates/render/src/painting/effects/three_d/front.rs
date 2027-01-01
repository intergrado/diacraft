//! The painting of a front face: the shape's fill, picture, inner shadow and line on the front of its solid, and the fill and the picture of a deep shape that is seen face on and drawn
//! flat, each as its light shows it (`shape-effects.md`).

use diacraft_geom::corners;
use kurbo::BezPath;

use crate::cells::geometry::ShapeGeometry;
use crate::cells::style::{FillLook, ShadowLook};
use crate::frames::frame::{Frame, Outlines, ShapeCtx};
use crate::frames::skips::SkipKind;
use crate::painting::effects::Silhouette;
use crate::painting::effects::bevel::{self, Light, Shading};
use crate::painting::picture::SeenPlane;
use crate::painting::target::{Refused, Target};

use super::carried::Carried;
use super::{FrontArt, Solid};

impl<T: Target> Frame<'_, '_, '_, T> {
    /// The shape's fill, picture, inner shadow and line, carried to the front face, which is `face` on paper and is lit by `light`, or not at all. A
    /// line keeps its weight on paper, and stands where the shape's outline does: at the foot of a top bevel. In perspective the face is a plane seen
    /// at an angle: the fill's outline, the line's path and a picture are carried by the projection itself, and the gradient and the inner shadow by the
    /// straight map that fits the face best at its middle.
    pub(super) fn paint_front(
        &mut self,
        solid: &Solid,
        art: &FrontArt<'_, '_>,
        (face, light): (&BezPath, Option<Light>),
        inner: Option<&ShadowLook>,
        who: &dyn Fn() -> String,
    ) {
        let front = art.sc.placed(solid.front * art.sc.to_paper);
        let carried = solid.warp.as_ref().and_then(|warp| Carried::of(warp, art.sc.to_paper, front.to_paper, art));
        // A bevel makes the face smaller than the shape: the paint is cut to it.
        let clipped = solid.top_bevel;
        if clipped {
            match self.canvas.bring_in(face.clone(), false, 0.0) {
                Ok(Some((paper, _))) => self.canvas.push_clip(&paper),
                Ok(None) => return,
                Err(Refused::OutOfRange) => {
                    self.cx.note(SkipKind::OutOfRange, || format!("{}: the front face of a bevel", who()));
                    return;
                }
            }
        }
        let straight = solid.warp.is_some() && carried.is_none();
        if straight {
            self.note_straight(who);
        }
        let lit = light.map(|light| solid.shading.fill(art.fill, light));
        self.draw_fill(lit.as_ref().unwrap_or(art.fill), (art.fill_local, carried.as_ref().map(|c| &c.fill)), front.to_paper, who);
        let plane = solid.warp.as_ref().map(|warp| SeenPlane { warp, flat: art.sc.to_paper });
        let veil = light.and_then(bevel::veil);
        let follows = self.draw_picture_on(&front, art.geom, plane.as_ref(), veil, who);
        self.lay_veil(&front, art.geom, light, plane.as_ref().filter(|_| follows), who);
        if let Some(shadow) = inner {
            let lit = if clipped {
                let mut part = Silhouette::default();
                part.add_fill(face.clone(), false);
                part
            } else {
                solid.flat.moved(solid.front)
            };
            self.draw_inner_shadow(shadow, &lit, who);
        }
        if clipped {
            self.canvas.pop_clip();
        }
        self.paint_face_line(solid, art, straight, who);
    }

    /// The shape's line, on its front face: where the outline stands, at the foot of a top bevel. `said` is whether the shape has said already that its face is drawn by a straight map.
    pub(super) fn paint_face_line(&mut self, solid: &Solid, art: &FrontArt<'_, '_>, said: bool, who: &dyn Fn() -> String) {
        let Some(line) = art.line else { return };
        let (plane, warp) = solid.line_plane();
        let at = art.sc.placed(plane * art.sc.to_paper);
        let along = warp.and_then(|warp| Carried::of(warp, art.sc.to_paper, at.to_paper, art));
        if warp.is_some() && along.is_none() && !said {
            self.note_straight(who);
        }
        let stroke = along.as_ref().map_or(art.stroke_local, |c| &c.stroke);
        self.draw_line(line, stroke, (at.to_paper, at.page_scale()), art.fill, None, who);
    }

    fn note_straight(&self, who: &dyn Fn() -> String) {
        let what = "a face seen in perspective, drawn by the straight map of its middle: its outline has too many points";
        self.cx.note(SkipKind::Rotation3d, || format!("{}: {what}", who()));
    }

    /// The fill `fill` and the picture of a shape drawn flat, each as `light` shows it: the one light of a deep solid that is seen face on. With none they are the shape's own.
    pub(crate) fn draw_flat_face(
        &mut self,
        (sc, geom): (&ShapeCtx<'_>, &ShapeGeometry),
        (fill, outlines): (&FillLook, Outlines<'_>),
        light: Option<Light>,
        who: &dyn Fn() -> String,
    ) {
        // Such a light is the Three Point rig's on Matte, which tints nothing.
        let lit = light.map(|light| Shading::stand_in().fill(fill, light));
        self.fill_flat_face((sc, geom), (lit.as_ref().unwrap_or(fill), outlines), who);
        let veil = light.and_then(bevel::veil);
        self.draw_picture(sc, geom, veil, who);
        self.lay_veil(sc, geom, light, None, who);
    }

    /// The fill of a flat face: the sets of an outline with faces one after the other, each in its shade (item 3), and the one fill of any other. A sketched outline has one
    /// wobbled ring, and a pattern of a master is one drawing: both are filled at once.
    fn fill_flat_face(&mut self, (sc, geom): (&ShapeCtx<'_>, &ShapeGeometry), (fill, outlines): (&FillLook, Outlines<'_>), who: &dyn Fn() -> String) {
        if geom.faces.is_empty() || outlines.1.is_some() || matches!(fill, FillLook::None | FillLook::Custom { .. }) {
            self.draw_fill(fill, outlines, sc.to_paper, who);
            return;
        }
        let rounding = self.cx.num(&sc.sheet, "Rounding").max(0.0);
        for set in &geom.faces {
            let rounded = (rounding > 0.0).then(|| corners::round(&set.path, rounding));
            self.draw_fill(&set.shaded(fill), (rounded.as_ref().unwrap_or(&set.path), None), sc.to_paper, who);
        }
    }

    /// The light `light` over the picture of the shape `sc`: a picture's own colours cannot be lit one by one. `plane` is the face a picture that follows its perspective is on.
    fn lay_veil(&mut self, sc: &ShapeCtx<'_>, geom: &ShapeGeometry, light: Option<Light>, plane: Option<&SeenPlane<'_>>, who: &dyn Fn() -> String) {
        let Some(veil) = light.and_then(bevel::veil) else { return };
        if self.picture_is_pixels(sc) {
            return;
        }
        let Some((picture, _)) = self.picture_box(sc, geom) else { return };
        let over = plane.and_then(|plane| plane.carried(&picture)).unwrap_or_else(|| sc.to_paper * picture);
        self.fill_flat(over, veil, who);
    }
}
