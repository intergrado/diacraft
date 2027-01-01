//! The colors of a shape and the place and the size of its name as a BPMN file has them (items 4 and 5), and which shape of a figure has them: the body that draws its
//! outline and the member that holds its name. The export reads them from the same shapes.
//!
//! A color is the shape's own. A fill goes on the body. A line color goes on every shape of the figure but the one that holds its name, as a line color given to a group does, so that a double
//! ring and an inner border are of one color. The lanes of a pool that the file fills let the fill show, but a lane that the file fills too.

use diacraft_bpmn::model::{Frame, Link, Look, Node, Pool};
use diacraft_doc::{Cell, CellAddr, Document, Member, Owner, RowKey, ShapeRef, SheetRef, Value};

use super::name_box::{self, NameBox, is_near};
use super::placeless::{self, Placeless};
use super::user_rows;
use crate::draw::{Reader, block_on_page, first_char_row, first_section_paints, shape_mut, words_holder, words_shown};
use crate::graphpage::cells::{PER_INCH, points};
use crate::stencil::{length, plain};

/// The cells of a text block that a box of a label sets.
const BLOCK_SIZE: [&str; 2] = ["TxtWidth", "TxtHeight"];

/// How far two sizes of a text are apart at most to be the same, in inches: a hundredth of a point.
const SAME_SIZE: f64 = 0.01 / PER_INCH;

/// How far the bounds of a name are apart at most from those that a save of its block would give, to be the same, in units of the diagram: a thousandth, what a file says.
const SAME_BOUNDS: f64 = 1e-3;

/// What the file says of how one shape looks.
#[derive(Debug)]
pub(super) struct Dress {
    /// The `ID` of the shape on its page.
    shape: u32,
    look: Look,
    /// Where the file puts the box of the name.
    label: Option<Frame>,
    /// Whether that box cannot be meant, so that the name stays where the master has it.
    is_left: bool,
    /// How the name comes to stand under the figure where the file gives it no place.
    under: Option<Placeless>,
    /// How large the text of the name is, in inches.
    size: Option<f64>,
    /// Whether the shape is a connector, which has no fill.
    is_line: bool,
    /// Whether the shape is a lane that the fill of its pool shows through.
    is_see_through: bool,
}

/// A cell to write on the shape at a place.
type Write = (ShapeRef, CellAddr, Cell);

impl Dress {
    fn new(shape: u32, look: Look, label: Option<Frame>, size: Option<f64>) -> Dress {
        Dress { shape, look, label, size, is_left: false, under: None, is_line: false, is_see_through: false }
    }

    /// Whether the file says nothing of the shape.
    fn is_empty(&self) -> bool {
        self.look == Look::default() && self.label.is_none() && self.size.is_none() && self.under.is_none() && !self.is_see_through
    }
}

/// What the file says of the looks of `pool`, whose frame and lanes are `frame` and `lanes`.
pub(super) fn of_pool(pool: &Pool, frame: u32, lanes: &[u32], dresses: &mut Vec<Dress>) {
    dresses.extend(Some(Dress::new(frame, pool.look, None, pool.text_size)).filter(|dress| !dress.is_empty()));
    for (lane, id) in pool.lanes.iter().zip(lanes) {
        let mut dress = Dress::new(*id, lane.look, None, lane.text_size);
        dress.is_see_through = pool.look.fill.is_some() && lane.look.fill.is_none();
        dresses.extend(Some(dress).filter(|dress| !dress.is_empty()));
    }
}

/// What the file says of the looks of `node`, whose shape is `id`.
pub(super) fn of_node(node: &Node, id: u32, dresses: &mut Vec<Dress>) {
    let mut dress = Dress::new(id, node.look, node.label_place, node.text_size);
    dress.is_left = node.is_label_left;
    dress.under = Placeless::of(&node.kind);
    dresses.extend(Some(dress).filter(|dress| !dress.is_empty()));
}

/// What the file says of the looks of `link`, whose connector is `id`. A path that DiaCraft routes places its own text.
pub(super) fn of_link(link: &Link, id: u32, dresses: &mut Vec<Dress>) {
    let label = link.label_place.filter(|_| !link.path.is_empty());
    let mut dress = Dress::new(id, link.look, label, link.text_size);
    dress.is_line = true;
    dresses.extend(Some(dress).filter(|dress| !dress.is_empty()));
}

/// The member of a figure of several that draws its outline: the first that draws a section, else the shape itself.
pub(super) fn body(reader: &Reader<'_>, at: &ShapeRef) -> ShapeRef {
    if first_section_paints(reader, at).is_some() {
        return at.clone();
    }
    let drawn = members(reader, at).into_iter().find(|member| first_section_paints(reader, member).is_some());
    drawn.unwrap_or_else(|| at.clone())
}

/// The shape that holds the words of the shape at `at`: the one rule of `draw::words_holder`.
pub(super) fn holder(reader: &Reader<'_>, at: &ShapeRef) -> ShapeRef {
    words_holder(reader, at)
}

/// The members of the shape at `at` that the shape holds, in order.
fn members(reader: &Reader<'_>, at: &ShapeRef) -> Vec<ShapeRef> {
    let members = reader.resolver().effective_members(at).unwrap_or_default();
    members.into_iter().filter_map(|member| if let Member::Local(at) = member { Some(at) } else { None }).collect()
}

/// Puts the colors, the label boxes and the text sizes of `dresses` on the shapes of the page `page`, whose values are worked out. `unit` is one unit of the diagram in inches: a box within it
/// of the block that the master has sets nothing. → the cells it wrote.
pub(super) fn apply(doc: &mut Document, page: u32, dresses: &[Dress], unit: f64) -> Vec<(SheetRef, CellAddr)> {
    // The colors and the sizes go first: the box of a name goes by the size of its letters.
    let mut written = write(doc, page, dresses, |reader, at, dress, writes| {
        fill(reader, at, dress, writes);
        line(reader, at, dress, writes);
        text(reader, at, dress, writes);
    });
    written.extend(write(doc, page, dresses, |reader, at, dress, writes| label(reader, at, dress, unit, writes)));
    written
}

/// Writes what `made` asks of the shape of each of `dresses` on the page `page`. → the cells it wrote.
fn write(
    doc: &mut Document,
    page: u32,
    dresses: &[Dress],
    made: impl Fn(&Reader<'_>, &ShapeRef, &Dress, &mut Vec<Write>),
) -> Vec<(SheetRef, CellAddr)> {
    let mut writes = Vec::new();
    {
        let reader = Reader::new(doc);
        for dress in dresses {
            let Some(at) = doc.find_shape(Owner::Page(page), dress.shape) else { continue };
            made(&reader, &at, dress, &mut writes);
        }
    }
    let mut written = Vec::new();
    for (at, addr, cell) in writes {
        if let Some(shape) = shape_mut(doc, page, &at.path) {
            // A sheet of an import takes every cell.
            if std::sync::Arc::make_mut(&mut shape.sheet).set_cell(&addr, cell).is_ok() {
                written.push((SheetRef::Shape(at), addr));
            }
        }
    }
    written
}

fn fill(reader: &Reader<'_>, at: &ShapeRef, dress: &Dress, writes: &mut Vec<Write>) {
    if dress.is_see_through {
        writes.push((at.clone(), CellAddr::direct("FillPattern"), plain(0.0)));
    }
    let Some(rgb) = dress.look.fill.filter(|_| !dress.is_line) else { return };
    let body = body(reader, at);
    show(reader, &body, "FillPattern", "FillGradientEnabled", writes);
    writes.push((body, CellAddr::direct("FillForegnd"), color(rgb)));
}

fn line(reader: &Reader<'_>, at: &ShapeRef, dress: &Dress, writes: &mut Vec<Write>) {
    let Some(rgb) = dress.look.line else { return };
    let body = if dress.is_line { at.clone() } else { body(reader, at) };
    show(reader, &body, "LinePattern", "LineGradientEnabled", writes);
    let mut targets = vec![at.clone()];
    if !dress.is_line {
        let named = holder(reader, at);
        targets.extend(members(reader, at).into_iter().filter(|member| *member != named));
    }
    writes.extend(targets.into_iter().map(|target| (target, CellAddr::direct("LineColor"), color(rgb))));
}

/// Makes the body at `at` draw what a color is given to: with a pattern, and without the gradient that would hide the color.
fn show(reader: &Reader<'_>, at: &ShapeRef, pattern: &str, gradient: &str, writes: &mut Vec<Write>) {
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_set(&sheet, &CellAddr::direct(pattern)) && reader.number(&sheet, pattern) == 0.0 {
        writes.push((at.clone(), CellAddr::direct(pattern), plain(1.0)));
    }
    if reader.number(&sheet, gradient) != 0.0 {
        writes.push((at.clone(), CellAddr::direct(gradient), plain(0.0)));
    }
}

/// The color and the size of the words of the shape at `at`.
fn text(reader: &Reader<'_>, at: &ShapeRef, dress: &Dress, writes: &mut Vec<Write>) {
    if dress.look.text.is_none() && dress.size.is_none() {
        return;
    }
    let held = holder(reader, at);
    let row = first_char_row(reader, &held);
    let [painted, sized] = ["Color", "Size"].map(|name| CellAddr::in_row("Character", None, RowKey::Ix(row), name));
    let now = reader.addr_number(&SheetRef::Shape(held.clone()), &sized);
    // A size that the master has already is no setting of the shape.
    let size = dress.size.filter(|size| (size - now).abs() > SAME_SIZE);
    writes.extend(dress.look.text.map(|rgb| (held.clone(), painted, color(rgb))));
    writes.extend(size.map(|size| (held, sized, points(size * PER_INCH))));
}

/// Puts the block of the name of the shape at `at` where `dress` has its label, the box of the words on the page, unless the block that stands there now is within `unit` of the one the box asks
/// for. The block of a connector is as wide as the words are: a box of their size sets its place alone. The bounds are kept where a save of the block would give others.
fn label(reader: &Reader<'_>, at: &ShapeRef, dress: &Dress, unit: f64, writes: &mut Vec<Write>) {
    let held = holder(reader, at);
    if !words_shown(reader, &held) {
        return;
    }
    if let Some(how) = dress.under.filter(|_| dress.label.is_none() || dress.is_left) {
        placeless::place(reader, &held, how, dress.is_left, unit, writes);
    }
    let Some(wanted) = &dress.label else { return };
    if dress.is_left {
        keep_row(reader, at, wanted, true, unit, writes);
        return;
    }
    let names = NameBox::of(reader.doc(), &held);
    if dress.is_line && names.as_ref().is_some_and(|names| is_of_the_words(reader, names, &held, wanted.size, unit)) {
        place(reader, &held, wanted.centre, writes);
        return;
    }
    let under = !dress.is_line && name_box::stands_under(reader, at, wanted);
    let block = names.as_ref().map_or(*wanted, |names| names.block(wanted, under));
    let is_left = !dress.is_line && is_near(block_on_page(reader, &held), &block, unit);
    if !is_left {
        place(reader, &held, block.centre, writes);
        let (width, height) = block.size;
        let mut cells: Vec<(&str, Cell)> = BLOCK_SIZE.into_iter().zip([length(width), length(height)]).collect();
        cells.extend([("TxtLocPinX", half("TxtWidth", width)), ("TxtLocPinY", half("TxtHeight", height))]);
        writes.extend(cells.into_iter().map(|(name, cell)| (held.clone(), CellAddr::direct(name), cell)));
    }
    let Some(names) = &names else { return };
    let written = if is_left { block_on_page(reader, &held) } else { name_box::corners_of(&block) };
    keep(reader, at, wanted, names.words_in(written), unit, writes);
}

/// Puts the pin of the block of the shape at `at` at `on_page`.
fn place(reader: &Reader<'_>, at: &ShapeRef, on_page: (f64, f64), writes: &mut Vec<Write>) {
    let Some((x, y)) = local(reader, at, on_page) else { return };
    writes.extend([("TxtPinX", length(x)), ("TxtPinY", length(y))].map(|(name, cell)| (at.clone(), CellAddr::direct(name), cell)));
}

/// Keeps `wanted`, the bounds of the file, on the figure at `at` when a save of its name, whose words have the box round `saved`, would give others.
fn keep(reader: &Reader<'_>, at: &ShapeRef, wanted: &Frame, saved: [(f64, f64); 4], unit: f64, writes: &mut Vec<Write>) {
    if !is_near(saved, wanted, unit * SAME_BOUNDS) {
        keep_row(reader, at, wanted, false, unit, writes);
    }
}

/// Keeps `wanted`, the bounds of the file, on the figure at `at`: from the figure's own corner, in units of the diagram. `is_left` says that the name was not put at them.
fn keep_row(reader: &Reader<'_>, at: &ShapeRef, wanted: &Frame, is_left: bool, unit: f64, writes: &mut Vec<Write>) {
    let [low, _] = name_box::round(name_box::corners_of(wanted));
    let (corner_x, corner_y) = name_box::corner_of(reader, at);
    let (width, height) = wanted.size;
    let numbers = [low.0 - corner_x, corner_y - (low.1 + height), width, height].map(|number| number / unit);
    let (addr, cell) = user_rows::label_box_row(numbers, is_left);
    writes.push((at.clone(), addr, cell));
}

/// Whether the words of the shape at `at` are of `size` within `unit`, with no line of them broken.
fn is_of_the_words(reader: &Reader<'_>, names: &NameBox, at: &ShapeRef, size: (f64, f64), unit: f64) -> bool {
    let words = names.unbroken(reader, at);
    words.is_some_and(|words| (words.0 - size.0).abs() <= unit && (words.1 - size.1).abs() <= unit)
}

/// Half of the cell `of`, whose value is `whole`.
fn half(of: &str, whole: f64) -> Cell {
    Cell::with_formula(&format!("{of}*0.5"), length(whole / 2.0).value)
}

/// The point `on_page` in the frame of the shape at `at`. `None` for a frame with no area.
fn local(reader: &Reader<'_>, at: &ShapeRef, on_page: (f64, f64)) -> Option<(f64, f64)> {
    let origin = reader.to_page(at, (0.0, 0.0));
    let (across, up) = (reader.to_page(at, (1.0, 0.0)), reader.to_page(at, (0.0, 1.0)));
    let (ex, ey) = ((across.0 - origin.0, across.1 - origin.1), (up.0 - origin.0, up.1 - origin.1));
    let area = ex.0 * ey.1 - ex.1 * ey.0;
    if !area.is_finite() || area.abs() < 1.0e-12 {
        return None;
    }
    let (dx, dy) = (on_page.0 - origin.0, on_page.1 - origin.1);
    Some(((dx * ey.1 - dy * ey.0) / area, (ex.0 * dy - ex.1 * dx) / area))
}

/// The color `rgb` as a cell holds it.
fn color([red, green, blue]: [u8; 3]) -> Cell {
    Cell::constant(Value::from_text(&format!("#{red:02x}{green:02x}{blue:02x}")))
}
