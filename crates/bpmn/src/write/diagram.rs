//! The diagram of a page: where its shapes and flows stand.

use super::model::{Bounds, Edge, Key, Page, Plane, Shape};
use super::part::{Part, Place};
use super::writer::Writer;

impl Writer<'_> {
    pub(super) fn diagram(&mut self, page: &Page) {
        let (key, diagram) = (Key::Diagram(page.page), &page.diagram);
        let attributes = |writer: &mut Self| {
            writer.out.said("name", &diagram.name);
            writer.out.said("documentation", &diagram.documentation);
            writer.out.number("resolution", diagram.resolution);
        };
        self.element("bpmndi:BPMNDiagram", (key, Part::Itself), attributes, |writer| {
            let attributes = |writer: &mut Self| {
                let names = match page.plane {
                    Plane::Collaboration => Key::Collaboration(page.page),
                    Plane::Process => Key::PageProcess(page.page),
                    Plane::Activity(activity) => activity,
                };
                writer.refer("bpmnElement", (names, Part::Itself));
                writer.out.number("diacraft:pageX", diagram.page.x);
                writer.out.number("diacraft:pageY", diagram.page.y);
                writer.out.number("diacraft:pageWidth", diagram.page.width);
                writer.out.number("diacraft:pageHeight", diagram.page.height);
            };
            writer.drawn("bpmndi:BPMNPlane", (key, Part::Plane), attributes, |writer| {
                for shape in &diagram.shapes {
                    writer.shape(shape);
                }
                for edge in &diagram.edges {
                    writer.edge(edge);
                }
            });
        });
    }

    fn shape(&mut self, shape: &Shape) {
        let attributes = |writer: &mut Self| {
            writer.refer("bpmnElement", (shape.of, Part::Itself));
            writer.flag("isHorizontal", shape.is_horizontal);
            writer.flag("isExpanded", shape.is_expanded);
            writer.flag("isMarkerVisible", shape.has_marker);
            writer.color("color:background-color", shape.look.fill);
            writer.color("color:border-color", shape.look.line);
        };
        self.drawn("bpmndi:BPMNShape", (shape.of, Part::Drawn), attributes, |writer| {
            writer.bounds(&shape.bounds);
            writer.label(shape.of, shape.label.as_ref(), shape.look.text);
        });
    }

    fn edge(&mut self, edge: &Edge) {
        let attributes = |writer: &mut Self| {
            if edge.names_element {
                writer.refer("bpmnElement", (edge.key, Part::Itself));
            }
            if let Some(from) = edge.from {
                writer.refer("sourceElement", (from, Part::Drawn));
            }
            if let Some(to) = edge.to {
                writer.refer("targetElement", (to, Part::Drawn));
            }
            if let Some(is_initiating) = edge.is_initiating {
                writer.out.attribute("messageVisibleKind", if is_initiating { "initiating" } else { "non_initiating" });
            }
            writer.out.said("diacraft:name", &edge.name);
            writer.color("color:border-color", edge.look.line);
        };
        self.drawn("bpmndi:BPMNEdge", (edge.key, Part::Drawn), attributes, |writer| {
            for (x, y) in &edge.points {
                writer.out.begin("di:waypoint");
                writer.out.number("x", *x);
                writer.out.number("y", *y);
                writer.out.end();
            }
            writer.label(edge.key, edge.label.as_ref(), edge.look.text);
        });
    }

    fn label(&mut self, of: Key, label: Option<&Option<Bounds>>, color: Option<[u8; 3]>) {
        let Some(bounds) = label else { return };
        self.drawn(
            "bpmndi:BPMNLabel",
            (of, Part::Label),
            |writer| writer.color("color:color", color),
            |writer| {
                if let Some(bounds) = bounds {
                    writer.bounds(bounds);
                }
            },
        );
    }

    /// Writes an element of the diagram: [`Writer::element`] with the extension that is kept for it before `content`.
    fn drawn(&mut self, name: &'static str, at: Place, attributes: impl FnOnce(&mut Self), content: impl FnOnce(&mut Self)) {
        self.element(name, at, attributes, |writer| {
            let kept = writer.kept_content(at);
            if !kept.is_empty() {
                writer.out.begin("di:extension");
                writer.kept(kept);
                writer.out.end();
            }
            content(writer);
        });
    }

    fn bounds(&mut self, bounds: &Bounds) {
        self.out.begin("dc:Bounds");
        self.out.number("x", bounds.x);
        self.out.number("y", bounds.y);
        self.out.number("width", bounds.width);
        self.out.number("height", bounds.height);
        self.out.end();
    }

    fn flag(&mut self, name: &'static str, is_so: Option<bool>) {
        if let Some(is_so) = is_so {
            self.out.attribute(name, if is_so { "true" } else { "false" });
        }
    }

    fn color(&mut self, name: &'static str, color: Option<[u8; 3]>) {
        if let Some([red, green, blue]) = color {
            self.out.attribute(name, &format!("#{red:02x}{green:02x}{blue:02x}"));
        }
    }
}
