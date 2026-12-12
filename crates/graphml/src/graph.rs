//! The GraphML structural layer and typed attributes.

use std::collections::{HashMap, HashSet};

use diacraft_container::xml::El;

use super::{
    Drawing, Edge, EdgeLook, Graph, Label, MAX_EDGES, MAX_ID, MAX_KEYS, MAX_NODES, Meter, Names, Node, NodeLook, Omissions, Property, Reply, Scalar,
    text, visual,
};

const MAX_GRAPHS: usize = 128;
const MAX_GROUP_NESTING: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Domain {
    Node,
    Edge,
    Other,
    All,
}

impl Domain {
    fn takes(self, domain: Domain) -> bool {
        self == domain || self == Self::All
    }
}

#[derive(Clone, Copy)]
enum Kind {
    Text,
    Boolean,
    Integer,
    Number,
    Unknown,
    Graphics,
}

struct Key {
    id: String,
    label: String,
    domain: Domain,
    kind: Kind,
    default: Option<Scalar>,
}

#[derive(Default)]
struct Keys {
    by_id: HashMap<String, usize>,
    ordered: Vec<Key>,
    defaults: Vec<usize>,
}

enum Appearance {
    Node(NodeLook),
    Edge(EdgeLook),
}

impl Appearance {
    fn domain(&self) -> Domain {
        match self {
            Self::Node(_) => Domain::Node,
            Self::Edge(_) => Domain::Edge,
        }
    }

    fn set_label(&mut self, text: String) {
        let label = match self {
            Self::Node(style) => &mut style.label,
            Self::Edge(style) => &mut style.label,
        };
        if label.is_none() {
            *label = Some(Label::plain(text));
        }
    }
}

struct Pending {
    id: Option<String>,
    source: String,
    target: String,
    directed: bool,
    appearance: EdgeLook,
    properties: Vec<Property>,
}

#[derive(Default)]
struct Building {
    nodes: Vec<Node>,
    ids: HashMap<String, usize>,
    edges: Vec<Pending>,
}

struct Reader<'a> {
    keys: Keys,
    seen_nodes: HashSet<String>,
    nodes: usize,
    edges: usize,
    notes: Omissions,
    meter: &'a mut Meter,
}

pub(super) fn read(root: &El, names: &Names, meter: &mut Meter) -> Reply<Drawing> {
    let mut reader = Reader { keys: Keys::default(), seen_nodes: HashSet::new(), nodes: 0, edges: 0, notes: Omissions::default(), meter };
    for child in root.elements() {
        let scope = names.enter(child);
        if scope.is(child, "key") {
            reader.key(child, &scope)?;
        }
    }
    let mut graphs = Vec::new();
    for child in root.elements() {
        let scope = names.enter(child);
        if scope.is(child, "graph") {
            if graphs.len() >= MAX_GRAPHS {
                return Err("the GraphML file contains too many graphs".to_owned());
            }
            let mut building = Building::default();
            reader.graph(child, &scope, None, 0, &mut building)?;
            let id = child.attr("id").map(str::to_owned).unwrap_or_default();
            let edges = building
                .edges
                .into_iter()
                .map(|edge| {
                    let source = building.ids.get(edge.source.as_str()).copied().ok_or("a GraphML edge's source is not a node of its graph")?;
                    let target = building.ids.get(edge.target.as_str()).copied().ok_or("a GraphML edge's target is not a node of its graph")?;
                    Ok(Edge { id: edge.id, source, target, directed: edge.directed, appearance: edge.appearance, properties: edge.properties })
                })
                .collect::<Result<Vec<_>, &str>>()?;
            graphs.push(Graph { id, nodes: building.nodes, edges });
        } else if !(scope.is(child, "key") || scope.is(child, "desc")) {
            reader.notes.foreign += 1;
        }
    }
    if graphs.is_empty() {
        return Err("the GraphML file has no graph".to_owned());
    }
    Ok(Drawing { graphs, omissions: reader.notes })
}

fn id<'a>(el: &'a El, attr: &str) -> Reply<&'a str> {
    el.attr(attr)
        .filter(|value| !value.is_empty() && value.len() <= MAX_ID && !value.chars().any(char::is_whitespace))
        .ok_or_else(|| format!("a GraphML {} needs a nonempty, bounded {attr} identifier", el.local()))
}

fn boolean(value: &str) -> Option<bool> {
    match value.trim() {
        "true" | "1" => Some(true),
        "false" | "0" => Some(false),
        _ => None,
    }
}

fn scalar(value: String, kind: Kind, notes: &mut Omissions) -> Scalar {
    let trimmed = value.trim();
    let parsed = match kind {
        Kind::Boolean => boolean(trimmed).map(Scalar::Boolean),
        Kind::Integer => trimmed.parse::<i64>().ok().filter(|n| n.unsigned_abs() <= 1_u64 << 53).map(|n| Scalar::Number(n as f64)),
        Kind::Number => trimmed.parse::<f64>().ok().filter(|n| n.is_finite()).map(Scalar::Number),
        Kind::Text | Kind::Graphics => return Scalar::Text(value),
        Kind::Unknown => None,
    };
    if let Some(parsed) = parsed {
        parsed
    } else {
        notes.data += 1;
        Scalar::Text(value)
    }
}

impl Reader<'_> {
    fn key(&mut self, el: &El, names: &Names) -> Reply<()> {
        if self.keys.ordered.len() >= MAX_KEYS {
            return Err("the GraphML drawing has too many data keys".to_owned());
        }
        let key = id(el, "id")?;
        if self.keys.by_id.contains_key(key) {
            return Err("the GraphML drawing repeats a data key identifier".to_owned());
        }
        let label = el.attr("attr.name").filter(|name| !name.is_empty()).unwrap_or(key);
        let domain = match el.attr("for") {
            Some("node") => Domain::Node,
            Some("edge") => Domain::Edge,
            None | Some("all") => Domain::All,
            _ => Domain::Other,
        };
        let kind = if el.attr("yfiles.type").is_some() {
            Kind::Graphics
        } else {
            match el.attr("attr.type") {
                None | Some("string") => Kind::Text,
                Some("boolean") => Kind::Boolean,
                Some("int" | "long") => Kind::Integer,
                Some("float" | "double") => Kind::Number,
                _ => Kind::Unknown,
            }
        };
        let mut default = None;
        for child in el.elements() {
            let scope = names.enter(child);
            if scope.is(child, "default") {
                if matches!(kind, Kind::Graphics) {
                    self.notes.styles += 1;
                    break;
                }
                if child.elements().next().is_some() {
                    self.notes.data += 1;
                }
                default = Some(scalar(text(child)?, kind, &mut self.notes));
                break;
            }
        }
        let default_size = match &default {
            Some(Scalar::Text(value)) => value.len(),
            _ => 0,
        };
        self.meter.charge(1_024 + key.len().saturating_mul(2) + label.len() + default_size)?;
        let pos = self.keys.ordered.len();
        if default.is_some() && domain != Domain::Other {
            self.keys.defaults.push(pos);
        }
        self.keys.by_id.insert(key.to_owned(), pos);
        self.keys.ordered.push(Key { id: key.to_owned(), label: label.to_owned(), domain, kind, default });
        Ok(())
    }

    fn graph(&mut self, el: &El, names: &Names, parent: Option<usize>, depth: usize, build: &mut Building) -> Reply<()> {
        if depth > MAX_GROUP_NESTING {
            return Err("the GraphML drawing nests groups too deeply".to_owned());
        }
        let directed = match el.attr("edgedefault") {
            Some("directed") => true,
            Some("undirected") | None => false,
            Some(_) => return Err("a GraphML graph's edgedefault must be directed or undirected".to_owned()),
        };
        for child in el.elements() {
            let scope = names.enter(child);
            if scope.is(child, "node") {
                self.node(child, &scope, parent, depth, build)?;
            } else if scope.is(child, "edge") {
                self.edge(child, &scope, directed, build)?;
            } else if scope.is(child, "hyperedge") {
                self.notes.hyperedges += 1;
            } else if !scope.is(child, "desc") {
                self.notes.foreign += 1;
            }
        }
        Ok(())
    }

    fn node(&mut self, el: &El, names: &Names, parent: Option<usize>, depth: usize, build: &mut Building) -> Reply<()> {
        self.nodes += 1;
        if self.nodes > MAX_NODES {
            return Err("the GraphML file has too many nodes".to_owned());
        }
        let id = id(el, "id")?;
        if !self.seen_nodes.insert(id.to_owned()) {
            return Err("the GraphML file repeats a node identifier".to_owned());
        }
        self.meter.charge(16_384 + id.len().saturating_mul(3))?;
        let (properties, appearance) = self.data(el, names, Appearance::Node(NodeLook::default()))?;
        let Appearance::Node(mut appearance) = appearance else { return Err("a GraphML node has edge graphics".to_owned()) };
        if appearance.label.is_none() {
            appearance.label = Some(Label::plain(id.to_owned()));
        }
        self.charge_label(appearance.label.as_ref())?;
        let pos = build.nodes.len();
        build.ids.insert(id.to_owned(), pos);
        let mut node = Node { id: id.to_owned(), parent, group: false, appearance, properties };
        let mut nested = None;
        for child in el.elements() {
            let scope = names.enter(child);
            if scope.is(child, "graph") {
                if nested.is_some() {
                    return Err("a GraphML node contains more than one child graph".to_owned());
                }
                nested = Some((child, scope));
            } else if scope.is(child, "port") {
                self.notes.ports += 1;
            } else if !(scope.is(child, "data") || scope.is(child, "desc")) {
                self.notes.foreign += 1;
            }
        }
        node.group = nested.is_some();
        build.nodes.push(node);
        if let Some((child, scope)) = nested {
            self.graph(child, &scope, Some(pos), depth + 1, build)?;
        }
        Ok(())
    }

    fn edge(&mut self, el: &El, names: &Names, default: bool, build: &mut Building) -> Reply<()> {
        self.edges += 1;
        if self.edges > MAX_EDGES {
            return Err("the GraphML file has too many edges".to_owned());
        }
        let (source, target) = (id(el, "source")?, id(el, "target")?);
        let directed = match el.attr("directed") {
            Some(value) => boolean(value).ok_or("a GraphML edge's directed override must be true or false")?,
            None => default,
        };
        if el.attr("sourceport").is_some() || el.attr("targetport").is_some() {
            self.notes.ports += 1;
        }
        self.meter.charge(24_576 + source.len() + target.len())?;
        for child in el.elements() {
            let scope = names.enter(child);
            if !(scope.is(child, "data") || scope.is(child, "desc")) {
                self.notes.foreign += 1;
            }
        }
        let (properties, appearance) = self.data(el, names, Appearance::Edge(EdgeLook::default()))?;
        let Appearance::Edge(appearance) = appearance else { return Err("a GraphML edge has node graphics".to_owned()) };
        self.charge_label(appearance.label.as_ref())?;
        let name = el.attr("id").map(|_| id(el, "id")).transpose()?.map(str::to_owned);
        build.edges.push(Pending { id: name, source: source.to_owned(), target: target.to_owned(), directed, appearance, properties });
        Ok(())
    }

    fn charge_label(&mut self, label: Option<&Label>) -> Reply<()> {
        if let Some(label) = label {
            let font = label.font_family.as_ref().map_or(0, String::len);
            self.meter.charge(label.text.len().saturating_add(font).saturating_mul(2))?;
        }
        Ok(())
    }

    fn data(&mut self, el: &El, names: &Names, mut appearance: Appearance) -> Reply<(Vec<Property>, Appearance)> {
        let mut seen = HashSet::new();
        let mut properties = Vec::new();
        let mut fallback = None;
        let mut graphics_seen = false;
        for child in el.elements() {
            let scope = names.enter(child);
            if scope.is(child, "desc") {
                if child.elements().next().is_some() {
                    self.notes.data += 1;
                }
                let value = Scalar::Text(text(child)?);
                self.meter.property("Description", &value)?;
                properties.push(Property { label: "Description".to_owned(), value });
                continue;
            }
            if !scope.is(child, "data") {
                continue;
            }
            let key_id = id(child, "key")?;
            if !seen.insert(key_id) {
                return Err("a GraphML node or edge repeats a data key".to_owned());
            }
            let key = self.keys.by_id.get(key_id).and_then(|pos| self.keys.ordered.get(*pos));
            let (label_name, kind) = match key {
                Some(key) => (key.label.as_str(), key.kind),
                None => (key_id, Kind::Text),
            };
            let decoded = match &mut appearance {
                Appearance::Node(out) => visual::node(child, &scope, &mut self.notes)?.map(|visual| *out = visual),
                Appearance::Edge(out) => visual::edge(child, &scope, &mut self.notes, self.meter)?.map(|visual| *out = visual),
            };
            if decoded.is_some() {
                if graphics_seen {
                    self.notes.styles += 1;
                }
                graphics_seen = true;
                continue;
            }
            if matches!(kind, Kind::Graphics) {
                if child.elements().next().is_some() {
                    self.notes.styles += 1;
                }
                continue;
            }
            if child.elements().next().is_some() {
                self.notes.data += 1;
            }
            let value = scalar(text(child)?, kind, &mut self.notes);
            if fallback.is_none() && label_name.eq_ignore_ascii_case("label") {
                fallback = Some(scalar_label(&value));
            }
            self.meter.property(label_name, &value)?;
            properties.push(Property { label: label_name.to_owned(), value });
        }

        for key in &self.keys.defaults {
            let Some(entry) = self.keys.ordered.get(*key) else { continue };
            let Some(value) = &entry.default else { continue };
            if !entry.domain.takes(appearance.domain()) {
                continue;
            }
            if seen.contains(entry.id.as_str()) {
                continue;
            }
            if fallback.is_none() && entry.label.eq_ignore_ascii_case("label") {
                fallback = Some(scalar_label(value));
            }
            self.meter.property(&entry.label, value)?;
            properties.push(Property { label: entry.label.clone(), value: value.clone() });
        }
        if let Some(fallback) = fallback {
            appearance.set_label(fallback);
        }
        Ok((properties, appearance))
    }
}

fn scalar_label(value: &Scalar) -> String {
    match value {
        Scalar::Text(text) => text.clone(),
        Scalar::Number(number) => number.to_string(),
        Scalar::Boolean(value) => value.to_string(),
    }
}
