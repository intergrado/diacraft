//! How a shape's frame stands to the page and the box LibreOffice measures its glue points in: the shape's size, its turn and mirrors as the model has them (`Angle`, `FlipX`, `FlipY`), and the box ([`crate::read::Boxed`]), which is what the reader places a `draw:glue-point` with ([`crate::read::Place`]).

use super::Size;
use super::outline_box::outline_box;
use crate::read::{Boxed, Kindof, Place, glue_box};
use crate::write::elements::drawn_frame::backward;
use crate::write::elements::own::PageTurn;
use diacraft_doc::Sheet;

/// How a shape's frame stands to the page and the box LibreOffice measures its glue points in: the shape's size, its turn and mirrors as the model has them
/// (`Angle`, `FlipX`, `FlipY`), and the box ([`crate::read::Boxed`]), which is what the reader places a `draw:glue-point` with ([`crate::read::Place`]). LibreOffice places such a point in the
/// page's axes, from the box the shape takes up on the page, so a turned or mirrored shape's point is written there and not at its share of its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlueFrame {
    pub place: crate::read::Place,
    pub size: (f64, f64),
}

impl GlueFrame {
    /// The frame of `sheet`, whose glue points LibreOffice measures in `boxed`: `None` for a size that is no length above 0.
    pub(crate) fn of(sheet: &Sheet, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        // A side below 0 is drawn at its length.
        let size = backward(sheet).as_ref().map_or_else(|| Size::of(sheet), Size::of);
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        let place =
            crate::read::Place { angle: number("Angle").unwrap_or(0.0), flip: (number("FlipX") == Some(1.0), number("FlipY") == Some(1.0)), boxed };
        Some(GlueFrame { place, size: (size.w?, size.h?) })
    }

    /// [`GlueFrame::of`] for a shape whose page pose is `turn` (the elements are in the page's axes, so a member of a turned or flipped group is placed by its turn and
    /// flips on the page and not by its own cells).
    pub(crate) fn on_page(sheet: &Sheet, turn: super::super::own::PageTurn, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        let mut frame = GlueFrame::of(sheet, boxed)?;
        frame.place.angle = turn.angle;
        frame.place.flip = turn.mirrors();
        Some(frame)
    }

    /// The frame of a shape the file holds as the element `element` (its local name, and its `draw:kind`), whose page pose is `turn`, at the size it has ([`GlueFrame::standing`]). `None` for a
    /// size that is no length above 0.
    pub(crate) fn of_element(sheet: &Sheet, turn: PageTurn, element: (&str, Option<&str>), steps: &mut u64) -> Option<GlueFrame> {
        let size = GlueFrame::of(sheet, Boxed::Frame)?.size;
        Some(GlueFrame::standing(sheet, (turn, size), element, steps))
    }

    /// The frame of a shape the file holds as the element `element` when it stands at `turn` with `size`, in the box LibreOffice measures that element's points in: the one the
    /// reader takes ([`glue_box`]), and for a polygon, a polyline or a path the box of the outline **the shape's cells draw now** ([`outline_box`]), whose rows are counted in `steps`. One whose
    /// box is not worked out (an elliptical arc) is measured in its own frame ([`Boxed::Own`]), as the reader reads it.
    pub(crate) fn standing(
        sheet: &Sheet,
        (turn, size): (PageTurn, (f64, f64)),
        (element, draw_kind): (&str, Option<&str>),
        steps: &mut u64,
    ) -> GlueFrame {
        let boxed = match element {
            "polygon" | "polyline" | "path" => {
                let drawn = backward(sheet);
                outline_box(drawn.as_ref().unwrap_or(sheet), turn, size, steps).unwrap_or(Boxed::Own)
            }
            "ellipse" => glue_box(Kindof::Ellipse, draw_kind),
            "circle" => glue_box(Kindof::Circle, draw_kind),
            // A custom shape's, a rectangle's and a frame's (`glue_box`), and that of any other element, whose points are not written.
            _ => Boxed::Frame,
        };
        GlueFrame { place: Place { angle: turn.angle, flip: turn.mirrors(), boxed }, size }
    }

    /// Whether the shape is turned or flipped on the page otherwise than it was.
    pub(crate) fn posed_since(&self, was: &GlueFrame) -> bool {
        let turned = self.place.angle - was.place.angle;
        self.place.flip != was.place.flip || turned.sin().abs() > 1e-9 || turned.cos() < 0.0
    }

    /// Whether the shape's width or height is another than it was.
    pub(crate) fn resized_since(&self, was: &GlueFrame) -> bool {
        let other = |p: f64, q: f64| (p - q).abs() > 1e-9 * (1.0 + p.abs().max(q.abs()));
        other(self.size.0, was.size.0) || other(self.size.1, was.size.1)
    }

    /// **Whether a `draw:glue-point` element that was at a place of the shape's own frame is at another now**: the shape is turned or flipped otherwise, or the box its points are measured in
    /// is not the old one stretched with the shape (a turned outline or ellipse that was resized, an outline whose points changed).
    ///
    /// A box is the old one to a hundred-thousandth of the shape's size: a file holds the points of an outline and the sides of a frame rounded, and what a read of them gives is no edit.
    pub(crate) fn moved_since(&self, was: &GlueFrame) -> bool {
        self.posed_since(was) || !self.place.same_box(self.size, (&was.place, was.size), 1e-5)
    }

    /// Whether the shape is turned or mirrored in the model, or its box is not its frame's: the points are then written in the page's axes.
    pub(crate) fn turned(&self) -> bool {
        !self.place.is_own()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/glue_frame/tests.rs"]
mod tests;
