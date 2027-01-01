//! The hidden line-end masters (DD18): a line end of DiaCraft's own form (a filled diamond
//! for UML composition) is a hidden built-in master, in no stencil, so no listing, window or search shows it.
//!
//! A connector that uses one names it in `More::brings`, so that `ensure_master` copies it into the drawing first; the masters are series 22 in their
//! GUIDs (`D1AC0016-...`, ids `line-end.<name>`). A master is written so that any program that follows the documented rule draws it, since another
//! program meets it in a saved file: its `PatternFlags` ([`pattern_flags`]), its pin on its tip ([`pin_at_tip`]), an
//! alignment box whose height is the line's weight at Medium size and whose length reaches from the tip back to the back of the figure,
//! and a filled section with no outline in black, which DiaCraft draws in the line's colour, as it does every mark.

use std::sync::OnceLock;

use diacraft_doc::{Cell, Document, Master, Value};
use diacraft_mxfile::Diamond;

use crate::formatting::line_styles::build::use_formula;
use crate::stencil::{
    Dress, Flag, MasterError, MasterSpec, More, Outline, PathSpec, Seg, TextBox, Units, builtin_of_master, ensure_master_in, fh, fw,
};

/// The prefix of the id of every hidden line end.
const ID_PREFIX: &str = "line-end.";

/// `PatternFlags` of a line end that turns with the line and is not scaled: bit 2.
const LINE_END: u32 = 2;

/// The number that a `USE` of a custom end gives `BeginArrow` or `EndArrow`.
const CUSTOM_END: &str = "254";

/// The vertices of two pictures of an end are the same within this, in heights of the box.
const SAME_VERTEX: f64 = 1.0e-6;

/// The most shapes, or rows of one shape, that a master can have and still be read for its picture, deleted ones too. The filled diamond has one shape of five rows.
/// The writer looks at the end of every connector, so a master of a file cannot make each look long.
const MOST_PARTS: usize = 16;

/// The height of the filled diamond's alignment box, in inches: its `Height`, `h`. The box reaches from the tip back to the back of the figure: `20 h` long for the long
/// diamond and `20 h / 3` long for the short one. Any size gives the same end, which is as tall as the weight; this one keeps the numbers of the figure (a diamond 1 inch long and half an
/// inch across) in a range a person reading the master finds ordinary.
const BOX: f64 = 0.05;

/// The filled diamond: the tip on the pin at the right edge of the box, the sides halfway along the box and `5 h` above and below the line, the back at the left edge,
/// `20 h` behind the tip, back to the tip. A line of the rows of `Width` and `Height`, so that a resize of the master moves every vertex with it.
static FILLED_DIAMOND_PATH: [PathSpec; 1] = [PathSpec {
    fill: true,
    segs: &[
        Seg::Move(fw(1.0), fh(0.5)),
        Seg::Line(fw(0.5), fh(5.5)),
        Seg::Line(fw(0.0), fh(0.5)),
        Seg::Line(fw(0.5), fh(-4.5)),
        Seg::Line(fw(1.0), fh(0.5)),
    ],
    no_show: Flag::Off,
    no_line: Flag::On,
}];

/// The short filled diamond: the same figure a third the size in a box as long as the figure, `20 / 3` heights long and one height high, for a line too heavy for the long one to be as
/// long as a hollow diamond.
static SHORT_DIAMOND_PATH: [PathSpec; 1] = [PathSpec {
    fill: true,
    segs: &[
        Seg::Move(fw(1.0), fh(0.5)),
        Seg::Line(fw(0.5), fh(13.0 / 6.0)),
        Seg::Line(fw(0.0), fh(0.5)),
        Seg::Line(fw(0.5), fh(-7.0 / 6.0)),
        Seg::Line(fw(1.0), fh(0.5)),
    ],
    no_show: Flag::Off,
    no_line: Flag::On,
}];

/// What the filled diamond's shape wears: a solid black fill and no outline, for a program that draws a master by its own look.
static FILLED_DIAMOND_DRESS: Dress = Dress { fill: Some("RGB(0,0,0)"), fill_pattern: Some(1), line_pattern: Some(Flag::Off), ..Dress::NONE };

static HIDDEN_FILLED_DIAMOND: More = More { dress: Some(&FILLED_DIAMOND_DRESS), hidden: true, brings: &[] };

/// The hidden line ends, in no stencil: [`crate::stencil::find_any`] finds them for the connectors that bring them. The long filled diamond and the short one, in this order.
pub(in crate::stencil) static MASTERS: [MasterSpec; 2] = [
    MasterSpec {
        id: "line-end.filled-diamond",
        name: crate::stencil::names::master("line-end.filled-diamond"),
        width: BOX * 20.0,
        height: BOX,
        identity: (22, 131),
        outline: Outline::Paths { paths: &FILLED_DIAMOND_PATH, text: TextBox::FULL },
        points: &[],
        more: &HIDDEN_FILLED_DIAMOND,
    },
    MasterSpec {
        id: "line-end.short-filled-diamond",
        name: crate::stencil::names::master("line-end.short-filled-diamond"),
        width: BOX * (20.0 / 3.0),
        height: BOX,
        identity: (22, 132),
        outline: Outline::Paths { paths: &SHORT_DIAMOND_PATH, text: TextBox::FULL },
        points: &[],
        more: &HIDDEN_FILLED_DIAMOND,
    },
];

fn spec_of(diamond: Diamond) -> &'static MasterSpec {
    let [long, short] = &MASTERS;
    match diamond {
        Diamond::Long => long,
        Diamond::Short => short,
    }
}

/// The `PatternFlags` of the master `spec` is built with: 2 for a line end, 0 for every other master of the catalogue.
pub(in crate::stencil) fn pattern_flags(spec: &MasterSpec) -> u32 {
    if spec.id.starts_with(ID_PREFIX) { LINE_END } else { 0 }
}

/// Puts the pin of a line end on its tip, the middle of its right edge: `LocPinX` is `Width` where the generic master puts it at the middle of the box. Any other master is
/// left as it is built. `width` and `height` are the master's default size.
pub(in crate::stencil) fn pin_at_tip(
    spec: &MasterSpec,
    cells: &mut std::collections::BTreeMap<diacraft_doc::CellName, diacraft_doc::Cell>,
    width: f64,
    height: f64,
) {
    if pattern_flags(spec) == LINE_END {
        crate::stencil::put(cells, "LocPinX", crate::stencil::length_formula("Width", width));
        crate::stencil::put(cells, "LocPinY", crate::stencil::length_formula("Height*0.5", height * 0.5));
    }
}

/// The formula that names DiaCraft's filled diamond as a line end, the master copied into `doc` in the size of `units` unless the drawing holds it ([`ensure_master_in`]).
pub(crate) fn bring_filled_diamond(doc: &mut Document, units: Units) -> Result<String, MasterError> {
    bring_diamond(doc, units, Diamond::Long)
}

/// [`bring_filled_diamond`] for the long filled diamond or the short one.
pub(crate) fn bring_diamond(doc: &mut Document, units: Units, diamond: Diamond) -> Result<String, MasterError> {
    let spec = spec_of(diamond);
    let id = ensure_master_in(doc, spec, units)?;
    // A master has a name of its own or an id, so `USE` has one of them to name it by.
    Ok(use_formula(doc, id).unwrap_or_else(|| format!("USE(\"{}\")", spec.name)))
}

/// The cell of `BeginArrow` or `EndArrow` that draws the custom end that `formula` names.
pub(crate) fn custom_end_cell(formula: &str) -> Cell {
    Cell::with_formula(formula, Some(Value::from_text(CUSTOM_END)))
}

/// Which of DiaCraft's filled diamonds `master` is: the master DiaCraft makes, or one of its name, that draws the picture DiaCraft's draws. A person's own end of such a
/// name, or DiaCraft's redrawn, is neither.
pub(crate) fn filled_diamond_of(master: &Master) -> Option<Diamond> {
    let held = picture(master)?;
    let built_from = builtin_of_master(master).map(|built| built.id);
    [Diamond::Long, Diamond::Short].into_iter().find(|&diamond| {
        let spec = spec_of(diamond);
        let named = [&master.name_u, &master.name].into_iter().any(|name| name.as_deref() == Some(spec.name));
        (built_from == Some(spec.id) || named) && built_picture(diamond).is_some_and(|built| same_picture(&held, built))
    })
}

/// The vertices of a line end's drawing from its pin, in heights of its box: what the end looks like on a line of any weight. `None` for a master that is not one
/// shape with one filled outline of straight lines and no line round it, or has more than [`MOST_PARTS`] shapes or rows.
fn picture(master: &Master) -> Option<Vec<(f64, f64)>> {
    if master.shapes.len() > MOST_PARTS {
        return None;
    }
    let mut shapes = master.shapes.iter().filter(|shape| !shape.del);
    let shape = shapes
        .next()
        .filter(|shape| shapes.next().is_none() && shape.children.len() <= MOST_PARTS && shape.children.iter().all(|child| child.del))?;
    let sheet = &shape.sheet;
    let number = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let (height, pin_x, pin_y) = (number("Height").filter(|height| *height > 0.0)?, number("LocPinX")?, number("LocPinY")?);
    let mut sections = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del);
    let section = sections.next().filter(|section| sections.next().is_none() && section.rows.len() <= MOST_PARTS)?;
    let flag = |name: &str| section.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number).unwrap_or(0.0) != 0.0;
    if flag("NoFill") || flag("NoShow") || !flag("NoLine") {
        return None;
    }
    let mut vertices = Vec::new();
    for (at, row) in section.rows.iter().filter(|row| !row.del).enumerate() {
        let kind = if at == 0 { "MoveTo" } else { "LineTo" };
        if row.row_type.as_deref() != Some(kind) {
            return None;
        }
        let coordinate = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
        vertices.push(((coordinate("X")? - pin_x) / height, (coordinate("Y")? - pin_y) / height));
    }
    Some(vertices)
}

fn same_picture(held: &[(f64, f64)], built: &[(f64, f64)]) -> bool {
    let close = |a: f64, b: f64| (a - b).abs() < SAME_VERTEX;
    held.len() == built.len() && held.iter().zip(built).all(|(held, built)| close(held.0, built.0) && close(held.1, built.1))
}

/// The picture of the master of `diamond` as DiaCraft builds it, built once.
fn built_picture(diamond: Diamond) -> Option<&'static [(f64, f64)]> {
    static LONG: OnceLock<Option<Vec<(f64, f64)>>> = OnceLock::new();
    static SHORT: OnceLock<Option<Vec<(f64, f64)>>> = OnceLock::new();
    let built = match diamond {
        Diamond::Long => &LONG,
        Diamond::Short => &SHORT,
    };
    built
        .get_or_init(|| {
            let mut doc = Document::new_blank();
            let id = ensure_master_in(&mut doc, spec_of(diamond), Units::Us).ok()?;
            picture(doc.master(id)?)
        })
        .as_deref()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/model/line_ends/tests.rs"]
mod tests;
