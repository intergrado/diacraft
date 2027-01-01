//! The renderer: the fonts it lays text out in, the limits it holds a frame to, and what it keeps between frames.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use kurbo::{Affine, Rect};

use crate::cells::layers::LayerRule;
use crate::cells::read::{Allowance, Cx};
use crate::cells::worked::WorkedCache;
use crate::frames::clock::Clock;
use crate::frames::frame::choice::Choice;
use crate::frames::frame::{self, Frame};
use crate::frames::limits::{Cancel, Limits, MAX_BACKGROUNDS};
use crate::frames::par::{self, MAX_THREADS, ParStats, Parallel};
use crate::frames::rendered::Rendered;
use crate::frames::skips::{SkipKind, Skipped, Skips};
use crate::frames::view::View;
use crate::lettering::text;
use crate::output::print;
use crate::painting::canvas::Canvas;
use crate::painting::target::Target;

/// The renderer: the fonts it lays text out in, the limits it holds a frame to, and what it keeps between frames.
///
/// It is `Send`, so a window can move it to a worker thread, but not `Sync`: a frame takes `&mut self`. A frame borrows the
/// shareable `diacraft_doc::Document` for as long as it runs.
pub struct Renderer {
    pub(crate) fonts: Arc<FontDb>,
    pub(crate) limits: Limits,
    pub(crate) paper: Option<Rgba>,
    /// The rectangle of paper drawn in the place of the page's own ([`Renderer::set_paper_box`]).
    pub(crate) paper_box: Option<Rect>,
    pub(crate) caches: text::Caches,
    pub(crate) cancel: Option<Cancel>,
    /// Which layers show a shape, and whether what does not print is left out ([`Renderer::set_layer_rule`]).
    pub(crate) layer_rule: LayerRule,
    /// Align thin outlines with screen pixels. A PNG export rasterises at the drawing coordinates.
    pub(crate) snap_strokes: bool,
    /// How the sheets of a print show their colours (`print.rs`, `gray.rs`): a page drawn for the screen or an export never reads it.
    pub(crate) print_color: print::PrintColor,
    /// The top shapes the frame draws: some alone for a print of a selection (`print.rs`, `Sheet::shapes`), and a page in parts (`pieces.rs`). All of
    /// them but while one of those is drawn.
    pub(crate) choice: Choice,
    /// The group whose members the frames draw alone ([`Renderer::set_group`]).
    pub(crate) group: Option<u32>,
    /// How many threads a frame is drawn on (`par.rs`): one until the caller says.
    pub(crate) par: Parallel,
    /// What each share of a walk shared out keeps between frames (`share.rs`).
    pub(crate) share_caches: Vec<text::Caches>,
    pub(crate) stats: ParStats,
    /// Where every frame reads the time its budgets are spent against (`clock.rs`): the machine's, unless the caller says.
    pub(crate) clock: Clock,
    /// The work the frames drawn so far were charged, in the units of `Limits::max_work`.
    pub(crate) work_done: u64,
    /// What the frames of one document worked out for the cells that hold a formula and no saved value, when the caller keeps it.
    pub(crate) worked: Option<Arc<WorkedCache>>,
    /// Whether the frames draw the shapes' text at all ([`Renderer::set_words`]).
    pub(crate) words: bool,
}

/// A page's `ID`.
pub type PageId = u32;

impl Renderer {
    /// A renderer with the bundled fonts only: nothing is read from the machine. A window builds the machine's font database off its UI
    /// thread and hands it to [`Renderer::with_fonts`].
    pub fn new() -> Renderer {
        Renderer::with_fonts(FontDb::bundled())
    }

    /// A renderer that lays text out in `fonts`.
    pub fn with_fonts(fonts: FontDb) -> Renderer {
        Renderer::with_shared_fonts(Arc::new(fonts))
    }

    /// A renderer that lays text out in a database others hold too: the window shares it with the commits that measure text for the blocks it
    /// draws, so that a block is sized in the faces it is drawn in.
    pub fn with_shared_fonts(fonts: Arc<FontDb>) -> Renderer {
        Renderer {
            fonts,
            limits: Limits::default(),
            paper: Some(Rgba::WHITE),
            paper_box: None,
            caches: text::Caches::default(),
            cancel: None,
            layer_rule: LayerRule::Visible,
            snap_strokes: true,
            print_color: print::PrintColor::Color,
            choice: Choice::All,
            group: None,
            par: Parallel::SINGLE,
            share_caches: Vec::new(),
            stats: ParStats::default(),
            clock: Clock::system(),
            work_done: 0,
            worked: None,
            words: true,
        }
    }

    /// How many threads the frames drawn from now on may use, and how big a frame must be to be shared out ([`Parallel`]). **A frame is the same
    /// bytes at any count**: the threads change how long it takes and nothing else. One thread (the default) draws on the calling thread alone,
    /// as the renderer always did. The web build draws on one whatever is said here. The caller chooses ([`default_threads`](crate::frames::par::default_threads) is a fair default).
    pub fn set_parallel(&mut self, par: Parallel) {
        self.par = Parallel { threads: par.threads.clamp(1, MAX_THREADS), ..par };
    }

    /// The threads and floor a frame is drawn with.
    pub fn parallel(&self) -> Parallel {
        self.par
    }

    /// The faces text is laid out in.
    pub fn fonts(&self) -> &FontDb {
        &self.fonts
    }

    /// Replaces the font database (the kept layouts and outlines belonged to the old one and are dropped).
    pub fn set_fonts(&mut self, fonts: FontDb) {
        self.fonts = Arc::new(fonts);
        self.caches.clear();
        self.share_caches.clear();
    }

    /// Drops everything kept between frames: laid-out text, glyph outlines, and decoded pictures together with the parts of the package they
    /// hold on to. A window calls it when another document opens, so that the old one's pictures do not outlive it; the next frame pays
    /// again for what it draws. Fonts and limits stay as they are.
    pub fn clear_caches(&mut self) {
        self.caches.clear();
        self.share_caches.clear();
        self.worked = None;
    }

    /// Keeps, for the frames drawn from now on, what they work out for the cells that hold a formula and no saved value in `cache` (a [`WorkedCache`]), until it is
    /// replaced or taken away with `None`. **A frame uses it only for the document it was made for** ([`WorkedCache::is_for`]): the frames of any other document, or of
    /// the same one after an edit, work out as they would with none. A window gives each new document value a cache of its own and has the frames of that value
    /// share it, so that a page is worked out once for as long as it is not changed; an export draws once, and has none.
    pub fn set_worked_cache(&mut self, cache: Option<Arc<WorkedCache>>) {
        self.worked = cache;
    }

    /// The cache the frames keep their answers in, if the caller gave one.
    pub fn worked_cache(&self) -> Option<&Arc<WorkedCache>> {
        self.worked.as_ref()
    }

    /// Lets a newer request stop the frames drawn from now on, until it is replaced or cleared with `None`: see [`Cancel`]. A frame that was
    /// stopped says [`SkipKind::Cancelled`], and **[`Rendered::rgba_premul`] of a [`Renderer::render`] that was stopped is empty** (its
    /// `width` and `height` are the view's); an export is stopped the same way and its writer is left as far as it got. A frame drawn with no
    /// request pending is as it is without this.
    pub fn set_cancel(&mut self, cancel: Option<Cancel>) {
        self.cancel = cancel;
    }

    /// How many blocks of text this renderer has laid out since it was made. A block is laid out once and kept, so a frame that draws only
    /// text already kept leaves this where it was. Like `Renderer::images_decoded`, it is a count of work done, and clearing the caches
    /// does not put it back to 0.
    pub fn texts_laid_out(&self) -> u64 {
        self.share_caches.iter().fold(self.caches.laid_out(), |n, c| n.saturating_add(c.laid_out()))
    }

    /// The work the frames this renderer drew were charged since it was made, in the units of [`Limits::max_work`]: what the walk that gave each
    /// picture did, in order or shared out (the shares of a walk that had to be done again in order are not counted, and a tally stops them within a budget's
    /// worth). Like [`Renderer::texts_laid_out`], it is a count of work done for a test, and it never goes back.
    pub fn work_done(&self) -> u64 {
        self.work_done
    }

    /// The limits a frame is held to.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    pub fn set_limits(&mut self, limits: Limits) {
        self.limits = limits;
    }

    /// The clock the frames drawn from now on read the time from ([`Clock`]): the machine's by default. A frame whose limits hold no time
    /// draws the same whatever the clock says; a test steps a clock past every deadline to see what one that has them leaves out.
    pub fn set_clock(&mut self, clock: Clock) {
        self.clock = clock;
    }

    /// The colour of the page's paper, drawn over the page's rectangle before any shape; `None` leaves the page transparent. White by default.
    pub fn set_paper(&mut self, paper: Option<Rgba>) {
        self.paper = paper;
    }

    /// The paper is painted over `area` (paper inches from the page's lower-left corner) and not over the page's rectangle, for the frames drawn from now on:
    /// a picture of a box of shapes that hang off the page has white behind all of it. `None` (the default) is the page's rectangle. It paints nothing with no
    /// paper colour.
    pub fn set_paper_box(&mut self, area: Option<Rect>) {
        self.paper_box = area;
    }

    /// The colour of the page's paper, or `None` for a transparent page.
    pub fn paper(&self) -> Option<Rgba> {
        self.paper
    }

    /// Whether thin outlines are aligned with screen pixels, as the window draws them (the default). A PNG export turns it off and draws at the drawing's own
    /// coordinates (`export::export_png`); a picture that is to be that PNG's pixels does the same.
    pub fn set_snap_strokes(&mut self, on: bool) {
        self.snap_strokes = on;
    }

    /// Which layers show a shape, and whether what does not print is left out, in the frames drawn from now on. [`LayerRule::Visible`] (the
    /// default) is what is on screen: a shape on a layer is drawn when a listed layer is visible, and a shape marked `NonPrinting` is drawn.
    /// [`LayerRule::Print`] is a print or a PDF: layers go by their `Print` cell, and a shape marked `NonPrinting` is left out with everything in
    /// it. [`LayerRule::Both`] is a picture of pixels: a listed layer must be both visible and print, and a shape marked `NonPrinting` is left out
    /// with everything in it.
    pub fn set_layer_rule(&mut self, rule: LayerRule) {
        self.layer_rule = rule;
    }

    /// Which layers show a shape, and whether what does not print is left out ([`Renderer::set_layer_rule`]).
    pub fn layer_rule(&self) -> LayerRule {
        self.layer_rule
    }

    /// Whether the frames drawn from now on draw the text of the shapes: `true` (the default) draws it, and `false` leaves every shape's text out, with the
    /// background of its block. No text is laid out then. The pictures of the templates on the New screen
    /// are drawn so: a diagram's look, with no words in it.
    pub fn set_words(&mut self, words: bool) {
        self.words = words;
    }

    /// Whether the frames draw the shapes' text ([`Renderer::set_words`]).
    pub fn words(&self) -> bool {
        self.words
    }

    /// The frames drawn from now on hold the members of the group `group` of their page alone, where they stand on it: not the group's own figure and words, and nothing else of the page or of its
    /// background pages. A page that has no such group draws nothing. `None` (the default) draws the page.
    pub fn set_group(&mut self, group: Option<u32>) {
        self.group = group;
    }

    /// Draws `page` of `doc` through `view`.
    ///
    /// Never panics: a view that is too large, a page the document lacks and a bug in drawing each give a result with the reason in
    /// [`Rendered::skipped`].
    pub fn render(&mut self, doc: &Document, page: PageId, view: &View) -> Rendered {
        self.render_guarded(doc, page, view, |renderer, w, h| renderer.draw(doc, page, view, w, h))
    }

    /// The picture of `view`'s size that `draw` makes of `page`, or the reason why there is none: see [`Renderer::render`].
    pub(crate) fn render_guarded(
        &mut self,
        doc: &Document,
        page: PageId,
        view: &View,
        draw: impl FnOnce(&mut Renderer, u16, u16) -> Result<(Vec<u8>, Skips), String>,
    ) -> Rendered {
        let (w, h) = match view.raster_size() {
            Ok(size) => size,
            Err(refused) => return refused,
        };
        let blank = || vec![0u8; usize::from(w) * usize::from(h) * 4];
        if doc.page(page).is_none() {
            let mut skips = Skips::default();
            skips.note(SkipKind::NoSuchPage, || format!("page {page}"));
            return Rendered { rgba_premul: blank(), width: view.width, height: view.height, skipped: skips.into_list() };
        }
        // A bug in drawing must not take the window down: the frame is lost, the kept caches are dropped, and the result says so.
        let drawn = catch_unwind(AssertUnwindSafe(|| draw(self, w, h)));
        let bug = match drawn {
            Ok(Ok((rgba_premul, skips))) => return Rendered { rgba_premul, width: view.width, height: view.height, skipped: skips.into_list() },
            Ok(Err(words)) => words,
            Err(_) => "a frame that met a bug".to_owned(),
        };
        self.caches.clear();
        self.share_caches.clear();
        let mut skips = Skips::default();
        skips.note(SkipKind::Recovered, || bug);
        Rendered { rgba_premul: blank(), width: view.width, height: view.height, skipped: skips.into_list() }
    }

    /// Draws `page` of `doc` onto any [`Target`]: the walk of [`Renderer::render`] with another thing to draw on. An export is this with a
    /// writer for SVG or PDF as the target (the target's `to_px` and `size` say where paper goes, as a [`View`] does for pixels).
    ///
    /// The page's paper is drawn first ([`Renderer::set_paper`]), then its background pages, then the page. Returns what was left out or
    /// drawn by a stand-in, as [`Rendered::skipped`] does. Never panics: a bug in drawing is caught, the clips and layers it left open on
    /// the target are closed, and [`SkipKind::Recovered`] is in the list; a page the document lacks gives [`SkipKind::NoSuchPage`].
    pub fn draw_onto<T: Target>(&mut self, doc: &Document, page: PageId, target: &mut T) -> Vec<Skipped> {
        if doc.page(page).is_none() {
            let mut skips = Skips::default();
            skips.note(SkipKind::NoSuchPage, || format!("page {page}"));
            return skips.into_list();
        }
        let mark = target.mark();
        match catch_unwind(AssertUnwindSafe(|| self.walk(doc, page, target))) {
            Ok(skips) => skips.into_list(),
            Err(_) => {
                target.rewind(mark);
                self.caches.clear();
                let mut skips = Skips::default();
                skips.note(SkipKind::Recovered, || "a page that met a bug".to_owned());
                skips.into_list()
            }
        }
    }

    pub(crate) fn draw(&mut self, doc: &Document, page: PageId, view: &View, w: u16, h: u16) -> Result<(Vec<u8>, Skips), String> {
        self.rasterise(doc, page, w, h, view.to_px, None)
    }

    /// Walks `page` onto a canvas of `w` by `h` pixels (with `clip`, paper inches, put on first) and gives its pixels, **empty if a newer
    /// request cancelled the frame** (nobody wants them: the layers still waiting in the canvas are dropped, not rasterised). A bug the
    /// rasteriser's threads meet is an `Err` in words.
    ///
    /// On one thread the walk draws straight onto the canvas. On more it is cut into shares walked at once onto recordings ([`record`](crate::frames::par::record), `share.rs`)
    /// and the rasteriser draws the bands of the frame on separate threads ([`par`]): the same calls in the same order, so the same pixels. A walk
    /// that cannot be shared out is done in order onto the canvas, as on one thread.
    pub(crate) fn rasterise(
        &mut self,
        doc: &Document,
        page: PageId,
        w: u16,
        h: u16,
        to_px: Affine,
        sheet: Option<&print::Sheet>,
    ) -> Result<(Vec<u8>, Skips), String> {
        let clip = sheet.map(print::Sheet::clip_in_page);
        let threads = self.par.usable_threads();
        // The frame's time is its own, however many times the walk is started: a walk done in order after one that was shared out has what the
        // first left.
        let started = self.clock.now();
        // A print of a selection and the members of one group are walked in order: they are few, and the shares would walk the page's others to leave them off.
        if threads > 1 && !self.choice.is_some_alone() && self.group.is_none() && Self::shapes_of(doc, page) >= self.par.min_shapes {
            let mut recorder = par::record::Recorder::new(w, h, to_px);
            let mark = recorder.mark();
            if let Some(clip) = &clip {
                recorder.push_clip(clip);
            }
            let shared = self.walk_shared(doc, page, &mut recorder, threads, started);
            if shared.is_none() {
                self.stats.abandoned_time += self.clock.since(started);
            }
            if let Some(mut skips) = shared {
                self.stats.walks_shared += 1;
                if skips.has(SkipKind::Cancelled) {
                    return Ok((Vec::new(), skips));
                }
                recorder.rewind(mark);
                if let Some(sheet) = sheet {
                    skips.absorb(self.paint_sheet_labels(doc, sheet, &mut recorder));
                }
                let walked = self.clock.since(started);
                let recording = recorder.finish();
                let rastered = self.clock.now();
                let (pixels, drawers) = par::raster(&recording, self.par, threads)?;
                self.stats.frames_banded += u64::from(drawers > 1);
                self.stats.most_band_threads = self.stats.most_band_threads.max(drawers);
                self.stats.walk_time += walked;
                self.stats.raster_time += self.clock.since(rastered);
                return Ok((pixels, skips));
            }
            // The walk could not be shared out (a picture, a budget, a bug): it is done in order, **drawn straight onto the canvas as it was before the
            // threads**. Writing it down to draw its pixels in bands costs more than the bands save, on a page whose walk is most of its frame.
            self.stats.walks_in_order += 1;
        }
        let mut canvas = Canvas::new(w, h, to_px);
        let mark = canvas.mark();
        if let Some(clip) = &clip {
            canvas.push_clip(clip);
        }
        let mut skips = self.walk_started(doc, page, &mut canvas, started, None);
        if skips.has(SkipKind::Cancelled) {
            return Ok((Vec::new(), skips));
        }
        canvas.rewind(mark);
        if let Some(sheet) = sheet {
            skips.absorb(self.paint_sheet_labels(doc, sheet, &mut canvas));
        }
        Ok((canvas.finish(), skips))
    }

    /// How many shapes at the top of `page` and the backgrounds behind it: what a frame's size is judged by before it is walked.
    fn shapes_of(doc: &Document, page: PageId) -> usize {
        let mut count = doc.page(page).map_or(0, |p| p.shapes.len());
        for background in doc.background_chain(page).iter().take(MAX_BACKGROUNDS) {
            count = count.saturating_add(doc.page(background.id).map_or(0, |p| p.shapes.len()));
        }
        count
    }

    /// The walk of a page and its backgrounds onto `target`.
    fn walk<T: Target>(&mut self, doc: &Document, page: PageId, target: &mut T) -> Skips {
        self.walk_started(doc, page, target, self.clock.now(), None)
    }

    /// As [`Renderer::walk`] for a frame that began at `started` (a reading of the renderer's clock): the frame's time budget counts from there.
    pub(crate) fn walk_started<T: Target>(
        &mut self,
        doc: &Document,
        page: PageId,
        target: &mut T,
        started: std::time::Duration,
        split: Option<frame::TextSplit<'_, T>>,
    ) -> Skips {
        let allowed = Allowance::of_frame(&self.limits);
        let mut eval = allowed.themed_ctx();
        let cx = Cx::new(doc, &mut eval).with_kept(self.worked.as_ref()).with(allowed);
        self.caches.begin_frame();
        let mut frame = Frame::new(&cx, target, &self.fonts, &mut self.caches, self.limits);
        frame.clock = self.clock.clone();
        frame.start = started;
        frame.cancel = self.cancel.clone();
        frame.layer_rule = self.layer_rule;
        frame.snap_strokes = self.snap_strokes;
        frame.words = self.words;
        frame.split_at_text = split;
        frame.choice = self.choice.of_background();
        if let Some(paper) = self.paper {
            frame.paper(page, paper, self.paper_box);
        }
        // Background pages first, the farthest first, each with its own scale and layers; the page itself last.
        // A print of a selection leaves the background pages off (`print.rs`), and so does a frame of one group's members.
        let chain = if self.choice.is_some_alone() || self.group.is_some() { Vec::new() } else { doc.background_chain(page) };
        for background in chain.iter().take(MAX_BACKGROUNDS).rev() {
            frame.draw_page(background.id);
        }
        frame.choice = self.choice.clone();
        match self.group {
            Some(group) => frame.draw_members_alone(page, group),
            None => frame.draw_page(page),
        }
        let counts = frame.counts();
        self.stats.walked_shapes = self.stats.walked_shapes.saturating_add(u64::try_from(counts.drawn).unwrap_or(u64::MAX));
        self.work_done = self.work_done.saturating_add(counts.work);
        cx.take_skips()
    }
}

impl Default for Renderer {
    fn default() -> Renderer {
        Renderer::new()
    }
}
