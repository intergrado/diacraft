//! What the engine's tests use to put side documents in a session before a command makes them: a stencil open for editing and a master window.
//!
//! Each function takes and gives documents by their ids as `document.list` says them (`stencil:file-1`, `master:1`).

#[path = "test_support/actions.rs"]
pub mod actions;
#[path = "test_support/catalogue_shipped.rs"]
pub mod catalogue_shipped;
#[path = "test_support/catalogue_work.rs"]
pub mod catalogue_work;
#[path = "test_support/disk_write.rs"]
pub mod disk_write;
#[path = "test_support/edit_caps.rs"]
pub mod edit_caps;
#[path = "test_support/first_rows.rs"]
pub mod first_rows;
#[path = "test_support/follow.rs"]
pub mod follow;
#[path = "test_support/former_identities.rs"]
pub mod former_identities;
#[path = "test_support/free_names.rs"]
pub mod free_names;
#[path = "test_support/odg_saves.rs"]
pub mod odg_saves;
#[path = "test_support/saves.rs"]
pub mod saves;
#[path = "test_support/scale.rs"]
pub mod scale;
#[path = "test_support/synthetic.rs"]
pub mod synthetic;
#[path = "test_support/zone.rs"]
pub mod zone;

#[path = "test_support/us_sizes.rs"]
pub(crate) mod us_sizes;

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::Session;
use crate::error::{Result, bad, failed};
use crate::line_styles::{END_DESIGNS, EndDesign, Part, Shape as Figure, Step};
use crate::session::{DocId, SideKind, SideSpec, State};
use crate::stencil::{length, length_formula, number_text, plain};
use diacraft_doc::{Cell, CellName, Document, Links, Master, RawAttrs, Row, Section, Shape, ShapeList, ShapeType, Sheet, Value};
use diacraft_sheetxml::model::{CodecError, SaveCaps, save_check_within};

const CMD: &str = "test_support";

const OLD_BOX: f64 = 0.05;
const OLD_PIXEL: f64 = OLD_BOX / 2.0;

/// A cap of what the routing scene of a page reads, which [`Session::lower_route_cap`] lowers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteCap {
    /// Two-dimensional top-level shapes and group members.
    Shapes,
    /// One-dimensional top-level shapes.
    Lines,
    /// Rows of routes, counted over all connectors.
    RouteRows,
    /// Rows of one connector's route.
    RowsEach,
    /// `Connect` rows.
    ConnectRows,
}

/// The id a text names, refused in words when it names none.
fn parsed(id: &str) -> Result<DocId> {
    DocId::parse(id).map_err(|why| bad(CMD, why))
}

/// Whether the save's check takes `doc` with `held_back` bytes of the model's pool left over.
pub fn save_check(doc: &Document, held_back: u64) -> std::result::Result<(), CodecError> {
    save_check_within(doc, &SaveCaps { held_back, ..SaveCaps::open() })
}

/// Opens `doc` as the stencil `id` for editing, parked: the drawing stays active. → the document's id.
pub fn add_side_stencil(session: &mut Session, id: &str, title: &str, doc: Document) -> Result<String> {
    let spec = SideSpec { kind: SideKind::Stencil { id: id.to_owned() }, title: title.to_owned(), state: State::fresh(doc.into()) };
    session.add_side(CMD, spec).map(|id| id.to_string())
}

/// Opens `doc` as a master window of the master `master` of the document `owner`, parked. → the window's id.
pub fn add_side_master(session: &mut Session, owner: &str, master: u32, title: &str, doc: Document) -> Result<String> {
    let owner = parsed(owner)?;
    let mark = session.document_of(&owner).and_then(|held| held.master(master).map(|held| held.mark.clone())).unwrap_or_default();
    let spec = SideSpec { kind: SideKind::Master { owner, master, mark }, title: title.to_owned(), state: State::fresh(doc.into()) };
    session.add_side(CMD, spec).map(|id| id.to_string())
}

/// Closes the side document `id`, as the commands that close one do, and lets go of what it held.
pub fn close_side(session: &mut Session, id: &str) -> Result<()> {
    let id = parsed(id)?;
    session.side_take(CMD, &id).map(drop)
}

/// The document `id` holds now, parked or active.
pub fn side_document(session: &Session, id: &str) -> Option<Document> {
    session.document_of(&DocId::parse(id).ok()?).map(|doc| Document::clone(&doc))
}

/// How many undo steps the document `id` has.
pub fn side_undo_steps(session: &Session, id: &str) -> Option<usize> {
    session.history_of(&DocId::parse(id).ok()?).map(|history| history.undo_len())
}

/// How many steps the document `id` has to redo.
pub fn side_redo_steps(session: &Session, id: &str) -> Option<usize> {
    session.history_of(&DocId::parse(id).ok()?).map(|history| history.redo_len())
}

/// Gives the history of the document `id` other limits, `steps` and `bytes` in each direction, as [`Session::set_history_limits`] gives the active one's.
pub fn set_side_history_limits(session: &mut Session, id: &str, steps: usize, bytes: u64) -> Result<()> {
    session.in_document(CMD, &parsed(id)?, |s| {
        s.set_history_limits(steps, bytes);
        Ok(())
    })
}

/// What the document `id` counts of the model, as the session adds it to its hold.
pub fn side_held(session: &Session, id: &str) -> Option<u64> {
    session.held_of(&DocId::parse(id).ok()?)
}

/// The id of the active document.
pub fn active_id(session: &Session) -> String {
    session.active_document().to_string()
}

/// Whether `id` is open, as a parked document or the active one.
pub fn is_open(session: &Session, id: &str) -> Result<bool> {
    let id = DocId::parse(id).map_err(|why| failed(CMD, why))?;
    Ok(session.side_is_open(&id))
}

/// Lowers what one Update of a master window may change: the most instances it reaches and the most members it adds and takes away. The design's caps (100,000 and 1,000,000) are out of
/// reach of a test, and what a refusal at them says is held to a lower figure.
pub fn set_master_update_caps(session: &mut Session, instances: usize, member_changes: usize) {
    session.set_master_update_caps(crate::master_window::UpdateCaps { instances, member_changes });
}

/// Whether a drop of the built-in master `id` builds more than the master draws: a calendar's cells, a Gantt chart's parts. A test that holds a master's tile to what a drop
/// draws on the page passes them over, as it passes over the Swimlane's structure.
pub fn builds_on_drop(id: &str) -> bool {
    matches!(crate::solutions::schedule::calendar::Kind::of(id), Some(kind) if !matches!(kind, crate::solutions::schedule::calendar::Kind::Appointment | crate::solutions::schedule::calendar::Kind::Event))
        || id == "gantt.gantt-chart-frame"
        // A wireframe bar or list fills itself with its items, a task list with its tasks, and UML Class, Interface and Enumeration
        // and Crow's Foot's entities make their items.
        || crate::stencil::hooks::fills_on_drop(id)
}

/// The master of the line end `id` as 0.3.0 built it: a square box a line weight wide, every stroke a line of its recipe's nominal width and no band.
pub fn line_end_old_master(id: &str) -> Option<Master> {
    END_DESIGNS.iter().find(|design| design.id == id).map(old_master)
}

fn old_colour((r, g, b): (u8, u8, u8)) -> Cell {
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

fn old_put(cells: &mut BTreeMap<CellName, Cell>, name: &str, cell: Cell) {
    cells.insert(CellName::new(name), cell);
}

fn old_x_cell(px: f64) -> Cell {
    let value = OLD_BOX + px * OLD_PIXEL;
    let shares = px / 2.0;
    if shares == 0.0 {
        length_formula("Width", value)
    } else {
        let sign = if shares < 0.0 { '-' } else { '+' };
        length_formula(&format!("Width{sign}Height*{}", number_text(shares.abs())), value)
    }
}

fn old_y_cell(px: f64) -> Cell {
    let share = 0.5 + px / 2.0;
    let value = share * OLD_BOX;
    if share == 0.0 {
        length(0.0)
    } else if share == 1.0 {
        length_formula("Height", value)
    } else {
        let sign = if share < 0.0 { "-" } else { "" };
        length_formula(&format!("{sign}Height*{}", number_text(share.abs())), value)
    }
}

fn old_row(ix: u32, row_type: &str, cells: Vec<(&str, Cell)>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(row_type)), ..Row::default() };
    for (name, cell) in cells {
        old_put(&mut row.cells, name, cell);
    }
    Arc::new(row)
}

fn old_rows(figure: &Figure) -> Vec<Arc<Row>> {
    let at = |(x, y): (f64, f64)| vec![("X", old_x_cell(x)), ("Y", old_y_cell(y))];
    let ix = |i: usize| u32::try_from(i + 1).unwrap_or(u32::MAX);
    match *figure {
        Figure::Polygon(points) => {
            let closing = points.first().copied();
            points.iter().copied().chain(closing).enumerate().map(|(i, p)| old_row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(p))).collect()
        }
        Figure::Line(points) => points.iter().enumerate().map(|(i, p)| old_row(ix(i), if i == 0 { "MoveTo" } else { "LineTo" }, at(*p))).collect(),
        Figure::Circle { x, y, r } => vec![old_row(
            1,
            "Ellipse",
            vec![
                ("X", old_x_cell(x)),
                ("Y", old_y_cell(y)),
                ("A", old_x_cell(x + r)),
                ("B", old_y_cell(y)),
                ("C", old_x_cell(x)),
                ("D", old_y_cell(y + r)),
            ],
        )],
        Figure::Path(steps) => steps
            .iter()
            .enumerate()
            .map(|(i, step)| match *step {
                Step::Move(x, y) => old_row(ix(i), "MoveTo", at((x, y))),
                Step::Line(x, y) => old_row(ix(i), "LineTo", at((x, y))),
                Step::Arc { via, to } => old_row(
                    ix(i),
                    "EllipticalArcTo",
                    vec![
                        ("X", old_x_cell(to.0)),
                        ("Y", old_y_cell(to.1)),
                        ("A", old_x_cell(via.0)),
                        ("B", old_y_cell(via.1)),
                        ("C", plain(0.0)),
                        ("D", plain(1.0)),
                    ],
                ),
            })
            .collect(),
    }
}

fn old_section(ix: u32, filled: bool, figure: &Figure) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for (flag, on) in [("NoFill", !filled), ("NoLine", filled), ("NoShow", false), ("NoSnap", false), ("NoQuickDrag", false)] {
        old_put(&mut section.cells, flag, plain(if on { 1.0 } else { 0.0 }));
    }
    for row in old_rows(figure) {
        section.append_row(row);
    }
    section
}

fn old_user_section(name: &str, value: &str) -> Section {
    let mut section = Section::new("User", None);
    let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
    let cell = Cell::constant(Value::from_text(value)).with_unit("STR");
    old_put(&mut row.cells, "Value", cell);
    section.append_row(Arc::new(row));
    section
}

fn old_sheet() -> Sheet {
    Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() }
}

fn old_member(design: &EndDesign, place: usize, part: &Part) -> Shape {
    let id = 5_u32.saturating_add(1).saturating_add(u32::try_from(place).unwrap_or(u32::MAX));
    let mut sheet = old_sheet();
    let cells = &mut sheet.cells;
    let group = "Sheet.5";
    old_put(cells, "PinX", length_formula(&format!("{group}!Width*0.5"), OLD_BOX * 0.5));
    old_put(cells, "PinY", length_formula(&format!("{group}!Height*0.5"), OLD_BOX * 0.5));
    old_put(cells, "Width", length_formula(&format!("{group}!Width"), OLD_BOX));
    old_put(cells, "Height", length_formula(&format!("{group}!Height"), OLD_BOX));
    old_put(cells, "LocPinX", length_formula("Width*0.5", OLD_BOX * 0.5));
    old_put(cells, "LocPinY", length_formula("Height*0.5", OLD_BOX * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        old_put(cells, flat, plain(0.0));
    }
    old_put(cells, "Rounding", length(0.0));
    let rgb = part.paint.rgb().unwrap_or((0, 0, 0));
    match part.stroke {
        None => {
            old_put(cells, "FillForegnd", old_colour(rgb));
            old_put(cells, "FillPattern", plain(1.0));
            old_put(cells, "LinePattern", plain(0.0));
        }
        Some((width, cap)) => {
            old_put(cells, "FillPattern", plain(0.0));
            old_put(cells, "LinePattern", plain(1.0));
            old_put(cells, "LineColor", old_colour(rgb));
            old_put(cells, "LineWeight", length(width * OLD_PIXEL));
            old_put(cells, "LineCap", plain(f64::from(cap.number())));
        }
    }
    for (i, figure) in part.shapes.iter().enumerate() {
        sheet.insert_section(usize::MAX, Arc::new(old_section(u32::try_from(i).unwrap_or(u32::MAX), part.stroke.is_none(), figure)));
    }
    if part.paint.rgb().is_some() {
        sheet.insert_section(usize::MAX, Arc::new(old_user_section(diacraft_render::END_PAINT_ROW, diacraft_render::END_PAINT_OWN)));
    }
    let name: Arc<str> = Arc::from(format!("{} {}", design.name, place + 1).as_str());
    let mut shape =
        Shape { id, name: Some(Arc::clone(&name)), name_u: Some(name), kind: ShapeType::Unspecified, sheet: Arc::new(sheet), ..Shape::new(id) };
    shape.fit_string_units();
    shape
}

fn old_master(design: &EndDesign) -> Master {
    let mut page_sheet = Sheet::default();
    for (name, value) in [("PageWidth", OLD_BOX), ("PageHeight", OLD_BOX)] {
        old_put(&mut page_sheet.cells, name, length(value));
    }
    for name in ["PageScale", "DrawingScale"] {
        old_put(&mut page_sheet.cells, name, length(1.0));
    }
    let mut raw = RawAttrs::new();
    raw.push("BaseID", &format!("{{D1AC0016-0000-4000-8000-{:012X}}}", design.ordinal));
    raw.push("Hidden", "1");
    let mut top = old_sheet();
    let cells = &mut top.cells;
    old_put(cells, "PinX", length_formula("Width", OLD_BOX));
    old_put(cells, "PinY", length_formula("Height*0.5", OLD_BOX * 0.5));
    old_put(cells, "Width", length(OLD_BOX));
    old_put(cells, "Height", length(OLD_BOX));
    old_put(cells, "LocPinX", length_formula("Width", OLD_BOX));
    old_put(cells, "LocPinY", length_formula("Height*0.5", OLD_BOX * 0.5));
    for flat in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        old_put(cells, flat, plain(0.0));
    }
    top.insert_section(usize::MAX, Arc::new(old_user_section(diacraft_render::END_ROW, design.id)));
    let members: Vec<Arc<Shape>> = design.parts.iter().enumerate().map(|(i, part)| Arc::new(old_member(design, i, part))).collect();
    let mut shape = Shape {
        id: 5,
        name: Some(Arc::from(design.name)),
        name_u: Some(Arc::from(design.name)),
        kind: ShapeType::Group,
        sheet: Arc::new(top),
        children: ShapeList::from_vec(members),
        ..Shape::new(5)
    };
    shape.fit_string_units();
    let mut master = Master {
        id: 1,
        name: Some(Arc::from(design.name)),
        name_u: Some(Arc::from(design.name)),
        unique_id: Some(Arc::from("old")),
        pattern_flags: Some(2),
        sheet: Arc::new(page_sheet),
        raw,
        ..Master::default()
    };
    master.push_shape(Arc::new(shape));
    master
}
