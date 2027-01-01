//! The sheet made: each master alone on a blank drawing, found by its ink and drawn into its tile.

use diacraft_color::Rgba;
use diacraft_render::export::export_limits;
use diacraft_render::{Rendered, Renderer, SkipKind, View, merge_skipped, page_paper_size};
use kurbo::Affine;
use serde_json::{Value, json};

use super::canvas::Canvas;
use super::fit::{fitted_view, ink_in, pixels, probe_ppi};
use super::grid::Grid;
use super::labels::{self, PPI, Room};
use super::masters::{self, Master};
use super::{Sheet, SheetOptions, Skipped, Tile};
use crate::Session;
use crate::draw::{self, Problem};
use crate::stencil;

/// The most a master is made larger than it is.
const MOST_GROWN: f64 = 4.0;

/// The part of a tile that is left around the ink, as a share of its side.
const MARGIN: u32 = 24;

/// The colour of the frame of a master that could not be drawn.
const EMPTY_FRAME: Rgba = Rgba::rgb(0xB0, 0xB0, 0xB0);

/// The most times a first frame is made larger, when the ink reaches its edge.
const MOST_PROBES: usize = 4;

/// What every tile is drawn from.
struct Job<'a> {
    session: &'a mut Session,
    renderer: &'a mut Renderer,
    stencil: &'a str,
    options: &'a SheetOptions,
    grid: Grid,
    /// The blank drawing's page.
    page: u32,
}

/// The sheet of the masters that the Shapes window shows of the stencil `stencil` (a built-in stencil's id, or the id `stencil.open` gave one read from
/// a file), drawn with `renderer`. The session is the sheet's own: the drawing it holds is replaced by a blank one, and the caller pins its clock
/// (`MADE_AT`) so that a calendar is the same every day.
///
/// Fails, before anything is drawn, for options that are no picture, a stencil that is not there and a sheet past the limits of a picture export. A
/// master that cannot be drawn leaves an empty frame and is told in [`Sheet::skipped`].
pub fn draw(session: &mut Session, stencil: &str, renderer: &mut Renderer, options: &SheetOptions) -> Result<Sheet, Problem> {
    check(options)?;
    let masters = masters::of_stencil(session, stencil)?;
    let grid = Grid::of(masters.len(), options);
    let size = grid.check(masters.len())?;
    let (limits, paper) = (renderer.limits(), renderer.paper());
    renderer.set_limits(export_limits());
    renderer.set_paper(None);
    let page = blank(session, options);
    let sheet = page.and_then(|page| fill(Job { session, renderer: &mut *renderer, stencil, options, grid, page }, &masters, size));
    renderer.set_limits(limits);
    renderer.set_paper(paper);
    sheet
}

fn check(options: &SheetOptions) -> Result<(), Problem> {
    let side = f64::from(options.tile) * options.scale;
    if options.columns == 0 || options.tile == 0 || !(side.is_finite() && side >= 1.0) {
        // i18n: The sheet is a picture of all the shapes of a stencil, not a ShapeSheet and not paper.
        return Err(Problem::bad("a sheet needs a column or more, and a tile and a scale that make a pixel or more"));
    }
    Ok(())
}

/// A blank drawing in the units asked, and its page.
fn blank(session: &mut Session, options: &SheetOptions) -> Result<u32, Problem> {
    session.execute("file.new", &json!({ "units": options.units.word() })).map_err(|e| Problem::failed(e.to_string()))?;
    let page = session.document().and_then(|doc| doc.first_foreground_page()).map(|page| page.id);
    page.ok_or_else(|| Problem::failed("the new drawing has no page"))
}

fn fill(mut job: Job<'_>, masters: &[Master], (width, height): (u32, u32)) -> Result<Sheet, Problem> {
    let mut canvas = Canvas::new(width, height, job.options.paper);
    let (mut tiles, mut skipped, mut left_out) = (Vec::with_capacity(masters.len()), Vec::new(), Vec::new());
    for (index, master) in masters.iter().enumerate() {
        let (x, y, side) = job.grid.tile_at(index);
        match tile(&mut job, master, side) {
            Ok(frame) => {
                canvas.place(&frame.rgba_premul, frame.width, x, y);
                merge_skipped(&mut left_out, frame.skipped);
            }
            Err(why) => {
                let inset = side / MARGIN;
                canvas.outline((x, y, side), inset, (side / 96).max(1), EMPTY_FRAME);
                skipped.push(Skipped { master: master.key.clone(), name: master.name.clone(), why });
            }
        }
        empty(&mut job)?;
        if job.options.names {
            name(&mut job, &mut canvas, index, &master.name);
        }
        tiles.push(Tile { master: master.key.clone(), name: master.name.clone(), x, y, width: side, height: side });
    }
    Ok(Sheet { picture: canvas.into_rendered(left_out), tiles, skipped })
}

/// The name under the tile `index`.
fn name(job: &mut Job<'_>, canvas: &mut Canvas, index: usize, name: &str) {
    let (x, y, width, height) = job.grid.name_at(index);
    let Some(doc) = job.session.document() else { return };
    let room = Room { width, height, ppi: PPI * job.options.scale };
    if let Some(label) = labels::picture(job.renderer, doc, name, room) {
        canvas.place(&label.rgba_premul, label.width, x, y);
    }
}

/// The picture of `master` dropped alone, in a square of `side` pixels, or why there is none.
fn tile(job: &mut Job<'_>, master: &Master, side: u32) -> Result<Rendered, String> {
    let page = job.page;
    let doc = job.session.document().ok_or("the drawing was closed")?;
    let (width, height) = page_paper_size(doc, page).ok_or("the page has no size")?;
    drop_one(job, master, (width / 2.0, height / 2.0))?;
    let ink = find_ink(job)?;
    let most = MOST_GROWN * PPI * job.options.scale;
    let view = fitted_view(ink, (side, side), side / MARGIN, most);
    let doc = job.session.document().ok_or("the drawing was closed")?;
    whole(job.renderer.render(doc, page, &view))
}

/// The drop of `master` for its picture, centred on `at` in inches: a routed connector's master is dropped as its tile is ([`draw::drop_for_picture`]), any other as `shape.drop` drops it.
fn drop_one(job: &mut Job<'_>, master: &Master, (x, y): (f64, f64)) -> Result<(), String> {
    let (page, stencil) = (job.page, job.stencil);
    let line = stencil::named_stencil(stencil).and_then(|held| stencil::find_master_in(held, &master.key));
    let dropped = match line.filter(|spec| draw::routes_on_drop(spec)) {
        // A blank drawing has one drawing unit to an inch on paper.
        Some(spec) => job
            .session
            .edit("Drop Shape", |doc| draw::drop_for_picture(doc, page, spec, Some(stencil), (x, y)).map_err(|e| e.into_engine("stencil.sheet")))
            .map(|_| ()),
        None => {
            let params = json!({ "master": master.key, "stencil": stencil, "page": page, "x": x, "y": y });
            job.session.execute("shape.drop", &params).map(|_| ())
        }
    };
    dropped.map_err(|e| e.to_string())
}

/// The box of what the drop drew, in paper inches: a first frame of the page, made larger while the ink reaches its edge.
fn find_ink(job: &mut Job<'_>) -> Result<(f64, f64, f64, f64), String> {
    let doc = job.session.document().ok_or("the drawing was closed")?;
    if doc.page(job.page).is_none_or(|page| page.shapes.is_empty()) {
        return Err("the drop made no shape".to_owned());
    }
    let (width, height) = page_paper_size(doc, job.page).ok_or("the page has no size")?;
    let (mut left, mut bottom, mut wide, mut high) = (0.0, 0.0, width, height);
    let mut found = None;
    for _ in 0..MOST_PROBES {
        let ppi = probe_ppi(wide, high);
        // The renderer refuses a view past its limits.
        let (columns, rows) = (pixels((wide * ppi).ceil()), pixels((high * ppi).ceil()));
        let to_px = Affine::new([ppi, 0.0, 0.0, -ppi, -left * ppi, (bottom + high) * ppi]);
        let frame = whole(job.renderer.render(doc, job.page, &View { to_px, width: columns, height: rows }))?;
        match ink_in(&frame.rgba_premul, frame.width, ppi, (left, bottom + high)) {
            Some(ink) if !ink.at_edge => return Ok(ink.paper),
            ink => found = ink.map(|ink| ink.paper).or(found),
        }
        (left, bottom, wide, high) = (left - wide, bottom - high, wide * 3.0, high * 3.0);
    }
    found.ok_or_else(|| "it draws nothing".to_owned())
}

/// A frame that drew what was on the page: one that met a bug, was refused or ran out of its work is none.
pub(in crate::stencil) fn whole(frame: Rendered) -> Result<Rendered, String> {
    let spoiled = frame.skipped.iter().find(|s| {
        matches!(
            s.kind,
            SkipKind::Recovered
                | SkipKind::ShapeFailed
                | SkipKind::ViewRefused
                | SkipKind::NoSuchPage
                | SkipKind::FrameBudget
                | SkipKind::Cancelled
                | SkipKind::ShapeLimit
                | SkipKind::RowLimit
                | SkipKind::WorkLimit
        )
    });
    match spoiled {
        Some(s) => Err(format!("it could not be drawn whole: {}", s.first)),
        None => Ok(frame),
    }
}

/// Empties the blank drawing for the next master: the drop is undone, and a drawing that still holds a shape is replaced by a new one.
fn empty(job: &mut Job<'_>) -> Result<(), Problem> {
    let held = |job: &Job<'_>| job.session.document().and_then(|doc| doc.page(job.page)).is_some_and(|page| !page.shapes.is_empty());
    if held(job) {
        // A drop that could not be undone leaves the drawing with its shapes, and a new one is made below.
        let _: Option<Value> = job.session.execute("edit.undo", &json!({})).ok();
    }
    if held(job) {
        job.page = blank(job.session, job.options)?;
    }
    Ok(())
}
