//! The phases of a container's look: its bars, box, separator, heading edge and divider.

use diacraft_doc::Section;

use super::{Bars, Co, Frame, OPEN, Side, StyleSpec, co, number_text, plain, section_filled, section_of};
use crate::stencil::theme_call::open_body;

/// The bar: the heading strip. **It comes first**, and the outline and the divider of a barred part take no fill after it: an `.odg` writes the sections that fill, then
/// those that only stroke, and a reader numbers them in that order, so a part saved in place gives its own rows back. **The bar of a heading that asks the theme takes no line**: with no
/// theme the part shows the edges of its box and its divider alone, and a lane of a pool has no line beside its label.
pub(super) fn bar_sections(style: &StyleSpec, side: Side, (width, height): (f64, f64), band: f64, geometry: &mut Vec<Section>) {
    if style.bars == Bars::None {
        return;
    }
    let part = |amount: f64, whole: f64| if whole > 0.0 { (amount / whole).clamp(0.0, 1.0) } else { 0.0 };
    let (deep_x, deep_y) = (part(band, width), part(band, height));
    let [x0, y0, x1, y1] = match side {
        Side::Top => [0.0, 1.0 - deep_y, 1.0, 1.0],
        Side::Bottom => [0.0, 0.0, 1.0, deep_y],
        Side::Left => [0.0, 0.0, deep_x, 1.0],
        Side::Right => [1.0 - deep_x, 0.0, 1.0, 1.0],
    };
    let mut bar = rect_section(u32::try_from(geometry.len()).unwrap_or(u32::MAX), [x0, y0, x1, y1], (width, height));
    if style.bars == Bars::OfTheTheme {
        bar.cells.put("NoLine", plain(1.0));
    }
    geometry.push(bar);
}

/// A filled rectangle over the shares `[left, bottom, right, top]` of a box `width` by `height`: a title bar, the corner above the lanes' titles of a flowchart's frame, or the rectangle of
/// its list of phases.
pub(crate) fn rect_section(ix: u32, [x0, y0, x1, y1]: [f64; 4], (width, height): (f64, f64)) -> Section {
    let at = |name: &str, share: f64, extent: f64| {
        if share.abs() < 1.0e-9 {
            co("0", 0.0)
        } else if (share - 1.0).abs() < 1.0e-9 {
            co(name, extent)
        } else {
            co(&format!("{name}*{}", number_text(share)), extent * share)
        }
    };
    let (left, right) = (at("Width", x0, width), at("Width", x1, width));
    let (bottom, top) = (at("Height", y0, height), at("Height", y1, height));
    section_of(ix, true, &[(left.clone(), bottom.clone()), (right.clone(), bottom), (right, top.clone()), (left, top)])
}

/// The box: a ring that takes the fill and the outline. A style with no outline has no tint either (the gallery has none). A barred part's ring takes no fill, for its bars are filled; that of a part whose heading asks the theme
/// takes the colour a person gives the part.
pub(super) fn box_sections(style: &StyleSpec, (width, height): (f64, f64), geometry: &mut Vec<Section>) {
    let (w, h, zero) = (co("Width", width), co("Height", height), co("0", 0.0));
    let share_w = |k: f64| co(&format!("Width*{}", number_text(k)), width * k);
    let share_h = |k: f64| co(&format!("Height*{}", number_text(k)), height * k);
    let part = |amount: f64, whole: f64| if whole > 0.0 { (amount / whole).clamp(0.0, 1.0) } else { 0.0 };
    let next = |geometry: &[Section]| u32::try_from(geometry.len()).unwrap_or(u32::MAX);
    let barred = style.bars != Bars::None;
    if matches!(style.frame, Frame::Plain | Frame::Heavy | Frame::Dashed) {
        let corners = [(zero.clone(), zero.clone()), (w.clone(), zero.clone()), (w.clone(), h.clone()), (zero.clone(), h.clone())];
        let mut ring = section_filled(next(geometry), true, !barred, &corners);
        if style.bars == Bars::OfTheTheme {
            ring.cells.put("NoFill", open_body(OPEN));
        }
        geometry.push(ring);
    }
    if style.frame == Frame::Brackets {
        // Each corner: two arms of a fifth of the shorter side, drawn out and back so that they enclose nothing.
        let arm = 0.2 * width.min(height);
        let (ax, ay) = (part(arm, width), part(arm, height));
        let (near_x, far_x, near_y, far_y) = (share_w(ax), share_w(1.0 - ax), share_h(ay), share_h(1.0 - ay));
        let corners: [[(Co, Co); 3]; 4] = [
            [(near_x.clone(), zero.clone()), (zero.clone(), zero.clone()), (zero.clone(), near_y.clone())],
            [(far_x.clone(), zero.clone()), (w.clone(), zero.clone()), (w.clone(), near_y.clone())],
            [(w.clone(), far_y.clone()), (w.clone(), h.clone()), (far_x, h.clone())],
            [(zero.clone(), far_y), (zero.clone(), h.clone()), (near_x, h.clone())],
        ];
        for [a, corner, c] in corners {
            geometry.push(section_of(next(geometry), true, &[a, corner.clone(), c, corner]));
        }
    }
}

/// The separator of a phase: one edge of the box, the line that marks where the phase ends: the right edge of a phase whose title is across its top, and the bottom edge of one whose title
/// is down a side.
pub(super) fn separator_section(style: &StyleSpec, side: Side, (width, height): (f64, f64), geometry: &mut Vec<Section>) {
    if style.frame != Frame::Edge {
        return;
    }
    let (w, h, zero) = (co("Width", width), co("Height", height), co("0", 0.0));
    let next = |geometry: &[Section]| u32::try_from(geometry.len()).unwrap_or(u32::MAX);
    let ends: [(Co, Co); 2] = if side.is_vertical() {
        [(zero.clone(), zero.clone()), (w.clone(), zero.clone())]
    } else {
        [(w.clone(), zero.clone()), (w.clone(), h.clone())]
    };
    geometry.push(section_filled(next(geometry), false, style.bars == Bars::None, &ends));
}

/// The cell that holds the place of the heading's inner edge, for the text block to follow it: the divider of the strip (its first end), else the heading bar of a barred look (the
/// first section; the corner of it that lies on its inner edge). A style with neither has none.
pub(super) fn heading_edge(style: &StyleSpec, side: Side, geometry: &[Section]) -> Option<String> {
    let edge_cell = |section: u32, row: u32| format!("Geometry{}.{}{row}", section.saturating_add(1), if side.is_vertical() { "X" } else { "Y" });
    if style.strip {
        Some(edge_cell(u32::try_from(geometry.len()).unwrap_or(u32::MAX), 1))
    } else if style.bars != Bars::None {
        Some(edge_cell(
            0,
            match side {
                Side::Top | Side::Right => 1,
                Side::Bottom => 3,
                Side::Left => 2,
            },
        ))
    } else {
        None
    }
}

/// The divider of the strip: along its inner edge, the whole length of the side.
pub(super) fn divider_section(style: &StyleSpec, side: Side, (width, height): (f64, f64), band: f64, geometry: &mut Vec<Section>) {
    if !style.strip {
        return;
    }
    let (w, h, zero) = (co("Width", width), co("Height", height), co("0", 0.0));
    let share_w = |k: f64| co(&format!("Width*{}", number_text(k)), width * k);
    let share_h = |k: f64| co(&format!("Height*{}", number_text(k)), height * k);
    let part = |amount: f64, whole: f64| if whole > 0.0 { (amount / whole).clamp(0.0, 1.0) } else { 0.0 };
    let next = |geometry: &[Section]| u32::try_from(geometry.len()).unwrap_or(u32::MAX);
    let barred = style.bars != Bars::None;
    let ends: [(Co, Co); 2] = match side {
        Side::Top => {
            let y = share_h(1.0 - part(band, height));
            [(zero.clone(), y.clone()), (w.clone(), y)]
        }
        Side::Bottom => {
            let y = share_h(part(band, height));
            [(zero.clone(), y.clone()), (w.clone(), y)]
        }
        Side::Left => {
            let x = share_w(part(band, width));
            [(x.clone(), zero.clone()), (x, h.clone())]
        }
        Side::Right => {
            let x = share_w(1.0 - part(band, width));
            [(x.clone(), zero.clone()), (x, h.clone())]
        }
    };
    geometry.push(section_filled(next(geometry), false, !barred, &ends));
}
