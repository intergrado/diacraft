//! The finisher of the site and map stencils: what a master's shape holds besides what the generic build gives it (its outline, its connection
//! points, its dress and its catalogue rows).
//!
//! The rule (M10) is on [`hide_data`]; the text block is on [`block_cells`], the handles on [`controls_section`] and
//! the cells the stencils' rules write on [`apply`].

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Shape, ShapeList, Value};

use super::spec::{Extra, Write};
use crate::stencil::art;
use crate::stencil::build::put_row_cell;
use crate::stencil::model::us_sizes::{self, Outside};
use crate::stencil::model::word_places;
use crate::stencil::{MasterSpec, Units, number_text, put};

/// The factor of the drop scale on the shape itself.
const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";
/// How many paths of a sign's drawing are its plate and its marker.
const PLATE_PATHS: usize = 2;
/// The width of the casing of the bridge of an interchange: 13 where its road is 9.
const CASING: &str = "Sheet.5!LineWeight*13/9";
/// The masters whose words stand below the shape, centred and clear of it.
const WORDS_BELOW: [&str; 3] = ["parking-roads.road-divider", "parking-roads.sidewalk-ramp", "parking-roads-classic.sidewalk-ramp"];
/// How far the middle of those words stands below the lower edge: a length of the drawing, which follows the drop factor. It is never nearer than clear of
/// the shape, half of the text block's height less its upper margin, a length on paper ([`words_below`]).
const BELOW: &str = "474.1 mm";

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
    if !spec.is_fixed_1d() {
        text_cells(extra, shape);
        block_cells(extra, outside, shape);
    }
    if WORDS_BELOW.contains(&spec.id) {
        words_below(shape);
    }
    if !extra.handles.is_empty() {
        let size = spec.size_in(units);
        let paper = spec.master_scale(units);
        let section = controls_section(extra, size, outside, |inches| paper.drawing_of(inches));
        Arc::make_mut(&mut shape.sheet).insert_section(usize::MAX, Arc::new(section));
    }
    hide_data(extra.hidden_data, shape);
    for write in extra.writes {
        apply(write, shape);
    }
    super::parking::in_feet(spec.id, units, shape);
    super::bands::show(spec, units, shape);
    super::radii::show(spec, units, shape);
    super::strips::show(spec, units, shape);
    super::curbs::dress(spec.id, shape);
    pictogram(spec, shape);
    match spec.id {
        // A square road ends flat where a round one ends round, and so do the corner and the curves, whose bands end square.
        "road-shapes.road-square" | "road-shapes.corner" | "road-shapes.curve-1" => {
            put(&mut Arc::make_mut(&mut shape.sheet).cells, "LineCap", constant("1"))
        }
        "road-shapes.roundabout" => roundabout(spec, shape),
        "road-shapes.cloverleaf-interchange" => interchange(spec, shape),
        _ => {}
    }
    // M13: the accessible sign's fill is colour 14, so that its cut pictogram shows.
    if spec.id.ends_with(".accessible-sign") {
        put(&mut Arc::make_mut(&mut shape.sheet).cells, "FillForegnd", constant("14"));
    }
}

/// The pictogram of a sign that is a drawing of `assets/stencil-art/`, on members over the plate. The plate, the first path of the table, and the marker, which
/// has a `NoShow` of its own, follow `User.Type` and stay.
fn pictogram(spec: &MasterSpec, shape: &mut Shape) {
    if !spec.id.starts_with("points-of-interest") {
        return;
    }
    let Some(drawing) = art::of(spec.id) else { return };
    let sheet = Arc::make_mut(&mut shape.sheet);
    let hidden = |section: &Section| section.cells.get(&CellName::new("NoShow")).is_some_and(|cell| cell.formula.text().is_some());
    sheet.remove_sections(|section| section.name.as_str() == "Geometry" && section.ix != Some(0) && !hidden(section));
    for (section, ix) in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Geometry").zip(0_u32..) {
        Arc::make_mut(section).ix = Some(ix);
    }
    art::over(drawing, PLATE_PATHS, shape);
}

/// The interchange of `assets/stencil-art/`: its roads are lines as wide as the road the menu chooses, its ramps two thirds of that, and the road on the bridge
/// stands in a white casing that is wider than it by the same share at every width.
fn interchange(spec: &MasterSpec, shape: &mut Shape) {
    roads(spec, shape);
    let mut members: Vec<Arc<Shape>> = shape.children.iter().map(Arc::clone).collect();
    let is_casing =
        |member: &&mut Arc<Shape>| member.sheet.cell("LineColor").and_then(|cell| cell.formula.text()).is_some_and(|text| text.starts_with("RGB("));
    for casing in members.iter_mut().filter(is_casing) {
        let casing = Arc::make_mut(casing);
        put(&mut Arc::make_mut(&mut casing.sheet).cells, "LineWeight", length_of(CASING).with_unit("PT"));
    }
    shape.children = ShapeList::from_vec(members);
}

/// The roundabout of `assets/stencil-art/`: its arms are lines as wide as the road the menu chooses, which end flat at the edges of the box. The ring and its
/// island keep their size.
fn roundabout(spec: &MasterSpec, shape: &mut Shape) {
    put(&mut Arc::make_mut(&mut shape.sheet).cells, "LineCap", constant("1"));
    roads(spec, shape);
}

/// Puts the drawing of `spec` on members, in the place of the lines of the table. The line of the shape is the road, whose width the menu sets.
fn roads(spec: &MasterSpec, shape: &mut Shape) {
    let Some(drawing) = art::of(spec.id) else { return };
    Arc::make_mut(&mut shape.sheet).remove_sections(|section| section.name.as_str() == "Geometry");
    art::over(drawing, 0, shape);
}

/// Margins and alignment.
fn text_cells(extra: &Extra, shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, pt) in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().zip(extra.margins) {
        put(&mut sheet.cells, name, points(pt));
    }
    put(&mut sheet.cells, "VerticalAlign", constant(&extra.align.1.to_string()));
    let mut row = Row { ix: Some(0), ..Row::default() };
    put_row_cell(&mut row, "HorzAlign", constant(&extra.align.0.to_string()));
    let mut section = Section::new("Paragraph", None);
    section.append_row(Arc::new(row));
    sheet.remove_sections(|s| s.name.as_str() == "Paragraph");
    sheet.insert_section(usize::MAX, Arc::new(section));
}

/// The text block as shares of the box (ours, M6): with the margins and the alignment the spec gives ([`text_cells`]), the
/// block where the spec gives one, written as formulas so that it follows a resize, and never narrower than the words it holds (`TEXTWIDTH`).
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
        // The block the spec gives is the empty one: words typed widen it.
        ("TxtWidth", format!("MAX(TEXTWIDTH(TheText),Width*{})", digits(w))),
        ("TxtHeight", format!("MAX(TEXTHEIGHT(TheText,TxtWidth),Height*{})", digits(h))),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned()),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned()),
    ] {
        put(cells, name, length_of(&text));
    }
}

/// Puts the words of `shape` below it, under the middle of its width: the larger of the two distances of [`BELOW`].
fn words_below(shape: &mut Shape) {
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    let clear = "TEXTHEIGHT(TheText,TxtWidth)*0.5-TopMargin*ThePage!DrawingScale/ThePage!PageScale";
    put(cells, "TxtPinX", length_of("Width*0.5"));
    put(cells, "TxtPinY", length_of(&format!("-MAX({BELOW}*{FACTOR},{clear})")));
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
/// **Handles** (ours, M8): each handle the spec counts, in its row, at its place, with its two behaviour codes. Its place is a share
/// of the box for codes 0, 1, 5 and 6 and a length from the edge the code names otherwise, in the master's drawing units times the drop factor.
/// What a drag does was not seen: a handle moves nothing of the drawing, except a road's width handle (
/// `hooks::road_width`) and the handle of a radial strip, which gives the number of its stalls (`strips`).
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
            put_row_cell(&mut row, cell, value);
        }
        section.append_row(Arc::new(row));
    }
    section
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
                put_row_cell(Arc::make_mut(held), "Invisible", constant("1").with_unit("BOOL"));
            }
        }
    }
}

/// The unit a written cell shows: none for a tick, a colour or a count, inches for a length the build settles.
fn unit_of(write: &Write) -> Option<&'static str> {
    match (write.section, write.cell) {
        ("Actions", _)
        | ("Control", "XCon" | "YCon")
        | ("", "LineColor" | "FillForegnd" | "FillBkgnd" | "FillPattern" | "HideText" | "LinePattern" | "LineCap") => None,
        // A Shape Data length shows millimetres, as its spec writes it.
        ("Property", "Value") => write.formula.contains(" mm").then_some("MM"),
        _ => Some("IN"),
    }
}

/// One cell the stencils' rules write (ours). A row the master does not hold is a fault of the tables, which the family's tests
/// catch. The rules write a road's width from the page's base width and its menu, a smart road's class, a parking
/// strip's size from its stall data, the colours the spec records where they are not the defaults, and the menu's ticks that
/// follow the cell an item chooses.
fn apply(write: &Write, shape: &mut Shape) {
    let cell = Cell::with_formula(write.formula, None);
    let cell = match unit_of(write) {
        Some(unit) => cell.with_unit(unit),
        None => cell,
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    if write.section.is_empty() {
        put(&mut sheet.cells, write.cell, cell);
        return;
    }
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == write.section) {
        let section = Arc::make_mut(section);
        for held in section.rows.iter_mut() {
            if held.name.as_deref().is_some_and(|n| n.eq_ignore_ascii_case(write.row)) {
                put_row_cell(Arc::make_mut(held), write.cell, cell);
                return;
            }
        }
    }
}
