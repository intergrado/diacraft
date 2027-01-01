//! The renderer, with the page's paper left clear: the window paints the paper and the grid first, and the picture goes over them (`canvas/page_drawing.rs`).

use std::sync::Arc;

use diacraft_engine::doc::Document;
use diacraft_render::{Limits, Parallel, Part, Rendered, Renderer, SkipKind, View, WorkedCache, default_threads};
use kurbo::{Affine, Rect};

use super::{Apart, Drawer, Drawn, Job, countdown};

/// The renderer, with the page's paper left clear: the window paints the paper and the grid first, and the picture goes over them
/// (`canvas/page_drawing.rs`).
///
/// **It keeps what the frames of a document work out for the cells that hold a formula and no saved value**: a [`WorkedCache`] made for the document of
/// the job, which the frames of that document share (a pan, a zoom, the rough picture and the full one) and which an edit leaves behind, since an edit makes a new document
/// and the next job's is not the one the cache is for. A page whose cells all hold a value never puts an answer in it.
pub(super) struct RendererDrawer {
    renderer: Renderer,
    cache: Option<Arc<WorkedCache>>,
    /// The group whose members the pages are drawn by alone.
    group: Option<u32>,
}

impl RendererDrawer {
    /// A drawer over `renderer`, which draws a frame on the machine's cores less one (`DIACRAFT_THREADS` says otherwise: `diacraft_render::default_threads`).
    /// The frame is the same bytes at any count, and a page of a few shapes is drawn on one thread whatever the count (`Parallel::with_threads`).
    pub(super) fn new(mut renderer: Renderer) -> RendererDrawer {
        renderer.set_parallel(Parallel::with_threads(default_threads()));
        RendererDrawer { renderer, cache: None, group: None }
    }

    /// The cache for `doc`: the one the last job's document had, when this job draws that very document, and else a new one for it (the last is let go, and the document
    /// it held with it).
    fn cache_for(&mut self, doc: &Arc<Document>) -> Arc<WorkedCache> {
        match &self.cache {
            Some(cache) if cache.is_for(doc) => Arc::clone(cache),
            _ => {
                let cache = WorkedCache::new(Arc::clone(doc));
                self.cache = Some(Arc::clone(&cache));
                cache
            }
        }
    }
}

impl Drawer for RendererDrawer {
    fn draw(&mut self, job: &Job) -> Rendered {
        let cache = self.cache_for(&job.doc);
        self.renderer.set_worked_cache(Some(cache));
        self.renderer.set_limits(job.limits);
        self.renderer.set_paper(None);
        self.renderer.set_cancel(job.cancel.clone());
        // A sheet of a print is the page's, whatever a window shows.
        self.renderer.set_group(self.group.filter(|_| job.sheet.is_none()));
        match job.sheet.as_deref() {
            Some((sheet, px_per_inch, color)) => {
                self.renderer.set_print_color(*color);
                self.renderer.render_sheet(&job.doc, sheet, *px_per_inch)
            }
            None => self.renderer.render(&job.doc, job.page, &job.view),
        }
    }

    /// The shapes alone first, which cost least, and the page without them last. The time is that of all the pictures: one that runs out of it says so, and those after it are not drawn.
    fn draw_apart(&mut self, job: &Job, apart: &Apart) -> Option<Drawn> {
        let left = countdown(apart.time);
        let within = || left().map_or(job.limits, |left| Limits { frame_time: Some(left), text_time: Some(left), ..job.limits });
        self.renderer.set_paper(None);
        self.renderer.set_cancel(job.cancel.clone());
        // A part says of which group it is, and the ground is a page's: the window of a group asks for none.
        self.renderer.set_group(None);
        let mut before = None;
        if let Some(earlier) = &apart.before {
            let whole = Rect::new(0.0, 0.0, f64::from(job.view.width), f64::from(job.view.height));
            let part = Part { group: None, shapes: earlier.shapes.clone(), within: whole };
            let view = View { to_px: job.view.to_px * Affine::translate(earlier.carried), ..job.view };
            // The drawing as it was is drawn this once: nothing is kept of what its cells work out to.
            self.renderer.set_worked_cache(None);
            self.renderer.set_limits(within());
            before = Some(self.renderer.render_pieces(&earlier.doc, job.page, &view, &[part], apart.most));
        }
        let cache = self.cache_for(&job.doc);
        self.renderer.set_worked_cache(Some(cache));
        self.renderer.set_limits(within());
        let pieces = self.renderer.render_pieces(&job.doc, job.page, &job.view, &apart.parts, apart.most);
        if !apart.ground {
            return Some(Drawn { ground: None, pieces, before });
        }
        if pieces.picture.count(SkipKind::FrameBudget) > 0 || left().is_some_and(|left| left.is_zero()) {
            return None;
        }
        self.renderer.set_limits(within());
        let ground = self.renderer.render_without(&job.doc, job.page, &job.view, &apart.taken_out());
        Some(Drawn { ground: Some(ground), pieces, before })
    }

    fn clear_caches(&mut self) {
        self.renderer.clear_caches();
        self.cache = None;
    }

    fn set_group(&mut self, group: Option<u32>) {
        self.group = group;
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/render_worker/renderer_drawer/tests.rs"]
mod tests;
