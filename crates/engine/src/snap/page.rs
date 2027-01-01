//! What a snap reads of a page, once: the page's size and margins, its `Ruler & Grid` cells, its guides and guide points and those of its
//! background pages, and, when a snap first reaches other shapes, the index of its shapes.
//!
//! A [`SnapPage`] is made for a document as it is and holds nothing that a setting or the zoom changes, so a window makes one when a drag begins
//! and asks it at every move (and again after an edit). **A command finds the read the window made** (`reads.rs`: [`crate::Session::kept_snap_page`], kept by the document's
//! revision, so an edit drops it) and, with none, makes its own for the document it works on and drops it with the command.

mod slanted_guide;

pub use slanted_guide::SlantedGuide;

use std::sync::OnceLock;

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, ShapeType, SheetRef};

use super::adapter::TargetsCache;
use super::extend::hover::Lines;
use super::grid::{Axis, GridCells};
use super::index::{MAX_INDEXED, P, ShapeIndex};
use super::line_paths::LinePaths;
use super::rooms::PageRooms;
use crate::draw::inside::Inside;
use crate::draw::{Reader, units_per_inch};

/// The most guides a page gives to a snap.
pub const MAX_GUIDES: usize = 1_000;

/// The most `Geometry` sections, and the most rows in one (counted before they are merged: `Resolver::effective_rows_within`), that a guide is read from.
const GUIDE_SECTIONS: usize = 4;

/// The most `Geometry` sections a guide may hold, counted over the shape, its master and the styles before any is merged, to be read for an `InfiniteLine`
/// row: a guide that holds more is the line through its pin along its angle, as one with no such row is.
const GUIDE_RAW_SECTIONS: usize = 16;
const GUIDE_ROWS: usize = 8;

/// The root's value of the page margins, in paper inches (0.25 in every file).
const ROOT_MARGIN: f64 = 0.25;

/// A guide: a straight line the page's shapes are laid out along.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuideLine {
    /// The guide shape's `ID`.
    pub id: u32,
    /// `X` for a vertical guide, which is a place on the x axis, and `Y` for a level one.
    pub axis: Axis,
    /// Where it falls, in paper inches.
    pub at: f64,
}

/// A guide point: a guide with no `Geometry` section and no width, a place that a shape snaps to on both axes at once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GuidePoint {
    /// The guide shape's `ID`.
    pub id: u32,
    /// Where it is, in paper inches.
    pub at: P,
}

/// The page margins, in paper inches (`PageLeftMargin`, `PageRightMargin`, `PageBottomMargin`, `PageTopMargin`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Margins {
    pub left: f64,
    pub right: f64,
    pub bottom: f64,
    pub top: f64,
}

/// One page, read for snapping.
#[derive(Debug)]
pub struct SnapPage {
    /// The page's `ID`.
    pub page: u32,
    /// The group that the snap runs inside, whose members are the targets in the place of the page's shapes and guides (`draw/group/inside.rs`).
    pub(super) within: Option<u32>,
    /// The drawing inches to a paper inch.
    pub k: f64,
    /// The page's size on paper, in inches.
    pub size: (f64, f64),
    pub margins: Margins,
    /// `InhibitSnap`: 1 turns off snapping to the page's objects; the ruler and the grid stay.
    pub inhibit: bool,
    pub grid: GridCells,
    /// The page's guides that lie along an axis: the ones every snap uses (every line in files lies along one).
    pub guides: Vec<GuideLine>,
    /// The page's guides that lie along no axis, which pull no shape, at most [`MAX_GUIDES`] with `guides`.
    pub slanted: Vec<SlantedGuide>,
    /// The page's guide points, at most [`MAX_GUIDES`] with `guides` and `slanted`.
    pub points: Vec<GuidePoint>,
    /// The guides of the page's background pages, nearest first along the chain, that pull a shape on this page and hold nothing.
    pub(super) back_guides: Vec<GuideLine>,
    /// The slanted guides of the page's background pages, read under the same limit and used for no hold.
    pub(super) back_slanted: Vec<SlantedGuide>,
    /// The guide points of the page's background pages, nearest first along the chain.
    pub(super) back_points: Vec<GuidePoint>,
    /// How many guides were past [`MAX_GUIDES`], or draw no line that can be read, and so are in none of the three.
    pub guides_left_out: usize,
    /// How many top-level shapes the read looked at to find the guides.
    pub scanned: usize,
    /// The most top-level shapes whose frames the index reads: [`MAX_INDEXED`], or what a measurement asks of [`SnapPage::read_with`].
    limit: usize,
    shapes: OnceLock<ShapeIndex>,
    /// The lines of the page and the shapes nothing snaps to, for the extension lines (`extend/hover.rs`): made when they are first asked for, which is when their option is on.
    lines: OnceLock<Lines>,
    /// The paths of the page's lines and connectors, which pull the end of another line and glue that and the end of a connector: made when such an end is first asked about
    /// (`line_paths.rs`).
    line_paths: OnceLock<LinePaths>,
    /// The containers of the page and the room each leaves for members, for the dynamic grid inside a container: made when first asked for (`rooms.rs`).
    rooms: OnceLock<PageRooms>,
    /// The target sets the library was last given for this page (`adapter.rs`): the last set with its shapes and the last without, built for a gesture, asked at every move.
    pub(super) targets: TargetsCache,
}

/// What a guide draws: a line along an axis (its place in paper inches), a line along none (a point of it, the direction it runs in and its pin), or no line at all,
/// a point.
enum Line {
    Axis(Axis, f64),
    Slanted(P, f64, P),
    Point(P),
}

impl SnapPage {
    /// Reads page `page` of `doc`; `None` for a page that is not there.
    pub fn read(doc: &Document, page: u32) -> Option<SnapPage> {
        SnapPage::read_with(doc, page, MAX_INDEXED)
    }

    /// [`SnapPage::read`] with the index reading the frames of at most `limit` shapes: the one number the cap is, which a measurement and its counted test vary.
    pub fn read_with(doc: &Document, page: u32, limit: usize) -> Option<SnapPage> {
        doc.page(page)?;
        let within = Inside::group_on(page);
        super::reads::count(|c| c.page_reads += 1);
        let reader = Reader::new(doc);
        let k = units_per_inch(doc, page);
        let sheet = SheetRef::Page(page);
        let size = {
            let (w, h) = (reader.number(&sheet, "PageWidth") / k, reader.number(&sheet, "PageHeight") / k);
            if w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0 { (w, h) } else { (0.0, 0.0) }
        };
        let margin = |name: &str| {
            if reader.is_set(&sheet, &CellAddr::direct(name)) {
                let n = reader.number(&sheet, name);
                if n.is_finite() { n } else { ROOT_MARGIN }
            } else {
                ROOT_MARGIN
            }
        };
        let margins = Margins {
            left: margin("PageLeftMargin"),
            right: margin("PageRightMargin"),
            bottom: margin("PageBottomMargin"),
            top: margin("PageTopMargin"),
        };
        let inhibit = reader.number(&sheet, "InhibitSnap") != 0.0;
        let grid = GridCells::read(&reader, page);
        let (guides, slanted, points, left_out, mut scanned) = read_guides_of_page(doc, &reader, page, k, within, MAX_GUIDES, true);
        let mut back_guides = Vec::new();
        let mut back_slanted = Vec::new();
        let mut back_points = Vec::new();
        if within.is_none() {
            for bg in doc.background_chain(page) {
                let stored = guides
                    .len()
                    .saturating_add(slanted.len())
                    .saturating_add(points.len())
                    .saturating_add(back_guides.len())
                    .saturating_add(back_slanted.len())
                    .saturating_add(back_points.len());
                let room = MAX_GUIDES.saturating_sub(stored);
                if room == 0 {
                    break;
                }
                let bg_k = units_per_inch(doc, bg.id);
                let (lines, tilted, dots, _, looked) = read_guides_of_page(doc, &reader, bg.id, bg_k, None, room, false);
                back_guides.extend(lines);
                back_slanted.extend(tilted);
                back_points.extend(dots);
                scanned = scanned.saturating_add(looked);
            }
        }
        Some(SnapPage {
            page,
            within,
            k,
            size,
            margins,
            inhibit,
            grid,
            guides,
            slanted,
            points,
            back_guides,
            back_slanted,
            back_points,
            guides_left_out: left_out,
            scanned,
            limit,
            shapes: OnceLock::new(),
            lines: OnceLock::new(),
            line_paths: OnceLock::new(),
            rooms: OnceLock::new(),
            targets: TargetsCache::default(),
        })
    }

    /// The index of the page's shapes: made the first time it is asked for (`ShapeIndex::build`), kept for as long as this page is. **Ask it with the document the page was read
    /// for, never with a draft of it that may be thrown away** (a read the session keeps outlives a command that fails): a command that snaps inside its edit makes the page ready
    /// before it (`snap_params::read_before_edit`).
    pub fn shapes(&self, doc: &Document) -> &ShapeIndex {
        self.shapes.get_or_init(|| {
            super::reads::count(|c| c.index_builds += 1);
            let _within = Inside::enter_as(self.page, self.within);
            ShapeIndex::build(doc, self.page, self.k, self.limit)
        })
    }

    /// The lines of the page, which are no targets, and the shapes whose layers hide them or let nothing snap to them: made the first time they are asked for and kept, as the shapes
    /// are.
    pub(super) fn lines(&self, doc: &Document) -> &Lines {
        self.lines.get_or_init(|| {
            super::reads::count(|c| c.index_builds += 1);
            let _within = Inside::enter_as(self.page, self.within);
            Lines::read(doc, self.page, self.k, self.limit)
        })
    }

    /// The paths of the page's lines and connectors, which pull the end of another line: made the first time they are asked for and kept, as the shapes are.
    pub(super) fn line_paths(&self, doc: &Document) -> &LinePaths {
        self.line_paths.get_or_init(|| {
            super::reads::count(|c| c.line_reads += 1);
            let _within = Inside::enter_as(self.page, self.within);
            LinePaths::read(doc, self.page, self.k, self.limit)
        })
    }

    /// The containers of the page, read the first time they are asked for and kept as the shapes are (a drag asks for them at every move).
    pub(super) fn rooms(&self, doc: &Document) -> &PageRooms {
        self.rooms.get_or_init(|| {
            super::reads::count(|c| c.room_reads += 1);
            if self.within.is_some() { PageRooms::none() } else { PageRooms::read(doc, self.page) }
        })
    }

    /// What this read holds in memory, in bytes, **estimated**: the guides, the index of the shapes if it has been made and the target set if one has been built. Counted from
    /// the number of entries and generous (the allocator's figure is not asked); it is what the cache of reads charges (`reads.rs`).
    pub fn held_bytes(&self) -> usize {
        let own = std::mem::size_of::<SnapPage>()
            + self.guides.len().saturating_mul(std::mem::size_of::<GuideLine>())
            + self.slanted.len().saturating_mul(std::mem::size_of::<SlantedGuide>())
            + self.points.len().saturating_mul(std::mem::size_of::<GuidePoint>())
            + self.back_guides.len().saturating_mul(std::mem::size_of::<GuideLine>())
            + self.back_slanted.len().saturating_mul(std::mem::size_of::<SlantedGuide>())
            + self.back_points.len().saturating_mul(std::mem::size_of::<GuidePoint>());
        own.saturating_add(self.shapes.get().map_or(0, ShapeIndex::held_bytes))
            .saturating_add(self.lines.get().map_or(0, Lines::held_bytes))
            .saturating_add(self.line_paths.get().map_or(0, LinePaths::held_bytes))
            .saturating_add(self.rooms.get().map_or(0, PageRooms::held_bytes))
            .saturating_add(self.targets.held_bytes())
    }

    /// How many target sets were built for this page (`adapter.rs`): one for a drag, whatever its moves, as long as they are asked of the same shapes that move and the same
    /// kinds of target. A test of the window's reader of pages holds a query after it to none more.
    pub fn target_builds(&self) -> usize {
        self.targets.builds()
    }

    /// Whether the shapes have been read into an index yet.
    pub fn shapes_read(&self) -> bool {
        self.shapes.get().is_some()
    }

    /// Whether a background page gave the read a line guide or a guide point.
    pub(super) fn has_background_guides(&self) -> bool {
        !self.back_guides.is_empty() || !self.back_points.is_empty()
    }
}

/// The guides of one page, read under the shared guide limit `room`: the lines along an axis, the slanted lines and the points, with how many guides were
/// past the limit (when `count_past`) and how many top-level shapes were looked at.
fn read_guides_of_page(
    doc: &Document,
    reader: &Reader<'_>,
    page: u32,
    k: f64,
    within: Option<u32>,
    room: usize,
    count_past: bool,
) -> (Vec<GuideLine>, Vec<SlantedGuide>, Vec<GuidePoint>, usize, usize) {
    let mut guides = Vec::new();
    let mut slanted = Vec::new();
    let mut points = Vec::new();
    let mut left_out = 0usize;
    let mut scanned = 0usize;
    let Some(page_ref) = doc.page(page) else { return (guides, slanted, points, left_out, scanned) };
    for (i, shape) in page_ref.shapes.iter().enumerate() {
        scanned += 1;
        // A guide of the page is no target inside a group, whose window shows none.
        if shape.kind != ShapeType::Guide || shape.del || within.is_some() {
            continue;
        }
        // The cap first: a guide past it is counted and not read, so that a page of thousands of guides that inherit a big master costs the cap.
        if guides.len().saturating_add(slanted.len()).saturating_add(points.len()) >= room {
            if count_past {
                left_out += 1;
                continue;
            }
            break;
        }
        let Ok(position) = u32::try_from(i) else { break };
        let at = ShapeRef { owner: Owner::Page(page), path: vec![position] };
        match guide_line(reader, &at, k) {
            Some(Line::Axis(axis, place)) => guides.push(GuideLine { id: shape.id, axis, at: place }),
            Some(Line::Slanted(at, angle, pin)) => slanted.push(SlantedGuide { id: shape.id, at, pin, angle }),
            Some(Line::Point(at)) => points.push(GuidePoint { id: shape.id, at }),
            None => {
                if count_past {
                    left_out += 1;
                }
            }
        }
    }
    (guides, slanted, points, left_out, scanned)
}

/// Whether the guide at `at` is a guide **point**: no `Geometry` section, its own or inherited, and no width. The sample files hold guides with
/// no section that are as wide as the page: those are lines along their angle.
pub(super) fn is_point(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    reader.number(&sheet, "Width") == 0.0
        && matches!(reader.resolver().effective_sections_within(&sheet, "Geometry", GUIDE_RAW_SECTIONS), Some(Ok(keys)) if keys.is_empty())
}

/// The line a guide shape draws, the unbounded line through the `InfiniteLine` row's (`X`, `Y`) and (`A`, `B`) in the shape's own frame, carried to the page; a guide
/// with no such row is the line through its pin along its angle, unless it is a point ([`is_point`]). A line along an axis is told by its place, in paper inches, and any other by
/// a point of it and its direction.
fn guide_line(reader: &Reader<'_>, at: &ShapeRef, k: f64) -> Option<Line> {
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    if is_point(reader, at) {
        let (x, y) = reader.to_page(at, (reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY")));
        let point = (x / k, y / k);
        return (point.0.is_finite() && point.1.is_finite()).then_some(Line::Point(point));
    }
    // A point of the line in the shape's frame and the way it runs there.
    let mut local: Option<(P, P)> = None;
    if let Some(Ok(keys)) = res.effective_sections_within(&sheet, "Geometry", GUIDE_RAW_SECTIONS) {
        for key in keys.iter().take(GUIDE_SECTIONS) {
            // A section of more than a handful of rows (over the shape, its master and the styles) is no guide's: it is skipped before any row is merged.
            let Some(Ok(rows)) = res.effective_rows_within(&sheet, key, GUIDE_ROWS) else { continue };
            for row in rows.iter() {
                if row.row_type.as_deref() != Some("InfiniteLine") {
                    continue;
                }
                // A cell that holds a formula and no saved value is what the formula works out to.
                let cell = |name: &str| {
                    row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(n, f)| {
                        let addr = diacraft_doc::CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
                        reader.worked().number_of(&sheet, &addr, f)
                    })
                };
                if let (Some(x), Some(y), Some(a), Some(b)) = (cell("X"), cell("Y"), cell("A"), cell("B")) {
                    local = Some(((x, y), (a - x, b - y)));
                }
            }
        }
    }
    let (start, way) = local.unwrap_or(((reader.number(&sheet, "LocPinX"), reader.number(&sheet, "LocPinY")), (1.0, 0.0)));
    let p = reader.to_page(at, start);
    // The direction is the shape's turn and flips applied to the way the line runs in its frame, and not the difference of two points of the page: far from the origin two points
    // are only known to a few steps of their size, and a slanted guide has to run as a shape turned alike does, to a billionth of a radian.
    let (dx, dy) = reader.pose(&sheet).up_vector(way);
    let length = dx.hypot(dy);
    if !(length.is_finite() && length > 0.0 && p.0.is_finite() && p.1.is_finite()) {
        return None;
    }
    // Along an axis to within a thousandth of a radian (a guide dragged from a ruler is exactly along one).
    const TILT: f64 = 1.0e-3;
    if dy.abs() / length < TILT {
        Some(Line::Axis(Axis::Y, p.1 / k)).filter(|l| matches!(l, Line::Axis(_, v) if v.is_finite()))
    } else if dx.abs() / length < TILT {
        Some(Line::Axis(Axis::X, p.0 / k)).filter(|l| matches!(l, Line::Axis(_, v) if v.is_finite()))
    } else {
        let (x, y, angle) = (p.0 / k, p.1 / k, dy.atan2(dx));
        let pin = (reader.number(&sheet, "PinX") / k, reader.number(&sheet, "PinY") / k);
        [x, y, angle, pin.0, pin.1].iter().all(|v| v.is_finite()).then_some(Line::Slanted((x, y), angle, pin))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/page/probes.rs"]
mod probes;
