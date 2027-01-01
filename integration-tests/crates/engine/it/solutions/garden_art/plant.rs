//! The shape tree of a plant (as revised at 4a2a529a3): a group (ID 5) with the footprint, one member for each area of the art, and the `Dates` member.
//!
//! Every formula is written with no value and worked out by the program's own calculation ([`settle`]), so that a cached value is what its formula gives at the master's own data.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};

use super::outline::{Area, sections_of};
use super::own::{Layer, Step};

/// The ID of a plant's group, and the first of its tree, as the catalogue's masters have it.
const GROUP: u32 = 5;
/// What `RGB(...)` of the Tint of the files is.
const TINT: &str = "RGB(112,146,86)";

/// What a plant is made from.
pub struct Plant<'a> {
    pub variety: &'a str,
    pub comment: &'a str,
    pub art: Art<'a>,
}

/// What a plant's picture is made of.
pub enum Art<'a> {
    /// The filled areas of the download.
    Areas(&'a [Area]),
    /// The layers of a drawing of DiaCraft's own.
    Drawing(&'a [Layer]),
}

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

fn string(text: &str) -> Cell {
    constant(text).with_unit("STR")
}

fn formula(source: &str) -> Cell {
    Cell::with_formula(source, None)
}

fn put(sheet: &mut Sheet, cells: Vec<(&str, Cell)>) {
    for (name, cell) in cells {
        sheet.cells.insert(CellName::new(name), cell);
    }
}

fn named_row(name: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    for (cell, value) in cells {
        row.cells.insert(CellName::new(cell), value);
    }
    Arc::new(row)
}

fn indexed_row(ix: u32, kind: Option<&str>, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: kind.map(Arc::from), ..Row::default() };
    for (cell, value) in cells {
        row.cells.insert(CellName::new(cell), value);
    }
    Arc::new(row)
}

fn add_section(sheet: &mut Sheet, section: Section) {
    sheet.sections.push(Arc::new(section));
}

fn shape(id: u32, name: &str, kind: ShapeType, sheet: Sheet) -> Shape {
    let mut shape = Shape::new(id);
    shape.name = Some(Arc::from(name));
    shape.name_u = Some(Arc::from(name));
    shape.kind = kind;
    shape.sheet = Arc::new(sheet);
    shape
}

/// A member's frame, each of its place and size guarded (the table of the design's frames).
fn frame(sheet: &mut Sheet, pin_y: &str, width: &str, height: &str) {
    put(
        sheet,
        vec![
            ("PinX", formula("GUARD(Sheet.5!Width*0.5)")),
            ("PinY", formula(pin_y)),
            ("Width", formula(width)),
            ("Height", formula(height)),
            ("LocPinX", formula("Width*0.5")),
            ("LocPinY", formula("Height*0.5")),
        ],
    );
}

/// The footprint: a dashed ring in the tint, with no fill, shown only when the plant has a spacing.
fn footprint() -> Shape {
    let mut sheet = Sheet::default();
    frame(&mut sheet, "GUARD(Sheet.5!Height*0.5)", "GUARD(Sheet.5!Width)", "GUARD(Sheet.5!Height)");
    put(&mut sheet, vec![("FillPattern", constant("0")), ("LinePattern", constant("2")), ("LineColor", formula("Sheet.5!User.Tint"))]);
    let mut ring = Section::new("Geometry", Some(0));
    ring.cells.insert(CellName::new("NoShow"), formula("Sheet.5!Prop.Spacing<=0"));
    ring.append_row(indexed_row(
        1,
        Some("Ellipse"),
        vec![
            ("X", formula("Width*0.5")),
            ("Y", formula("Height*0.5")),
            ("A", formula("Width*1")),
            ("B", formula("Height*0.5")),
            ("C", formula("Width*0.5")),
            ("D", formula("Height*1")),
        ],
    ));
    add_section(&mut sheet, ring);
    shape(GROUP + 1, "Footprint", ShapeType::Shape, sheet)
}

/// A sheet with the frame of the art: the plant's box, or six tenths of it inside the ring of its spacing.
fn art_sheet() -> Sheet {
    let mut sheet = Sheet::default();
    frame(
        &mut sheet,
        "GUARD(Sheet.5!Height*0.5)",
        "GUARD(Sheet.5!Width*IF(Sheet.5!Prop.Spacing>0,0.6,1))",
        "GUARD(Sheet.5!Height*IF(Sheet.5!Prop.Spacing>0,0.6,1))",
    );
    sheet
}

/// The member that draws one layer of a drawing of DiaCraft's own. Its line is a share of the plant's width on paper, so that the picture is the same at any size.
fn layer(id: u32, number: usize, layer: &Layer) -> Shape {
    let mut sheet = art_sheet();
    let paper = "ThePage!PageScale/ThePage!DrawingScale";
    let mut cells = vec![("ShdwPattern", constant("0")), ("FillPattern", constant(if layer.fill.is_some() { "1" } else { "0" }))];
    cells.extend(layer.fill.as_deref().map(|colour| ("FillForegnd", constant(colour))));
    match layer.line.as_deref() {
        Some(colour) => cells.extend([
            ("LinePattern", constant("1")),
            ("LineCap", constant("0")),
            ("LineColor", constant(colour)),
            ("LineWeight", formula(&format!("Width*{}*{paper}", layer.width)).with_unit("IN")),
        ]),
        None => cells.push(("LinePattern", constant("0"))),
    }
    put(&mut sheet, cells);
    for (at, path) in (0_u32..).zip(&layer.paths) {
        let mut section = Section::new("Geometry", Some(at));
        for (flag, on) in [("NoFill", layer.fill.is_none()), ("NoLine", layer.line.is_none())] {
            section.cells.insert(CellName::new(flag), constant(if on { "1" } else { "0" }));
        }
        for (ix, step) in (1_u32..).zip(path) {
            let (kind, values) = match step {
                Step::Move(to) => ("RelMoveTo", to.as_slice()),
                Step::Line(to) => ("RelLineTo", to.as_slice()),
                Step::Cubic(all) => ("RelCubBezTo", all.as_slice()),
            };
            let cells = ["X", "Y", "A", "B", "C", "D"].into_iter().zip(values).map(|(name, value)| (name, constant(&value.to_string()))).collect();
            section.append_row(indexed_row(ix, Some(kind), cells));
        }
        add_section(&mut sheet, section);
    }
    shape(id, &format!("Art {number}"), ShapeType::Shape, sheet)
}

/// The member that draws one area of the art.
fn art(id: u32, number: usize, area: &Area) -> Shape {
    let mut sheet = art_sheet();
    put(
        &mut sheet,
        vec![("LinePattern", constant("0")), ("ShdwPattern", constant("0")), ("FillForegnd", constant(&area.colour)), ("FillPattern", constant("1"))],
    );
    sheet.sections.extend(sections_of(area));
    shape(id, &format!("Art {number}"), ShapeType::Shape, sheet)
}

/// The words under the art: a text member with a rectangle of no fill and no line, with no text in the master.
fn dates(id: u32) -> Shape {
    let mut sheet = Sheet::default();
    frame(&mut sheet, "GUARD(Sheet.5!Height*0.2)", "GUARD(Sheet.5!Width)", "GUARD(Sheet.5!Height*0.4)");
    put(
        &mut sheet,
        vec![
            ("LeftMargin", constant("0")),
            ("RightMargin", constant("0")),
            ("TopMargin", constant("0")),
            ("BottomMargin", constant("0")),
            ("VerticalAlign", constant("1")),
            ("LockTextEdit", constant("1")),
        ],
    );
    let mut rect = Section::new("Geometry", Some(0));
    rect.cells.insert(CellName::new("NoFill"), constant("1"));
    rect.cells.insert(CellName::new("NoLine"), constant("1"));
    for (ix, kind, x, y) in
        [(1, "RelMoveTo", "0", "0"), (2, "RelLineTo", "1", "0"), (3, "RelLineTo", "1", "1"), (4, "RelLineTo", "0", "1"), (5, "RelLineTo", "0", "0")]
    {
        rect.append_row(indexed_row(ix, Some(kind), vec![("X", constant(x)), ("Y", constant(y))]));
    }
    add_section(&mut sheet, rect);
    let mut character = Section::new("Character", None);
    character.append_row(indexed_row(
        0,
        None,
        vec![
            ("Color", formula("RGB(31,58,45)")),
            // 6 points, in inches as the files hold a text size.
            ("Size", constant("0.08333333333333333").with_unit("PT")),
        ],
    ));
    add_section(&mut sheet, character);
    let mut paragraph = Section::new("Paragraph", None);
    paragraph.append_row(indexed_row(0, None, vec![("HorzAlign", constant("1"))]));
    add_section(&mut sheet, paragraph);
    shape(id, "Dates", ShapeType::Shape, sheet)
}

/// A Shape Data row of a plant. Every row asks for its value on a person's drop (`Verify` 1).
fn data_row(name: &str, number: usize, kind: &str, label: &str, prompt: &str, format: &str, value: Cell) -> Arc<Row> {
    named_row(
        name,
        vec![
            ("Value", value),
            // The label, the prompt, the picture and the sort key say no unit, as DiaCraft's own Shape Data does.
            ("Label", constant(label)),
            ("Prompt", constant(prompt)),
            ("Type", constant(kind)),
            ("Format", constant(format)),
            ("SortKey", constant(&format!("{number:04}"))),
            ("Invisible", constant("0")),
            ("Verify", constant("1")),
            ("Calendar", constant("0")),
        ],
    )
}

/// The five rows, none of them set: the source holds no spacing, dates or germination days, and none is invented.
fn shape_data(plant: &Plant<'_>) -> Section {
    let mut section = Section::new("Property", None);
    section.append_row(data_row(
        "Variety",
        1,
        "0",
        "Variety",
        "Plants with the same name share the values below. Keep each variety's name different.",
        "",
        string(plant.variety),
    ));
    section.append_row(data_row(
        "Spacing",
        2,
        "2",
        "Spacing",
        "Distance between the centers of two plants, such as 6 in or 15 cm.",
        "0.## u",
        constant("0").with_unit("IN"),
    ));
    section.append_row(data_row(
        "Sown",
        3,
        "5",
        "Sowing date",
        "Type 2027-05-01, or 5/1/2027 with the month first.",
        &diacraft_calc::field_picture(24),
        constant("0"),
    ));
    section.append_row(data_row(
        "GermMin",
        4,
        "2",
        "Germination from (days)",
        "The first day the seeds may come up, in days after sowing.",
        "0",
        constant("0"),
    ));
    section.append_row(data_row(
        "GermMax",
        5,
        "2",
        "Germination to (days)",
        "The last day the seeds should have come up, in days after sowing.",
        "0",
        constant("0"),
    ));
    section
}

fn user_rows() -> Section {
    let mut section = Section::new("User", None);
    section.append_row(named_row("DiaCraftPart", vec![("Value", string("plant"))]));
    for name in ["Block", "BlockRow", "BlockColumn"] {
        section.append_row(named_row(name, vec![("Value", constant("0"))]));
    }
    section.append_row(named_row("Tint", vec![("Value", formula(TINT))]));
    section
}

fn actions() -> Section {
    let mut section = Section::new("Actions", None);
    section.append_row(named_row("RepeatPlants", vec![("Menu", string("Repeat Plants...")), ("Action", constant(""))]));
    section
}

/// The whole tree of a plant.
fn tree(plant: &Plant<'_>) -> Shape {
    let mut sheet = Sheet::default();
    put(
        &mut sheet,
        vec![
            ("Width", formula("GUARD(IF(Prop.Spacing>0,Prop.Spacing,1*IF(DropOnPageScale>0,DropOnPageScale,1)))")),
            ("Height", formula("GUARD(Width)")),
            ("PinX", constant("0.5")),
            ("PinY", constant("0.5")),
            ("LocPinX", formula("Width*0.5")),
            ("LocPinY", formula("Height*0.5")),
            ("FillPattern", constant("0")),
            ("LinePattern", constant("0")),
            ("LockAspect", constant("1")),
            ("LockRotate", constant("1")),
            ("SelectMode", constant("1")),
            ("IsTextEditTarget", constant("0")),
            ("ObjType", constant("4")),
            ("Comment", string(plant.comment)),
        ],
    );
    add_section(&mut sheet, shape_data(plant));
    add_section(&mut sheet, user_rows());
    add_section(&mut sheet, actions());
    let mut group = shape(GROUP, plant.variety, ShapeType::Group, sheet);
    let mut children = vec![footprint()];
    let ids = GROUP + 2..;
    match plant.art {
        Art::Areas(areas) => children.extend(ids.zip(areas).zip(1..).map(|((id, area), number)| art(id, number, area))),
        Art::Drawing(layers) => children.extend(ids.zip(layers).zip(1..).map(|((id, held), number)| layer(id, number, held))),
    }
    let last = children.last().map_or(GROUP, |child| child.id);
    children.push(dates(last + 1));
    let mut list = ShapeList::default();
    for child in children {
        list.push(Arc::new(child));
    }
    group.children = list;
    group
}

/// Works out the cells that hold a formula, as the catalogue settles its own masters: the master alone in a document of its own.
fn settle(master: Master) -> Result<Master, String> {
    let id = master.id;
    let name = master.name.clone();
    let mut scratch = Document::new_blank();
    scratch.add_master(master).map_err(|e| format!("{name:?}: {e}"))?;
    let report = diacraft_calc::commit(&mut scratch, &diacraft_calc::Budget::default(), diacraft_calc::EvalOptions::default());
    if report.budget_exhausted {
        return Err(format!("{name:?}: the calculation's budget is spent"));
    }
    scratch.master(id).map(|m| (**m).clone()).ok_or_else(|| format!("{name:?}: the master is lost"))
}

/// The master of `plant`, with everything of `of` that names it (its attributes and page) and the shape tree of `plant`.
pub fn master(mut of: Master, plant: &Plant<'_>) -> Result<Master, String> {
    of.shapes = ShapeList::default();
    of.shapes.push(Arc::new(tree(plant)));
    settle(of)
}
