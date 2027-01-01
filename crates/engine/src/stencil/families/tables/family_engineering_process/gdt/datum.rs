//! The words of the datum frames: the group shows none of its own, the diameter mark stands in the tolerance box and each datum letter
//! in a box of its own, the last of them on top, so that typing on the frame reaches it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape, Value};

use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::build::put_cell as put;
use crate::stencil::family_business_visual::kit::unpainted;
use crate::stencil::family_general::figure::{Member, grouped};
use crate::stencil::number_text;

/// The margins of each box, in points (M6).
const MARGIN_PT: f64 = 4.0;

/// The height of the letters, in points (M6).
const LETTER_PT: f64 = 8.0;

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// Each frame and its boxes from left to right: the two sides of a box as shares of the width, and the words it holds. The sides are those of the
/// figure of the frame.
const FRAMES: [(&str, Boxes); 3] = [
    ("me-gdt.1-datum-frame", &[(0.143, 0.857, "Ø"), (0.857, 1.0, "A")]),
    ("me-gdt.2-datum-frame", &[(0.125, 0.75, "Ø"), (0.75, 0.875, "A"), (0.875, 1.0, "B")]),
    ("me-gdt.3-datum-frame", &[(0.111, 0.667, "Ø"), (0.667, 0.778, "A"), (0.778, 0.889, "B"), (0.889, 1.0, "C")]),
];

/// The boxes of a frame from left to right: the two sides of each as shares of the width, and the words it holds.
type Boxes = &'static [(f64, f64, &'static str)];

/// Gives the datum frame `id` the words of its boxes in members, in the place of its own words. Any other master keeps what it has.
pub(in crate::stencil) fn letters(id: &str, shape: &mut Shape) {
    let Some((_, boxes)) = FRAMES.iter().find(|(frame, _)| *frame == id) else { return };
    let members: Vec<Member> = boxes.iter().map(|&(left, right, words)| member(left, right, words)).collect();
    grouped(shape, &members);
    shape.text = None;
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(sheet, &CellAddr::direct("DisplayMode"), Cell::constant(Value::from_text("1")));
    put(sheet, &CellAddr::direct("IsTextEditTarget"), Cell::constant(Value::from_text("0")));
}

/// The box from `left` to `right` of the width, over the whole height, which paints nothing and holds `words`.
fn member(left: f64, right: f64, words: &'static str) -> Member {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let mut member = Member::new("Words", vec![unpainted()]).text_size(LETTER_PT);
    member.frame = Some([
        format!("{group}!Width*{}", number_text((left + right) / 2.0)),
        format!("{group}!Height*0.5"),
        format!("{group}!Width*{}", number_text(right - left)),
        format!("{group}!Height"),
    ]);
    member.text = Some(words);
    MARGINS
        .into_iter()
        .fold(member, |member, name| member.cell(name, Cell::constant(Value::from_text(&number_text(MARGIN_PT / 72.0))).with_unit("PT")))
}
