//! GraphML topology, attributes and its drawing extensions. Only the public XML formats are read; nothing is fetched.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use diacraft_color::Rgba;
use diacraft_container::xml::{self, El, Node as XmlNode, XmlError, XmlLimits};
use diacraft_sheetxml::ns::{Scope, Vocabulary, frame_bytes};

mod graph;
mod visual;

pub const MAX_INPUT: usize = 16 * 1024 * 1024;
const MAX_XML_ITEMS: usize = 240_000;
const MAX_XML_DEPTH: usize = 48;
const MAX_TEXT: usize = 16_384;
const MAX_ID: usize = 1_024;
const MAX_KEYS: usize = 2_048;
const MAX_NODES: usize = 8_192;
const MAX_EDGES: usize = 16_384;
const MAX_PROPERTIES: usize = 65_536;
const MAX_POINTS: usize = 65_536;
const MAX_EDGE_POINTS: usize = 256;
const GRAPH_NS: &str = "http://graphml.graphdrawing.org/xmlns";
const GRAPH_NS_LONG: &str = "http://graphml.graphdrawing.org/xmlns/graphml";
const LOOK_NS: &str = "http://www.yworks.com/xml/graphml";

pub type Point = (f64, f64);

#[derive(Clone, Copy, Default)]
struct GraphVocabulary;

impl Vocabulary for GraphVocabulary {
    fn reads(self, uri: Option<&str>) -> bool {
        matches!(uri, None | Some(GRAPH_NS | GRAPH_NS_LONG))
    }
}

type Names = Scope<GraphVocabulary>;
type Reply<T> = Result<T, String>;

fn look(names: &Names, el: &El) -> bool {
    names.classify(el, |uri| uri == Some(LOOK_NS))
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Omissions {
    pub foreign: usize,
    pub data: usize,
    pub styles: usize,
    pub shapes: usize,
    pub labels: usize,
    pub ports: usize,
    pub hyperedges: usize,
    pub groups: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Drawing {
    pub graphs: Vec<Graph>,
    pub omissions: Omissions,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Graph {
    pub id: String,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    /// Parent node's position in this graph's flattened, parent-before-child node list.
    pub parent: Option<usize>,
    pub group: bool,
    pub appearance: NodeLook,
    pub properties: Vec<Property>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub id: Option<String>,
    pub source: usize,
    pub target: usize,
    pub directed: bool,
    pub appearance: EdgeLook,
    pub properties: Vec<Property>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Property {
    pub label: String,
    pub value: Scalar,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Scalar {
    Text(String),
    Boolean(bool),
    /// An exactly representable author integer or a finite floating-point number.
    Number(f64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glyph {
    #[default]
    Rectangle,
    RoundRectangle,
    Ellipse,
    Diamond,
    Hexagon,
    Parallelogram,
    Triangle,
    Octagon,
    Trapezoid,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fill {
    #[default]
    Default,
    Clear,
    Solid(Rgba),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LineKind {
    #[default]
    Solid,
    Dash,
    Dot,
    DashDot,
    Clear,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stroke {
    pub color: Option<Rgba>,
    pub width: Option<f64>,
    pub kind: LineKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    pub text: String,
    pub font_family: Option<String>,
    pub font_size: Option<f64>,
    pub color: Option<Rgba>,
    pub bold: bool,
    pub italic: bool,
    pub visible: bool,
}

impl Label {
    pub fn plain(text: String) -> Self {
        Self { text, font_family: None, font_size: None, color: None, bold: false, italic: false, visible: true }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeLook {
    pub geometry: Option<Geometry>,
    pub glyph: Glyph,
    pub fill: Fill,
    pub stroke: Stroke,
    pub label: Option<Label>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    None,
    Standard,
    Open,
    Diamond,
    Circle,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Way {
    /// Logical port offsets in source units relative to the centres of the end nodes.
    pub source: Point,
    pub target: Point,
    /// Absolute bend coordinates, in the same source units as node geometry.
    pub bends: Vec<Point>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EdgeLook {
    pub path: Option<Way>,
    pub stroke: Stroke,
    pub arrows: Option<(Arrow, Arrow)>,
    pub label: Option<Label>,
}

struct Meter {
    left: usize,
    properties: usize,
    bends: usize,
}

impl Meter {
    fn charge(&mut self, bytes: usize) -> Reply<()> {
        self.left = self.left.checked_sub(bytes).ok_or("the GraphML drawing exceeds the available memory budget")?;
        Ok(())
    }

    fn property(&mut self, name: &str, value: &Scalar) -> Reply<()> {
        self.properties += 1;
        if self.properties > MAX_PROPERTIES {
            return Err("the GraphML drawing has too many data values".to_owned());
        }
        let bytes = match value {
            Scalar::Text(text) => text.len(),
            Scalar::Number(_) | Scalar::Boolean(_) => 0,
        };
        // A Property row: names, label, type, value and the retained strings.
        self.charge(1_024 + name.len().saturating_add(bytes).saturating_mul(2))
    }

    fn point(&mut self) -> Reply<()> {
        self.bends += 1;
        if self.bends > MAX_POINTS {
            return Err("the GraphML drawing has too many edge bends".to_owned());
        }
        self.charge(1_024)
    }
}

/// A direct text value, bounded before copying its runs. Text is not interpreted as markup or a formula.
fn text(el: &El) -> Reply<String> {
    let mut result = String::new();
    for child in &el.children {
        if let XmlNode::Text(part) | XmlNode::CData(part) = child {
            if result.len().saturating_add(part.len()) > MAX_TEXT {
                return Err("a GraphML text value is too long".to_owned());
            }
            result.push_str(part);
        }
    }
    Ok(result)
}

fn check_names(root: &El, room: usize) -> Reply<()> {
    let mut remaining = u64::try_from(room).unwrap_or(u64::MAX);
    let mut pending = vec![root];
    while let Some(el) = pending.pop() {
        let mut prefixes = 0usize;
        let mut bytes = 0u64;
        for (name, value) in el.attrs.iter().filter(|(name, _)| name == "xmlns" || name.starts_with("xmlns:")) {
            prefixes += 1;
            bytes = bytes.saturating_add(u64::try_from(name.len().saturating_mul(2).saturating_add(value.len())).unwrap_or(u64::MAX));
        }
        if prefixes > 64 {
            return Err("a GraphML element declares too many namespaces".to_owned());
        }
        if prefixes != 0 {
            remaining = remaining.checked_sub(frame_bytes(prefixes, bytes)).ok_or("GraphML namespace declarations exceed the memory budget")?;
        }
        pending.extend(el.elements());
    }
    Ok(())
}

/// Reads a whole original drawing within the working memory allowance; the caller can then create editable shapes.
pub fn read(bytes: &[u8], room: usize) -> Reply<Drawing> {
    if bytes.len() > MAX_INPUT {
        return Err(format!("a GraphML file is at most {MAX_INPUT} bytes"));
    }
    let usable = room.checked_sub(bytes.len()).ok_or("the GraphML source exceeds the available memory budget")?;
    let xml_budget = usable / 2;
    let namespace_budget = xml_budget / 4;
    let size = xml::parse_size(bytes);
    let string_bytes = usize::try_from(size.text_bytes.saturating_add(size.copy_bytes)).unwrap_or(usize::MAX);
    let items = (xml_budget - namespace_budget).checked_sub(string_bytes).ok_or("the GraphML XML exceeds the available memory budget")? / 256;
    let limits = XmlLimits { max_depth: MAX_XML_DEPTH, max_nodes: items.min(MAX_XML_ITEMS), max_attr_bytes: MAX_TEXT };
    let root = xml::parse_with(bytes, &limits).map_err(|error| match error {
        XmlError::EntityRefused { .. } => "GraphML DTDs or entity declarations and references are not allowed",
        XmlError::Malformed { .. } => "the GraphML XML is not well-formed or the encoding is unsupported",
        _ => "the GraphML XML exceeds a nesting, element or attribute limit",
    })?;
    check_names(&root, namespace_budget)?;
    let names = Names::empty().enter(&root);
    if !names.is(&root, "graphml") {
        return Err("the XML root must be a GraphML graphml element".to_owned());
    }
    graph::read(&root, &names, &mut Meter { left: usable / 2, properties: 0, bends: 0 })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]
    use super::*;

    const ROOM: usize = 64 * 1024 * 1024;

    #[test]
    fn exact_namespaces_and_key_identifiers_have_distinct_meanings() {
        let bytes = br#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:x="urn:unrelated" xmlns:y="http://www.yworks.com/xml/graphml">
          <key id="k1" attr.name="Weight" attr.type="long" for="node"><default>9007199254740993</default></key>
          <key id="k2" attr.name="Weight" attr.type="double" for="node"/>
          <graph edgedefault="directed">
             <x:node id="not-a-node"/>
             <node id="actual"><data key="k2">1.75</data>
               <data key="style"><y:ShapeNode><x:Geometry x="1" y="2" width="72" height="36"/>
                  <y:Geometry x="18" y="-25" width="54" height="36"/><y:Shape type="unlisted-star"/>
               </y:ShapeNode></data>
             </node>
          </graph>
        </graphml>"#;
        let drawing = read(bytes, ROOM).unwrap();
        let nodes = &drawing.graphs[0].nodes;
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].appearance.geometry.unwrap().x, 18.0);
        assert_eq!(nodes[0].appearance.glyph, Glyph::Rectangle);
        assert_eq!(drawing.omissions.shapes, 1);
        assert_eq!(nodes[0].properties[0], Property { label: "Weight".to_owned(), value: Scalar::Number(1.75) });
        assert_eq!(nodes[0].properties[1], Property { label: "Weight".to_owned(), value: Scalar::Text("9007199254740993".to_owned()) });
        assert!(drawing.omissions.foreign >= 2 && drawing.omissions.data > 0);
    }

    #[test]
    fn invalid_xml_dangling_endpoints_and_dupes_are_refused_in_words() {
        let doctype = br#"<!DOCTYPE graphml [<!ENTITY name 'payload'>]><graphml><graph edgedefault="undirected"/></graphml>"#;
        assert!(read(doctype, ROOM).unwrap_err().contains("DTDs"));
        let dangling = br#"<graphml><graph edgedefault="undirected"><node id="a"/><edge source="a" target="b"/></graph></graphml>"#;
        assert!(read(dangling, ROOM).unwrap_err().contains("not a node"));
        let duplicate = br#"<graphml><graph edgedefault="directed"><node id="a"/><node id="a"/></graph></graphml>"#;
        assert!(read(duplicate, ROOM).unwrap_err().contains("repeats a node identifier"));
    }

    #[test]
    fn small_xml_cannot_expand_default_values_into_an_unbounded_model() {
        let input = format!(
            "<graphml><key id=\"1\" for=\"node\" attr.type=\"string\"><default>{}</default></key><graph edgedefault=\"directed\">{}</graph></graphml>",
            "t".repeat(4_000),
            (0..100).map(|id| format!("<node id=\"n{id}\"/>")).collect::<String>()
        );
        assert!(read(input.as_bytes(), 200_000).unwrap_err().contains("memory budget"));
        assert!(
            read(
                format!(
                    "<graphml><graph edgedefault=\"directed\"><node id=\"n\"><data key=\"d\">{}</data></node></graph></graphml>",
                    "x".repeat(MAX_TEXT + 1)
                )
                .as_bytes(),
                ROOM
            )
            .unwrap_err()
            .contains("text value is too long")
        );
    }
}
