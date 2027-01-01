//! The page in parts: asked of the worker that draws the page, and kept until it is dropped.
//!
//! The parts are the page without some of its shapes, those shapes alone, and what stood in their place before (`render_worker/apart.rs`). They
//! say with [`Coverage`] where on the page each of them belongs. A glide holds the page's own picture back until they have come: a newer request for
//! the page stops them. A drag asks for the shapes alone, over the page as it is ([`Purpose`]).

mod lay;
mod purpose;
mod slots;

pub(crate) use lay::lay;
pub(crate) use purpose::Purpose;
pub(super) use slots::Slots;

use std::time::Duration;

use diacraft_engine::doc::Document;
use diacraft_render::{Pieces, View};
use egui::{ColorImage, Context, Rect, TextureHandle, TextureOptions, pos2};
use kurbo::Affine;

use super::{Coverage, Pictures, Plan, Want, inline_limits_apply, limits_for, plan_with};
use crate::canvas::glide::pace::PATIENCE_INLINE;
use crate::canvas::render_worker::{Apart, ApartImages, Done, Job, RenderWorker};

/// A part of a picture of shapes alone: where it is on the picture, and what of the page it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PartImage {
    /// The part of the texture, each side from 0 to 1.
    pub(crate) uv: Rect,
    pub(crate) covers: Coverage,
}

/// The pictures of a page in parts, uploaded.
pub(crate) struct ApartPictures {
    /// The page without the shapes that stand alone, and what it covers; `None` where it was not asked for.
    pub(crate) ground: Option<(TextureHandle, Coverage)>,
    /// The shapes alone; `None` where they paint nothing.
    pub(crate) pieces: Option<TextureHandle>,
    /// For each part asked for, in order: `None` for one that paints nothing.
    pub(crate) parts: Vec<Option<PartImage>>,
    /// What stood in the place of some of them before.
    pub(crate) before: Option<(TextureHandle, PartImage)>,
}

/// Where the page in parts is.
#[derive(Default)]
pub(super) enum Slot {
    /// None was asked for.
    #[default]
    Empty,
    /// Asked for with this serial and plan.
    Awaited(u64, Plan),
    /// The answer has come: `None` where the parts could not be drawn whole.
    Came(Option<Box<ApartPictures>>),
}

/// What a view that asked for the page in parts finds.
pub(crate) enum Coming<'a> {
    Awaited,
    /// They will not come: they could not be drawn whole in their time, or were not asked for.
    Not,
    Here(&'a ApartPictures),
}

impl Pictures {
    /// Asks for the page of `want` in the parts that `make` says for the view planned and the time the pictures may take. The answer is waited for with [`Pictures::collect`].
    pub(crate) fn ask_apart(
        &mut self,
        ctx: &Context,
        (doc, revision): (&Document, u64),
        want: &Want,
        purpose: Purpose,
        make: impl FnOnce(&View, Option<Duration>) -> Apart,
    ) {
        *self.apart.of_mut(purpose) = Slot::Came(None);
        let Some(plan) = plan_with(want, 0.0) else { return };
        let doc = self.copy_of(doc, revision);
        self.start_if_none(ctx);
        let Some(worker) = self.worker.as_mut() else { return };
        self.serial += 1;
        let serial = self.serial;
        let view = View { to_px: Affine::new(plan.to_px), width: plan.width, height: plan.height };
        let limits = limits_for(false, inline_limits_apply(worker.is_inline()), 0);
        // A drawer on the calling thread is the web's, which freezes the window, or a test's, which has the time it needs on any machine.
        let time = match (worker.is_inline(), inline_limits_apply(worker.is_inline())) {
            (false, _) => Some(purpose.patience()),
            (true, true) => Some(PATIENCE_INLINE),
            (true, false) => None,
        };
        let apart = make(&view, time);
        *self.apart.of_mut(purpose) = Slot::Awaited(serial, plan);
        let supersedes = purpose.is_for_the_page();
        worker.submit_apart(Job { serial, doc, page: want.page, view, limits, supersedes, cancel: None, sheet: None }, apart);
        if supersedes {
            // Pictures of the page asked for before it are stopped, and whatever comes of them is of the drawing as it was.
            self.pending.clear();
        }
    }

    /// Whether the page in parts is on its way, here, or not to be had.
    pub(crate) fn apart(&self, purpose: Purpose) -> Coming<'_> {
        match self.apart.of(purpose) {
            Slot::Awaited(..) => Coming::Awaited,
            Slot::Came(Some(pictures)) => Coming::Here(pictures),
            Slot::Empty | Slot::Came(None) => Coming::Not,
        }
    }

    /// Lets go of the page in parts, asked for or here.
    pub(crate) fn drop_apart(&mut self, purpose: Purpose) {
        *self.apart.of_mut(purpose) = Slot::Empty;
    }

    /// Hands the page in parts over to whoever asked for it, if it is here.
    pub(crate) fn take_apart(&mut self, purpose: Purpose) -> Option<Box<ApartPictures>> {
        match std::mem::take(self.apart.of_mut(purpose)) {
            Slot::Came(pictures) => pictures,
            Slot::Empty | Slot::Awaited(..) => None,
        }
    }

    /// Whether pictures are drawn on this thread, for want of another or because a test says so.
    pub(crate) fn is_inline(&self) -> bool {
        self.worker.as_ref().is_some_and(RenderWorker::is_inline)
    }

    /// Takes `answer` in if it is the page in parts. → the answer, if it is another's.
    pub(super) fn take_apart_in(&mut self, ctx: &Context, answer: Done) -> Option<Done> {
        let Some((slot, plan)) = self.apart.waiting_for(answer.serial) else { return Some(answer) };
        *slot = Slot::Came(answer.apart.map(|images| Box::new(uploaded(ctx, *images, &plan, answer.serial))));
        ctx.request_repaint();
        None
    }
}

/// `images`, drawn by `plan`, as textures.
fn uploaded(ctx: &Context, images: ApartImages, plan: &Plan, serial: u64) -> ApartPictures {
    let upload = |name: &str, image: ColorImage| ctx.load_texture(format!("{name}-{serial}"), image, TextureOptions::LINEAR);
    let place = |pieces: &Pieces| -> Vec<Option<PartImage>> {
        let (width, height) = (f64::from(pieces.picture.width.max(1)), f64::from(pieces.picture.height.max(1)));
        let part = |on: kurbo::Rect, seen: kurbo::Rect| PartImage {
            uv: Rect::from_min_max(pos2((on.x0 / width) as f32, (on.y0 / height) as f32), pos2((on.x1 / width) as f32, (on.y1 / height) as f32)),
            covers: covered(plan, seen),
        };
        pieces.places.iter().map(|place| place.map(|place| part(place.on_picture, place.in_view))).collect()
    };
    let parts = images.pieces.as_ref().map(|(_, pieces)| place(pieces)).unwrap_or_default();
    let before = images.before.and_then(|(image, pieces)| {
        let part = place(&pieces).into_iter().flatten().next()?;
        Some((upload("before", image), part))
    });
    ApartPictures {
        ground: images.ground.map(|image| (upload("ground", image), plan.covers)),
        pieces: images.pieces.map(|(image, _)| upload("pieces", image)),
        parts,
        before,
    }
}

/// The part of the page under the pixels `seen` of the picture that `plan` plans.
fn covered(plan: &Plan, seen: kurbo::Rect) -> Coverage {
    let [scale, _, _, _, left, bottom] = plan.to_px;
    Coverage { x0: (seen.x0 - left) / scale, y0: (bottom - seen.y1) / scale, x1: (seen.x1 - left) / scale, y1: (bottom - seen.y0) / scale }
}
