//! Where another program puts the words of a connector: by the upright box round its path, a curve with its bulge (`docs/commands/connectors.md`, the label). The marker of its route says
//! that a connector keeps that rule ([`route_row::words_in_box`]), and the reader puts the pin of its words in the middle of that box. For words at the top or bottom it makes their block as high
//! as the box too.

use std::sync::Arc;

use diacraft_doc::{CellName, Row, Section, Sheet, route_row};
use diacraft_geom::kurbo::{CubicBez, Point, Rect, Shape as _};

use super::line::Line;
use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::cells;
use crate::write::splice::shapes::route::control_points;

/// How far apart two places are, in inches, that are one.
const SAME_PLACE: f64 = 1e-6;

/// The marker section `User.DiaCraftRoute`: a route DiaCraft may route again. `in_box` for a connector of another program, whose words stand in the middle of the
/// box round its path.
pub(crate) fn route_marker(in_box: bool) -> Section {
    let mut user = Section::new("User", None);
    let mut marker = Row { name: Some(Arc::from(route_row::ROW)), ..Row::default() };
    marker.cells.insert(CellName::new("Value"), cells::plain(if in_box { route_row::WORDS_IN_BOX } else { 1.0 }));
    user.rows.push(Arc::new(marker));
    user
}

/// Gives the words of a connector of another program the upright box round the line it draws: the pin of their block is in the middle of it, and with `at_an_edge`, words at the top or bottom, the
/// block is as high as the box, so that they stand by it. Words in the middle stand there whatever the height, so their block keeps the one it has. With `path` the line is the `Geometry` section that
/// `sheet` was just given, in the connector's frame, else it is the straight one between the ends. A box with its middle between the two ends keeps the pin it has, and a box of no height leaves the
/// block as it is.
pub(crate) fn words_to_box(r: &mut Reader, sheet: &mut Sheet, line: &Line, path: bool, at_an_edge: bool) -> Result<(), OdgError> {
    let boxed = if path { sheet.sections.last().and_then(|rows| box_of(rows, line)) } else { Some(Rect::from_points(line.begin, line.end)) };
    let Some(boxed) = boxed else { return Ok(()) };
    if at_an_edge && boxed.height() > SAME_PLACE {
        r.take_cells(1)?;
        sheet.cells.insert(CellName::new("TxtHeight"), cells::length(boxed.height(), line.unit));
    }
    let middle = line.to_frame((boxed.center().x, boxed.center().y));
    let half = (line.end.0 - line.begin.0).hypot(line.end.1 - line.begin.1) / 2.0;
    if (middle.0 - half).hypot(middle.1) <= SAME_PLACE {
        return Ok(());
    }
    r.take_cells(2)?;
    for (name, value) in [("TxtPinX", middle.0), ("TxtPinY", middle.1)] {
        sheet.cells.insert(CellName::new(name), cells::length(value, line.unit));
    }
    Ok(())
}

/// The upright box on the page round the rows of `path`, which are in the connector's frame. `None` for a row that is no `MoveTo`, `LineTo` or cubic `NURBSTo`, and for no row.
fn box_of(path: &Section, line: &Line) -> Option<Rect> {
    let (sin, cos) = line.angle().sin_cos();
    let on_page = |x: f64, y: f64| Point::new(line.begin.0 + x * cos - y * sin, line.begin.1 + x * sin + y * cos);
    let mut pen = Point::ZERO;
    let mut boxed: Option<Rect> = None;
    for row in path.rows.iter() {
        let number = |name: &str| row.cells.get(name)?.value.as_ref()?.number();
        let end = on_page(number("X")?, number("Y")?);
        let part = match row.row_type.as_deref()? {
            "MoveTo" | "LineTo" => Rect::from_points(end, end),
            "NURBSTo" => {
                let [x1, y1, x2, y2] = control_points(row)?;
                CubicBez::new(pen, on_page(x1, y1), on_page(x2, y2), end).bounding_box()
            }
            _ => return None,
        };
        boxed = Some(boxed.map_or(part, |so_far| so_far.union(part)));
        pen = end;
    }
    boxed
}
