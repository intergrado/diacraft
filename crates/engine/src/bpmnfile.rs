//! Materialise BPMN 2.0 models and DI as editable drawings.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use diacraft_bpmn::{Element, Flow, Point, Process};
use diacraft_doc::{Cell, CellAddr, CellName, Connects, Document, Row, RowKey, Section, Shape, Sheet, Text, TextPart, Value};
use diacraft_layout::{Direction, Graph, Node, Settings, Style};
use web_time::Instant;

use crate::draw;
use crate::import::{Imported, Note};
use crate::stencil::{ensure_master_in, find_master, number_text};

const PER_INCH: f64 = 96.0;
const MARGIN: f64 = 0.5;
const TIME: Duration = Duration::from_secs(30);
const MAX_DRAWING: f64 = 40_000.0;

type Reply<T> = Result<T, String>;

pub(crate) fn matches(name: &str) -> bool {
    Path::new(name).extension().and_then(|ext| ext.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("bpmn"))
}

/// The byte cap for an input named as a BPMN model.
pub fn file_limit(name: &str) -> Option<u64> {
    matches(name).then_some(diacraft_bpmn::MAX_BYTES)
}

/// The same import as file.open, without changing a session, for image export.
pub fn read_unattended(bytes: &[u8], name: &str) -> Reply<Option<(Document, Imported)>> {
    if !matches(name) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(Some)
}

pub(crate) fn read(bytes: &[u8], name: &str, room: u64) -> Reply<(Document, Imported)> {
    let start = Instant::now();
    let process = diacraft_bpmn::read(bytes, room / 2).map_err(|why| why.to_string())?;
    let count = process.elements.len().saturating_mul(100_000).saturating_add(process.flows.len().saturating_mul(32_768));
    if count as u64 > room / 2 {
        return Err("the BPMN shapes exceed the available memory budget".to_owned());
    }
    let mut omitted = process.omitted;
    let mut doc = Document::new_blank();
    let file = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    if let Some(stem) = Path::new(file).file_stem().and_then(|name| name.to_str()) {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    let ids: HashMap<&str, usize> = process.elements.iter().enumerate().map(|(index, element)| (element.id.as_str(), index)).collect();
    let (positions, paper) = place(&process, &ids)?;
    let mut made = vec![None; positions.len()];
    let mut order: Vec<_> = process.elements.iter().zip(&positions).enumerate().collect();
    // Container frames must be behind the activities they surround, regardless of XML declaration order.
    order.sort_by_key(|(_, (element, _))| match element.kind.as_str() {
        "participant" => 0,
        "lane" => 1,
        "group" => 2,
        "subProcess" | "transaction" | "adHocSubProcess" if element.expanded => 2,
        _ => 3,
    });
    for (semantic_index, (element, at)) in order {
        if start.elapsed() > TIME {
            return Err("the BPMN drawing exceeded the import time limit".to_owned());
        }
        let master = find_master(master(element)).ok_or("the BPMN stencil is not available")?;
        let shape = draw::drop_shape_following(&mut doc, 1, master, (at.x, at.y), 0, draw::drop_scale::Follow::Never).map_err(|why| why.message)?;
        let index = doc.page(1).map(|p| p.shapes.len().saturating_sub(1)).ok_or("the BPMN page is missing")?;
        let path = [u32::try_from(index).map_err(|_| "too many BPMN shapes")?];
        let node = draw::shape_mut(&mut doc, 1, &path).ok_or("the BPMN shape was not placed")?;
        let sheet = Arc::make_mut(&mut node.sheet);
        for (name, value) in [("Width", at.width), ("Height", at.height)] {
            insert(sheet, name, length(value));
        }
        for (name, formula, value) in [("LocPinX", "Width*0.5", at.width / 2.0), ("LocPinY", "Height*0.5", at.height / 2.0)] {
            insert(sheet, name, Cell::with_formula(formula, Some(Value::from_text(&number_text(value)))).with_unit("IN"));
        }
        position_heading(sheet, element, at);
        let mut fields = BTreeMap::new();
        fields.insert("BpmnId", element.id.as_str());
        fields.insert("BpmnName", element.name.as_str());
        fields.insert("BpmnDocumentation", element.doc.as_str());
        shape_fields(element, &mut fields);
        if let Some(event) = &element.event {
            if let Some(trigger) = trigger(event) {
                fields.insert("BpmnTriggerOrResult", trigger);
            } else {
                omitted += 1;
            }
        }
        write_properties(sheet, fields)?;
        name_shape(node, &element.name);
        if let Some(slot) = made.get_mut(semantic_index) {
            *slot = Some((shape.id, path));
        }
    }
    let mut connector_id = draw::page_stats(&doc, 1).map_or(0, |(highest, _)| highest);
    let mut connections = Vec::with_capacity(process.flows.len().saturating_mul(2));
    for flow in &process.flows {
        if start.elapsed() > TIME {
            return Err("the BPMN drawing exceeded the import time limit".to_owned());
        }
        let Some((from, to)) = ids.get(flow.source.as_str()).copied().zip(ids.get(flow.target.as_str()).copied()) else {
            omitted += 1;
            continue;
        };
        let ((begin_id, begin_path), (end_id, end_path)) =
            made.get(from).and_then(Option::as_ref).zip(made.get(to).and_then(Option::as_ref)).ok_or("a BPMN flow's shape is missing")?;
        let (source, target) = positions.get(from).zip(positions.get(to)).ok_or("a BPMN flow's endpoint is missing")?;
        let authored_endpoints = [from, to].iter().all(|index| process.elements.get(*index).is_some_and(|element| element.bounds.is_some()));
        let route: Vec<Point> = if authored_endpoints {
            flow.waypoints.iter().map(|point| paper.diagram(*point)).collect()
        } else {
            omitted += usize::from(!flow.waypoints.is_empty());
            Vec::new()
        };
        let (begin, end) = route.first().copied().zip(route.last().copied()).unwrap_or_else(|| endpoints(source, target));
        let begin_port = port(&mut doc, begin_path, source, begin)?;
        let end_port = port(&mut doc, end_path, target, end)?;
        connector_id = connector_id.checked_add(1).ok_or("no connector IDs are available")?;
        let (mut link, rows) = draw::imported_connector(connector_id, (*begin_id, begin_port, begin), (*end_id, end_port, end));
        decorate_flow(
            &mut doc,
            &mut link,
            flow,
            process.elements.get(from).and_then(|element| element.default_flow.as_deref()) == Some(flow.id.as_str()),
        )?;
        author_path(&mut link, begin, end, &route);
        let page = draw::page_mut(&mut doc, 1).ok_or("the BPMN page is missing")?;
        page.push_shape(Arc::new(link));
        connections.extend(rows);
    }
    let page = draw::page_mut(&mut doc, 1).ok_or("the BPMN page is missing")?;
    page.connects = Connects::from_vec(connections);
    let sheet = Arc::make_mut(&mut page.sheet);
    insert(sheet, "PageWidth", length(paper.width));
    insert(sheet, "PageHeight", length(paper.height));
    drop(ids);
    drop(process);
    let scope = diacraft_calc::Scope::Page(1);
    let room = room.saturating_sub(bytes.len() as u64);
    let model = diacraft_sheetxml::model::held_bytes_of([&doc], room);
    let evaluation = room.saturating_sub(model);
    if model > room || diacraft_calc::commit_scratch_estimate(&doc, scope) > evaluation {
        return Err("the BPMN drawing leaves no room to calculate its cells".to_owned());
    }
    let budget = diacraft_calc::Budget { bytes: evaluation, ..diacraft_calc::Budget::default() };
    let calculated = diacraft_calc::commit_in(&mut doc, &budget, crate::measure::eval_options(), scope);
    if calculated.budget_exhausted || calculated.memory_exhausted {
        return Err("the BPMN drawing exceeded the calculation budget".to_owned());
    }
    let notes = (omitted > 0).then(|| Note { class: "bpmn_omitted".to_owned(), count: omitted as u64, cases: Vec::new() }).into_iter().collect();
    Ok((doc, Imported { name: crate::shown(file, 160), notes, routed: 0, left_unrouted: 0 }))
}

fn name_shape(shape: &mut Shape, name: &str) {
    let text = Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(name))], ..Text::default() });
    // The BPMN group masters put their editable text in the last member, at the element's authored location.
    let last = shape.children.len().checked_sub(1);
    if let Some(label) = last.and_then(|index| shape.children.get_mut(index)) {
        Arc::make_mut(label).text = Some(text);
    } else {
        shape.text = Some(text);
    }
}

fn position_heading(sheet: &mut Sheet, element: &Element, at: &Node) {
    if !matches!(element.kind.as_str(), "participant" | "lane") {
        return;
    }
    let band = 0.26_f64;
    let (x, y, width, angle) = if element.horizontal {
        ((at.width / 2.0).min(band / 2.0), at.height / 2.0, at.height, std::f64::consts::FRAC_PI_2)
    } else {
        (at.width / 2.0, (at.height - band / 2.0).max(at.height / 2.0), at.width, 0.0)
    };
    for (name, value) in
        [("TxtPinX", x), ("TxtPinY", y), ("TxtWidth", width), ("TxtHeight", band), ("TxtLocPinX", width / 2.0), ("TxtLocPinY", band / 2.0)]
    {
        insert(sheet, name, length(value));
    }
    insert(sheet, "TxtAngle", Cell::constant(Value::from_text(&number_text(angle))).with_unit("RAD"));
}

struct Paper {
    width: f64,
    height: f64,
    origin: Point,
    bottom: f64,
}

impl Paper {
    fn diagram(&self, (x, y): Point) -> Point {
        (x / PER_INCH - self.origin.0 + MARGIN, self.bottom - y / PER_INCH + MARGIN)
    }
}

fn place(process: &Process, ids: &HashMap<&str, usize>) -> Reply<(Vec<Node>, Paper)> {
    let mut min = (0.0_f64, 0.0_f64);
    let mut max = (0.0_f64, 0.0_f64);
    let mut include = |(x, y): Point| {
        min = (min.0.min(x / PER_INCH), min.1.min(y / PER_INCH));
        max = (max.0.max(x / PER_INCH), max.1.max(y / PER_INCH));
    };
    for element in &process.elements {
        if let Some(rect) = element.bounds {
            include((rect.x, rect.y));
            include((rect.x + rect.width, rect.y + rect.height));
        }
    }
    for flow in &process.flows {
        for point in &flow.waypoints {
            include(*point);
        }
    }
    let mut paper = Paper { width: max.0 - min.0 + 2.0 * MARGIN, height: max.1 - min.1 + 2.0 * MARGIN, origin: min, bottom: max.1 };
    let mut layout = Graph::default();
    for element in &process.elements {
        let spec = find_master(master(element)).ok_or("a BPMN shape is not supported")?;
        let node = if let Some(rect) = element.bounds {
            let (x, y) = paper.diagram((rect.x + rect.width * 0.5, rect.y + rect.height * 0.5));
            Node { x, y, width: rect.width / PER_INCH, height: rect.height / PER_INCH }
        } else {
            Node { x: 0.0, y: 0.0, width: spec.width, height: spec.height }
        };
        layout.nodes.push(node);
    }
    if process.elements.iter().any(|element| element.bounds.is_none()) {
        layout.edges =
            process.flows.iter().filter_map(|edge| Some((*ids.get(edge.source.as_str())? as u32, *ids.get(edge.target.as_str())? as u32))).collect();
        let settings = Settings { style: Style::Flowchart(Direction::LeftToRight), gap_x: 0.5, gap_y: 0.65 };
        let placed = diacraft_layout::layout(&layout, &settings).map_err(|why| why.to_string())?;
        let x_min = placed.iter().zip(&layout.nodes).map(|(point, node)| point.0 - node.width / 2.0).fold(0.0, f64::min);
        let y_min = placed.iter().zip(&layout.nodes).map(|(point, node)| point.1 - node.height / 2.0).fold(0.0, f64::min);
        let start = if process.elements.iter().any(|element| element.bounds.is_some()) { paper.width } else { MARGIN };
        for ((element, node), point) in process.elements.iter().zip(&mut layout.nodes).zip(placed) {
            if element.bounds.is_none() {
                node.x = point.0 - x_min + start;
                node.y = point.1 - y_min + MARGIN;
                paper.width = paper.width.max(node.x + node.width / 2.0 + MARGIN);
                paper.height = paper.height.max(node.y + node.height / 2.0 + MARGIN);
            }
        }
    }
    if paper.width > MAX_DRAWING || paper.height > MAX_DRAWING {
        return Err("the BPMN diagram is too large to put on a page".to_owned());
    }
    Ok((layout.nodes, paper))
}

fn master(element: &Element) -> &'static str {
    match element.kind.as_str() {
        "startEvent" => "bpmn.start-event",
        "endEvent" => "bpmn.end-event",
        "intermediateCatchEvent" | "intermediateThrowEvent" | "boundaryEvent" => "bpmn.intermediate-event",
        "exclusiveGateway" | "inclusiveGateway" | "parallelGateway" | "complexGateway" | "eventBasedGateway" => "bpmn.gateway",
        "subProcess" | "adHocSubProcess" | "transaction" if element.expanded => "bpmn.expanded-sub-process",
        "subProcess" | "adHocSubProcess" | "transaction" => "bpmn.sub-process",
        "callActivity" => "bpmn.call-activity",
        "dataObject" | "dataObjectReference" | "dataInput" | "dataOutput" => "bpmn.data-object",
        "dataStore" | "dataStoreReference" => "bpmn.data-store",
        "participant" => "bpmn.pool",
        "lane" => "bpmn.lane",
        "group" => "bpmn.group",
        "textAnnotation" => "bpmn.text-annotation",
        _ => "bpmn.task",
    }
}

fn shape_fields(element: &Element, out: &mut BTreeMap<&str, &str>) {
    let (key, value) = match element.kind.as_str() {
        "userTask" => ("BpmnTaskType", "User"),
        "serviceTask" => ("BpmnTaskType", "Service"),
        "scriptTask" => ("BpmnTaskType", "Script"),
        "manualTask" => ("BpmnTaskType", "Manual"),
        "businessRuleTask" => ("BpmnTaskType", "Business Rule"),
        "sendTask" => ("BpmnTaskType", "Send"),
        "receiveTask" if element.trigger => ("BpmnTaskType", "Instantiating Receive"),
        "receiveTask" => ("BpmnTaskType", "Receive"),
        "startEvent" if element.non_interrupting => ("BpmnEventType", "Start (Non-Interrupting)"),
        "intermediateThrowEvent" => ("BpmnEventType", "Intermediate (Throwing)"),
        "boundaryEvent" if element.non_interrupting => ("BpmnEventType", "Intermediate (Non-Interrupting)"),
        "inclusiveGateway" => ("BpmnGatewayType", "Inclusive"),
        "parallelGateway" => ("BpmnGatewayType", "Parallel"),
        "complexGateway" => ("BpmnGatewayType", "Complex"),
        "eventBasedGateway" if element.trigger => ("BpmnGatewayType", "Exclusive Event (Instantiate)"),
        "eventBasedGateway" => ("BpmnExclusiveType", "Event"),
        "exclusiveGateway" => ("BpmnMarkerVisible", "1"),
        "callActivity" => ("BpmnBoundaryType", "Call"),
        "transaction" => ("BpmnBoundaryType", "Transaction"),
        "adHocSubProcess" => ("BpmnAdHoc", "1"),
        "subProcess" if element.trigger => ("BpmnBoundaryType", "Event"),
        _ => return,
    };
    out.insert(key, value);
}

fn trigger(kind: &str) -> Option<&'static str> {
    Some(match kind {
        "messageEventDefinition" => "Message",
        "timerEventDefinition" => "Timer",
        "errorEventDefinition" => "Error",
        "signalEventDefinition" => "Signal",
        "conditionalEventDefinition" => "Conditional",
        "escalationEventDefinition" => "Escalation",
        "compensateEventDefinition" => "Compensation",
        "terminateEventDefinition" => "Terminate",
        "cancelEventDefinition" => "Cancel",
        "linkEventDefinition" => "Link",
        "multipleEventDefinition" => "Multiple",
        "parallelMultipleEventDefinition" => "Parallel Multiple",
        _ => return None,
    })
}

fn endpoints(a: &Node, b: &Node) -> (Point, Point) {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    if dx.abs() >= dy.abs() {
        let side = if dx >= 0.0 { 0.5 } else { -0.5 };
        ((a.x + side * a.width, a.y), (b.x - side * b.width, b.y))
    } else {
        let side = 0.5 * dy.signum();
        ((a.x, a.y + side * a.height), (b.x, b.y - side * b.height))
    }
}

fn port(doc: &mut Document, path: &[u32], node: &Node, at: Point) -> Reply<u32> {
    let shape = draw::shape_mut(doc, 1, path).ok_or("a BPMN flow's shape is missing")?;
    let sheet = Arc::make_mut(&mut shape.sheet);
    let index = if let Some(index) = sheet.sections.iter().position(|section| section.name.as_str() == "Connection") {
        index
    } else {
        let index = sheet.sections.len();
        sheet.sections.push(Arc::new(Section::new("Connection", None)));
        index
    };
    let section = Arc::make_mut(sheet.sections.get_mut(index).ok_or("a BPMN shape's connection section is missing")?);
    let ix = u32::try_from(section.rows.len()).map_err(|_| "too many BPMN connection points")?.saturating_add(32);
    let mut row = Row { ix: Some(ix), ..Row::default() };
    let (x, y) = (at.0 - node.x + node.width / 2.0, at.1 - node.y + node.height / 2.0);
    for (key, dimension, prior, full) in [("X", "Width", x, node.width), ("Y", "Height", y, node.height)] {
        let formula = format!("{dimension}*{}", number_text(prior / full));
        row.cells.insert(CellName::new(key), Cell::with_formula(&formula, Some(Value::from_text(&number_text(prior)))).with_unit("IN"));
    }
    for name in ["DirX", "DirY", "Type"] {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text("0")));
    }
    section.rows.push(Arc::new(row));
    Ok(ix)
}

fn decorate_flow(doc: &mut Document, shape: &mut Shape, flow: &Flow, default: bool) -> Reply<()> {
    let master = match flow.kind.as_str() {
        "messageFlow" => "bpmn.message-flow",
        "association" => "bpmn.association",
        "dataInputAssociation" | "dataOutputAssociation" => "bpmn.data-association",
        _ => "bpmn.sequence-flow",
    };
    let spec = find_master(master).ok_or("the BPMN flow stencil is unavailable")?;
    shape.master = Some(ensure_master_in(doc, spec, crate::template::system_units()).map_err(|why| why.to_string())?);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.remove("EndArrow");
    let mut props = BTreeMap::from([("BpmnId", flow.id.as_str()), ("BpmnName", flow.name.as_str()), ("BpmnDocumentation", flow.doc.as_str())]);
    if flow.kind == "sequenceFlow" {
        props.insert(
            "BpmnConditionType",
            if default {
                "Default"
            } else if flow.condition.is_some() {
                "Expression"
            } else {
                "None"
            },
        );
        if let Some(condition) = flow.condition.as_deref() {
            props.insert("BpmnConditionExpression", condition);
        }
    } else if flow.kind == "association" && !flow.direction.is_empty() {
        props.insert("BpmnDirection", &flow.direction);
    }
    write_properties(sheet, props)?;
    if !flow.name.is_empty() {
        shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(flow.name.as_str()))], ..Text::default() }));
    }
    Ok(())
}

fn write_properties(sheet: &mut Sheet, fields: BTreeMap<&str, &str>) -> Reply<()> {
    for (field, text) in fields {
        let numeric = matches!(field, "BpmnAdHoc" | "BpmnMarkerVisible");
        let cell = if numeric {
            Cell::constant(Value::from_text(text))
        } else {
            let formula = format!("\"{}\"", text.replace('"', "\"\""));
            Cell::with_formula(&formula, Some(Value::from_text(text))).with_unit("STR")
        };
        sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(field), "Value"), cell).map_err(|why| why.to_string())?;
    }
    Ok(())
}

fn author_path(shape: &mut Shape, begin: Point, end: Point, authored: &[Point]) {
    let (sin, cos) = (end.1 - begin.1).atan2(end.0 - begin.0).sin_cos();
    let sheet = Arc::make_mut(&mut shape.sheet);
    if !authored.is_empty() {
        insert(sheet, "ConFixedCode", Cell::constant(Value::from_text("2")));
    }
    let Some(geometry) = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry") else { return };
    let rows = &mut Arc::make_mut(geometry).rows;
    let inferred = if authored.is_empty() { draw::route::route(begin, None, end, None) } else { Vec::new() };
    let points = if authored.is_empty() { inferred.as_slice() } else { authored };
    let last = points.len().saturating_sub(1);
    for (index, point) in points.iter().enumerate() {
        let (x, y) = (point.0 - begin.0, point.1 - begin.1);
        let mut row =
            Row { ix: u32::try_from(index + 1).ok(), row_type: Some(Arc::from(if index == 0 { "MoveTo" } else { "LineTo" })), ..Row::default() };
        let (x, y) = if index == 0 {
            (length(0.0), length(0.0))
        } else if index == last {
            // The authored path stays fixed except for the connector's frame and end.
            let width = (end.0 - begin.0).hypot(end.1 - begin.1);
            (Cell::with_formula("Width*1", Some(Value::from_text(&number_text(width)))).with_unit("IN"), length(0.0))
        } else {
            (length(x * cos + y * sin), length(y * cos - x * sin))
        };
        row.cells.insert(CellName::new("X"), x);
        row.cells.insert(CellName::new("Y"), y);
        rows.push(Arc::new(row));
    }
}

fn length(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value))).with_unit("IN")
}

fn insert(sheet: &mut Sheet, name: &str, cell: Cell) {
    sheet.cells.insert(CellName::new(name), cell);
}
