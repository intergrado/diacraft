//! What a new line weight does to the stand-ins for another program's line end and dash, and a new cap to the one for the dash: the file keeps the marker and the dash as
//! read, so it would read back as another class or pattern, and the model's cell rides in DiaCraft's data.

use diacraft_doc::{CellName, Shape};

use super::Pair;
use crate::read::styling::props::{NO_MARKER_WIDTH, nearest_class};
use crate::read::values::{cells, units};
use crate::write::elements::own::{self, Said};
use crate::write::styling::stylemap::StyleEdit;

/// The line ends: the attributes of each, its arrow cell and its size cell.
const ENDS: [(&str, &str, &str, &str); 2] = [
    ("draw:marker-start", "draw:marker-start-width", "BeginArrow", "BeginArrowSize"),
    ("draw:marker-end", "draw:marker-end-width", "EndArrow", "EndArrowSize"),
];

/// For an edit of `LineWeight` of a shape that holds another program's marker or dash and keeps the cells: carries the size class where the file would now read another,
/// and the pattern, which an edit of `LineCap` and another style sheet have carried too. **The data may hold a size class from an edit before this one**, judged by what the marker was read
/// as at the weight of then, so what it is read as now is noted.
pub(super) fn keep_standins(pair: &Pair<'_>, edit: &StyleEdit, delta: &mut Option<own::Tier2Delta>, steps: &mut u64) {
    let changed = |cell: &str| edit.changes.iter().any(|(c, _)| *c == cell);
    let shape = pair.doc.shape;
    let number = |cell: &str, steps: &mut u64| {
        let own = shape.sheet.cell(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
        own.or_else(|| pair.line_number(cell, steps))
    };
    // The pattern of a dash is the shape's own where its style says the stroke or the dash, the other of them with it or in a style above.
    let dashed = held(shape, "draw:stroke-dash").is_some() || held(shape, "draw:stroke") == Some("dash");
    if dashed && (changed("LineWeight") || changed("LineCap") || edit.parent.is_some()) && !changed("LinePattern") {
        // (A shape without the cell shows the pattern of its style sheet. The data says that it has none, so that it still follows the sheet when the file is read again.)
        let name = CellName::new("LinePattern");
        own::carry(delta.get_or_insert_default(), &name, shape.sheet.cells.get(&name));
    }
    if !changed("LineWeight") {
        return;
    }
    let weight_pt = number("LineWeight", steps).map_or(0.0, |inches| inches.max(0.0) * 72.0);
    for (name, width, arrow, size) in ENDS {
        if changed(arrow) || changed(size) {
            continue;
        }
        let Some(shown) = number(arrow, steps) else { continue };
        // The marker is the shape's own style's to name, or a common style's above it: the reader classes it by the new weight either way.
        if held(shape, name).is_none() && !pair.line_end_above(name, (arrow, shown), steps) {
            continue;
        }
        let said = held(shape, width).or_else(|| Some(pair.fills.line_said(&shape.sheet, width, steps)?.0));
        let inches = said.and_then(units::length).map_or(NO_MARKER_WIDTH, |l| l.inches);
        let class = number(size, steps).unwrap_or(2.0);
        let read_back = (1..=45_u32)
            .find(|n| (f64::from(*n) - shown).abs() < 0.5)
            .and_then(|n| nearest_class(n, weight_pt, inches * 72.0))
            .and_then(|(back, _)| u32::try_from(back).ok());
        let Some(read_back) = read_back.map(f64::from) else { continue };
        if (read_back - class).abs() >= 0.5 {
            carry_cell(shape, size, class, delta);
        }
        if pair.in_file || delta.is_some() {
            delta.get_or_insert_default().sizes_at_the_weight.push((size, Said::Number(read_back)));
        }
    }
}

/// What the shape holds of the attribute `name` of its own graphic style, as the file wrote it.
fn held<'a>(shape: &'a Shape, name: &str) -> Option<&'a str> {
    shape.ext.get()?.odf.held.iter().find_map(|h| h.attrs.get(name))
}

/// Carries the cell `name` of the shape, or one that says `value` where the shape takes it from a style.
fn carry_cell(shape: &Shape, name: &str, value: f64, delta: &mut Option<own::Tier2Delta>) {
    let name = CellName::new(name);
    let stands = shape.sheet.cells.get(&name).cloned().unwrap_or_else(|| cells::plain(value));
    own::carry(delta.get_or_insert_default(), &name, Some(&stands));
}
