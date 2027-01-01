//! The letters that the members of the instruments hold (M4): the flow meters' F, the level meters' L, the pressure gauges' P, the thermometers' T, the rotameter's FI, the converter's two words and the
//! operator box's A and B, each in a member of its own that paints nothing and draws its words over the shape's own figure.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Shape, Value};

use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::build::put_cell as put;
use crate::stencil::family_business_visual::kit::unpainted;
use crate::stencil::family_general::figure::{Member, grouped};
use crate::stencil::number_text;

const MARGINS: [&str; 4] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// The words of each master that holds them in members, and their places (M4, M18).
const WORDS: [(&str, &[Word]); 7] = [
    ("pe-instruments.flowmeters", &[("F", 0.93, 0.23, 0.14, 0.45, 6.0)]),
    ("pe-instruments.level-meters", &[("L", 0.93, 0.23, 0.14, 0.45, 6.0)]),
    ("pe-instruments.pressure-gauges", &[("P", 0.93, 0.23, 0.14, 0.45, 6.0)]),
    ("pe-instruments.thermometers", &[("T", 0.93, 0.23, 0.14, 0.45, 6.0)]),
    ("pe-instruments.rotameter", &[("FI", 1.0 / 3.0, 0.75, 0.4, 0.45, 6.0)]),
    ("pe-instruments.converter", &[("0-100 deg", 0.25, 0.75, 0.45, 0.45, 6.0), ("mV 10-50", 0.75, 0.25, 0.45, 0.45, 6.0)]),
    ("pe-instruments.operator-box", &[("A", 0.25, 0.75, 0.4, 0.45, 6.0), ("B", 0.75, 0.25, 0.4, 0.45, 6.0)]),
];

/// A member's words, the middle of its text block in shares of the box, the width and height of that block in shares of the box, and its letters' height in points.
type Word = (&'static str, f64, f64, f64, f64, f64);

/// Gives the master `id` its members' words. Any other master keeps what it has.
pub(in crate::stencil) fn letters(id: &str, shape: &mut Shape) {
    let Some((_, words)) = WORDS.iter().find(|(master, _)| *master == id) else { return };
    let members: Vec<Member> = words.iter().map(|&(word, x, y, w, h, pt)| member(word, x, y, w, h, pt)).collect();
    grouped(shape, &members);
    let over = Cell::constant(Value::from_text("1"));
    put(Arc::make_mut(&mut shape.sheet), &CellAddr::direct("DisplayMode"), over);
    let whole = Cell::constant(Value::from_text("0"));
    put(Arc::make_mut(&mut shape.sheet), &CellAddr::direct("SelectMode"), whole);
}

/// The member of `words` whose text block is centred at `(x, y)` of the box, `w` wide and `h` high, its letters `pt` points tall.
fn member(words: &'static str, x: f64, y: f64, w: f64, h: f64, pt: f64) -> Member {
    let group = format!("Sheet.{MASTER_SHAPE_ID}");
    let mut member = Member::new("Words", vec![unpainted()]).text_size(pt);
    member.frame = Some([
        format!("{group}!Width*{}", number_text(x)),
        format!("{group}!Height*{}", number_text(y)),
        format!("{group}!Width*{}", number_text(w)),
        format!("{group}!Height*{}", number_text(h)),
    ]);
    member.text = Some(words);
    MARGINS.into_iter().fold(member, |member, name| member.cell(name, Cell::constant(Value::from_text("0")).with_unit("PT")))
}
