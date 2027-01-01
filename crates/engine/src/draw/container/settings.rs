//! A container's settings: how it resizes, its margin, whether it is locked, where its heading sits and its style, as `User.DiaCraftContainer*` rows
//! of ours (`docs/commands/containers.md` "Settings, locks and the tab"). A container with none of them, as a file holds it,
//! expands as needed, with a quarter inch of margin, unlocked and with no strip of ours.
//!
//! A cross-functional frame and its lanes keep their margin in the reference's cells alone: the frame's
//! `User.visMargins` and a lane's `User.msvSDContainerMargin` ([`super::lists::margin_cell`]). A file's frame with no margin cell keeps the room it
//! had round its lists: the refit that expands as needed does not add the quarter inch to it (`fit.rs` `plan_one`). The frame's
//! title bar is as thick as its `User.visHeadingHeight`; every other container keeps its strip,
//! `User.DiaCraftContainerBand`, else 0.3 in. A BPMN pool and its lanes keep theirs, else the strip their cells draw, else 0.5 in.

mod resize;

pub use resize::Resize;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};

use super::lists::{MarginCell, Role, margin_cell, own_role};
use super::page::{Page, Rect};
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::designs::{self, Design, UNIT_INCHES};
use crate::stencil::container::{
    BAND_ROW, HEADING_ROW, LOCK_ROW, MARGIN_ROW, REFERENCE_LOCK_ROW, REFERENCE_RESIZE_ROW, RESIZE_ROW, STYLE_ROW, Side, find_style,
};
use crate::stencil::swimlane::{FRAME_HEADING_ROW, FRAME_MARGIN_ROW, LANE_MARGIN_ROW};

/// The thickness of the heading strip, in paper inches (ours).
pub(crate) const BAND_INCHES: f64 = 0.3;

/// The thickness of the name strip of a BPMN pool and of each of its lanes, in paper inches: that of the reference's lane heading.
pub(crate) const POOL_STRIP_INCHES: f64 = 0.5;

/// The margin a container has when it holds none of its own, in paper inches.
pub(crate) const DEFAULT_MARGIN_INCHES: f64 = 0.25;

/// Two margins closer than this, in paper inches, are the same length: the Margins menu marks a length this near (`crates/ui-egui/src/features/container.rs`), and a choice this near what a container has is no change.
pub const MARGIN_SAME_INCHES: f64 = 1.0e-6;

/// The presets of the Margins menu, in paper inches (the specification does not describe its choices: these are ours).
pub const MARGIN_PRESETS: [(&str, f64); 4] = [("none", 0.0), ("narrow", 0.1), ("medium", DEFAULT_MARGIN_INCHES), ("wide", 0.5)];

/// The `User` row by which a container or a list of the reference application's asks for no Container Format tab.
const NO_RIBBON_ROW: &str = "msvSDContainerNoRibbon";

/// What a container's settings say, in the page's drawing units.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Settings {
    pub resize: Resize,
    /// Whether a cell of DiaCraft's own says how the container follows its members, its own or its master's, and not the default every container has.
    pub resize_held: bool,
    pub margin: f64,
    /// Whether the margin is the container's own: a cell it holds ([`chosen_margin`]'s), and not the default every container has.
    pub margin_held: bool,
    pub locked: bool,
    pub heading: Side,
    /// The style's id, when the container is one made here.
    pub style: Option<String>,
    /// The design, when the style is one of the fifteen designs.
    pub design: Option<&'static Design>,
    /// The heading strip's thickness: 0 for a container with no strip of ours, and for a design, whose heading is a share of its box ([`Settings::fit_box`]).
    pub band: f64,
    /// Drawing units to a unit of the designs.
    pub unit: f64,
}

impl Settings {
    /// What the container `id` says (the defaults for a cell it has not). The reads are charged: a spent budget is an error and never the defaults.
    pub(super) fn read(page: &Page<'_>, id: u32) -> Result<Settings, Problem> {
        page.work.charge(8)?;
        let sheet = page.sheet(id);
        // A row that holds no number (a text, no value) is none.
        let number = |name: &str| sheet.as_ref().and_then(|s| page.reader.worked().number_at(page.reader.resolver(), s, &row(name)));
        let text = sheet.as_ref().and_then(|s| {
            let found = page.reader.resolver().resolve(s, &row(STYLE_ROW))?;
            Some(page.reader.worked().text_of(s, &row(STYLE_ROW), &found)?.trim().to_owned())
        });
        let older = text.as_deref().and_then(find_style);
        let design = text.as_deref().and_then(designs::find);
        let style = older.map(|s| s.id).or_else(|| design.map(|d| d.id)).map(str::to_owned);
        // A cross-functional part's margin is the reference's cell and no other, and a frame's title bar is as thick as its heading height. The part is
        // asked of a shape that holds such a cell, and of one whose own margin row a swimlane's role row stands beside; a file's cells are not searched for any other container's.
        let (frame_cell, lane_cell, heading_cell) = (number(FRAME_MARGIN_ROW), number(LANE_MARGIN_ROW), number(FRAME_HEADING_ROW));
        let own_margin = number(MARGIN_ROW);
        let swimlane_role = match own_margin {
            Some(_) => own_role(page, id)?,
            None => None,
        };
        let part = if frame_cell.is_some() || lane_cell.is_some() || heading_cell.is_some() || swimlane_role.is_some() {
            margin_cell(page, id)?
        } else {
            None
        };
        let held = match part {
            Some(MarginCell::Frame) => frame_cell.filter(|m| m.is_finite()),
            Some(MarginCell::Lane) => lane_cell.filter(|m| m.is_finite()),
            None => own_margin,
        };
        let heading_height = if part == Some(MarginCell::Frame) { heading_cell } else { None };
        // The frame and the lanes of a pool DiaCraft made are those parts of a structure that hold no margin cell of the reference's.
        let pool_part = swimlane_role.filter(|role| part.is_none() && matches!(role, Role::Frame | Role::Lane));
        // A cross-functional frame's heading height, else the strip a shape holds of its own. A shape with no strip of ours is asked for neither.
        let own_strip = || heading_height.filter(is_strip).or_else(|| number(BAND_ROW).filter(is_strip));
        let band = match older {
            Some(_) => own_strip().map_or_else(|| usual_strip(page, id, pool_part), Ok)?,
            None => 0.0,
        };
        let (resize, resize_held) = resize_by(number, || plain_for_resize(page, id))?;
        Ok(Settings {
            resize: resize.map_or(Resize::Expand, Resize::from_number),
            resize_held,
            margin: chosen_margin(held, DEFAULT_MARGIN_INCHES * page.k),
            margin_held: held.is_some(),
            locked: locked_by(number),
            heading: number(HEADING_ROW).map_or(Side::Top, Side::from_number),
            band,
            unit: UNIT_INCHES * page.k,
            style,
            design,
        })
    }

    /// The box a container needs to hold `content` (its members' boxes with the margin round them) and its heading, no smaller on any side than `floor` when one is given. An older style's heading is a
    /// strip of a fixed thickness; a design's is a share of the box's depth (and a number of units), so that the box is made deeper until the share holds the strip it is.
    pub(super) fn fit_box(&self, content: Rect, floor: Option<Rect>) -> Rect {
        let Some(design) = self.design else {
            let mut need = content;
            match self.heading {
                Side::Top => need.y1 += self.band,
                Side::Bottom => need.y0 -= self.band,
                Side::Left => need.x0 -= self.band,
                Side::Right => need.x1 += self.band,
            }
            return floor.map_or(need, |f| f.union(need));
        };
        heading_box(content, floor, self.heading, design.band.0, design.band.1 * self.unit)
    }
}

/// The thickness of the strip of the shape `id`, which holds none of its own, in drawing units: a part of a pool (`pool_part`, its role) has the strip its cells draw, else a pool's, and every other
/// container the usual one.
fn usual_strip(page: &Page<'_>, id: u32, pool_part: Option<Role>) -> Result<f64, Problem> {
    Ok(match pool_part {
        Some(role) => drawn_strip(page, id, role)?.unwrap_or(POOL_STRIP_INCHES * page.k),
        None => BAND_INCHES * page.k,
    })
}

/// The strip the cells of a pool's part draw, for one that holds no row of it, so that a pool made with another strip keeps it. A lane's heading block is as deep as its strip whatever size the
/// lane's box is. A frame's block follows a share of its box, which a drag of the box changes, so a frame asks a lane of its list. `None` where no cell draws one.
fn drawn_strip(page: &Page<'_>, id: u32, role: Role) -> Result<Option<f64>, Problem> {
    if role == Role::Lane {
        return lane_strip(page, id);
    }
    for list in page.members_of(id)? {
        if own_role(page, list)? != Some(Role::Lanes) {
            continue;
        }
        if let Some(lane) = page.list_members_of(list)?.first() {
            return lane_strip(page, *lane);
        }
    }
    Ok(None)
}

/// The strip of the lane `id`: the one it holds, else the depth of the text block of its heading.
fn lane_strip(page: &Page<'_>, id: u32) -> Result<Option<f64>, Problem> {
    page.work.charge(2)?;
    let held = |addr: CellAddr| page.sheet(id).and_then(|s| page.reader.worked().number_at(page.reader.resolver(), &s, &addr)).filter(is_strip);
    Ok(held(row(BAND_ROW)).or_else(|| held(CellAddr::direct("TxtHeight"))))
}

/// Whether a length is the thickness of a strip.
fn is_strip(length: &f64) -> bool {
    length.is_finite() && *length > 0.0
}

/// Whether the shape `id` holds [`NO_RIBBON_ROW`] TRUE (a number but 0), its own or inherited. A spent budget is an error and never "no".
pub(super) fn no_ribbon(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    page.work.charge(2)?;
    let held = page.sheet(id).and_then(|s| page.reader.worked().number_at(page.reader.resolver(), &s, &row(NO_RIBBON_ROW)));
    Ok(held.is_some_and(|n| n != 0.0))
}

fn row(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

/// Whether a shape is a plain container for its Automatic Resize: a container neither a list nor a part of a swimlane structure (`lists::role` is
/// `Role::Other`). Its reference `User.msvSDContainerResize` row is read, and written beside DiaCraft's own; for any other role the reference's row
/// is not read and only DiaCraft's own row is written.
pub(super) fn plain_for_resize(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(page.typed(id) != Some("List") && super::lists::role(page, id)? == Role::Other)
}

/// How the container whose `User` rows `number` reads follows its members, and whether DiaCraft's own row says so: by the reference's
/// `User.msvSDContainerResize` where it holds a finite number, its own or its master's, and `plain` says the container is plain, so that a change
/// another program made to it wins; else by DiaCraft's own `User.DiaCraftContainerResize`. `plain` is asked only where the reference's row holds a
/// finite number.
fn resize_by(number: impl Fn(&str) -> Option<f64>, plain: impl FnOnce() -> Result<bool, Problem>) -> Result<(Option<f64>, bool), Problem> {
    let own = number(RESIZE_ROW);
    let reference = number(REFERENCE_RESIZE_ROW).filter(|n| n.is_finite());
    let chosen = match reference {
        Some(n) if plain()? => Some(n),
        _ => own,
    };
    Ok((chosen, own.is_some()))
}

/// The place in the page's list of each container `ids`, and whether it is plain for its Automatic Resize ([`plain_for_resize`]).
pub(super) fn resize_places(page: &Page<'_>, ids: impl IntoIterator<Item = u32>) -> Result<Vec<(usize, bool)>, Problem> {
    let mut places = Vec::new();
    for id in ids {
        if let Some(at) = page.at(id) {
            places.push((at, plain_for_resize(page, id)?));
        }
    }
    Ok(places)
}

/// Writes how the container at place `at` follows its members: DiaCraft's own row and, for a plain container (`plain`), the reference's
/// `User.msvSDContainerResize` beside it, with the same number.
pub(super) fn put_resize(doc: &mut Document, page: u32, at: usize, plain: bool, mode: Resize) -> Result<(), Problem> {
    let cell = number_cell(f64::from(mode.number()));
    if plain {
        put(doc, page, at, REFERENCE_RESIZE_ROW, cell.clone())?;
    }
    put(doc, page, at, RESIZE_ROW, cell)
}

/// Whether the container whose `User` rows `number` reads has Lock Container on: by the reference's `User.msvSDContainerLocked` where it holds a
/// number, so that a change another program made to it wins, else by DiaCraft's own `User.DiaCraftContainerLock`.
pub(super) fn locked_by(number: impl Fn(&str) -> Option<f64>) -> bool {
    number(REFERENCE_LOCK_ROW).filter(|n| n.is_finite()).or_else(|| number(LOCK_ROW)).is_some_and(|n| n != 0.0)
}

/// The two cells Lock Container writes, on or off, the reference's as a truth value, so that they are in step.
pub(super) fn lock_cells(on: bool) -> [(&'static str, Cell); 2] {
    let n = f64::from(u8::from(on));
    [(REFERENCE_LOCK_ROW, number_cell(n).with_unit("BOOL")), (LOCK_ROW, number_cell(n))]
}

/// The margin a container has: `held`, the number its margin cell holds, else `default`; never negative, and 0 for a number that is no finite one.
pub(super) fn chosen_margin(held: Option<f64>, default: f64) -> f64 {
    match held.unwrap_or(default) {
        m if m.is_finite() => m.max(0.0),
        _ => 0.0,
    }
}

/// The box that holds `content` (and `floor`) whose heading on `side`, `share` of the depth and `extra` drawing units, lies clear of the content.
pub(super) fn heading_box(content: Rect, floor: Option<Rect>, side: Side, share: f64, extra: f64) -> Rect {
    // A share past nine tenths would ask for a box with no end to it: the table's shares are all under a quarter and a half.
    let share = share.clamp(0.0, 0.9);
    let mut out = floor.map_or(content, |f| f.union(content));
    // `hi` is the box's edge on the heading's side and `lo` the far one: the depth is `hi - lo`, and the heading is `share * depth + extra`, which must end where the content begins.
    match side {
        Side::Top => out.y1 = out.y1.max((content.y1 + extra - share * out.y0) / (1.0 - share)),
        Side::Right => out.x1 = out.x1.max((content.x1 + extra - share * out.x0) / (1.0 - share)),
        Side::Bottom => out.y0 = out.y0.min((content.y0 - extra - share * out.y1) / (1.0 - share)),
        Side::Left => out.x0 = out.x0.min((content.x0 - extra - share * out.x1) / (1.0 - share)),
    }
    out
}

/// Writes a `User` row of a container's settings on the shape at `at` of the page's list.
pub(super) fn put(doc: &mut Document, page: u32, at: usize, name: &str, cell: Cell) -> Result<(), Problem> {
    let index = u32::try_from(at).map_err(|_| Problem::failed("a shape's place is out of range"))?;
    let shape = shape_mut(doc, page, &[index]).ok_or_else(|| Problem::failed("a shape went away"))?;
    shape.counted_sheet().set_cell(&row(name), cell).map_err(|e| Problem::failed(e.to_string()))?;
    Ok(())
}

/// A whole-number cell.
pub(super) fn number_cell(n: f64) -> Cell {
    Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text("0")))
}

/// A length cell in drawing units.
pub(super) fn length_cell(n: f64) -> Cell {
    number_cell(n).with_unit("IN")
}

/// A text cell the way a file holds one: the string as the formula, and the text as the value.
pub(super) fn text_cell(text: &str) -> Cell {
    Cell::with_formula(&format!("\"{text}\""), Some(Value::from_text(text)))
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/container/settings/kani_proofs.rs"]
mod kani_proofs;
