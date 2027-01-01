//! The diagrams of a file: the boxes and the points it gives its elements.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use diacraft_container::xml::El;

use super::{Reader, flag};
use crate::error::Error;
use crate::limits::{FONT_SIZES, MAX_COORDINATE, MAX_WAYPOINTS, MAX_WAYPOINTS_EACH};
use crate::model::{Of, Point};
use crate::names::{Colored, Space};
use crate::raw::{Bounds, Drawn, RawBounds, RawDiagram, RawEdge, RawShape, Source};
use crate::write::model::Look;

impl<'a> Reader<'a> {
    pub(super) fn diagram(&mut self, el: &'a El) -> Result<(), Error> {
        let at = self.raw.diagrams.len();
        let id = el.attr("id").map(str::trim).unwrap_or_default();
        let name = self.words(el, "name", id);
        let documentation = self.words(el, "documentation", id);
        let source = Source::Written(el.attr("resolution"));
        let settings = self.kept(el, Of::Diagram, id)?.into_iter().collect();
        self.raw.diagrams.push(RawDiagram { id, name: name.trim().into(), source, documentation, settings, ..RawDiagram::default() });
        // The styles of the labels stand after the plane that names them.
        self.text_sizes = self.label_styles(el)?;
        let mut has_plane = false;
        self.children(el, |reader, space, child| {
            // A diagram has one plane.
            if space == Space::Diagram && child.local() == "BPMNPlane" && !has_plane {
                has_plane = true;
                return reader.plane(child, at);
            }
            Ok(())
        })
    }

    /// The size of the font of each label style in the diagram `el`, by the id of the style. The first style with an id is the one that a label names.
    fn label_styles(&mut self, el: &'a El) -> Result<HashMap<&'a str, Option<f64>>, Error> {
        let mut sizes = HashMap::new();
        self.children(el, |reader, space, style| {
            let id = style.attr("id").map(str::trim).filter(|id| !id.is_empty());
            if let Some(id) = id.filter(|_| space == Space::Diagram && style.local() == "BPMNLabelStyle") {
                let mut font = None;
                reader.children(style, |_, space, child| {
                    if space == Space::Bounds && child.local() == "Font" && font.is_none() {
                        font = Some(child);
                    }
                    Ok(())
                })?;
                sizes.entry(id).or_insert_with(|| font.and_then(|font| font_size(font.attr("size")?)));
            }
            Ok(())
        })?;
        Ok(sizes)
    }

    fn plane(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let plane = self.attribute_reference(el, "bpmnElement");
        let page = self.foreign(el, "")?.page();
        let settings = self.kept(el, Of::Plane, "")?;
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.plane = plane;
            diagram.page = page;
            diagram.settings.extend(settings);
        }
        self.children(el, |reader, space, child| match (space, child.local()) {
            (Space::Diagram, "BPMNShape") => reader.shape(child, at),
            (Space::Diagram, "BPMNEdge") => reader.edge(child, at),
            _ => Ok(()),
        })
    }

    /// Makes `drawn` what the id of `el`, an element of a diagram, names. → the id.
    fn own_drawn(&mut self, el: &'a El, drawn: Drawn) -> &'a str {
        let id = el.attr("id").map(str::trim).unwrap_or_default();
        if id.is_empty() {
            return id;
        }
        match self.raw.drawn.entry(id) {
            Entry::Vacant(free) => {
                free.insert(drawn);
            }
            Entry::Occupied(_) => self.repeat(id),
        }
        id
    }

    fn shape(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let place = self.raw.diagrams.get(at).map_or(0, |diagram| diagram.shapes.len());
        let mut shape = RawShape {
            id: self.own_drawn(el, Drawn::Shape(at, place)),
            of: self.attribute_reference(el, "bpmnElement"),
            bounds: RawBounds::default(),
            label: None,
            text_size: None,
            is_expanded: flag(el, "isExpanded", false),
            has_marker: flag(el, "isMarkerVisible", false),
            is_vertical: !flag(el, "isHorizontal", true),
            look: Look::default(),
            settings: self.kept(el, Of::Shape, "")?.into_iter().collect(),
        };
        self.colors(el, Colored::Shape, &mut shape.look);
        let mut has_bounds = false;
        self.children(el, |reader, space, child| {
            match (space, child.local()) {
                (Space::Bounds, "Bounds") if !has_bounds => {
                    has_bounds = true;
                    shape.bounds = bounds(child);
                }
                (Space::Diagram, "BPMNLabel") => (shape.label, shape.text_size) = reader.label(child, &mut shape.look, &mut shape.settings)?,
                _ => {}
            }
            Ok(())
        })?;
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.shapes.push(shape);
        }
        Ok(())
    }

    /// The box of a label and the size of its text, each when it has a valid one, the color of its words into `look` and the place of its settings into `settings`.
    fn label(&mut self, el: &'a El, look: &mut Look, settings: &mut Vec<usize>) -> Result<(Option<Bounds>, Option<f64>), Error> {
        self.colors(el, Colored::Label, look);
        let place = self.kept(el, Of::Label, "")?;
        self.raw.kept.put(settings, place);
        let style = self.attribute_reference(el, "labelStyle").and_then(|style| style.id);
        let size = style.and_then(|style| self.text_sizes.get(style)).copied().flatten();
        let mut found = None;
        self.children(el, |_, space, child| {
            if space == Space::Bounds && child.local() == "Bounds" && found.is_none() {
                found = bounds(child).valid();
            }
            Ok(())
        })?;
        Ok((found, size))
    }

    fn edge(&mut self, el: &'a El, at: usize) -> Result<(), Error> {
        let place = self.raw.diagrams.get(at).map_or(0, |diagram| diagram.edges.len());
        let mut edge = RawEdge {
            id: self.own_drawn(el, Drawn::Edge(at, place)),
            of: self.attribute_reference(el, "bpmnElement"),
            from: self.attribute_reference(el, "sourceElement"),
            to: self.attribute_reference(el, "targetElement"),
            points: Vec::new(),
            is_whole: true,
            envelope: el.attr("messageVisibleKind").map(|kind| kind.trim() == "initiating"),
            label: None,
            text_size: None,
            name: "".into(),
            look: Look::default(),
            settings: self.kept(el, Of::Shape, "")?.into_iter().collect(),
        };
        self.colors(el, Colored::Edge, &mut edge.look);
        if let Some(name) = self.foreign(el, edge.id)?.attribute("name") {
            edge.name = self.text(name, edge.id);
        }
        let mut waypoints = 0_usize;
        self.children(el, |reader, space, child| {
            match (space, child.local()) {
                (Space::Points, "waypoint") => {
                    reader.waypoints = reader.waypoints.saturating_add(1);
                    if reader.waypoints > MAX_WAYPOINTS {
                        return Err(Error::too_large(format!("the diagrams have more than {MAX_WAYPOINTS} waypoints")));
                    }
                    waypoints = waypoints.saturating_add(1);
                    match point(child).filter(|_| waypoints <= MAX_WAYPOINTS_EACH) {
                        Some(point) => edge.points.push(point),
                        None => edge.is_whole = false,
                    }
                }
                (Space::Diagram, "BPMNLabel") => (edge.label, edge.text_size) = reader.label(child, &mut edge.look, &mut edge.settings)?,
                _ => {}
            }
            Ok(())
        })?;
        if waypoints > MAX_WAYPOINTS_EACH {
            edge.points = Vec::new();
        }
        if let Some(diagram) = self.raw.diagrams.get_mut(at) {
            diagram.edges.push(edge);
        }
        Ok(())
    }
}

/// The coordinate that `written` is, `None` when it is no number or too far away.
pub(super) fn coordinate(written: &str) -> Option<f64> {
    let value: f64 = written.trim().parse().ok()?;
    (value.is_finite() && value.abs() <= MAX_COORDINATE).then_some(value)
}

/// The size of a font that `written` is, `None` when it is no number or one that no label has.
fn font_size(written: &str) -> Option<f64> {
    coordinate(written).filter(|size| FONT_SIZES.contains(size))
}

fn point(el: &El) -> Option<Point> {
    el.attr("x").and_then(coordinate).zip(el.attr("y").and_then(coordinate))
}

fn bounds(el: &El) -> RawBounds {
    let of = |name: &str| el.attr(name).and_then(coordinate);
    RawBounds { x: of("x"), y: of("y"), width: of("width"), height: of("height") }
}
