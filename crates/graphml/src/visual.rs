//! The declared graphics vocabulary. Geometry and label style are independent of GraphML topology.

use diacraft_color::Rgba;
use diacraft_container::xml::El;

use super::{
    Arrow, EdgeLook, Fill, Geometry, Glyph, Label, LineKind, MAX_EDGE_POINTS, MAX_ID, Meter, Names, NodeLook, Omissions, Reply, Stroke, Way, look,
    text,
};

fn bounded_number(text: &str, max: f64) -> Option<f64> {
    text.parse::<f64>().ok().filter(|n| n.is_finite() && n.abs() <= max)
}

fn coordinate(el: &El, name: &str) -> Option<f64> {
    bounded_number(el.attr(name)?, 720_000.0)
}

fn geometry(el: &El) -> Option<Geometry> {
    let x = coordinate(el, "x")?;
    let y = coordinate(el, "y")?;
    let width = coordinate(el, "width")?;
    let height = coordinate(el, "height")?;
    (width >= 0.001 && height >= 0.001).then_some(Geometry { x, y, width, height })
}

fn color(value: &str) -> Option<Rgba> {
    if value.starts_with('#') && value.len() == 7 { Rgba::from_hex(value) } else { None }
}

fn color_attr(el: &El, name: &str, notes: &mut Omissions) -> Option<Rgba> {
    let value = el.attr(name)?;
    let color = color(value);
    if color.is_none() {
        notes.styles += 1;
    }
    color
}

fn fill(el: &El, notes: &mut Omissions) -> Fill {
    if matches!(el.attr("transparent"), Some("true" | "1")) || matches!(el.attr("hasColor"), Some("false" | "0")) {
        return Fill::Clear;
    }
    if el.attr("color2").is_some() {
        notes.styles += 1;
    }
    color_attr(el, "color", notes).map_or(Fill::Default, Fill::Solid)
}

fn stroke(el: &El, notes: &mut Omissions) -> Stroke {
    let kind = match el.attr("type") {
        None | Some("line" | "solid") => LineKind::Solid,
        Some("dashed") => LineKind::Dash,
        Some("dotted") => LineKind::Dot,
        Some("dashed_dotted" | "dashdot") => LineKind::DashDot,
        Some("none") => LineKind::Clear,
        Some(_) => {
            notes.styles += 1;
            LineKind::Solid
        }
    };
    let width = el.attr("width").and_then(|v| bounded_number(v, 720.0)).filter(|n| *n >= 0.0);
    if width.is_none() && el.attr("width").is_some() {
        notes.styles += 1;
    }
    Stroke { color: color_attr(el, "color", notes), width, kind }
}

fn glyph(el: &El, notes: &mut Omissions) -> Glyph {
    match el.attr("type") {
        None | Some("rectangle") => Glyph::Rectangle,
        Some("roundrectangle" | "roundRectangle" | "round_rect") => Glyph::RoundRectangle,
        Some("ellipse" | "circle") => Glyph::Ellipse,
        Some("diamond") => Glyph::Diamond,
        Some("hexagon") => Glyph::Hexagon,
        Some("parallelogram") => Glyph::Parallelogram,
        Some("triangle") => Glyph::Triangle,
        Some("octagon") => Glyph::Octagon,
        Some("trapezoid" | "trapezium") => Glyph::Trapezoid,
        Some(_) => {
            notes.shapes += 1;
            Glyph::Rectangle
        }
    }
}

fn label(el: &El, notes: &mut Omissions) -> Reply<Label> {
    let text = text(el)?;
    if el.elements().next().is_some() {
        notes.labels += 1;
    }
    let font_size = el.attr("fontSize").and_then(|v| bounded_number(v, 288.0)).filter(|n| *n > 0.0);
    if font_size.is_none() && el.attr("fontSize").is_some() {
        notes.styles += 1;
    }
    let mut font_family = el.attr("fontFamily").filter(|v| !v.is_empty()).map(str::to_owned);
    if font_family.as_ref().is_some_and(|name| name.len() > MAX_ID) {
        font_family = None;
        notes.styles += 1;
    }
    let style = el.attr("fontStyle").unwrap_or("plain");
    let (bold, italic) = match style {
        "plain" | "normal" => (false, false),
        "bold" => (true, false),
        "italic" => (false, true),
        "bolditalic" | "boldItalic" => (true, true),
        _ => {
            notes.styles += 1;
            (false, false)
        }
    };
    Ok(Label {
        text,
        font_family,
        font_size,
        color: color_attr(el, "textColor", notes),
        bold,
        italic,
        visible: !matches!(el.attr("visible"), Some("false" | "0")),
    })
}

pub(super) fn node(data: &El, names: &Names, notes: &mut Omissions) -> Reply<Option<NodeLook>> {
    let mut nodes = data.elements().map(|el| (el, names.enter(el))).filter(|(el, scope)| look(scope, el));
    let Some((first, scope)) = nodes.next() else { return Ok(None) };
    notes.styles += nodes.count();
    if first.is("ProxyAutoBoundsNode") {
        for real in first.elements() {
            let outer = scope.enter(real);
            if !(real.is("Realizers") && look(&outer, real)) {
                continue;
            }
            let active = real.attr("active").and_then(|index| index.parse::<usize>().ok()).unwrap_or_default();
            if active != 0 {
                // All imported members remain editable and visible. Use the open group's frame rather than the folder's icon size.
                notes.groups += 1;
            }
            for candidate in real.elements() {
                let inner = outer.enter(candidate);
                if look(&inner, candidate) && candidate.is("GroupNode") {
                    return node_style(candidate, &inner, notes).map(Some);
                }
            }
        }
        notes.styles += 1;
        return Ok(Some(NodeLook::default()));
    }
    if !matches!(first.local(), "ShapeNode" | "GroupNode") {
        notes.shapes += 1;
    }
    node_style(first, &scope, notes).map(Some)
}

fn node_style(el: &El, names: &Names, notes: &mut Omissions) -> Reply<NodeLook> {
    let mut found = NodeLook::default();
    for child in el.elements() {
        let scope = names.enter(child);
        if !look(&scope, child) {
            notes.foreign += 1;
            continue;
        }
        match child.local() {
            "Geometry" if found.geometry.is_none() => {
                found.geometry = geometry(child);
                if found.geometry.is_none() {
                    notes.styles += 1;
                }
            }
            "Fill" => found.fill = fill(child, notes),
            "BorderStyle" => found.stroke = stroke(child, notes),
            "Shape" => found.glyph = glyph(child, notes),
            "NodeLabel" if found.label.is_none() => found.label = Some(label(child, notes)?),
            "NodeLabel" => notes.labels += 1,
            _ => notes.styles += 1,
        }
    }
    Ok(found)
}

fn path(el: &El, names: &Names, notes: &mut Omissions, meter: &mut Meter) -> Reply<Way> {
    let mut offset = |key| match el.attr(key) {
        Some(_) => coordinate(el, key).unwrap_or_else(|| {
            notes.styles += 1;
            0.0
        }),
        None => 0.0,
    };
    let (source, target) = ((offset("sx"), offset("sy")), (offset("tx"), offset("ty")));
    let mut bends = Vec::new();
    for child in el.elements() {
        let scope = names.enter(child);
        if child.is("Point") && look(&scope, child) {
            if bends.len() >= MAX_EDGE_POINTS {
                return Err("a GraphML connector has too many bends".to_owned());
            }
            let (Some(x), Some(y)) = (coordinate(child, "x"), coordinate(child, "y")) else {
                notes.styles += 1;
                continue;
            };
            meter.point()?;
            bends.push((x, y));
        } else {
            notes.styles += 1;
        }
    }
    Ok(Way { source, target, bends })
}

fn arrow(el: &El, end: &str, notes: &mut Omissions) -> Arrow {
    match el.attr(end) {
        None | Some("none") => Arrow::None,
        Some("standard" | "delta") => Arrow::Standard,
        Some("plain" | "open" | "short") => Arrow::Open,
        Some("diamond") => Arrow::Diamond,
        Some("circle") => Arrow::Circle,
        Some(_) => {
            notes.styles += 1;
            Arrow::Standard
        }
    }
}

pub(super) fn edge(data: &El, names: &Names, notes: &mut Omissions, meter: &mut Meter) -> Reply<Option<EdgeLook>> {
    let mut styles = data.elements().map(|el| (el, names.enter(el))).filter(|(el, scope)| look(scope, el));
    let Some((first, scope)) = styles.next() else { return Ok(None) };
    notes.styles += styles.count();
    if !first.is("PolyLineEdge") {
        notes.styles += 1;
    }
    let mut found = EdgeLook::default();
    for child in first.elements() {
        let names = scope.enter(child);
        if !look(&names, child) {
            notes.foreign += 1;
            continue;
        }
        match child.local() {
            "Path" if found.path.is_none() => found.path = Some(path(child, &names, notes, meter)?),
            "LineStyle" => found.stroke = stroke(child, notes),
            "Arrows" => found.arrows = Some((arrow(child, "source", notes), arrow(child, "target", notes))),
            "EdgeLabel" if found.label.is_none() => found.label = Some(label(child, notes)?),
            "EdgeLabel" => notes.labels += 1,
            _ => notes.styles += 1,
        }
    }
    Ok(Some(found))
}
