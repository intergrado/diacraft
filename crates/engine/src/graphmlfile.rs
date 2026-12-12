//! GraphML openings build ordinary editable DiaCraft shapes, groups, connectors and Shape Data.

use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Connects, Document, Links, Row, RowKey, Section, Shape, ShapeList, ShapeType, Sheet, Text, TextPart, Value,
};
use diacraft_graphml::{Arrow, Edge, Fill, Graph, Label, LineKind, Node, Omissions, Point, Property, Scalar, Stroke};

use crate::import::{Imported, Note};
use crate::stencil::number_text;

mod geometry;

use geometry::{Frame, PER_INCH, minus, node_glyph, plus};

type Reply<T> = Result<T, String>;

pub(crate) fn matches(name: &str) -> bool {
    Path::new(name).extension().and_then(|value| value.to_str()).is_some_and(|ext| ext.eq_ignore_ascii_case("graphml"))
}

/// The early admission limit at native, web and command-line file doors.
pub fn file_limit(name: &str) -> Option<u64> {
    matches(name).then_some(diacraft_graphml::MAX_INPUT as u64)
}

/// Read an import for a headless export. Other file types pass through.
pub fn read_unattended(bytes: &[u8], name: &str) -> Reply<Option<(Document, Imported)>> {
    if !matches(name) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(Some)
}

pub(crate) fn read(bytes: &[u8], name: &str, room: u64) -> Reply<(Document, Imported)> {
    let source = diacraft_graphml::read(bytes, usize::try_from(room).unwrap_or(usize::MAX))?;
    let file = Path::new(name).file_name().and_then(|name| name.to_str()).unwrap_or_default();
    let stem = Path::new(file).file_stem().and_then(|stem| stem.to_str()).unwrap_or_default();
    let mut doc = Document::new_blank();
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    for (index, graph) in source.graphs.iter().enumerate() {
        let page = if index == 0 { 1 } else { doc.add_page(None).map_err(|why| why.to_string())? };
        build_page(&mut doc, page, graph)?;
        let name = graph.id.trim().chars().take(31).collect::<String>();
        if !name.is_empty()
            && doc.check_free_page_name(&name, Some(page)).is_ok()
            && let Some(page) = page_mut(&mut doc, page)
        {
            page.name = Arc::from(name);
        }
    }
    let imported = Imported { name: crate::shown(file, 160), notes: notices(source.omissions), routed: 0, left_unrouted: 0 };
    Ok((doc, imported))
}

fn notices(notes: Omissions) -> Vec<Note> {
    [
        ("graphml_foreign", notes.foreign),
        ("graphml_data_text", notes.data),
        ("graphml_shapes", notes.shapes),
        ("graphml_styles", notes.styles),
        ("graphml_labels", notes.labels),
        ("graphml_ports", notes.ports),
        ("graphml_hyperedges", notes.hyperedges),
        ("graphml_groups", notes.groups),
    ]
    .into_iter()
    .filter(|(_, count)| *count != 0)
    .map(|(class, count)| Note { class: class.to_owned(), count: count as u64, cases: Vec::new() })
    .collect()
}

fn build_page(doc: &mut Document, page: u32, graph: &Graph) -> Reply<()> {
    let frames = geometry::frames(graph)?;
    let routes = graph.edges.iter().map(|edge| geometry::route(edge, graph, &frames)).collect::<Reply<Vec<_>>>()?;
    let (shift, (width, height)) = geometry::page_frame(&frames, &routes)?;
    let mut shapes = Vec::with_capacity(graph.nodes.len());
    for (index, (node, frame)) in graph.nodes.iter().zip(&frames).enumerate() {
        let local = match node.parent {
            Some(parent) => minus(frame.pin, frames.get(parent).ok_or("a GraphML member has no group frame")?.origin()),
            None => plus(frame.pin, shift),
        };
        shapes.push(Some(make_node(local_id(index)?, node, *frame, local)?));
    }
    let mut connectors = Vec::with_capacity(graph.edges.len());
    let mut glue = Vec::with_capacity(graph.edges.len().saturating_mul(2));
    for (index, (edge, path)) in graph.edges.iter().zip(routes).enumerate() {
        let (Some(begin), Some(end)) = (path.first().copied(), path.last().copied()) else {
            return Err("a GraphML connector has no endpoints".to_owned());
        };
        let begin = connection(&mut shapes, &frames, edge.source, begin, shift)?;
        let end = connection(&mut shapes, &frames, edge.target, end, shift)?;
        let (mut connector, here) = crate::draw::imported_connector(local_id(graph.nodes.len().saturating_add(index))?, begin, end);
        let shifted: Vec<_> = path.into_iter().map(|point| plus(point, shift)).collect();
        geometry::write_route(&mut connector, &shifted, edge.appearance.path.is_some() || edge.source == edge.target)?;
        decorate_edge(&mut connector, edge)?;
        glue.extend(here);
        connectors.push(Arc::new(connector));
    }
    let mut roots = tree(&graph.nodes, shapes)?;
    roots.extend(connectors);
    let Some(page) = page_mut(doc, page) else { return Err("a GraphML page disappeared".to_owned()) };
    let sheet = Arc::make_mut(&mut page.sheet);
    put(sheet, "PageWidth", length_cell(width));
    put(sheet, "PageHeight", length_cell(height));
    cell(sheet, "DrawingResizeType", "2");
    cell(sheet, "DrawingSizeType", "3");
    for shape in roots {
        page.push_shape(shape);
    }
    page.connects = Connects::from_vec(glue);
    Ok(())
}

fn tree(nodes: &[Node], mut shapes: Vec<Option<Shape>>) -> Reply<Vec<Arc<Shape>>> {
    let mut roots = Vec::new();
    let mut children = vec![Vec::new(); shapes.len()];
    for (index, node) in nodes.iter().enumerate().rev() {
        let mut shape = shapes.get_mut(index).and_then(Option::take).ok_or("a GraphML node is missing its shape")?;
        let members = children.get_mut(index).ok_or("a GraphML group is missing")?;
        members.reverse();
        shape.children = ShapeList::from_vec(std::mem::take(members));
        let shape = Arc::new(shape);
        if let Some(parent) = node.parent {
            children.get_mut(parent).ok_or("a GraphML node is missing its parent")?.push(shape);
        } else {
            roots.push(shape);
        }
    }
    roots.reverse();
    Ok(roots)
}

fn page_mut(doc: &mut Document, id: u32) -> Option<&mut diacraft_doc::Page> {
    let index = doc.pages.iter().position(|page| page.id == id)?;
    doc.pages.get_mut(index).map(Arc::make_mut)
}

fn local_id(index: usize) -> Reply<u32> {
    u32::try_from(index.saturating_add(1)).map_err(|_| "the GraphML graph has too many shapes".to_owned())
}

fn make_node(id: u32, node: &Node, frame: Frame, local: Point) -> Reply<Shape> {
    let kind = if node.group { ShapeType::Group } else { ShapeType::Shape };
    let mut shape = Shape { kind, ..Shape::new(id) };
    shape.name = Some(Arc::from(crate::shown(&node.id, 128)));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    geometry::write_node(sheet, node_glyph(node), frame.size)?;
    if node.group {
        group_label(sheet, frame);
    }
    for (name, value) in [("PinX", local.0), ("PinY", local.1), ("Width", frame.size.0), ("Height", frame.size.1)] {
        put(sheet, name, length_cell(value));
    }
    put(sheet, "LocPinX", share("Width", 0.5, frame.size.0));
    put(sheet, "LocPinY", share("Height", 0.5, frame.size.1));
    cell(sheet, "ObjType", "1");
    style(sheet, node.appearance.stroke, node.appearance.fill, node.group);
    properties(sheet, &node.properties);
    if let Some(label) = &node.appearance.label {
        label_style(sheet, label)?;
        shape.text = Some(native_text(label));
    }
    Ok(shape)
}

fn group_label(sheet: &mut Sheet, frame: Frame) {
    put(sheet, "TxtPinX", share("Width", 0.5, frame.size.0));
    let label_y = 0.84;
    put(sheet, "TxtPinY", share("Height", label_y, frame.size.1));
    put(sheet, "TxtHeight", length_cell(0.26));
    put(sheet, "TxtLocPinY", length_cell(0.13));
}

fn connection(shapes: &mut [Option<Shape>], frames: &[Frame], index: usize, point: Point, shift: Point) -> Reply<(u32, u32, Point)> {
    let shape = shapes.get_mut(index).and_then(Option::as_mut).ok_or("a GraphML connector's node is missing")?;
    let frame = *frames.get(index).ok_or("a GraphML connector's frame is missing")?;
    let (x, y) = minus(point, frame.origin());
    let sheet = Arc::make_mut(&mut shape.sheet);
    let section_at = sheet.sections.iter().position(|section| section.name.as_str() == "Connection");
    let section_at = match section_at {
        Some(index) => index,
        None => {
            let index = sheet.sections.len();
            sheet.sections.push(Arc::new(Section::new("Connection", None)));
            index
        }
    };
    let section = Arc::make_mut(sheet.sections.get_mut(section_at).ok_or("a GraphML node has no connection section")?);
    // Keep the basic master's own perimeter rows, which use low indices.
    let ix = local_id(section.rows.len())?.saturating_add(31);
    let mut row = Row { ix: Some(ix), ..Row::default() };
    row.cells.insert(CellName::new("X"), share("Width", x / frame.size.0, frame.size.0));
    row.cells.insert(CellName::new("Y"), share("Height", y / frame.size.1, frame.size.1));
    for name in ["DirX", "DirY", "Type"] {
        row.cells.insert(CellName::new(name), Cell::constant(Value::from_text("0")));
    }
    section.rows.push(Arc::new(row));
    Ok((shape.id, ix, plus(point, shift)))
}

fn decorate_edge(shape: &mut Shape, edge: &Edge) -> Reply<()> {
    if let Some(name) = &edge.id {
        shape.name = Some(Arc::from(crate::shown(name, 128)));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (first, last) = edge.appearance.arrows.unwrap_or((Arrow::None, if edge.directed { Arrow::Standard } else { Arrow::None }));
    cell(sheet, "BeginArrow", arrow(first));
    cell(sheet, "EndArrow", arrow(last));
    style(sheet, edge.appearance.stroke, Fill::Clear, false);
    properties(sheet, &edge.properties);
    if let Some(label) = &edge.appearance.label {
        label_style(sheet, label)?;
        shape.text = Some(native_text(label));
    }
    Ok(())
}

fn arrow(arrow: Arrow) -> &'static str {
    match arrow {
        Arrow::None => "0",
        Arrow::Standard => "4",
        Arrow::Open => "1",
        Arrow::Diamond => "13",
        Arrow::Circle => "10",
    }
}

fn style(sheet: &mut Sheet, stroke: Stroke, fill: Fill, group: bool) {
    let pattern = match stroke.kind {
        LineKind::Solid => "1",
        LineKind::Dash => "2",
        LineKind::Dot => "3",
        LineKind::DashDot => "4",
        LineKind::Clear => "0",
    };
    cell(sheet, "LinePattern", pattern);
    if let Some(color) = stroke.color {
        cell(sheet, "LineColor", &format!("#{}", color.hex()));
    }
    if let Some(width) = stroke.width {
        put(sheet, "LineWeight", length_cell(width / PER_INCH));
    }
    match fill {
        Fill::Default if group => cell(sheet, "FillPattern", "0"),
        Fill::Default => {}
        Fill::Clear => cell(sheet, "FillPattern", "0"),
        Fill::Solid(color) => {
            cell(sheet, "FillPattern", "1");
            cell(sheet, "FillForegnd", &format!("#{}", color.hex()));
        }
    }
}

fn label_style(sheet: &mut Sheet, label: &Label) -> Reply<()> {
    let mut chars = |name, cell| sheet.set_cell(&CellAddr::in_row("Character", None, RowKey::Ix(0), name), cell).map_err(|why| why.to_string());
    if let Some(size) = label.font_size {
        chars("Size", length_cell(size / PER_INCH))?;
    }
    if let Some(color) = label.color {
        chars("Color", Cell::constant(Value::from_text(&format!("#{}", color.hex()))))?;
    }
    if let Some(font) = &label.font_family {
        chars("Font", Cell::constant(Value::from_text(font)).with_unit("STR"))?;
    }
    let bits = u8::from(label.bold) + 2 * u8::from(label.italic);
    if bits > 0 {
        chars("Style", Cell::constant(Value::from_text(&bits.to_string())))?;
    }
    if !label.visible {
        cell(sheet, "HideText", "1");
    }
    Ok(())
}

fn native_text(label: &Label) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(label.text.as_str()))], ..Text::default() })
}

fn properties(sheet: &mut Sheet, props: &[Property]) {
    if props.is_empty() {
        return;
    }
    let mut section = Section::new("Property", None);
    for (index, property) in props.iter().enumerate() {
        let mut row = Row { name: Some(Arc::from(format!("GraphML_{}", index + 1))), ..Row::default() };
        let (kind, value) = match &property.value {
            Scalar::Text(text) => ("0", Cell::constant(Value::from_text(text)).with_unit("STR")),
            Scalar::Boolean(value) => ("3", Cell::constant(Value::from_text(if *value { "1" } else { "0" }))),
            Scalar::Number(value) => ("2", Cell::constant(Value::from_number(*value).unwrap_or_else(|| Value::from_text(&value.to_string())))),
        };
        for (name, value) in [
            ("Label", Cell::constant(Value::from_text(&property.label)).with_unit("STR")),
            ("Type", Cell::constant(Value::from_text(kind))),
            ("Value", value),
        ] {
            row.cells.insert(CellName::new(name), value);
        }
        section.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(section));
}

fn put(sheet: &mut Sheet, name: &str, value: Cell) {
    sheet.cells.insert(CellName::new(name), value);
}

fn cell(sheet: &mut Sheet, name: &str, value: &str) {
    put(sheet, name, Cell::constant(Value::from_text(value)));
}

fn length_cell(value: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(value))).with_unit("IN")
}

fn share(axis: &str, fraction: f64, length: f64) -> Cell {
    Cell::with_formula(&format!("{axis}*{}", number_text(fraction)), Some(Value::from_text(&number_text(fraction * length)))).with_unit("IN")
}
