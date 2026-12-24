//! The grammar: a file's words into a [`Graph`].
//!
//! **What it costs.** Each word is taken once. An object shares the defaults it was made under with every other object made under them, so a default costs nothing for each edge of a
//! product; what the objects hold is added up at the end, against the limits. The nodes of a subgraph are looked for only when an edge names it as a side ([`Parser::nodes_of`]).

mod members;

use std::collections::HashMap;
use std::sync::Arc;

use crate::error::{ErrorKind, Refusal};
use crate::graph::{Attributes, Cluster, Edge, Graph, Map, Node, Port, Value};
use crate::lex::{Charset, Lexer, Token};
use crate::limits::{MAX_ATTRIBUTES, MAX_DEPTH, MAX_EDGES, MAX_HELD_TEXT, MAX_ID_BYTES, MAX_NODES, MAX_POINTS, MAX_STATEMENTS, MAX_STEPS};
use crate::notes::class;
use crate::spline;

use members::{Item, Subgraph};

/// What the reader counts for an attribute it keeps, beside its text: the entry of the map and the two counted strings.
const ATTRIBUTE_BYTES: usize = 128;

/// What the reader counts for a node or an edge it keeps, beside its name and attributes.
const OBJECT_BYTES: usize = 256;

/// What the reader counts for a mention of a node: an end of an edge, a member of a subgraph.
const MENTION_BYTES: usize = 48;

/// The defaults in force at a place of the file.
#[derive(Clone, Default)]
struct Defaults {
    graph: Arc<Map>,
    node: Arc<Map>,
    edge: Arc<Map>,
}

/// A node an edge statement names, with the port it gives.
#[derive(Clone)]
struct End {
    node: usize,
    port: Option<Arc<Port>>,
}

/// One side of an edge operator: a list of nodes, or a subgraph, whose nodes are all its ends.
enum Side {
    Nodes(Vec<End>),
    Subgraph(usize),
}

pub(crate) struct Parser<'a> {
    lexer: Lexer<'a>,
    next: Token,
    /// The byte `next` starts at.
    at: usize,
    /// The bytes the reader may still keep.
    room: usize,
    statements: usize,
    steps: usize,
    strict: bool,
    graph: Graph,
    nodes: HashMap<Arc<str>, usize>,
    /// The edge between two nodes of a `strict` graph.
    joined: HashMap<(usize, usize), usize>,
    subgraphs: Vec<Subgraph>,
    /// A name reopens a subgraph only within the same parent. The outer graph has no index.
    named: HashMap<(Option<usize>, Arc<str>), usize>,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(source: &'a [u8], charset: Charset, room: usize) -> Result<Self, Refusal> {
        let mut lexer = Lexer::new(source, charset);
        let (next, at) = lexer.next()?;
        Ok(Self {
            lexer,
            next,
            at,
            room,
            statements: 0,
            steps: 0,
            strict: false,
            graph: Graph::default(),
            nodes: HashMap::new(),
            joined: HashMap::new(),
            subgraphs: Vec::new(),
            named: HashMap::new(),
        })
    }

    /// A refusal for the word that stands next.
    fn refuse<T>(&self, words: &str) -> Result<T, Refusal> {
        Err(Refusal::syntax(self.at, words))
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Refusal> {
        match self.room.checked_sub(bytes) {
            Some(left) => {
                self.room = left;
                Ok(())
            }
            None => Err(Refusal { kind: ErrorKind::OutOfMemory, at: self.at, words: "there is not enough memory left for this graph".to_owned() }),
        }
    }

    fn step(&mut self, steps: usize) -> Result<(), Refusal> {
        self.steps = self.steps.saturating_add(steps);
        if self.steps > MAX_STEPS {
            return Err(Refusal::too_large(
                self.at,
                format!("the graph names its subgraphs too often: finding their nodes would take more than {MAX_STEPS} steps"),
            ));
        }
        Ok(())
    }

    fn take(&mut self) -> Result<Token, Refusal> {
        let (next, at) = self.lexer.next()?;
        self.at = at;
        Ok(std::mem::replace(&mut self.next, next))
    }

    fn eat(&mut self, token: &Token) -> Result<bool, Refusal> {
        let is_next = self.next == *token;
        if is_next {
            self.take()?;
        }
        Ok(is_next)
    }

    fn eat_word(&mut self, keyword: &str) -> Result<bool, Refusal> {
        let is_next = self.next.is(keyword);
        if is_next {
            self.take()?;
        }
        Ok(is_next)
    }

    /// The name or string that stands next, strings in quotation marks joined by `+`; `expected` says what the grammar wants here.
    fn id(&mut self, expected: &str) -> Result<Value, Refusal> {
        if self.next.is_keyword() {
            return self.refuse("a word of the language cannot be a name unless it is in quotation marks");
        }
        if !self.next.is_id() {
            return self.refuse(expected);
        }
        let start = self.at;
        let (mut text, quoted, html) = match self.take()? {
            Token::Quoted(text) => (text, true, false),
            Token::Html(text) => (text, false, true),
            Token::Bare(text) => (text, false, false),
            _ => return self.refuse(expected),
        };
        if !quoted && self.next == Token::Plus {
            return self.refuse("+ joins only strings in quotation marks");
        }
        while self.eat(&Token::Plus)? {
            if !matches!(self.next, Token::Quoted(_)) {
                return self.refuse("+ joins only strings in quotation marks");
            }
            if let Token::Quoted(more) = self.take()? {
                text.push_str(&more);
            }
            if text.len() > MAX_ID_BYTES {
                return Err(Refusal::too_large(start, format!("this joined string is too long: it may hold {MAX_ID_BYTES} bytes")));
            }
        }
        Ok(Value { text: Arc::from(text), html })
    }

    /// The whole file: the first graph, and a count of what follows it.
    pub(crate) fn graph(mut self) -> Result<Graph, Refusal> {
        self.strict = self.eat_word("strict")?;
        self.graph.directed = self.next.is("digraph");
        if !self.graph.directed && !self.next.is("graph") {
            let words = "this is not a graph: the file must start with graph, digraph or strict".to_owned();
            return Err(Refusal { kind: ErrorKind::NotDot, at: self.at, words });
        }
        self.take()?;
        if self.next.is_id() {
            self.graph.name = self.id("a name")?.text;
        }
        let mut defaults = Defaults::default();
        self.body(&mut defaults, None, 0)?;
        self.ignored_graphs();
        self.graph.attributes = Attributes { defaults: Arc::default(), own: defaults.graph };
        self.graph.clusters = self.subgraphs.iter().filter(|subgraph| subgraph.cluster).map(|s| Cluster { name: Arc::clone(&s.name) }).collect();
        self.graph.subgraph_attributes = self.subgraphs.iter_mut().flat_map(|subgraph| std::mem::take(&mut subgraph.set)).collect();
        self.held()?;
        for (class, noted) in std::mem::take(&mut self.lexer.notes).iter() {
            self.graph.notes.count(class, noted.count.saturating_sub(noted.cases.len() as u64));
            noted.cases.iter().for_each(|case| self.graph.notes.add(class, case));
        }
        Ok(self.graph)
    }

    /// Counts the graphs that follow the first. What stands there is not read: a word the language has no place for ends the count and is no refusal.
    fn ignored_graphs(&mut self) {
        if self.next == Token::Eof {
            return;
        }
        // The strings of what is not read are not the graph's.
        let notes = self.lexer.notes.clone();
        let (mut graphs, mut depth) = (0_u64, 0_usize);
        while self.next != Token::Eof {
            match self.next {
                Token::LBrace => depth = depth.saturating_add(1),
                Token::RBrace => depth = depth.saturating_sub(1),
                _ if depth == 0 && (self.next.is("graph") || self.next.is("digraph")) => graphs = graphs.saturating_add(1),
                _ => {}
            }
            if self.take().is_err() {
                break;
            }
        }
        self.lexer.notes = notes;
        self.graph.notes.count(class::GRAPHS_IGNORED, graphs.max(1));
    }

    /// Holds what the objects of the graph hold, each value counted for each object, to its limits.
    fn held(&self) -> Result<(), Refusal> {
        let nodes = self.graph.nodes.iter().map(|node| &node.attributes);
        let text = nodes.chain(self.graph.edges.iter().map(|edge| &edge.attributes)).map(Attributes::text_bytes).fold(0, usize::saturating_add);
        if text > MAX_HELD_TEXT {
            return Err(Refusal::too_large(
                self.at,
                format!("the attributes of the nodes and edges hold too much text: they may hold {MAX_HELD_TEXT} bytes"),
            ));
        }
        // A path many edges take from one default is looked through once.
        let mut counted: HashMap<*const str, usize> = HashMap::new();
        let mut points = 0_usize;
        for path in self.graph.edges.iter().filter_map(|edge| edge.attributes.written("pos")) {
            let count = *counted.entry(Arc::as_ptr(&path.text)).or_insert_with(|| spline::count_points(&path.text));
            points = points.saturating_add(count);
        }
        if points > MAX_POINTS {
            return Err(Refusal::too_large(self.at, format!("the paths of the edges hold too many points: they may hold {MAX_POINTS}")));
        }
        Ok(())
    }

    /// The statements between two braces, those of the subgraph `inside` or, for `None`, the graph's own.
    fn body(&mut self, defaults: &mut Defaults, inside: Option<usize>, depth: usize) -> Result<(), Refusal> {
        if depth > MAX_DEPTH {
            return Err(Refusal::too_large(self.at, format!("the subgraphs are nested too deeply: they may be {MAX_DEPTH} deep")));
        }
        if !self.eat(&Token::LBrace)? {
            return self.refuse("an opening brace { is expected here");
        }
        loop {
            if self.next == Token::RBrace {
                if inside.is_none() {
                    return self.close_graph();
                }
                self.eat(&Token::RBrace)?;
                return Ok(());
            }
            if self.next == Token::Eof {
                return self.refuse("the file ends before the closing brace } of the graph");
            }
            if self.eat(&Token::Semicolon)? || self.eat(&Token::Comma)? {
                continue;
            }
            self.statements = self.statements.saturating_add(1);
            if self.statements > MAX_STATEMENTS {
                return Err(Refusal::too_large(self.at, format!("the graph has too many statements: it may have {MAX_STATEMENTS}")));
            }
            self.statement(defaults, inside, depth)?;
        }
    }

    /// Takes the closing brace of the graph. The word after it is not read, so a bad word there is counted, not refused; an
    /// unclosed comment still refuses the file.
    fn close_graph(&mut self) -> Result<(), Refusal> {
        if let Err(refusal) = self.take() {
            if refusal.words == "this comment has no closing */" {
                return Err(refusal);
            }
            self.next = Token::Eof;
            self.graph.notes.count(class::GRAPHS_IGNORED, 1);
        }
        Ok(())
    }

    fn statement(&mut self, defaults: &mut Defaults, inside: Option<usize>, depth: usize) -> Result<(), Refusal> {
        for (word, slot) in [("graph", 0), ("node", 1), ("edge", 2)] {
            if self.next.is(word) {
                return self.defaults_statement(defaults, inside, slot);
            }
        }
        if self.next.opens_subgraph() {
            let left = Side::Subgraph(self.subgraph(defaults, inside, depth)?);
            return if matches!(self.next, Token::Edge(_)) { self.edges(left, defaults, inside, depth) } else { Ok(()) };
        }
        let name = self.id("a node, an edge, a subgraph or an attribute is expected here")?.text;
        if self.eat(&Token::Equals)? {
            let value = self.id("a value is expected after =")?;
            return self.set_defaults(&mut defaults.graph, inside, Map::from([(name, value)]));
        }
        let nodes = self.node_list(name, defaults, inside)?;
        if matches!(self.next, Token::Edge(_)) {
            return self.edges(Side::Nodes(nodes), defaults, inside, depth);
        }
        let attributes = self.attribute_lists()?;
        for end in nodes {
            self.set_node(end.node, &attributes)?;
        }
        Ok(())
    }

    /// `graph [...]`, `node [...]` or `edge [...]`.
    fn defaults_statement(&mut self, defaults: &mut Defaults, inside: Option<usize>, slot: u8) -> Result<(), Refusal> {
        self.take()?;
        if self.next != Token::LBracket {
            return self.refuse("a list of attributes [ is expected here: a word of the language cannot be a name unless it is in quotation marks");
        }
        let attributes = self.attribute_lists()?;
        if slot == 0 {
            return self.set_defaults(&mut defaults.graph, inside, attributes);
        }
        let target = if slot == 1 { &mut defaults.node } else { &mut defaults.edge };
        self.merge(target, &attributes)?;
        // Only a named subgraph can be opened again. Save what it sets, so other keys still follow the parent.
        let Some(at) = inside.filter(|at| self.subgraphs.get(*at).is_some_and(|s| !s.name.is_empty())) else { return Ok(()) };
        self.charge(attributes.len().saturating_mul(ATTRIBUTE_BYTES))?;
        if let Some(subgraph) = self.subgraphs.get_mut(at) {
            let kept = if slot == 1 { &mut subgraph.node_defaults } else { &mut subgraph.edge_defaults };
            let kept = kept.get_or_insert_default();
            Arc::make_mut(kept).extend(attributes);
            let count = kept.len();
            self.few_enough(count)?;
        }
        Ok(())
    }

    /// Sets attributes of the graph, or of the subgraph `inside`, which are its own and the defaults of the subgraphs after them.
    fn set_defaults(&mut self, graph: &mut Arc<Map>, inside: Option<usize>, attributes: Map) -> Result<(), Refusal> {
        self.merge(graph, &attributes)?;
        if let Some(subgraph) = inside.and_then(|at| self.subgraphs.get_mut(at)) {
            subgraph.set.extend(attributes.into_keys());
        }
        Ok(())
    }

    /// Puts `more` into `map`, over what it holds. Another object that shares the map keeps it as it was.
    fn merge(&mut self, map: &mut Arc<Map>, more: &Map) -> Result<(), Refusal> {
        if more.is_empty() {
            return Ok(());
        }
        let copied = if Arc::strong_count(map) > 1 { map.len() } else { 0 };
        self.charge(copied.saturating_add(more.len()).saturating_mul(ATTRIBUTE_BYTES))?;
        Arc::make_mut(map).extend(more.iter().map(|(name, value)| (Arc::clone(name), value.clone())));
        self.few_enough(map.len())
    }

    fn few_enough(&self, attributes: usize) -> Result<(), Refusal> {
        if attributes > MAX_ATTRIBUTES {
            return Err(Refusal::too_large(self.at, format!("an object of the graph has too many attributes: it may have {MAX_ATTRIBUTES}")));
        }
        Ok(())
    }

    fn set_node(&mut self, node: usize, attributes: &Map) -> Result<(), Refusal> {
        let Some(mut held) = self.graph.nodes.get_mut(node).map(|node| std::mem::take(&mut node.attributes)) else { return Ok(()) };
        self.merge(&mut held.own, attributes)?;
        self.few_enough(held.iter().count())?;
        if let Some(node) = self.graph.nodes.get_mut(node) {
            node.attributes = held;
        }
        Ok(())
    }

    /// The node called `name`, made with the node defaults in force here when this is its first mention.
    fn node(&mut self, name: &Arc<str>, defaults: &Defaults) -> Result<usize, Refusal> {
        if let Some(node) = self.nodes.get(name) {
            return Ok(*node);
        }
        let node = self.graph.nodes.len();
        if node >= MAX_NODES {
            return Err(Refusal::too_large(self.at, format!("the graph has too many nodes: it may have {MAX_NODES}")));
        }
        self.charge(OBJECT_BYTES.saturating_add(name.len()))?;
        self.nodes.insert(Arc::clone(name), node);
        let attributes = Attributes { defaults: Arc::clone(&defaults.node), own: Arc::default() };
        self.graph.nodes.push(Node { name: Arc::clone(name), attributes });
        Ok(node)
    }

    /// A list of nodes whose first name is read, each with its port.
    fn node_list(&mut self, first: Arc<str>, defaults: &Defaults, inside: Option<usize>) -> Result<Vec<End>, Refusal> {
        let mut ends = Vec::new();
        let mut name = first;
        loop {
            let node = self.node(&name, defaults)?;
            let port = self.port()?;
            self.charge(MENTION_BYTES)?;
            self.mention(inside, Item::Node(node))?;
            ends.push(End { node, port });
            if !self.eat(&Token::Comma)? {
                return Ok(ends);
            }
            name = self.id("another node is expected after the comma")?.text;
        }
    }

    fn port(&mut self) -> Result<Option<Arc<Port>>, Refusal> {
        if !self.eat(&Token::Colon)? {
            return Ok(None);
        }
        let first = self.id("the name of a port is expected after :")?.text;
        let second = if self.eat(&Token::Colon)? { Some(self.id("a compass point is expected after :")?.text) } else { None };
        self.charge(OBJECT_BYTES.saturating_add(first.len()).saturating_add(second.as_ref().map_or(0, |text| text.len())))?;
        Ok(Some(Arc::new(Port { first, second })))
    }

    /// The bracketed lists that stand next, as one set: a name set twice keeps its last value.
    fn attribute_lists(&mut self) -> Result<Map, Refusal> {
        let mut attributes = Map::new();
        while self.eat(&Token::LBracket)? {
            while !self.eat(&Token::RBracket)? {
                if self.eat(&Token::Comma)? || self.eat(&Token::Semicolon)? {
                    continue;
                }
                let name = self.id("the name of an attribute or a closing bracket ] is expected here")?.text;
                if !self.eat(&Token::Equals)? {
                    return self.refuse("= and a value are expected after the name of an attribute");
                }
                let value = self.id("a value is expected after =")?;
                attributes.insert(name, value);
                self.few_enough(attributes.len())?;
            }
        }
        let text = attributes.iter().map(|(name, value)| name.len().saturating_add(value.text.len())).fold(0, usize::saturating_add);
        self.charge(text)?;
        Ok(attributes)
    }

    /// The edges of a statement whose first side is read: every node of a side to every node of the next, link by link.
    fn edges(&mut self, first: Side, defaults: &Defaults, inside: Option<usize>, depth: usize) -> Result<(), Refusal> {
        let at = self.at;
        let mut sides = vec![first];
        while let Token::Edge(directed) = self.next {
            if directed != self.graph.directed {
                return self.refuse(if directed {
                    "this edge operator is -> and the graph is not directed: its edges are written --"
                } else {
                    "this edge operator is -- and the graph is directed: its edges are written ->"
                });
            }
            self.take()?;
            self.charge(MENTION_BYTES)?;
            let side = if self.next.opens_subgraph() {
                Side::Subgraph(self.subgraph(defaults, inside, depth)?)
            } else {
                let name = self.id("a node or a subgraph is expected after the edge operator")?.text;
                Side::Nodes(self.node_list(name, defaults, inside)?)
            };
            sides.push(side);
        }
        let own = Arc::new(self.attribute_lists()?);
        self.charge(own.len().saturating_mul(ATTRIBUTE_BYTES))?;
        let attributes = Attributes { defaults: Arc::clone(&defaults.edge), own };
        self.few_enough(attributes.iter().count())?;
        self.room_for_edges(&sides, at)?;
        let mut left = Vec::new();
        for (place, side) in sides.iter().enumerate() {
            let right = self.ends_of(side)?;
            if place > 0 {
                for (tail, head) in left.iter().flat_map(|tail| right.iter().map(move |head| (tail, head))) {
                    self.edge(tail, head, &attributes)?;
                }
            }
            left = right;
        }
        Ok(())
    }

    /// Refuses a statement whose edges would pass the most a graph may have, before any of them is made.
    fn room_for_edges(&mut self, sides: &[Side], at: usize) -> Result<(), Refusal> {
        let mut made = 0_usize;
        let mut before = 0_usize;
        for (place, side) in sides.iter().enumerate() {
            let ends = match side {
                Side::Nodes(ends) => ends.len(),
                Side::Subgraph(_) => self.ends_of(side)?.len(),
            };
            if place > 0 {
                made = made.saturating_add(before.saturating_mul(ends));
            }
            before = ends;
        }
        // A `strict` graph may hold some of them already, so only what one statement makes is known here.
        let held = if self.strict { 0 } else { self.graph.edges.len() };
        if held.saturating_add(made) > MAX_EDGES {
            return Err(too_many_edges(at));
        }
        Ok(())
    }

    /// Makes an edge, or in a `strict` graph adds to the one that joins the same two nodes.
    fn edge(&mut self, tail: &End, head: &End, attributes: &Attributes) -> Result<(), Refusal> {
        let joined = if self.graph.directed || tail.node <= head.node { (tail.node, head.node) } else { (head.node, tail.node) };
        let port = |end: &End| end.port.as_deref().cloned();
        if self.strict {
            self.step(attributes.own.len().saturating_add(1))?;
            if let Some(at) = self.joined.get(&joined).copied() {
                return self.add_to_edge(at, (tail.node, port(tail)), port(head), attributes);
            }
            self.joined.insert(joined, self.graph.edges.len());
        }
        if self.graph.edges.len() >= MAX_EDGES {
            return Err(too_many_edges(self.at));
        }
        self.charge(OBJECT_BYTES)?;
        let (tail_port, head_port) = (port(tail), port(head));
        self.graph.edges.push(Edge { tail: tail.node, head: head.node, tail_port, head_port, attributes: attributes.clone() });
        Ok(())
    }

    /// Adds a later statement's attributes and ports to edge `at`, whose tail the statement may name second.
    fn add_to_edge(&mut self, at: usize, tail: (usize, Option<Port>), head_port: Option<Port>, attributes: &Attributes) -> Result<(), Refusal> {
        let Some(edge) = self.graph.edges.get_mut(at) else { return Ok(()) };
        let mut held = std::mem::take(&mut edge.attributes);
        let (tail_port, head_port) = if edge.tail == tail.0 { (tail.1, head_port) } else { (head_port, tail.1) };
        edge.tail_port = tail_port.or(edge.tail_port.take());
        edge.head_port = head_port.or(edge.head_port.take());
        self.merge(&mut held.own, &attributes.own)?;
        self.few_enough(held.iter().count())?;
        if let Some(edge) = self.graph.edges.get_mut(at) {
            edge.attributes = held;
        }
        Ok(())
    }
}

fn too_many_edges(at: usize) -> Refusal {
    Refusal::too_large(at, format!("the graph has too many edges: it may have {MAX_EDGES}"))
}
