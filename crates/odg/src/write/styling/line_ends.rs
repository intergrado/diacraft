//! **The line ends of a line that takes its weight or their size from a style sheet.** The width of a marker of DiaCraft's own is that of a size class at the line's weight,
//! and the reader works the class back from the width and the weight the file gives the line. A line that holds neither cell shows what its style sheet gives it, which a theme or an
//! edit of the style sheet changes with no cell of the line changed. So a width is judged by what the line shows now, whether the cells say it or the file did.

use diacraft_doc::{Cell, CellAddr, Held, Resolver, ShapeRef, Sheet, SheetRef, Value};

use super::held::value_of;
use super::older_boxes::OlderBoxes;
use super::stylemap::{GRAPHIC, Op, StyleEdit, Val};
use crate::ext::fingerprint::filled_diamond;
use crate::read::styling::props::{MarkBox, nearest_class_in};
use crate::read::values::names::Ns;
use crate::read::values::units;
use crate::read::{HeldEnd as End, HeldValue};
use crate::write::splice::styles::markers::{self, DIAMOND};

/// The line ends: the marker and its width in the markup, and the cell of the size.
const ENDS: [(&str, &str, &str); 2] = [("marker-start", "marker-start-width", "BeginArrowSize"), ("marker-end", "marker-end-width", "EndArrowSize")];

/// The points of an inch.
const POINTS: f64 = 72.0;

/// The attribute that names the marker of the line end whose size is the cell `size`.
pub(super) fn marker_of(size: &str) -> Option<&'static str> {
    ENDS.iter().find(|(_, _, name)| *name == size).map(|(marker, ..)| *marker)
}

/// The cell `name` that the sheet at `at` shows: the one `sheet` holds, its copy, else the one found above it.
pub(super) fn shown<'s, 'a: 's>(res: &Resolver<'a>, at: &SheetRef, sheet: &'s Sheet, name: &str) -> Option<&'s Cell> {
    sheet.cell(name).or_else(|| res.resolve(at, &CellAddr::direct(name))?.value.cell)
}

/// The number of `cell`; `None` for a word, as the cell of a theme that is gone holds.
pub(super) fn number(cell: Option<&Cell>) -> Option<f64> {
    cell?.value.as_ref().and_then(Value::number)
}

/// The size class that the size cell `name` shows, medium where none does.
fn class(res: &Resolver<'_>, at: &SheetRef, sheet: &Sheet, name: &str) -> Option<u32> {
    markers::class_of_cell(number(shown(res, at, sheet, name))).ok()
}

/// Whether a marker of the number `number`, in the box `mark_box`, that is `width_pt` wide reads back as the size class `class` on a line of `weight_pt`.
fn says_the_class(number: u32, mark_box: MarkBox, class: u32, weight_pt: f64, width_pt: f64) -> bool {
    nearest_class_in(number, mark_box, weight_pt, width_pt).is_none_or(|(found, _)| u32::try_from(found) == Ok(class))
}

/// Has the markers of DiaCraft's own in `ops`, the attributes written for `sheet`, follow the weight and the size that the line at `at` shows: each is named for the two, and one whose width says another
/// size is given the width of that size. A width of the file that says the size stays as the file has it.
pub(crate) fn follow_the_line(res: &Resolver<'_>, at: &SheetRef, sheet: &Sheet, ops: &mut [Op], boxes: &OlderBoxes) {
    // The markup of a line that holds no weight says none, whatever its master holds: the style sheets above it give it one.
    let above = || number(res.resolve(&SheetRef::Style(sheet.links.line?), &CellAddr::direct("LineWeight"))?.value.cell);
    let Ok(weight_pt) = markers::weight_pt(number(sheet.cell("LineWeight")).or_else(above)) else { return };
    for (marker, width, size) in ENDS {
        let said = |local: &str| {
            ops.iter().find(|op| op.prop == GRAPHIC && op.ns == Ns::Draw && op.local == local).and_then(|op| match &op.val {
                Val::Text(text) => Some(text.as_str()),
                _ => None,
            })
        };
        let Some(key) = said(marker).and_then(markers::key_of) else { continue };
        let Some(class) = class(res, at, sheet, size) else { continue };
        let Ok(plan) = markers::plan(key.number, class, weight_pt) else { continue };
        let name = plan.key.name();
        let mark_box = boxes.of_name(&name);
        let stands =
            said(width).and_then(units::length).is_none_or(|wide| says_the_class(key.number, mark_box, class, weight_pt, wide.inches * POINTS));
        for op in ops.iter_mut().filter(|op| op.prop == GRAPHIC && op.ns == Ns::Draw) {
            if op.local == marker {
                op.val = Val::Text(name.clone());
            } else if op.local == width && !stands {
                op.val = Val::Text(markers::points_text(boxes.width(&name, plan.width)));
            }
        }
    }
}

/// The number of the marker of DiaCraft's own that a new weight writes again for the line end of the cell `arrow`: the one that the shape's own style names (`named`), or, where it says the width
/// alone, the one of the end ([`StyleEdit::widths_alone`]).
pub(super) fn number_after_weight(edit: &StyleEdit, arrow: &str, named: Option<&str>) -> Option<u32> {
    if let Some(name) = named {
        return markers::key_of(name).map(|key| key.number);
    }
    if !edit.widths_alone.contains(&arrow) {
        return None;
    }
    if let Some((_, diamond)) = edit.diamonds.iter().find(|(name, _)| *name == arrow) {
        return Some(*diamond);
    }
    let value = edit.line.iter().find(|(name, _)| *name == arrow)?.1;
    (1..=DIAMOND).find(|n| (f64::from(*n) - value).abs() < 0.5).map(markers::drawn_as)
}

/// Whether the held value `held` of the shape at `at` is the width of a marker of DiaCraft's own that says another size than the line end shows now, for the theme or a style sheet gave the line another
/// weight or size since the file was read. A save writes the width of the size shown ([`follow_the_line`]), so the check after it does not ask for this one.
pub fn is_width_of_another_size(held: &Held, res: &Resolver<'_>, at: &ShapeRef) -> bool {
    let Some(HeldValue::OwnMarkerWidth(end)) = value_of(held) else { return false };
    let (width, arrow, size) = match end {
        End::Begin => ("draw:marker-start-width", "BeginArrow", "BeginArrowSize"),
        End::End => ("draw:marker-end-width", "EndArrow", "EndArrowSize"),
    };
    let Some(wide) = held.attrs.get(width).and_then(units::length) else { return false };
    let Some(shape) = res.shape(at) else { return false };
    let (sheet, at) = (&*shape.sheet, SheetRef::Shape(at.clone()));
    let arrow_cell = shown(res, &at, sheet, arrow);
    let Some(drawn) = number(arrow_cell).and_then(|value| (1..=DIAMOND).find(|n| (f64::from(*n) - value).abs() < 0.5)) else { return false };
    let drawn = arrow_cell.and_then(|cell| filled_diamond(arrow, cell)).unwrap_or_else(|| markers::drawn_as(drawn));
    let Ok(weight_pt) = markers::weight_pt(number(shown(res, &at, sheet, "LineWeight"))) else { return false };
    // (Which box the held width was written by is not told here: a width that either box reads as another size is left out of the check.)
    let wide_pt = wide.inches * POINTS;
    class(res, &at, sheet, size)
        .is_some_and(|class| [MarkBox::Current, MarkBox::Older].iter().any(|mark_box| !says_the_class(drawn, *mark_box, class, weight_pt, wide_pt)))
}
