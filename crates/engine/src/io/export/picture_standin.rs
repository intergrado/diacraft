//! **The PNG that stands for an SVG, a WebP or a TIFF picture, made in this one place** (`docs/commands/clipboard.md`
//!). `odg` and `vsdx` draw nothing, so the engine draws the PNG and hands it to
//! both writers in the drawing's stand-ins (`diacraft_doc::standin::StandIns`); the renderer shows the same PNG.
//!
//! A WebP or a TIFF is decoded and encoded as a PNG of its own size, a TIFF by the renderer's reader and for an `.odg` file alone, and an SVG is read by DiaCraft's SVG reader (`diacraft_svg::read`, with its budgets) and
//! drawn by the renderer. A StarView metafile, which the page draws from its own bytes, has for a VSDX file an EMF in its place ([`starview`]). What cannot be drawn is the renderer's placeholder, and a save says which shapes got one; nothing is refused for it. A PNG
//! a file held is kept (`StandIns::from_file`). An open draws within [`OPEN`], and a save draws within [`SAVE`] the PNG of every picture for its
//! file. What writes a page out for good draws first what an open left ([`for_output`]), and a copy draws the pictures of what it takes within an open's bounds ([`fill_shown`]). A picture whose
//! drawing ran out of its time has no PNG, so that a later call draws it.

mod failure;
mod starview;
mod written_out;

pub(crate) use failure::{Failure, odg_words, vsdx_words};
pub(crate) use starview::png as starview_png;
pub(crate) use written_out::{fill_shown, for_output};

use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::io::Cursor;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use diacraft_doc::standin::{Original, StandIns, stand_in_pixels};
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Media, Owner, Shape, ShapeList, ShapeRef, SheetRef};
use diacraft_render::export::{encode_png, unpremultiply};
use diacraft_render::{Limits, Renderer, SkipKind, Skipped, View};
use kurbo::Affine;

// std's `Instant` panics in the browser, where the web build saves these formats.
use web_time::Instant;

use crate::draw::Reader;
use crate::draw::pictures::tiff_size;

/// The bounds of an open or a paste: 128 pictures, 16 million pixels (some 64 MiB of RGBA at the most), 8 MiB of originals, a second for each and
/// two seconds for all of them.
pub(crate) const OPEN: Bounds =
    Bounds { drawn: 128, pixels: 16 * 1024 * 1024, input: 8 * 1024 * 1024, frame: Duration::from_secs(1), total: Duration::from_secs(2) };

/// The bounds of a save: 1,024 pictures, 64 million pixels, 256 MiB of originals, 10 seconds for each and a minute for all of them.
pub(crate) const SAVE: Bounds =
    Bounds { drawn: 1024, pixels: 64 * 1024 * 1024, input: 256 * 1024 * 1024, frame: Duration::from_secs(10), total: Duration::from_secs(60) };

/// The most pixels of a WebP that is decoded.
const MAX_WEBP_PIXELS: u64 = 64 * 1024 * 1024;
/// The size of the placeholder given past the bounds of a call.
const SMALL: (u32, u32) = (64, 64);

/// A PNG of one pale pixel, written out whole: what stands where even the placeholder could not be encoded, so that a part is never empty.
const ONE_PALE_PIXEL: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01,
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4, 0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x78, 0xf1, 0xe2, 0xc5,
    0x7f, 0x00, 0x09, 0x2c, 0x03, 0xb8, 0xbe, 0xc2, 0x6b, 0x45, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// What one call may draw: the pictures, the pixels they have between them, the bytes of the originals it reads, the time each may take and
/// the time all of them may take.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Bounds {
    pub drawn: usize,
    pub pixels: u64,
    pub input: u64,
    pub frame: Duration,
    pub total: Duration,
}

/// A picture that needs a stand-in: the largest frame that shows it, in pixels, and the shapes that do.
struct Wanted {
    media: Arc<Media>,
    kind: Original,
    size: (u32, u32),
    /// The name of the first shape that shows it, and how many more do.
    first: String,
    more: u64,
}

/// What a call has drawn, of its bounds.
pub(crate) struct Budget {
    bounds: Bounds,
    /// Where the call reads the time: the machine's clock, or a test's ([`Budget::timed`]).
    now: fn() -> Instant,
    /// When the call began.
    since: Instant,
    /// The pictures drawn.
    pub drawn: usize,
    /// The pixels of the pictures drawn.
    pub pixels: u64,
    /// The bytes of the originals read.
    pub input: u64,
}

/// Why a picture has no drawn stand-in, which says what stands for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NotDrawn {
    /// The time for its drawing ran out: a later call with time draws it, so it keeps no stand-in.
    OutOfTime,
    /// It cannot be read, it is past what a reader takes, or drawing it met a bug: the placeholder stands for it.
    Unreadable,
}

impl Budget {
    pub(crate) fn new(bounds: Bounds) -> Budget {
        Budget::timed(bounds, Instant::now)
    }

    /// A call whose time is read from `now`: [`Budget::new`] gives the machine's clock, and a test gives one that it moves by hand.
    pub(crate) fn timed(bounds: Bounds, now: fn() -> Instant) -> Budget {
        Budget { bounds, now, since: now(), drawn: 0, pixels: 0, input: 0 }
    }

    /// The time since the call began.
    fn spent(&self) -> Duration {
        (self.now)().saturating_duration_since(self.since)
    }

    /// Whether `w` is within what is left, and takes it when it is. An SVG costs the pixels of its frame; a WebP or a TIFF is decoded at its
    /// own size, which its header says, and costs those.
    fn admit(&mut self, w: &Wanted) -> bool {
        // A picture whose header does not read gets a placeholder at the frame's size, and costs that.
        let (width, height) = match w.kind {
            Original::Svg => w.size,
            Original::Webp => webp_size(&w.media.bytes).unwrap_or(w.size),
            Original::Tiff => tiff_size(&w.media.bytes).unwrap_or(w.size),
            Original::Undrawn => w.size,
        };
        let drawn = self.drawn.saturating_add(1);
        let pixels = self.pixels.saturating_add(u64::from(width).saturating_mul(u64::from(height)));
        let input = self.input.saturating_add(w.media.bytes.len() as u64);
        let late = self.spent() >= self.bounds.total;
        if drawn > self.bounds.drawn || pixels > self.bounds.pixels || input > self.bounds.input || late {
            return false;
        }
        (self.drawn, self.pixels, self.input) = (drawn, pixels, input);
        true
    }

    /// What a picture may take of time: what is left of the time of the call, and no more than its own.
    fn frame(&self) -> Duration {
        self.bounds.total.saturating_sub(self.spent()).min(self.bounds.frame)
    }

    /// The stand-in that is the picture of `w`, or why there is none.
    fn draw(&self, w: &Wanted) -> Result<Arc<Media>, NotDrawn> {
        let left = self.frame();
        // A StarView metafile is shown by an EMF made from it.
        if w.kind == Original::Undrawn && diacraft_metafile::reads_svm(&w.media.bytes) {
            return starview::emf(&w.media, w.size, left).map(|emf| stand_in_media("image/x-emf", emf)).map_err(|_| NotDrawn::Unreadable);
        }
        draw(&w.media.bytes, w.kind, w.size, left).map(png_media)
    }

    /// The stand-in of a picture past the bounds: a small placeholder.
    fn skipped(&self) -> Arc<Media> {
        png_media(placeholder(SMALL))
    }
}

/// Draws a stand-in for each SVG and WebP picture of `doc` that has none, within `bounds`, so that the pictures show. What cannot be read
/// shows the placeholder; what the bounds leave out, or whose drawing ran out of its time, has none, and what writes it out draws it. Returns what it spent.
pub(crate) fn fill(doc: &mut Document, bounds: Bounds) -> Budget {
    let wanted = {
        let owners = owners_of(doc);
        without_stand_in(doc, &owners)
    };
    fill_wanted(doc, wanted, bounds)
}

/// Draws the PNG that stands for each SVG and WebP picture of a drawing that was read outside a session, within the bounds of a save, as an
/// export from the command line needs it: a session draws them itself when it opens a drawing.
pub fn draw_stand_ins(doc: &mut Document) {
    fill(doc, SAVE);
}

/// [`fill`] of the pictures that one page shows, those of its shapes and of the masters they are instances of: what a paste puts on it and brings with it.
pub(crate) fn fill_page(doc: &mut Document, page: u32, bounds: Bounds) -> Budget {
    let wanted = {
        let owner = Owner::Page(page);
        let Some(list) = doc.shapes_of(owner) else { return Budget::new(bounds) };
        let named = masters_of(list);
        let masters = doc.masters.iter().filter(|m| named.contains(&m.id)).map(|m| (Owner::Master(m.id), &m.shapes));
        without_stand_in(doc, &std::iter::once((owner, list)).chain(masters).collect::<Vec<_>>())
    };
    fill_wanted(doc, wanted, bounds)
}

/// The masters that the shapes of `list`, and the shapes inside them, are instances of.
fn masters_of(list: &ShapeList) -> HashSet<u32> {
    let mut named = HashSet::new();
    let mut stack = vec![list];
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            named.extend(shape.master);
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    named
}

/// [`fill`] of the pictures of master `master`, within what is left of `budget`: one budget serves all the masters of a copy.
pub(crate) fn fill_master(doc: &mut Document, master: u32, budget: &mut Budget) {
    let wanted = {
        let owner = Owner::Master(master);
        let Some(list) = doc.shapes_of(owner) else { return };
        without_stand_in(doc, &[(owner, list)])
    };
    draw_each(doc, wanted, budget);
}

/// [`fill`] of the one picture `media`, which a shape of `page` shows: whether its stand-in is the picture (`true`, and for one the drawing held already), and `None` when `bounds` leave it out,
/// so that it has none. `false` is a placeholder on the page, which is one of two: a picture that cannot be read has the placeholder as its PNG; one whose drawing ran out of its time has none, the
/// page shows the renderer's own, and a later call draws it.
pub(crate) fn fill_one(doc: &mut Document, page: u32, media: &Arc<Media>, bounds: Bounds) -> Option<bool> {
    if doc.stand_ins.png(media).is_some() {
        return Some(true);
    }
    let w = {
        let owner = Owner::Page(page);
        let list = doc.shapes_of(owner)?;
        wanted(doc, &[(owner, list)], |_, of, kind| Arc::ptr_eq(of, media) && is_shown_by_a_png(kind)).pop()?
    };
    let mut budget = Budget::new(bounds);
    if !budget.admit(&w) {
        return None;
    }
    Some(keep(doc, &budget, w))
}

fn fill_wanted(doc: &mut Document, wanted: Vec<Wanted>, bounds: Bounds) -> Budget {
    let mut budget = Budget::new(bounds);
    draw_each(doc, wanted, &mut budget);
    budget
}

/// Whether the page shows a picture of this kind by a PNG: an SVG or a WebP. (One that nothing draws is the renderer's own placeholder there.)
fn is_shown_by_a_png(kind: Original) -> bool {
    matches!(kind, Original::Svg | Original::Webp)
}

/// The pictures of `owners` that are shown by a stand-in and have none: the SVG and WebP ones.
fn without_stand_in(doc: &Document, owners: &[(Owner, &ShapeList)]) -> Vec<Wanted> {
    wanted(doc, owners, |stand_ins, media, kind| is_shown_by_a_png(kind) && stand_ins.png(media).is_none())
}

/// Draws the stand-ins `wanted`, those that `budget` admits.
fn draw_each(doc: &mut Document, wanted: Vec<Wanted>, budget: &mut Budget) {
    for w in wanted {
        if budget.admit(&w) {
            keep(doc, budget, w);
        }
    }
}

/// Draws `w`, which `budget` admits, and keeps what stands for it: the picture, or the placeholder for one that cannot be read, or nothing for one whose time ran out. Says whether it is the picture.
fn keep(doc: &mut Document, budget: &Budget, w: Wanted) -> bool {
    let (png, drawn) = match budget.draw(&w) {
        Ok(png) => (png, true),
        Err(NotDrawn::Unreadable) => (png_media(placeholder(w.size)), false),
        Err(NotDrawn::OutOfTime) => return false,
    };
    doc.stand_ins.insert(w.media, png, false);
    drawn
}

/// `doc` with a stand-in for each SVG, WebP and TIFF picture, as the writer of an `.odg` file takes it, and the pictures that could not be
/// drawn. A stand-in a file held is kept; every other is drawn at the size its frame has now. `None` when `doc` holds no such picture.
pub(crate) fn for_writer(doc: &Document) -> Option<(Document, Vec<Failure>)> {
    stood_in(doc, |kind| kind != Original::Undrawn)
}

/// [`for_writer`] for a VSDX file, of a drawing held either way: the drawing the writer takes (the one given when it holds no picture that
/// such a file shows by a stand-in: SVG and WebP, one of an `.odg` in a format that nothing here draws, whose stand-in is the placeholder, and no TIFF) and the pictures that could not be drawn.
/// Those in a format that nothing draws are not among them: a save counts them by their number (`across::shown_alone`).
pub(crate) fn for_writer_of(doc: Cow<'_, Document>) -> (Cow<'_, Document>, Vec<Failure>) {
    match stood_in(&doc, |kind| !kind.drawn_from_its_bytes()) {
        Some((drawn, failed)) => (Cow::Owned(drawn), failed),
        None => (doc, Vec::new()),
    }
}

/// `doc` with a stand-in for each picture of a kind that `takes` says, within the bounds of a save, and the pictures that could not be drawn.
/// `None` when it holds none that needs one.
fn stood_in(doc: &Document, takes: fn(Original) -> bool) -> Option<(Document, Vec<Failure>)> {
    let wanted = {
        let owners = owners_of(doc);
        wanted(doc, &owners, |stand_ins, media, kind| takes(kind) && !stand_ins.from_file(media))
    };
    if wanted.is_empty() {
        return None;
    }
    let mut out = doc.clone();
    let mut budget = Budget::new(SAVE);
    let mut failed = Vec::new();
    for w in wanted {
        // A save keeps a placeholder for what its time cut short too, and says so.
        let (png, drawn) = if budget.admit(&w) {
            budget.draw(&w).map_or_else(|_| (png_media(placeholder(w.size)), false), |png| (png, true))
        } else {
            (budget.skipped(), false)
        };
        if !drawn && (w.kind != Original::Undrawn || diacraft_metafile::reads_svm(&w.media.bytes)) {
            failed.push(Failure { shape: w.first, more: w.more, kind: w.kind, stays_in_file: false, media: Arc::clone(&w.media) });
        }
        out.stand_ins.insert(w.media, png, false);
    }
    Some((out, failed))
}

/// Whether the file that reads back as `written` keeps `failure`'s picture in a part of its own as it was, rather than in DiaCraft's own data: a
/// shape of the file shows the same bytes and no stand-in of DiaCraft's says what a PNG stands for.
pub(crate) fn stays_in_file(written: &Document, failure: &Failure) -> bool {
    for (_, list) in owners_of(written) {
        let mut stack: Vec<&ShapeList> = vec![list];
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                if let Some((media, kind)) = picture(shape)
                    && kind == failure.kind
                    && media.bytes == failure.media.bytes
                    && !written.stand_ins.from_file(media)
                {
                    return true;
                }
                if !shape.children.is_empty() {
                    stack.push(&shape.children);
                }
            }
        }
    }
    false
}

/// The pages and masters of `doc`.
fn owners_of(doc: &Document) -> Vec<(Owner, &ShapeList)> {
    doc.pages.iter().map(|p| (Owner::Page(p.id), &p.shapes)).chain(doc.masters.iter().map(|m| (Owner::Master(m.id), &m.shapes))).collect()
}

/// Whether any shape of `owners` shows a picture that `needs` a stand-in.
fn holds_any(owners: &[(Owner, &ShapeList)], needs: impl Fn(&Arc<Media>, Original) -> bool) -> bool {
    let mut stack: Vec<&ShapeList> = owners.iter().map(|(_, list)| *list).collect();
    while let Some(list) = stack.pop() {
        for shape in list.iter() {
            if picture(shape).is_some_and(|(media, kind)| needs(media, kind)) {
                return true;
            }
            if !shape.children.is_empty() {
                stack.push(&shape.children);
            }
        }
    }
    false
}

/// The SVG, WebP or TIFF picture a shape shows itself, or a StarView metafile, or one of an `.odg` in a format that nothing here draws. (What a VSDX file holds of another format is that file's own, and stays as it is;
/// no VSDX file holds a StarView metafile of its own.)
fn picture(shape: &Shape) -> Option<(&Arc<Media>, Original)> {
    let media = shape.foreign.as_ref()?.picture.as_ref()?;
    let undrawn = || if crate::theme::from_odg(shape) || diacraft_metafile::reads_svm(&media.bytes) { Original::for_vsdx(media) } else { None };
    Original::of_media(media).or_else(undrawn).map(|kind| (media, kind))
}

/// The pictures of `owners` that `needs` a stand-in, each once, with the largest frame that shows it.
fn wanted(doc: &Document, owners: &[(Owner, &ShapeList)], needs: impl Fn(&StandIns, &Arc<Media>, Original) -> bool) -> Vec<Wanted> {
    // The walk that reads cells is made only for a drawing that holds such a picture: with every stand-in there, one walk over the shapes is all.
    if !holds_any(owners, |media, kind| needs(&doc.stand_ins, media, kind)) {
        return Vec::new();
    }
    let reader = Reader::new(doc);
    let mut out: Vec<Wanted> = Vec::new();
    let mut by_media: HashMap<usize, usize> = HashMap::new();
    for &(owner, list) in owners {
        // Drawing units to a paper inch.
        let sheet = match owner {
            Owner::Page(id) => SheetRef::Page(id),
            Owner::Master(id) => SheetRef::Master(id),
        };
        let scale = reader.sheet_units_per_inch(&sheet);
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(list, Vec::new())];
        while let Some((list, prefix)) = stack.pop() {
            for (at, shape) in list.iter().enumerate() {
                let mut path = prefix.clone();
                path.push(u32::try_from(at).unwrap_or(u32::MAX));
                if let Some((media, kind)) = picture(shape)
                    && needs(&doc.stand_ins, media, kind)
                {
                    let of = SheetRef::Shape(ShapeRef { owner, path: path.clone() });
                    let size = stand_in_pixels(reader.number(&of, "Width") / scale, reader.number(&of, "Height") / scale);
                    match by_media.get(&Arc::as_ptr(media).addr()).and_then(|slot| out.get_mut(*slot)) {
                        Some(w) => {
                            if u64::from(size.0) * u64::from(size.1) > u64::from(w.size.0) * u64::from(w.size.1) {
                                w.size = size;
                            }
                            w.more = w.more.saturating_add(1);
                        }
                        None => {
                            let first =
                                shape.name_u.as_deref().or(shape.name.as_deref()).map_or_else(|| format!("Sheet.{}", shape.id), str::to_owned);
                            by_media.insert(Arc::as_ptr(media).addr(), out.len());
                            out.push(Wanted { media: Arc::clone(media), kind, size, first, more: 0 });
                        }
                    }
                }
                if !shape.children.is_empty() && path.len() < MAX_SHAPE_DEPTH {
                    stack.push((&shape.children, path));
                }
            }
        }
    }
    out
}

fn png_media(png: Vec<u8>) -> Arc<Media> {
    stand_in_media("image/png", png)
}

fn stand_in_media(content_type: &str, bytes: Vec<u8>) -> Arc<Media> {
    Arc::new(Media { part: Arc::from(""), content_type: Arc::from(content_type), bytes: Arc::from(bytes) })
}

/// The size a WebP says it has, read from its header.
pub(crate) fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    catch_unwind(AssertUnwindSafe(|| image_webp::WebPDecoder::new(Cursor::new(bytes)).ok().map(|d| d.dimensions()))).ok().flatten()
}

/// The PNG of `bytes`: an SVG drawn at `size`, a WebP or a TIFF at its own size. A bug in drawing is an error as a refusal is.
fn draw(bytes: &[u8], kind: Original, size: (u32, u32), frame: Duration) -> Result<Vec<u8>, NotDrawn> {
    catch_unwind(AssertUnwindSafe(|| match kind {
        Original::Svg => svg(bytes, size, frame),
        Original::Webp => webp(bytes).map_err(|_| NotDrawn::Unreadable),
        Original::Tiff => tiff(bytes).map_err(|_| NotDrawn::Unreadable),
        Original::Undrawn => Err(NotDrawn::Unreadable),
    }))
    .unwrap_or(Err(NotDrawn::Unreadable))
}

/// The SVG in `bytes` drawn on a transparent ground, its viewport stretched to `size` pixels as a picture is stretched to its box.
fn svg(bytes: &[u8], (width, height): (u32, u32), frame: Duration) -> Result<Vec<u8>, NotDrawn> {
    use diacraft_svg::read::{Limits as ReadLimits, ReadError, read};
    let png_of = |rgba: &[u8]| encode(width, height, rgba).map_err(|_| NotDrawn::Unreadable);
    let drawing = match read(bytes, &ReadLimits::default()) {
        Ok(drawing) => drawing,
        // A drawing of nothing is a picture of nothing.
        Err(ReadError::Empty) => return png_of(&vec![0; width as usize * height as usize * 4]),
        Err(_) => return Err(NotDrawn::Unreadable),
    };
    let (w, h) = drawing.size;
    // A drawing of no size is none.
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return Err(NotDrawn::Unreadable);
    }
    let view = View { to_px: Affine::new([f64::from(width) / w, 0.0, 0.0, -f64::from(height) / h, 0.0, f64::from(height)]), width, height };
    let mut renderer = Renderer::with_shared_fonts(crate::measure::renderer_fonts());
    renderer.set_limits(Limits { frame_time: Some(frame), text_time: Some(frame), label_time: Some(frame), ..Limits::default() });
    renderer.set_paper(None);
    let rendered = renderer.render(&drawing.document, drawing.page, &view);
    if out_of_time(&rendered.skipped) {
        return Err(NotDrawn::OutOfTime);
    }
    if drawn_in_part(&rendered.skipped) || rendered.width != width || rendered.height != height {
        return Err(NotDrawn::Unreadable);
    }
    png_of(&unpremultiply(&rendered.rgba_premul))
}

/// Whether the time of the picture cut it: its frame or its text ran past it.
fn out_of_time(skipped: &[Skipped]) -> bool {
    skipped.iter().any(|s| matches!(s.kind, SkipKind::FrameBudget | SkipKind::TextBudget))
}

/// Whether a frame holds only a part of the picture: a bug in drawing cut it, or its time did. (The budgets that are counts are past what the reader takes, and an SVG has no labels
/// of the renderer's own.)
fn drawn_in_part(skipped: &[Skipped]) -> bool {
    let cut = [SkipKind::Recovered, SkipKind::ShapeFailed, SkipKind::ViewRefused, SkipKind::NoSuchPage, SkipKind::FrameBudget, SkipKind::TextBudget];
    skipped.iter().any(|s| cut.contains(&s.kind))
}

/// The WebP in `bytes` as a PNG of its own size.
fn webp(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let failed = |e: image_webp::DecodingError| format!("a WebP that does not decode: {e}");
    let mut decoder = image_webp::WebPDecoder::new(Cursor::new(bytes)).map_err(failed)?;
    let (width, height) = decoder.dimensions();
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 || pixels > MAX_WEBP_PIXELS {
        return Err("a WebP of a size DiaCraft does not draw".to_owned());
    }
    let len = decoder.output_buffer_size().ok_or_else(|| "a WebP of a size DiaCraft does not draw".to_owned())?;
    let mut decoded = vec![0u8; len];
    decoder.read_image(&mut decoded).map_err(failed)?;
    let rgba = if decoder.has_alpha() {
        decoded
    } else {
        let mut out = Vec::with_capacity(len / 3 * 4);
        for [r, g, b] in decoded.as_chunks::<3>().0 {
            out.extend_from_slice(&[*r, *g, *b, 255]);
        }
        out
    };
    encode(width, height, &rgba)
}

/// The first page of the TIFF in `bytes` as a PNG of its own size, read as the page draws it.
fn tiff(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let page = diacraft_render::tiff_pixels(bytes, None).ok_or_else(|| "a TIFF that DiaCraft does not draw".to_owned())?;
    encode(page.width, page.height, &page.rgba)
}

fn encode(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    encode_png(width, height, rgba, None).map_err(|e| e.to_string())
}

/// The renderer's placeholder of a picture it does not draw: a pale box with a gray outline and a cross.
fn placeholder((width, height): (u32, u32)) -> Vec<u8> {
    let (width, height) = (width.max(1), height.max(1));
    let (w, h) = (width as usize, height as usize);
    let mut rgba = [232u8, 232, 232, 255].repeat(w.saturating_mul(h));
    let mut put = |x: usize, y: usize, shade: u8| {
        if x < w
            && y < h
            && let Some(px) = rgba.get_mut((y * w + x) * 4..(y * w + x) * 4 + 3)
        {
            px.fill(shade);
        }
    };
    let steps = w.max(h);
    for step in 0..steps {
        let (x, y) = (step * (w - 1) / (steps - 1).max(1), step * (h - 1) / (steps - 1).max(1));
        put(x, y, 170);
        put(x, h - 1 - y, 170);
    }
    for x in 0..w {
        put(x, 0, 150);
        put(x, h - 1, 150);
    }
    for y in 0..h {
        put(0, y, 150);
        put(w - 1, y, 150);
    }
    placeholder_png(width, height, &rgba)
}

/// The PNG of the placeholder's pixels. A buffer of the size asked, at most 4,096 a side, encodes; should it ever not, one pale pixel stands.
fn placeholder_png(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    encode(width, height, rgba).unwrap_or_else(|_| ONE_PALE_PIXEL.to_vec())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/export/picture_standin/tests.rs"]
mod tests;
