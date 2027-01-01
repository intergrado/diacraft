//! The finisher of the Building Plan stencils: what a master's shape holds besides what the generic build gives it (its outline, its connection
//! points, its dress and its catalogue rows).
//!
//! The rules are (M10), (M11: a menu item that mirrors the drawing turns a `User` cell over, which
//! `FlipX` or `FlipY` reads) and (item 7: a stair, a lift or the L-shaped countertop sizes itself from its Shape
//! Data, and a drop never writes over it); the text block is on [`block_cells`] and the handles on [`controls_section`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, Shape, Sheet, Value};

use super::door_handles;
use super::spec::{Extra, Handle, Sized};
use crate::stencil::build::put_shape_cell;
use crate::stencil::model::us_sizes::{self, Outside};
use crate::stencil::model::word_places;
use crate::stencil::{MasterSpec, Units, art, number_text, put};

/// The factor of the drop scale on the shape itself.
pub(super) const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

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
pub(super) fn digits(n: f64) -> String {
    let text = format!("{n}");
    if text.contains('e') { number_text(n) } else { text }
}

/// What a master of this family holds besides the generic build.
pub(super) fn finish(spec: &MasterSpec, extra: &Extra, units: Units, shape: &mut Shape) {
    let outside = us_sizes::outside_of(spec, units);
    let eight_point = eight_point_us(spec, units);
    if eight_point {
        put_shape_cell(shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"), points(8.0));
    }
    let one_d = spec.is_fixed_1d();
    let size = spec.size_in(units);
    let word_place = word_place(spec, extra, units, size.1);
    if !one_d {
        text_cells(extra, shape);
        block_cells(extra, size, outside, word_place, eight_point, shape);
    }
    if !extra.handles.is_empty() {
        let section = controls_section(extra, spec, units, outside, word_place);
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    hide_data(extra.hidden_data, shape);
    if let Some(sized) = extra.sized {
        self_sized(spec.id, &sized, units, shape);
    }
    if extra.measure {
        if let Some(drawing) = art::of(spec.id) {
            super::evidence::picture(drawing, shape);
        }
        super::evidence::finish(shape);
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    if let Some(cell) = extra.flip_x {
        put(&mut sheet.cells, "FlipX", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
    }
    if let Some(cell) = extra.flip_y {
        put(&mut sheet.cells, "FlipY", Cell::with_formula(&format!("User.{cell}"), None).with_unit("BOOL"));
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

/// The y share where the handle of the words stands in the metric form of a master whose US handles were read: the half a line, below the box or above it.
fn word_place(spec: &MasterSpec, extra: &Extra, units: Units, height: f64) -> Option<(&'static str, f64)> {
    if units != Units::Metric || !us_sizes::has_handle_places(spec.id) {
        return None;
    }
    let [_, y, _, _] = extra.block?;
    if (0.0..=1.0).contains(&y) {
        return None;
    }
    let handle = extra.handles.iter().find(|handle| word_places::moves_the_words(handle.tip) && (handle.y - y).abs() < 0.002)?;
    let pt = spec.dress()?.chars.first()?.size_pt;
    let [_, _, top, bottom] = extra.margins;
    let line = (1.2 * pt + top + bottom) / 72.0;
    let drawn = spec.master_scale(units).denominator();
    let paper = height / drawn;
    if paper <= 0.0 {
        return None;
    }
    let half = (line / 2.0) / paper;
    Some((handle.row, if y < 0.0 { -half } else { 1.0 + half }))
}

/// Whether the master is a wall whose US form bends at a radius of 10 ft, whatever place was read of its handle on the drop.
fn us_wall(spec: &MasterSpec, units: Units) -> bool {
    units == Units::Us
        && matches!(
            spec.id,
            "walls-shell-structure.wall"
                | "walls-shell-structure.exterior-wall"
                | "walls-shell-structure.curved-wall"
                | "walls-doors-windows.wall"
                | "walls-doors-windows.curved-wall"
        )
}

/// The radius a bend handle stands for: 10 ft in the US form of the walls, else the one of the wall's data, but 4,000 mm for the Wall of Walls, Doors and Windows, whose handle was read at that
/// radius while its data says 3 m.
fn arc_radius(spec: &MasterSpec, units: Units) -> String {
    if us_wall(spec, units) {
        format!("120*{FACTOR}")
    } else if spec.id == "walls-doors-windows.wall" {
        format!("{}*{FACTOR}", digits(4000.0 / 25.4))
    } else {
        format!("Prop.Radius*{FACTOR}")
    }
}

/// The masters of Walls, Shell and Structure whose US form has letters of 8 points; the others keep theirs.
fn eight_point_us(spec: &MasterSpec, units: Units) -> bool {
    units == Units::Us
        && spec.id.starts_with("walls-shell-structure.")
        && !matches!(
            spec.id,
            "walls-shell-structure.controller-dimension"
                | "walls-shell-structure.door-schedule"
                | "walls-shell-structure.grid-line"
                | "walls-shell-structure.grid-origin"
                | "walls-shell-structure.l-room"
                | "walls-shell-structure.l-space"
                | "walls-shell-structure.room"
                | "walls-shell-structure.room-measurements"
                | "walls-shell-structure.slab"
                | "walls-shell-structure.space"
                | "walls-shell-structure.t-room"
                | "walls-shell-structure.t-space"
                | "walls-shell-structure.window-schedule"
        )
}

/// The text block as shares of the box (ours, M6): with the margins and the alignment the spec gives ([`text_cells`]), the
/// block where the spec gives one, written as formulas so that it follows a resize, and never narrower than the words it holds (`TEXTWIDTH`, which
/// reads the master's scale).
fn block_cells(
    extra: &Extra,
    (mw, mh): (f64, f64),
    outside: Option<Outside>,
    word_place: Option<(&'static str, f64)>,
    eight_point: bool,
    shape: &mut Shape,
) {
    let Some([x, y, w, h]) = extra.block else { return };
    // A reading of no block places nothing: the words stay on the whole shape, or follow the handle that moves them.
    if word_places::no_block_read(&[x, y, w, h]) {
        if let Some(handle) = extra.handles.iter().find(|handle| word_places::moves_the_words(handle.tip)) {
            word_places::words_at_handle(shape, handle.row);
        }
        return;
    }
    let words = extra.handles.iter().find(|handle| word_places::moves_the_words(handle.tip) && (handle.y - y).abs() < 0.002);
    let placed = words.and_then(|handle| {
        let row = outside.and_then(|outside| outside.place(handle.row));
        let exact = word_place.filter(|&(held, _)| held == handle.row).map(|(_, y)| (handle.x, y));
        row.or(exact).map(|(px, py)| (place("Width", px, mw, handle.xcon), place("Height", py, mh, handle.ycon)))
    });
    let (y, h) = if eight_point { (y, h) } else { outside.map_or((y, h), |outside| outside.words((y, h))) };
    // Eight-point letters keep their words half a line past the box, whatever their size; the others stand at the handle or at their share.
    let (x, pin_y) = if eight_point {
        let pin = if y > 1.0 { "Height+TxtHeight*0.5" } else { "TxtHeight*-0.5" };
        // Across the box the words go with their handle.
        (placed.map_or_else(|| format!("Width*{}", digits(x)), |(x, _)| x), pin.to_owned())
    } else {
        placed.unwrap_or_else(|| (format!("Width*{}", digits(x)), format!("Height*{}", digits(y))))
    };
    let height =
        if eight_point { "TEXTHEIGHT(TheText,TxtWidth)".to_owned() } else { format!("MAX(TEXTHEIGHT(TheText,TxtWidth),Height*{})", digits(h)) };
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    for (name, text) in [
        ("TxtPinX", x),
        ("TxtPinY", pin_y),
        // The block the spec gives is the empty one: words typed widen it, as the reference's measure of its text does (a block of a thousandth of an inch would put one letter on a line).
        ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),Width*{})", digits(w))),
        ("TxtHeight", height),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(cells, name, length_of(&text));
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

/// The `Control` section (the element's name; a formula spells it `Controls`).
///
/// **Handles** (ours, M8): each handle the spec counts, in its row, at its place, with its two behaviour codes. Its place is a share
/// of the box for codes 0, 1, 5 and 6 and a length from the edge the code names otherwise, in the master's drawing units times
/// the drop factor. The second handle of a door and the bend of a wall go by formulas of the shape's size. What a drag does was
/// not seen: a handle moves nothing of the drawing.
fn controls_section(extra: &Extra, spec: &MasterSpec, units: Units, outside: Option<Outside>, word_place: Option<(&'static str, f64)>) -> Section {
    let mut section = Section::new("Control", None);
    for handle in extra.handles {
        let (x, y) =
            door_handles::places(spec.id, handle.row, units).unwrap_or_else(|| handle_places(handle, extra, spec, units, outside, word_place));
        section.append_row(Arc::new(control_row(handle, &x, &y)));
    }
    section
}

/// The formulas of `X` and `Y` of a handle that stands by its row: at the share of the box the spec gives, or at the place read of it on a US page, or at the bend of a wall.
fn handle_places(
    handle: &Handle,
    extra: &Extra,
    spec: &MasterSpec,
    units: Units,
    outside: Option<Outside>,
    word_place: Option<(&'static str, f64)>,
) -> (String, String) {
    let (w, h) = spec.size_in(units);
    let at = (handle.x, handle.y);
    let (x, y) = outside.map_or(at, |outside| outside.handle_of_words(handle.row, at, (handle.xcon, handle.ycon), extra.block));
    let x = place("Width", x, w, handle.xcon);
    let row_place = outside.and_then(|outside| outside.place(handle.row));
    let word_y = word_place.filter(|&(row, _)| row == handle.row).map(|(_, y)| y);
    let y = if handle.y_inches {
        format!("{}*{FACTOR}", digits(spec.master_scale(units).drawing_of(row_place.map_or(handle.y, |(_, y)| y))))
    } else if handle.tip == "Drag to change radius." && (row_place.is_none() || us_wall(spec, units)) {
        let radius = arc_radius(spec, units);
        format!("{radius}-SQRT(MAX(0,({radius})*({radius})-(Width*0.5)*(Width*0.5)))")
    } else if let Some(word_y) = word_y.filter(|_| row_place.is_none()) {
        place("Height", word_y, h, handle.ycon)
    } else {
        place("Height", y, h, handle.ycon)
    };
    (x, y)
}

/// The `Control` row of a handle at the places `x` and `y`.
fn control_row(handle: &Handle, x: &str, y: &str) -> Row {
    let mut row = Row { name: Some(Arc::from(handle.row)), ..Row::default() };
    for (cell, value) in [
        ("X", length_of(x)),
        ("Y", length_of(y)),
        ("XDyn", length_of(&format!("Controls.{}", handle.row))),
        ("YDyn", length_of(&format!("Controls.{}.Y", handle.row))),
        ("XCon", constant(&handle.xcon.to_string())),
        ("YCon", constant(&handle.ycon.to_string())),
        ("CanGlue", constant(if handle.glue { "1" } else { "0" })),
        ("Prompt", string(handle.tip)),
    ] {
        put(&mut row.cells, cell, value);
    }
    row
}

/// A length of `mm` millimetres as a cell that shows millimetres.
fn millimetres(mm: f64) -> Cell {
    Cell::constant(Value::from_number(mm / 25.4).unwrap_or_else(|| Value::from_text("0"))).with_unit("MM")
}

/// The width and height of a master sized by its data, and the rows' defaults as lengths.
fn self_sized(id: &str, sized: &Sized, units: Units, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The US variant stands for the size its own file holds (a public sample's).
    let read = us_sizes::box_of(id, sized.size_mm.1 / 25.4).filter(|_| units == Units::Us);
    let size_mm = match (units, read.or(sized.us_in)) {
        (Units::Us, Some((w, h))) => (w * 25.4, h * 25.4),
        _ => sized.size_mm,
    };
    // A side that is the same on every page is the least it takes, and on a US page that is its US length.
    let least = |least: f64, metric: f64, side: f64| if read.is_some() && (least - metric).abs() < 1e-6 { side } else { least };
    let rows = [(sized.width_row, size_mm.0)].into_iter().chain(sized.height_row.map(|row| (row, size_mm.1)));
    for (row, mm) in rows {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
        if sheet.set_cell(&addr, millimetres(mm)).is_err() {
            debug_assert!(false, "no Shape Data row {row}");
        }
    }
    if id.ends_with(".multi-urinal") {
        length_by_count(sized.height_row, size_mm.1, sheet);
    }
    let side = |row: Option<&str>, mm: f64, least: f64| {
        let asked = row.map_or_else(|| digits(mm / 25.4), |row| format!("Prop.{row}"));
        let least = digits(least / 25.4);
        if sized.least_on_data { format!("GUARD(MAX({asked},{least})*{FACTOR})") } else { format!("GUARD(MAX({asked}*{FACTOR},{least}))") }
    };
    put(&mut sheet.cells, "Width", length_of(&side(Some(sized.width_row), size_mm.0, least(sized.least_mm.0, sized.size_mm.0, size_mm.0))));
    put(&mut sheet.cells, "Height", length_of(&side(sized.height_row, size_mm.1, least(sized.least_mm.1, sized.size_mm.1, size_mm.1))));
}

/// The length of Multi urinal's row follows its number of urinals: six make the length of `length_mm`, and each takes a sixth of it.
fn length_by_count(row: Option<&str>, length_mm: f64, sheet: &mut Sheet) {
    let Some(row) = row else { return };
    let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Value");
    let cell = Cell::with_formula(&format!("Prop.UrinalCount*{} mm", digits(length_mm / 6.0)), None).with_unit("MM");
    if sheet.set_cell(&addr, cell).is_err() {
        debug_assert!(false, "no Shape Data row {row}");
    }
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
