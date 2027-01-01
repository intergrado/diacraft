//! The finisher of the building services, plant and security stencils: what a master's shape holds besides what the generic build gives it (its
//! outline, its connection points, its dress and its catalogue rows).
//!
//! The rules are (M10) and (the Variable bend, the Container ramp and the Shipping container
//! keep a size of their own in drawing units), and (M11); the text block is on [`block_cells`], the handles on
//! [`controls_section`], the kinds of the connection points on [`point_types`], and the ducts' size rows and size label on [`duct_cells`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Lookup, Row, RowKey, Section, Shape, Value};

use super::spec::{DUCT_SIZE_US, Duct, Extra, Sized};
use crate::stencil::model::us_sizes::{self, Outside};
use crate::stencil::model::word_places;
use crate::stencil::{MasterSpec, Units, number_text, put};

/// The factor of the drop scale on the shape itself.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

/// The ducts whose size label stands above their box, on the handle that moves it.
const LABEL_ABOVE: [&str; 3] = ["hvac-ductwork.branch-duct", "hvac-ductwork.straight-duct", "hvac-ductwork.vertical-duct"];
/// The row of that handle.
const LABEL_HANDLE: &str = "Row_2";

const DROPPED: [(&str, bool, f64); 3] =
    [("hvac-equipment.centrifugal-fan", true, 0.0), ("pipes-1.elbow-45", true, 180.0), ("pipes-1.elbow-90", true, -180.0)];

/// The doors and bays of Warehouse - Shipping and Receiving that drop with no height, as their specs read them (a gap in a wall band): their looks draw them by a fixed thickness (`looks.rs`).
pub(super) const NO_HEIGHT: [&str; 6] = [
    "warehouse-shipping.gate",
    "warehouse-shipping.insulated-door",
    "warehouse-shipping.loading-bay",
    "warehouse-shipping.roller-shutter",
    "warehouse-shipping.swing-door-1",
    "warehouse-shipping.swing-door-2",
];

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn points(pt: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pt / 72.0))).with_unit("PT")
}

fn length_of(text: &str) -> Cell {
    Cell::with_formula(text, None).with_unit("IN")
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A number written with every digit, so that a formula's constant is what it says (a nine-place cache never recalculates).
fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// What a master of this family holds besides the generic build.
pub(super) fn finish(spec: &MasterSpec, extra: &Extra, units: Units, shape: &mut Shape) {
    let outside = us_sizes::outside_of(spec, units);
    let one_d = spec.is_fixed_1d();
    if !one_d {
        text_cells(extra, shape);
        block_cells(extra, outside, shape);
    }
    if !extra.handles.is_empty() {
        let size = spec.size_in(units);
        let paper = spec.master_scale(units);
        let section = controls_section(extra, size, outside, |inches| paper.drawing_of(inches));
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    super::duct_figures::draw(spec, units, shape);
    if LABEL_ABOVE.contains(&spec.id) {
        label_above(shape);
    }
    if spec.id == "hvac-ductwork.branch-duct" {
        super::taper::add(shape, spec.size_in(units));
    }
    hide_data(extra.hidden_data, shape);
    if let Some(sized) = extra.sized {
        self_sized(spec.id, &sized, units, shape);
    }
    if !extra.point_types.is_empty() {
        point_types(extra.point_types, shape);
    }
    if let Some(duct) = extra.duct {
        duct_cells(&duct, units, shape);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if let Some(cell) = extra.flip_x {
        put(&mut sheet.cells, "FlipX", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
    }
    if let Some(cell) = extra.flip_y {
        put(&mut sheet.cells, "FlipY", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
    }
    if let Some((_, flip, angle)) = DROPPED.iter().find(|(id, _, _)| *id == spec.id) {
        if *flip {
            put(&mut sheet.cells, "FlipX", Cell::with_formula("TRUE", None).with_unit("BOOL"));
        }
        if *angle != 0.0 {
            put(&mut sheet.cells, "Angle", Cell::with_formula(&format!("{} deg", digits(*angle)), None).with_unit("DEG"));
        }
    }
    if NO_HEIGHT.contains(&spec.id) {
        put(&mut sheet.cells, "Height", constant("0").with_unit("IN"));
    }
}

/// Margins and alignment.
fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    let mut row = Row { ix: Some(0), ..Row::default() };
    put(&mut row.cells, "HorzAlign", constant(&extra.align.0.to_string()));
    let mut section = Section::new("Paragraph", None);
    section.append_row(Arc::new(row));
    sheet.remove_sections(|s| s.name.as_str() == "Paragraph");
    sheet.insert_section(usize::MAX, Arc::new(section));
}

/// The text block as shares of the box (ours, M6): with the margins and the alignment the spec gives ([`text_cells`]), the
/// block where the spec gives one, written as formulas so that it follows a resize, and never narrower than the words it holds (`TEXTWIDTH`, which
/// reads the master's scale).
fn block_cells(extra: &Extra, outside: Option<Outside>, shape: &mut Shape) {
    let Some([x, y, w, h]) = extra.block else { return };
    // A reading of no block places nothing: the words stay on the whole shape, or follow the handle that moves them.
    if word_places::no_block_read(&[x, y, w, h]) {
        if let Some(handle) = extra.handles.iter().find(|handle| word_places::moves_the_words(handle.tip)) {
            word_places::words_at_handle(shape, handle.row);
        }
        return;
    }
    let words = extra.handles.iter().find(|handle| word_places::moves_the_words(handle.tip) && (handle.y - y).abs() < 0.002);
    let (y, h) = outside.map_or((y, h), |outside| outside.words((y, h)));
    let (x, y) = outside.and_then(|outside| words.and_then(|handle| outside.place(handle.row))).unwrap_or((x, y));
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    for (name, text) in [
        ("TxtPinX", format!("Width*{}", digits(x))),
        ("TxtPinY", format!("Height*{}", digits(y))),
        // The block the spec gives is the empty one: words typed widen it, as the reference's measure of its text does.
        ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),Width*{})", digits(w))),
        ("TxtHeight", format!("MAX(TEXTHEIGHT(TheText,TxtWidth),Height*{})", digits(h))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(cells, name, length_of(&text));
    }
}

/// The size label above the box: the block's lower side on the upper edge and its middle over the middle of the width, and the handle that moves it at the block's middle, so that the
/// words follow a resize and a drag of the handle. The block is as high as its words, so that no resize lowers it into the box.
fn label_above(shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    put(&mut sheet.cells, "TxtHeight", length_of("TEXTHEIGHT(TheText,TxtWidth)"));
    put(&mut sheet.cells, "TxtPinX", length_of(&format!("Controls.{LABEL_HANDLE}")));
    put(&mut sheet.cells, "TxtPinY", length_of(&format!("Controls.{LABEL_HANDLE}.Y")));
    for (cell, formula) in [("X", "Width*0.5"), ("Y", "Height+TxtHeight*0.5")] {
        let addr = CellAddr::in_row("Control", None, RowKey::name(LABEL_HANDLE), cell);
        if sheet.set_cell(&addr, length_of(formula)).is_err() {
            debug_assert!(false, "no handle {LABEL_HANDLE}");
        }
    }
}

/// The formula of a handle's place on one axis: `of` is `Width` or `Height`, `share` its place, `size` the master's size on that axis in drawing units and `code`
/// its behaviour.
fn place(of: &str, share: f64, size: f64, code: u8) -> String {
    match code % 5 {
        2 => format!("{}*{FACTOR}", digits(share * size)),
        3 => format!("{of}*0.5+{}*{FACTOR}", digits((share - 0.5) * size)),
        4 => format!("{of}-{}*{FACTOR}", digits((1.0 - share) * size)),
        _ => format!("{of}*{}", digits(share)),
    }
}

/// The `Control` section (the element's name; a formula spells it `Controls`). `drawing` turns a length on the master's paper into its drawing units.
///
/// **Handles** (ours, M8): each handle the spec counts, in its row, at its place, with its two behaviour codes. What a drag does
/// was not seen: a handle moves nothing of the drawing.
fn controls_section(extra: &Extra, (w, h): (f64, f64), outside: Option<Outside>, drawing: impl Fn(f64) -> f64) -> Section {
    let mut section = Section::new("Control", None);
    for handle in extra.handles {
        let at = (handle.x, handle.y);
        let (x, y) = outside.map_or(at, |outside| outside.handle_of_words(handle.row, at, (handle.xcon, handle.ycon), extra.block));
        let x = place("Width", x, w, handle.xcon);
        let row_place = outside.and_then(|outside| outside.place(handle.row));
        let y = if handle.y_inches {
            format!("{}*{FACTOR}", digits(drawing(row_place.map_or(handle.y, |(_, y)| y))))
        } else {
            place("Height", y, h, handle.ycon)
        };
        let mut row = Row { name: Some(Arc::from(handle.row)), ..Row::default() };
        for (cell, value) in [
            ("X", length_of(&x)),
            ("Y", length_of(&y)),
            ("XDyn", length_of(&format!("Controls.{}", handle.row))),
            ("YDyn", length_of(&format!("Controls.{}.Y", handle.row))),
            ("XCon", constant(&handle.xcon.to_string())),
            ("YCon", constant(&handle.ycon.to_string())),
            ("CanGlue", constant(if handle.glue { "1" } else { "0" })),
            ("Prompt", string(handle.tip)),
        ] {
            put(&mut row.cells, cell, value);
        }
        section.append_row(Arc::new(row));
    }
    section
}

/// The width and height of a master that keeps a size of its own.
fn self_sized(id: &str, sized: &Sized, units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The US variant stands for the size its own file holds.
    let read = us_sizes::box_of(id, sized.size_mm.1 / 25.4).filter(|_| units == Units::Us);
    let size_mm = match (units, read.or(sized.us_in)) {
        (Units::Us, Some((w, h))) => (w * 25.4, h * 25.4),
        _ => sized.size_mm,
    };
    // A side that is the same on every page is the least it takes, and on a US page that is its US length.
    let least = |least: f64, metric: f64, side: f64| if read.is_some() && (least - metric).abs() < 1e-6 { side } else { least };
    let side = |row: Option<&str>, mm: f64, least: f64| {
        let asked = row.map_or_else(|| digits(mm / 25.4), |row| format!("Prop.{row}"));
        format!("GUARD(MAX({asked}*{FACTOR},{}))", digits(least / 25.4))
    };
    put(&mut sheet.cells, "Width", length_of(&side(sized.width_row, size_mm.0, least(sized.least_mm.0, sized.size_mm.0, size_mm.0))));
    put(&mut sheet.cells, "Height", length_of(&side(sized.height_row, size_mm.1, least(sized.least_mm.1, sized.size_mm.1, size_mm.1))));
}

/// `Invisible` 1 on the Shape Data rows the spec marks hidden.
fn hide_data(rows: &[&str], shape: &mut Shape) {
    if rows.is_empty() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Property") {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| rows.contains(&n)) {
                put(&mut Arc::make_mut(held).cells, "Invisible", constant("1").with_unit("BOOL"));
            }
        }
    }
}

/// The kind of each connection point (ours, M7): the rows the generic build wrote, in order. Each point holds
/// the kind the spec observed (`Type` 0 inward, 1 outward, 2 both) and its direction (`DirX`, `DirY`, the generic build's), in the shape's own
/// frame, so a turn of the shape turns its ports, and a pipe's or a duct's ends glue to them.
fn point_types(types: &[u8], shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Connection") {
        let section = Arc::make_mut(section);
        for (held, kind) in section.rows.iter_mut().zip(types) {
            put(&mut Arc::make_mut(held).cells, "Type", constant(&kind.to_string()));
        }
    }
}

/// The duct's size rows tied to its size, the bends' own rows given their unit, and its size label shown or hidden.
///
/// * **Size rows** (ours, maps-scale V5): a duct's width, depth and length rows that the tester read at the dropped size follow the
///   shape: `SETATREF(Height)` or `SETATREF(Width)`, which reads the size and, written through, sizes the shape.
/// * **The bends' rows** (M10): a labelled duct with no row that follows its size is a bend. Its width and
///   depth are meters of its own. The label counts a number with no unit as millimeters, and a duct that joins the bend counts it as inches.
/// * **Size label** (ours): a duct that shows its size has the size as its text, a field of its rows, hidden while `User.HideTB2Text` is
///   true (Show Duct Size and Hide Duct Size turn it over). A person's own words replace it. On a US page the size is in inches.
fn duct_cells(duct: &Duct, units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (row, cell) in duct.ties {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
        if sheet.set_cell(&addr, Cell::with_formula(&format!("SETATREF({cell})"), None).with_unit("MM")).is_err() {
            debug_assert!(false, "no Shape Data row {row}");
        }
    }
    if duct.label && duct.ties.is_empty() {
        for row in ["DuctWidth", "DuctDepth"] {
            let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
            let held = match sheet.lookup(&addr) {
                Lookup::Found(cell) => cell.value.as_ref().and_then(Value::number),
                Lookup::Missing | Lookup::Deleted => None,
            };
            let Some(meters) = held else {
                debug_assert!(false, "no number in Shape Data row {row}");
                continue;
            };
            let inches = number_text(meters / 0.0254);
            if sheet.set_cell(&addr, Cell::constant(Value::from_text(&inches)).with_unit("M")).is_err() {
                debug_assert!(false, "no Shape Data row {row}");
            }
        }
    }
    if duct.label {
        put(&mut sheet.cells, "HideText", Cell::with_formula("User.HideTB2Text", None).with_unit("BOOL"));
    }
    if duct.label && units == Units::Us {
        let addr = CellAddr::in_row("Field", None, RowKey::Ix(0), "Value");
        if sheet.set_cell(&addr, Cell::with_formula(DUCT_SIZE_US, None).with_unit("STR")).is_err() {
            debug_assert!(false, "no field of the size");
        }
    }
}
