//! The edits of a line by the commands of the program, and where its outline stands after them: in the session, in the file, and in the file as another program reads it.

use diacraft_doc::{Document, Shape};
use diacraft_odg::{Limits, read};
use diacraft_testkit::drawn_outline::DrawnOutline;
use diacraft_testkit::edited_file::EditedFile;
use serde_json::{Value, json};

use super::drawing::{Drawing, page};
use super::without_ours::as_another_program_reads;

/// The styles of the lines: a plain one, one with an arrow, and one that names a fill.
const STYLES: &str = concat!(
    r##"<style:style style:name="plain" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000"/></style:style>"##,
    r##"<style:style style:name="arrow" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#0000c0" draw:marker-end="Arrow" draw:marker-end-width="0.4cm"/></style:style>"##,
    r##"<style:style style:name="filled" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ffe080" draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000"/></style:style>"##,
);

const MARKER: &str = r#"<draw:marker draw:name="Arrow" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#;

/// The ends of the line of most cases, 8 cm to the right and 5 cm down.
pub const ENDS: &str = r#"svg:x1="3cm" svg:y1="3cm" svg:x2="11cm" svg:y2="8cm""#;

/// The height of the page, in centimetres.
pub const HEIGHT: f64 = 29.7;

/// How far an outline may be from another and still stand where it does, in centimetres.
pub const NEAR: f64 = 0.01;

/// An edit of a shape by the commands of the program.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edit {
    /// A point is added at the middle of the line, (7, 5.5).
    Add,
    /// The point of the row (from 1) goes to a place.
    Move(u32, f64, f64),
    /// The segment to the row 2 is bent through (8, 4).
    Bend,
    /// A line is drawn on from its end to (14, 3).
    DrawOn,
    Close,
    /// It is moved 1 cm to the right and 2 cm down.
    Shift,
    /// It is turned 30 degrees.
    Turn,
    /// It is mirrored from left to right.
    Flip,
    /// It is put into a group with the shape called `r`.
    Group,
    /// It is given words.
    Words,
    /// A cell of its sheet is given a formula.
    Cell(&'static str, &'static str),
    /// The page is given the scale 1:20: the shapes keep their lengths, and the paper shows them that much smaller. The edits after it are at the same places of the drawing.
    Scale,
    /// The drawing is saved.
    Save,
    /// The last edits are undone, as many as the number says.
    Undo(usize),
}

impl Edit {
    /// The commands of the edit of the shape `id`. A command counts on the paper, which shows the drawing at the scale of the page.
    fn commands(self, doc: &Document, id: u32) -> Vec<(&'static str, Value)> {
        let scale = on_paper(doc);
        let at = |x: f64, y: f64| (at(x, y).0 * scale, at(x, y).1 * scale);
        let to = |name: &'static str, row: u32, (x, y): (f64, f64)| vec![(name, json!({ "id": id, "section": 0, "row": row, "x": x, "y": y }))];
        match self {
            Edit::Add => {
                let (x, y) = at(7.0, 5.5);
                vec![("shape.vertex_add", json!({ "id": id, "x": x, "y": y, "reach": 1 }))]
            }
            Edit::Move(row, x, y) => to("shape.vertex_move", row, at(x, y)),
            Edit::Bend => to("shape.segment_bend", 2, at(8.0, 4.0)),
            Edit::DrawOn => {
                let (from, end) = (at(11.0, 8.0), at(14.0, 3.0));
                vec![("shape.draw", json!({ "page": 0, "tool": "line", "points": [[from.0, from.1], [end.0, end.1]], "continue": id }))]
            }
            Edit::Close => vec![("shape.close", json!({ "id": id }))],
            Edit::Shift => vec![("shape.move_by", json!({ "ids": [id], "dx": scale / 2.54, "dy": -2.0 * scale / 2.54 }))],
            Edit::Turn => vec![("shape.rotate", json!({ "ids": [id], "by": 30 }))],
            Edit::Flip => vec![("shape.flip", json!({ "ids": [id], "axis": "horizontal" }))],
            Edit::Group => vec![("shape.group", json!({ "ids": [named(doc, "r").id, id] }))],
            Edit::Words => vec![("shape.set_text", json!({ "id": id, "text": "A word" }))],
            Edit::Cell(cell, formula) => vec![("sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }))],
            Edit::Scale => vec![("page.scale", json!({ "paper": 1, "paper_unit": "cm", "drawing": 20, "drawing_unit": "cm" }))],
            Edit::Save => vec![("file.save", json!({}))],
            Edit::Undo(times) => vec![("edit.undo", json!({})); times],
        }
    }
}

/// How long the paper of the first page shows a length of the drawing.
fn on_paper(doc: &Document) -> f64 {
    let length = |cell: &str| page(doc, 0).sheet.cell(cell).and_then(|cell| cell.value.as_ref()?.number());
    length("PageScale").zip(length("DrawingScale")).map_or(1.0, |(paper, drawing)| paper / drawing)
}

/// The drawing whose one page holds `shapes`.
pub fn drawing(shapes: &str) -> Drawing {
    Drawing::a4().common(MARKER).auto(STYLES).page(shapes)
}

/// A line of the style `style` called `l`, with the attributes `more` and what it holds.
pub fn line(style: &str, more: &str, holds: &str) -> String {
    format!(r#"<draw:line draw:style-name="{style}" draw:name="l" {more}>{holds}</draw:line>"#)
}

/// The point `x` cm from the left edge of the page and `y` cm down from its top, as the commands count.
pub fn at(x: f64, y: f64) -> (f64, f64) {
    (x / 2.54, (HEIGHT - y) / 2.54)
}

/// The shape of the first page called `name`, at the top level or in a group.
pub fn named<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let of_page = &page(doc, 0).shapes;
    let members = of_page.iter().flat_map(|shape| shape.children.iter());
    of_page.iter().chain(members).find(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The file `bytes`, opened, with `edits` made to the shape called `name`. Panics on an edit that the program refuses.
pub fn edited(bytes: &[u8], name: &str, edits: &[Edit]) -> EditedFile {
    let extension = if bytes.starts_with(b"PK") { "odg" } else { "fodg" };
    let mut file = EditedFile::open(bytes, extension).unwrap();
    let id = named(file.document().unwrap(), name).id;
    for edit in edits {
        for (command, params) in edit.commands(file.document().unwrap(), id) {
            file.run(command, &params).unwrap_or_else(|e| panic!("{edits:?}: {e}"));
        }
    }
    file
}

/// Where the shape called `name` is drawn in `doc`.
pub fn outline(doc: &Document, name: &str) -> DrawnOutline {
    DrawnOutline::of(doc, 0, named(doc, name).id).unwrap()
}

/// **How far the shape called `name` of the file `bytes` stands from where the session has it, in centimetres: first as a program that knows nothing of DiaCraft reads the file, then as DiaCraft does.** Such a
/// program's reader finds the shape by its name too, which the element says.
pub fn off_the_session(file: &EditedFile, name: &str) -> (f64, f64) {
    let bytes = file.bytes().unwrap();
    let session = outline(file.document().unwrap(), name);
    let ours = read(&bytes, &Limits::default()).unwrap().0;
    (outline(&as_another_program_reads(&bytes), name).apart_from(&session), outline(&ours, name).apart_from(&session))
}

/// **The cells of the shape called `name` that the file reads other than the session has them**, in words: the ends, the frame, the turn and the flips, and the kinds of the rows of its outline. A shape with no
/// cell for its turn or for a flip has none.
pub fn cells_off_the_session(file: &EditedFile, name: &str) -> Vec<String> {
    const FRAME: [&str; 13] =
        ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"];
    let ours = read(&file.bytes().unwrap(), &Limits::default()).unwrap().0;
    let (session, ours) = (named(file.document().unwrap(), name), named(&ours, name));
    let number = |shape: &Shape, cell: &str| match shape.sheet.cell(cell) {
        None if matches!(cell, "Angle" | "FlipX" | "FlipY") => Some(0.0),
        found => found.and_then(|cell| cell.value.as_ref()?.number()),
    };
    let near = |a: Option<f64>, b: Option<f64>| a.is_some() == b.is_some() && (a.unwrap_or(0.0) - b.unwrap_or(0.0)).abs() <= NEAR / 2.54;
    let cells = FRAME.iter().filter(|cell| !near(number(session, cell), number(ours, cell)));
    let mut off: Vec<String> = cells.map(|cell| format!("{cell} {:?} for {:?}", number(ours, cell), number(session, cell))).collect();
    let rows = |shape: &Shape| -> Vec<Vec<String>> {
        let outlines = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry");
        outlines.map(|section| section.rows.iter().map(|row| row.row_type.as_deref().unwrap_or_default().to_owned()).collect()).collect()
    };
    if rows(session) != rows(ours) {
        off.push(format!("the rows {:?} for {:?}", rows(ours), rows(session)));
    }
    off
}
