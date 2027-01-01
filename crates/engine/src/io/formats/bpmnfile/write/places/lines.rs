//! The edges of a diagram, each with its corners, what it is drawn from and to, its label and its colors.

use std::collections::HashMap;

use diacraft_bpmn::model::Position;
use diacraft_bpmn::write::model::{Edge, Key};
use diacraft_doc::{CellAddr, RowKey, ShapeRef, SheetRef};

use super::paths::{self, Route};
use super::units::finite;
use super::wanted::{Joins, Kind, Line, PageWanted, place_of};
use super::{Sheet, bounds, colours, labels};
use crate::bpmnfile::look::holder;
use crate::bpmnfile::write::wires::glued_ends;
use crate::bpmnfile::written::{Class, Told};
use crate::draw::{Reader, drawn_ends, name_in_summary, shown_text_view_at, words_shown};

/// What is on a page, by the shape's `ID`: the key and kind of each shape of the diagram, the key of each flow, and the shapes that the two ends of each connector are glued to.
struct Held {
    shapes: HashMap<u32, (Key, Kind)>,
    flows: HashMap<u32, Key>,
    ends: HashMap<u32, [Option<u32>; 2]>,
}

impl Held {
    fn of(sheet: &Sheet<'_, '_>, page: &PageWanted) -> Held {
        let shapes = page.shapes.iter().map(|shape| (shape.shape, (shape.key, shape.kind))).collect();
        let flows = page.lines.iter().filter(|line| line.joins == Joins::Sequence).map(|line| (line.shape, line.key)).collect();
        let ends = sheet.reader.doc().page(sheet.page).map(glued_ends).unwrap_or_default();
        Held { shapes, flows, ends }
    }
}

/// An edge for each that the page asks, in the order given.
pub(super) fn made(sheet: &Sheet<'_, '_>, page: &PageWanted, told: &mut Told) -> Vec<Edge> {
    let held = Held::of(sheet, page);
    page.lines.iter().filter_map(|line| one(sheet, &held, line, told)).collect()
}

fn one(sheet: &Sheet<'_, '_>, held: &Held, line: &Line, told: &mut Told) -> Option<Edge> {
    let at = sheet.drawn.at(line.shape)?;
    if line.joins == Joins::Leader {
        return Some(leader(sheet, line, at));
    }
    let reader = sheet.reader;
    let glued = drawn_ends(reader, at, held.ends.get(&line.shape).copied().unwrap_or_default());
    let mut route = paths::of_connector(reader, &sheet.units, at);
    if route.curved {
        told.add(Class::CurvesStraightened, &name_in_summary(reader, at));
    }
    let (from, to) = drawn_from_to(held, line, glued);
    if route.points.len() < 2 {
        route = Route { points: fallback(sheet, line, at), curved: false };
    } else if runs_backward(line, to, glued) {
        route.points.reverse();
    }
    let holder = holder(reader, at);
    let names_no_element = !line.names_element;
    let text = matches!(line.joins, Joins::Association | Joins::Input(_) | Joins::Output(_)) || names_no_element;
    Some(Edge {
        key: line.key,
        names_element: line.names_element,
        points: route.points,
        from,
        to,
        is_initiating: line.message.and_then(|message| initiating(sheet, message)),
        name: if text { words(reader, &holder).into() } else { "".into() },
        label: labels::of_line(reader, &sheet.units, at),
        look: colours::of_shape(reader, at, true),
    })
}

/// The words the shape at `at` shows, each field as what it displays, with no blank at either end; none where it shows none.
fn words(reader: &Reader<'_>, at: &ShapeRef) -> String {
    let Some(view) = shown_text_view_at(reader.doc(), at).filter(|_| words_shown(reader, at)) else { return String::new() };
    let mut fields = view.fields.iter().peekable();
    let mut out = String::new();
    for (at_char, ch) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|field| field.at <= at_char) {
            out.push_str(&field.text);
        }
        out.push(ch);
    }
    fields.for_each(|field| out.push_str(&field.text));
    out.trim().to_owned()
}

/// What an edge is drawn from and to where that is not the model's own end: the activity or event of a data association, the event on a sub-process's edge that a sequence flow
/// is drawn to, and the data and the flow of an edge that names no element.
fn drawn_from_to(held: &Held, line: &Line, glued: [Option<u32>; 2]) -> (Option<Key>, Option<Key>) {
    match line.joins {
        Joins::Input(node) => (None, Some(node)),
        Joins::Output(node) => (Some(node), None),
        Joins::Half => {
            let flow = glued.into_iter().flatten().find_map(|id| held.flows.get(&id).copied());
            (Some(line.source), flow)
        }
        Joins::Sequence => {
            let drawn = |end: Option<u32>, model: Key| {
                let (key, kind) = *held.shapes.get(&end?)?;
                (matches!(kind, Kind::Event(Position::Start | Position::StartNonInterrupting | Position::End)) && key != model).then_some(key)
            };
            (drawn(glued[0], line.source), drawn(glued[1], line.target))
        }
        Joins::Message | Joins::Association | Joins::Leader => (None, None),
    }
}

/// Whether the connector is drawn from the model's target to its source, so that its corners are told the other way round.
fn runs_backward(line: &Line, to: Option<Key>, glued: [Option<u32>; 2]) -> bool {
    let shape = |key: Key| place_of(key).map(|(_, shape)| shape);
    if line.joins == Joins::Half {
        return to.and_then(shape).is_some_and(|flow| glued[0] == Some(flow));
    }
    let (source, target) = (shape(line.source), shape(line.target));
    source != target && source.is_some() && glued[0] == target && glued[1] == source
}

/// Two waypoints for a connector that draws no path: the middles of its ends' shapes, else its end points.
fn fallback(sheet: &Sheet<'_, '_>, line: &Line, at: &ShapeRef) -> Vec<(f64, f64)> {
    let middle = |key: Key| {
        let shape = sheet.drawn.at(place_of(key)?.1)?;
        let (held, _) = bounds::of_shape(sheet.reader, &sheet.units, shape);
        Some((held.x + held.width / 2.0, held.y + held.height / 2.0))
    };
    match middle(line.source).zip(middle(line.target)) {
        Some((from, to)) => vec![from, to],
        None => paths::ends(sheet.reader, &sheet.units, at).to_vec(),
    }
}

/// Whether the envelope of the message starts the exchange.
fn initiating(sheet: &Sheet<'_, '_>, message: Key) -> Option<bool> {
    let at = sheet.drawn.at(place_of(message)?.1)?;
    Some(bounds::says_yes(sheet.reader, at, "BpmnInitiating"))
}

/// The edge along the leader of a text annotation: from its box to the end its leader is kept at, else to the box of what it is tied to.
fn leader(sheet: &Sheet<'_, '_>, line: &Line, at: &ShapeRef) -> Edge {
    let reader = sheet.reader;
    let (own, _) = bounds::of_shape(reader, &sheet.units, at);
    let target = place_of(line.target).and_then(|(_, id)| sheet.drawn.at(id));
    let other = target.map(|target| bounds::of_shape(reader, &sheet.units, target).0);
    let middle = |b: diacraft_bpmn::write::model::Bounds| (b.x + b.width / 2.0, b.y + b.height / 2.0);
    let other_middle = other.map_or_else(|| middle(own), middle);
    let start = on_side(own, other_middle);
    let tip = tip(sheet, at);
    let end = tip.unwrap_or_else(|| other.map_or(other_middle, |other| on_side(other, middle(own))));
    let mut points = vec![start, end];
    paths::apart(&mut points);
    Edge {
        key: line.key,
        names_element: true,
        points,
        from: None,
        to: None,
        is_initiating: None,
        name: "".into(),
        label: None,
        look: colours::of_shape(reader, at, true),
    }
}

/// The end of the leader that a callout keeps in `Scratch` row 0.
fn tip(sheet: &Sheet<'_, '_>, at: &ShapeRef) -> Option<(f64, f64)> {
    let reader = sheet.reader;
    let sheet_ref = SheetRef::Shape(at.clone());
    let style = CellAddr::in_row("User", None, RowKey::name("CalloutStyle"), "Value");
    let x = CellAddr::in_row("Scratch", None, RowKey::Ix(0), "X");
    if !(reader.is_set(&sheet_ref, &style) && reader.is_set(&sheet_ref, &x)) {
        return None;
    }
    let y = CellAddr::in_row("Scratch", None, RowKey::Ix(0), "Y");
    let p = (finite(reader.addr_number(&sheet_ref, &x)), finite(reader.addr_number(&sheet_ref, &y)));
    Some(paths::plain(sheet.units.point(reader.to_page(at, p))))
}

/// Where the line from the middle of `held` to `toward` leaves the box.
fn on_side(held: diacraft_bpmn::write::model::Bounds, toward: (f64, f64)) -> (f64, f64) {
    let (cx, cy) = (held.x + held.width / 2.0, held.y + held.height / 2.0);
    let (dx, dy) = (toward.0 - cx, toward.1 - cy);
    let across = if dx.abs() > 0.0 { held.width / 2.0 / dx.abs() } else { f64::INFINITY };
    let down = if dy.abs() > 0.0 { held.height / 2.0 / dy.abs() } else { f64::INFINITY };
    let share = across.min(down).min(1.0);
    paths::plain((cx + dx * share, cy + dy * share))
}
