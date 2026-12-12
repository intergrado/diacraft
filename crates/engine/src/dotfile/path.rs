//! DOT layout points are in points with y upward. Convert each cubic to one
//! absolute, clamped NURBS row in the connector's frame.

use std::sync::Arc;

use crate::stencil::number_text;
use diacraft_doc::{Cell, CellName, Row, Rows, Shape, Value};

use super::{Point, cell, offset_by, points};

pub(super) struct Spline {
    pub start: Option<Point>,
    pub end: Option<Point>,
    pub points: Vec<Point>,
}

pub(super) fn splines(value: &str, offset: Point) -> Option<Vec<Spline>> {
    if value.is_empty() {
        return None;
    }
    let mut list = Vec::new();
    for subpath in value.split(';') {
        let mut path = Spline { start: None, end: None, points: Vec::new() };
        for word in subpath.split_whitespace() {
            if let Some(pair) = word.strip_prefix("s,") {
                path.start = Some(offset_by(points(pair)?, offset));
            } else if let Some(pair) = word.strip_prefix("e,") {
                path.end = Some(offset_by(points(pair)?, offset));
            } else {
                path.points.push(offset_by(points(word)?, offset));
            }
        }
        if path.points.len() < 4 || !(path.points.len() - 1).is_multiple_of(3) {
            return None;
        }
        list.push(path);
    }
    Some(list)
}

fn row(index: usize, kind: &str, point: Point) -> Row {
    let mut row = Row { ix: u32::try_from(index + 1).ok(), row_type: Some(Arc::from(kind)), ..Row::default() };
    for (name, value) in [("X", point.0), ("Y", point.1)] {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&number_text(value))).with_unit("IN"));
    }
    row
}

fn append(rows: &mut Rows, kind: &str, point: Point) {
    let index = rows.len();
    rows.push(Arc::new(row(index, kind, point)));
}

pub(super) fn draw(shape: &mut Shape, from: Point, to: Point, splines: Option<Vec<Spline>>) {
    let dx = to.0 - from.0;
    let dy = to.1 - from.1;
    let width = dx.hypot(dy);
    let (sin, cos) = dy.atan2(dx).sin_cos();
    let local = |(x, y): Point| {
        let x = x - from.0;
        let y = y - from.1;
        (cos * x + sin * y, -sin * x + cos * y)
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    let authored = splines.is_some();
    if authored {
        cell(sheet, "ConFixedCode", Value::from_text("2"));
    }
    let Some(geometry) = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry") else { return };
    let out = &mut Arc::make_mut(geometry).rows;
    if let Some(splines) = splines {
        for path in splines {
            let Some(first) = path.points.first().copied() else { continue };
            append(out, "MoveTo", local(path.start.unwrap_or(first)));
            if path.start.is_some_and(|point| point != first) {
                append(out, "LineTo", local(first));
            }
            for triple in path.points.get(1..).unwrap_or_default().chunks_exact(3) {
                let [a, b, point] = triple else { continue };
                let a = local(*a);
                let b = local(*b);
                let mut curve = row(out.len(), "NURBSTo", local(*point));
                for (name, value) in [("A", "0"), ("B", "1"), ("C", "0"), ("D", "1")] {
                    curve.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
                }
                let (ax, ay, bx, by) = (number_text(a.0), number_text(a.1), number_text(b.0), number_text(b.1));
                let spline = format!("NURBS(1,3,1,1,{ax},{ay},0,1,{bx},{by},0,1)");
                curve.cells.insert(CellName::new("E"), Cell::constant(Value::from_text(&spline)).with_unit("NURBS"));
                out.push(Arc::new(curve));
            }
            if let Some(point) = path.end {
                append(out, "LineTo", local(point));
            }
        }
    } else {
        let points = crate::draw::route::route(from, None, to, None);
        for (index, point) in points.into_iter().enumerate() {
            let kind = if index == 0 { "MoveTo" } else { "LineTo" };
            out.push(Arc::new(row(index, kind, local(point))));
        }
        if out.len() < 2 {
            append(out, "LineTo", (width, 0.0));
        }
    }
    // The glue can change the connector's frame even though its authored bends are held.
    if authored && let Some(last) = out.len().checked_sub(1).and_then(|index| out.get_mut(index)) {
        let last = Arc::make_mut(last);
        last.cells.insert(CellName::new("X"), Cell::with_formula("Width*1", Some(Value::from_text(&number_text(width)))).with_unit("IN"));
        last.cells.insert(CellName::new("Y"), Cell::constant(Value::from_text("0")).with_unit("IN"));
    }
}
