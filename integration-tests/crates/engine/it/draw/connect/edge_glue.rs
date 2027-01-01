//! Glue to the edge of a shape: the connection point that comes with the first end glued there and goes with the last.

mod at_a_line;
mod comes_and_goes;
mod commands;
mod corners;
mod files;
mod handles;
mod routes;
mod vertices;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, SectionKey, SheetRef};
use diacraft_engine::Session;
use serde_json::{Map, Value as Json, json};

use crate::draw::shapes::edit::id_of;
use crate::{blank_session, run};

/// A connection point of a shape as its row holds it: `X` and `Y` as the formula or, with none, the value, then `DirX` and `DirY`.
type Point = (String, String, f64, f64);

/// The connection points of shape `id` on page 1, in row order.
fn points(d: &Document, id: u32) -> Vec<Point> {
    let res = Resolver::new(d);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let Some(rows) = res.effective_rows(&SheetRef::Shape(at), &SectionKey::new("Connection", None)) else { return Vec::new() };
    rows.iter()
        .map(|row| {
            let cell = |name: &str| row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, found)| found.value.cell);
            let number = |name: &str| cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0);
            let said = |name: &str| cell(name).and_then(|c| c.formula.text()).map_or_else(|| number(name).to_string(), str::to_owned);
            (said("X"), said("Y"), number("DirX"), number("DirY"))
        })
        .collect()
}

/// How many rows shape `id` holds of its own in its `Connection` section, `None` when it holds no such section.
fn own_rows(d: &Document, id: u32) -> Option<usize> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().sheet.section(&SectionKey::new("Connection", None)).map(|section| section.rows.iter().filter(|row| !row.del).count())
}

/// What an end (`Begin` or `End`) of the shape `id` is glued to: the shape and the number of its connection point, from 0. `None` for an end glued to no point.
fn glued(d: &Document, id: u32, which: &str) -> Option<(u32, u32)> {
    let cell = format!("{which}X");
    let row = d.page(1).unwrap().connects.iter().find(|c| c.from_sheet == id && c.from_cell.as_deref() == Some(cell.as_str()))?;
    Some((row.to_sheet, row.to_part?.checked_sub(100)?))
}

/// The formula of a cell of shape `id`, `None` for a cell with none.
fn formula(d: &Document, id: u32, cell: &CellAddr) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    Resolver::new(d).resolve(&SheetRef::Shape(at), cell).and_then(|found| found.value.cell.and_then(|c| c.formula.text().map(str::to_owned)))
}

/// The formula that both cells of an end glued to point `number` (from 1) of shape `id` hold.
fn point_glue(id: u32, number: u32) -> Option<String> {
    Some(format!("PAR(PNT(Sheet.{id}!Connections.X{number},Sheet.{id}!Connections.Y{number}))"))
}

/// A rectangle 2 in wide and 1 in high with its middle at (3, 5) in, drawn with the Rectangle tool: it has no connection point.
fn drawn() -> (Session, u32) {
    let mut s = blank_session();
    let id = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.0, 4.5], [4.0, 5.5]]})));
    assert_eq!(own_rows(s.document().unwrap(), id), None, "a drawn rectangle has no connection point");
    (s, id)
}

/// Gives shape `id` a connection point a share `x` along and `y` up its box: one that glue made (`AutoGen` 1), or one that a person did. → its number from 0.
fn give_point(s: &mut Session, id: u32, (x, y): (f64, f64), by_glue: bool) -> u32 {
    let before = points(s.document().unwrap(), id).len();
    if own_rows(s.document().unwrap(), id).is_none() && before == 0 {
        run(s, "sheet.add_section", json!({"id": id, "page": 1, "section": "Connections"}));
    } else {
        run(s, "sheet.add_row", json!({"id": id, "page": 1, "section": "Connections"}));
    }
    let n = before + 1;
    let mut writes = vec![
        json!({"cell": format!("Connections.X{n}"), "formula": format!("=Width*{x}")}),
        json!({"cell": format!("Connections.Y{n}"), "formula": format!("=Height*{y}")}),
        json!({"cell": format!("Connections.DirY[{n}]"), "formula": "-1 in"}),
    ];
    if by_glue {
        writes.push(json!({"cell": format!("Connections.AutoGen[{n}]"), "formula": "1"}));
    }
    run(s, "sheet.set_cells", json!({"id": id, "page": 1, "writes": writes}));
    u32::try_from(before).unwrap()
}

/// A connector from the free place (`x`, 8) in to what `to` says. → its `ID`.
fn connect(s: &mut Session, x: f64, to: Json) -> u32 {
    id_of(&run(s, "connector.add", json!({"page": 1, "from": {"x": x, "y": 8.0}, "to": to})))
}

/// A line of the Line tool from (1, 8) to (6, 7.5) in.
fn line(s: &mut Session) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 8.0], [6.0, 7.5]]})))
}

/// Lets the end of shape `id` go at (`x`, `y`) in with the pull of the snap. → what it is glued to.
fn let_go(s: &mut Session, id: u32, x: f64, y: f64) -> Json {
    let target = json!({"page": 1, "id": id, "end": "end", "target": {"x": x, "y": y}, "snap": {"zoom": 100.0}});
    run(s, "connector.reconnect", target)["end"].clone()
}

/// Ticks the boxes `on` under Glue to, and clears the others.
fn only(s: &mut Session, on: &[&str]) {
    let every = ["glue_guides", "glue_handles", "glue_vertices", "glue_connection_points", "glue_geometry"];
    let boxes: Map<String, Json> = every.into_iter().map(|name| (name.to_owned(), json!(on.contains(&name)))).collect();
    run(s, "snap.set", Json::Object(boxes));
}

/// A path of two segments from (2, 2) over (4, 3) to (6, 2) in.
fn open_path(s: &mut Session) -> u32 {
    let path = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 2.0], [4.0, 3.0]]})));
    run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[4.0, 3.0], [6.0, 2.0]], "continue": path}));
    path
}

fn cell(name: &str) -> CellAddr {
    CellAddr::direct(name)
}

fn user(row: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(row), "Value")
}
