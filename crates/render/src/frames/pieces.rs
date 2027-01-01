//! A page in parts: the page without some of its shapes, and some shapes alone on a picture of their own.
//!
//! The window shows shapes on their way with the two: the page without them ([`Renderer::render_without`]) once, and over it the shapes from
//! one picture ([`Renderer::render_pieces`]), laid somewhere else in each frame. Every part has the room that what it paints takes (its
//! shadows, its text beside it, its line ends), which is measured before it is drawn, so that nothing of it is on the part beside it.
//! **A part has on its picture the pixels it has on the page**: it is drawn at the same pixels to the inch and moved by whole tiles of the rasteriser, which a soft shadow needs.

mod sheet;

pub(crate) use sheet::Sheet;

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use diacraft_doc::Document;
use kurbo::{Affine, Rect, Shape as _};

use crate::frames::frame::choice::Choice;
use crate::frames::skips::{SkipKind, Skips};
use crate::painting::canvas::Canvas;
use crate::painting::extent::Extent;
use crate::painting::target::Target as _;
use crate::{PageId, Rendered, Renderer, View};

/// The most parts one picture holds: each is walked by itself, past every shape of the page.
pub const MAX_PIECES: usize = 1_024;

/// The room, in pixels, round what a part paints: a thin line is drawn a pixel wide and moved to whole pixels, and an edge fades over one.
const MARGIN: f64 = 2.0;

/// Some shapes of a page that are to stand on a picture of shapes alone, and how much of them is wanted.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    /// The group that the shapes are members of, at any depth of the page; `None` for top shapes.
    pub group: Option<u32>,
    /// The `ID`s of the shapes, in any order: each is drawn with what is in it, in the page's order.
    pub shapes: Vec<u32>,
    /// The pixels of the view that are wanted of them: the view itself, or more for shapes that come in from beside it. A soft shadow that is cut there is paler at the cut,
    /// since nothing past it is blurred.
    pub within: Rect,
}

/// Where a part stands on the picture, and where the same pixels lie in the view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    /// The box on the picture, in whole pixels.
    pub on_picture: Rect,
    /// The same box in the view's pixels, which may lie beside the view.
    pub in_view: Rect,
}

/// A picture of some shapes alone on clear ground, and where each part of it stands.
#[derive(Clone, Debug, PartialEq)]
pub struct Pieces {
    pub picture: Rendered,
    /// For each part asked for, in order: `None` for one that paints nothing of what was wanted.
    pub places: Vec<Option<Placed>>,
}

impl Renderer {
    /// Draws `page` of `doc` through `view` as [`Renderer::render`] does, with its paper and its backgrounds, but without its top shapes `ids` and what is in them.
    pub fn render_without(&mut self, doc: &Document, page: PageId, view: &View, ids: &[u32]) -> Rendered {
        let kept = std::mem::replace(&mut self.choice, Choice::without(ids));
        // A bug in drawing does not come out of it, so the choice is put back whatever happens.
        let drawn = self.render(doc, page, view);
        self.choice = kept;
        drawn
    }

    /// Draws `parts`, each some shapes of `page` alone, onto one picture at `view`'s pixels to the inch: no paper, no backgrounds and none of the page's other shapes.
    ///
    /// The picture is as large as the parts need, at most `most` pixels wide and high. Where they need more, or are more than [`MAX_PIECES`], it is refused
    /// ([`SkipKind::ViewRefused`]). The limits of time are those of the whole picture. Never panics, as [`Renderer::render`].
    pub fn render_pieces(&mut self, doc: &Document, page: PageId, view: &View, parts: &[Part], most: u32) -> Pieces {
        let nowhere = |picture: Rendered| Pieces { picture, places: vec![None; parts.len()] };
        if let Err(refused) = view.raster_size() {
            return nowhere(refused);
        }
        if parts.len() > MAX_PIECES || view.to_px.determinant() == 0.0 {
            return nowhere(Rendered::refused("a picture of too many parts, or of parts seen from nowhere".to_owned()));
        }
        let started = self.clock.now();
        let kept = (std::mem::take(&mut self.choice), self.paper.take(), self.group.take());
        let mut skips = Skips::default();
        // What a bug leaves of the look at the parts is a picture of nothing, which says so.
        let looked =
            catch_unwind(AssertUnwindSafe(|| parts.iter().map(|part| self.ink_of(doc, page, view, part, started, &mut skips)).collect::<Vec<_>>()));
        let inks = looked.unwrap_or_else(|_| {
            self.clear_caches();
            skips.note(SkipKind::Recovered, || "parts of a page that met a bug".to_owned());
            vec![None; parts.len()]
        });
        let pieces = match Sheet::pack(&inks, most) {
            None => nowhere(Rendered::refused(format!("parts that need more than {most} pixels"))),
            Some(sheet) => {
                let size = View { to_px: Affine::IDENTITY, width: sheet.width, height: sheet.height };
                let picture = self.render_guarded(doc, page, &size, |renderer, w, h| {
                    Ok(renderer.draw_parts(doc, page, (Canvas::new(w, h, Affine::IDENTITY), view), parts, &sheet, (started, skips)))
                });
                Pieces { picture, places: sheet.places }
            }
        };
        (self.choice, self.paper, self.group) = kept;
        pieces
    }

    /// The box of what `part` paints of what is wanted of it, in whole pixels of `view`; `None` where that is nothing. What stopped the look at it is added to `skips`.
    fn ink_of(&mut self, doc: &Document, page: PageId, view: &View, part: &Part, started: Duration, skips: &mut Skips) -> Option<Rect> {
        doc.page(page)?;
        (self.choice, self.group) = (Choice::only(&part.shapes), part.group);
        let mut ink = Extent::new();
        let walked = self.walk_started(doc, page, &mut ink, started, None);
        // What the look at a part leaves out for another reason is left out, and said, when it is drawn.
        if walked.has(SkipKind::Cancelled) || walked.has(SkipKind::FrameBudget) {
            skips.absorb(walked);
            return None;
        }
        let [left, bottom, right, top] = ink.exact()?;
        let painted = view.to_px.transform_rect_bbox(Rect::new(left, bottom, right, top)).inflate(MARGIN, MARGIN);
        let room = painted.intersect(part.within).expand();
        (room.is_finite() && room.width() > 0.0 && room.height() > 0.0).then_some(room)
    }

    fn draw_parts(
        &mut self,
        doc: &Document,
        page: PageId,
        (mut canvas, view): (Canvas, &View),
        parts: &[Part],
        sheet: &Sheet,
        (started, mut skips): (Duration, Skips),
    ) -> (Vec<u8>, Skips) {
        for (part, placed) in parts.iter().zip(&sheet.places) {
            let Some(placed) = placed else { continue };
            let to_px = Affine::translate(placed.on_picture.origin() - placed.in_view.origin()) * view.to_px;
            let cut = to_px.inverse().transform_rect_bbox(placed.on_picture);
            (self.choice, self.group) = (Choice::only(&part.shapes), part.group);
            let mark = canvas.mark();
            canvas.push_transform(to_px);
            canvas.push_clip(&cut.to_path(0.1));
            skips.absorb(self.walk_started(doc, page, &mut canvas, started, None));
            canvas.rewind(mark);
            if skips.has(SkipKind::Cancelled) {
                return (Vec::new(), skips);
            }
        }
        (canvas.finish(), skips)
    }
}
