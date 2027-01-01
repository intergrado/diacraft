//! The corner above the lanes' titles: what lies before the first phase and beside the band of the phases. A frame whose look has one fills it in the color of
//! the frame, and in the style that fills the inside and has no corner of its own (Style with Fill 2) the list of phases' rectangle is drawn from the lanes' edge instead.

use std::ops::RangeInclusive;

use diacraft_doc::{Section, Sheet};

use super::super::page::Page;
use super::super::settings::Settings;
use super::{MAX_LIST_MEMBERS, Screen, Write, is_pool, own_role, screen_of};
use crate::draw::Problem;
use crate::stencil::container::{Bars, fills_its_bar, find_style, look, rect_section};

/// With how many phases the corner is filled. It was read with one phase: should two turn out to leave it empty, this becomes `1..=1`.
const CORNER_FILLED_WITH: RangeInclusive<usize> = 1..=MAX_LIST_MEMBERS;

/// What the layout has worked out for a structure's corner: the frame and its box to be, the list of phases and its box to be, the corner (all on the page), and how many phases there are.
pub(super) struct Corner {
    pub(super) frame: u32,
    pub(super) frame_box: Screen,
    pub(super) list: Option<(u32, Screen)>,
    pub(super) corner: Option<Screen>,
    pub(super) phases: usize,
}

/// Sets the outline of the frame, with the corner where its look has one, and the list of phases' rectangle, on the writes of `writes`, and adds the writes of those that draw them otherwise.
/// Nothing for another program's frame and for a pool's. The reads are charged.
pub(super) fn draw_corner(page: &Page<'_>, c: &Corner, writes: &mut Vec<Write>) -> Result<(), Problem> {
    if own_role(page, c.frame)?.is_none() || is_pool(page, c.frame)? {
        return Ok(());
    }
    let settings = Settings::read(page, c.frame)?;
    let Some(style) = settings.style.as_deref().and_then(find_style).filter(|s| fills_its_bar(s)) else { return Ok(()) };
    let corner = c.corner.filter(|corner| CORNER_FILLED_WITH.contains(&c.phases) && corner.width() > 0.0 && corner.height() > 0.0);
    let inside = super::super::swimlane_style::style_of(page, c.frame)?.is_some_and(|s| s.fill && !s.edge);
    if style.bars == Bars::StripAndCorner {
        let size = (c.frame_box.width(), c.frame_box.height());
        let mut geometry = look(style, settings.heading, size, settings.band).geometry;
        if let Some(corner) = corner {
            // Filled sections come before the outline (an `.odg` writes them so), after the title bar, which the corner lies beside and does not cover.
            let section = rect_section(1, shares(corner, c.frame_box), size);
            geometry.insert(1.min(geometry.len()), section);
            renumber(&mut geometry);
        }
        draw(page, c.frame, c.frame_box, geometry, writes);
    }
    if let Some((list, at)) = c.list {
        let size = (at.width(), at.height());
        let drawn = corner.filter(|_| inside).map_or(at, |corner| at.union(corner));
        draw(page, list, at, vec![rect_section(0, shares(drawn, at), size)], writes);
    }
    Ok(())
}

/// The shares of the box `of` (its width and its height, up from its bottom) that the box `part` takes: left, bottom, right, top.
fn shares(part: Screen, of: Screen) -> [f64; 4] {
    let (w, h) = (of.width().max(f64::MIN_POSITIVE), of.height().max(f64::MIN_POSITIVE));
    [(part.l - of.l) / w, (of.b - part.b) / h, (part.r - of.l) / w, (of.b - part.t) / h]
}

/// Numbers the `Geometry` sections from 0 in the order they are in.
fn renumber(geometry: &mut [Section]) {
    for (ix, section) in geometry.iter_mut().enumerate() {
        section.ix = u32::try_from(ix).ok();
    }
}

/// Puts `geometry` on the write of the shape `id`, or adds one (the shape's box `to` as it is) where the shape draws otherwise.
fn draw(page: &Page<'_>, id: u32, to: Screen, geometry: Vec<Section>, writes: &mut Vec<Write>) {
    let Some(at) = page.at(id) else { return };
    if let Some(write) = writes.iter_mut().find(|w| w.id == id) {
        write.outline = None;
        write.geometry = Some((at, geometry));
        return;
    }
    let same = page.shape_ref(id).and_then(|r| page.doc.shape(&r)).is_some_and(|shape| draws(&shape.sheet, &geometry));
    if !same && let Ok(Some(now)) = screen_of(page, id) {
        let to = if to.differs(now) { to } else { now };
        writes.push(Write { id, to: to.rect(), outline: None, also: Vec::new(), geometry: Some((at, geometry)) });
    }
}

/// Whether the sheet's `Geometry` sections are these: the same flags, rows and formulas (a cell with no formula by its value).
fn draws(sheet: &Sheet, wanted: &[Section]) -> bool {
    let now: Vec<&Section> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| &**s).collect();
    now.len() == wanted.len()
        && now.iter().zip(wanted).all(|(a, b)| {
            a.cells == b.cells
                && a.rows.len() == b.rows.len()
                && a.rows.iter().zip(b.rows.iter()).all(|(x, y)| {
                    x.row_type == y.row_type
                        && ["X", "Y"].iter().all(|n| {
                            let (p, q) = (x.cells.get(*n), y.cells.get(*n));
                            p.map(|c| &c.formula) == q.map(|c| &c.formula)
                                && (p.is_none_or(|c| c.formula != diacraft_doc::FormulaSlot::Absent) || p.map(|c| &c.value) == q.map(|c| &c.value))
                        })
                })
        })
}
