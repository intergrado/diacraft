//! The colour a cell holds, the stops of a fill gradient, and how see-through a paint is in the file.

use diacraft_doc::{CellAddr, SectionKey, SheetRef};
use diacraft_mxfile::write::number;
use diacraft_sort::SharedSort as _;

use super::super::super::colour;
use crate::draw::read::Reader;

/// The colour a cell holds as `#RRGGBB`, a theme's colour too (the renderer's reading, where the saved value is no colour of its own).
pub(in crate::draw::copy::diagram_copy) fn paint(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    paint_at(reader, sheet, &CellAddr::direct(name))
}

#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 0 to 1e9 before rounding")]
pub(in crate::draw::copy::diagram_copy) fn paint_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    if let Some(colour) = colour(reader, sheet, addr) {
        return Some(colour);
    }
    reader.resolver().resolve(sheet, addr)?.value.cell.and_then(|c| c.value.as_ref())?;
    match diacraft_render::read_cell(reader.doc(), sheet, addr) {
        diacraft_render::CellValue::Color(c) => Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)),
        diacraft_render::CellValue::Num(n) if n.is_finite() && (0.0..1.0e9).contains(&n) => {
            reader.doc().color(n.round() as i64).map(|c| format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
        }
        _ => None,
    }
}

/// The colours of the gradient's stops and how see-through each is (0 to 1), in the order of their positions.
pub(in crate::draw::copy::diagram_copy) fn gradient_stops(reader: &Reader<'_>, sheet: &SheetRef) -> Vec<(String, f64)> {
    gradient_stops_of(reader, sheet, "FillGradient")
}

/// [`gradient_stops`] of the gradient in the section `section`.
pub(in crate::draw::copy::diagram_copy) fn gradient_stops_of(reader: &Reader<'_>, sheet: &SheetRef, section: &str) -> Vec<(String, f64)> {
    let Some(Ok(rows)) = reader.resolver().effective_rows_within(sheet, &SectionKey::new(section, None), 100) else { return Vec::new() };
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let mut stops: Vec<(f64, (String, f64))> = rows
        .iter()
        .filter_map(|row| {
            let addr = |name: &str| CellAddr::in_row(section, None, row.key.clone(), name);
            let colour = addr("GradientStopColor");
            if diacraft_render::stop_without_theme(reader.doc(), sheet, &colour) {
                return None;
            }
            let position = finite(reader.addr_number(sheet, &addr("GradientStopPosition")));
            let transparency = finite(reader.addr_number(sheet, &addr("GradientStopColorTrans"))).clamp(0.0, 1.0);
            paint_at(reader, sheet, &colour).map(|colour| (position, (colour, transparency)))
        })
        .collect();
    stops.shared_sort_by(|a, b| a.0.total_cmp(&b.0));
    stops.into_iter().map(|stop| stop.1).collect()
}

/// The transparency that the file's one opacity of a fill stands for where a gradient of `stops` fills it, and whether the stops differ: theirs when the file
/// would write the same for each, else the mean of the first and the last. `None` for a gradient with no stops, whose fill is the foreground colour's.
pub(in crate::draw::copy::diagram_copy) fn gradient_transparency(stops: &[(String, f64)]) -> Option<(f64, bool)> {
    let (first, last) = (stops.first()?.1, stops.last()?.1);
    let uneven = stops.iter().any(|(_, t)| percent_left(*t) != percent_left(first));
    Some(if uneven { ((first + last) * 0.5, true) } else { (first, false) })
}

/// The percent of opacity that a transparency of 0 to 1 leaves, as the file writes it.
fn percent_left(transparency: f64) -> f64 {
    (100.0 * (1.0 - transparency.clamp(0.0, 1.0))).round()
}

/// Writes under `key` the opacity that a paint of `transparency` (0 to 1) keeps: nothing for a solid one.
pub(in crate::draw::copy::diagram_copy) fn opacity(transparency: f64, key: &'static str, style: &mut Vec<(&'static str, String)>) {
    let left = percent_left(transparency);
    if left < 100.0 {
        style.push((key, number(left)));
    }
}
