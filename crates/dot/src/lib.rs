//! A bounded reader for the published DOT grammar. The reader runs no external program.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet, HashMap};

mod lex;
use lex::{Lexer, Token};

/// Most bytes in a DOT file, before model memory is counted separately.
pub const MAX_INPUT: usize = 4 * 1024 * 1024;
const MAX_NODES: usize = 8_192;
const MAX_EDGES: usize = 16_384;
const MAX_STATEMENTS: usize = 65_536;
const MAX_DEPTH: usize = 24;
const MAX_TEXT: usize = 8_192;
const MAX_ATTRS: usize = 128;
const MAX_MEMORY: usize = 64 * 1024 * 1024;

/// Explicit and defaulted graph attributes. Keys and values retain their case.
pub type Attributes = BTreeMap<String, String>;

/// A graph read from DOT, with nodes and edges in first-seen order.
#[derive(Debug)]
pub struct Graph {
    pub directed: bool,
    pub attributes: Attributes,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub clusters: usize,
    pub ports: usize,
}

#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub attributes: Attributes,
}

#[derive(Debug)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub attributes: Attributes,
}

/// A refusal is in the reader's words, without any text from the file.
#[derive(Debug)]
pub struct Error {
    offset: usize,
    reason: &'static str,
}

impl std::fmt::Display for Error {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "DOT at byte {}: {}", self.offset, self.reason)
    }
}

impl std::error::Error for Error {}

/// Reads one graph from a UTF-8 DOT file. The allowance includes both the input
/// and the reader's estimated temporary and retained allocations.
pub fn read(bytes: &[u8], allowance: usize) -> Result<Graph, Error> {
    if bytes.len() > MAX_INPUT {
        return Err(Error { offset: 0, reason: "a DOT file holds at most 4 MiB" });
    }
    let remaining = allowance.min(MAX_MEMORY).checked_sub(bytes.len()).ok_or(Error { offset: 0, reason: "the DOT memory budget was exceeded" })?;
    let text = std::str::from_utf8(bytes).map_err(|error| Error { offset: error.valid_up_to(), reason: "the DOT file is not UTF-8" })?;
    let lexer = Lexer::new(text.strip_prefix('\u{feff}').unwrap_or(text));
    Parser::new(lexer, remaining)?.graph()
}

#[derive(Default)]
struct Defaults {
    graph: Attributes,
    node: Attributes,
    edge: Attributes,
}

struct Parser<'a> {
    lexer: Lexer<'a>,
    next: Token,
    remaining: usize,
    statements: usize,
    strict: bool,
    graph: Graph,
    nodes: HashMap<String, usize>,
    edges: HashMap<(usize, usize), usize>,
}

impl<'a> Parser<'a> {
    fn new(mut lexer: Lexer<'a>, remaining: usize) -> Result<Self, Error> {
        let next = lexer.next()?;
        Ok(Self {
            lexer,
            next,
            remaining,
            statements: 0,
            strict: false,
            graph: Graph { directed: false, attributes: Attributes::new(), nodes: Vec::new(), edges: Vec::new(), clusters: 0, ports: 0 },
            nodes: HashMap::new(),
            edges: HashMap::new(),
        })
    }

    fn error(&self, reason: &'static str) -> Error {
        Error { offset: self.lexer.offset(), reason }
    }

    fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.remaining = self.remaining.checked_sub(bytes).ok_or_else(|| self.error("the DOT memory budget was exceeded"))?;
        Ok(())
    }

    fn take(&mut self) -> Result<Token, Error> {
        let next = self.lexer.next()?;
        Ok(std::mem::replace(&mut self.next, next))
    }

    fn eat(&mut self, token: Token) -> Result<bool, Error> {
        if self.next != token {
            return Ok(false);
        }
        self.take()?;
        Ok(true)
    }

    fn need(&mut self, token: Token, reason: &'static str) -> Result<(), Error> {
        if self.eat(token)? { Ok(()) } else { Err(self.error(reason)) }
    }

    fn keyword(&mut self, word: &str) -> Result<bool, Error> {
        if !self.next.keyword(word) {
            return Ok(false);
        }
        self.take()?;
        Ok(true)
    }

    fn text(&mut self) -> Result<String, Error> {
        let (mut id, quoted) = match self.take()? {
            Token::Id(id, quoted) => (id, quoted),
            Token::Html(id) => (id, false),
            _ => return Err(self.error("an identifier or a string is required")),
        };
        if quoted {
            while self.eat(Token::Plus)? {
                let Token::Id(next, true) = self.take()? else { return Err(self.error("only quoted strings can be concatenated")) };
                if id.len().saturating_add(next.len()) > MAX_TEXT {
                    return Err(self.error("a concatenated string is too long"));
                }
                id.push_str(&next);
            }
        }
        self.charge(id.len().saturating_add(32))?;
        Ok(id)
    }

    fn graph(mut self) -> Result<Graph, Error> {
        self.strict = self.keyword("strict")?;
        self.graph.directed = self.keyword("digraph")?;
        if !self.graph.directed && !self.keyword("graph")? {
            return Err(self.error("expected graph or digraph"));
        }
        if matches!(self.next, Token::Id(..) | Token::Html(_)) {
            self.text()?;
        }
        let mut defaults = Defaults::default();
        self.body(&mut defaults, 0)?;
        if self.next != Token::Eof {
            return Err(self.error("unexpected content after the graph"));
        }
        self.graph.attributes = defaults.graph;
        Ok(self.graph)
    }

    fn body(&mut self, defaults: &mut Defaults, depth: usize) -> Result<BTreeSet<usize>, Error> {
        if depth > MAX_DEPTH {
            return Err(self.error("subgraphs are nested too deeply"));
        }
        self.need(Token::LBrace, "expected an opening brace")?;
        let mut members = BTreeSet::new();
        while !self.eat(Token::RBrace)? {
            if self.next == Token::Eof {
                return Err(self.error("a closing brace is missing"));
            }
            if self.eat(Token::Semicolon)? || self.eat(Token::Comma)? {
                continue;
            }
            self.statements += 1;
            if self.statements > MAX_STATEMENTS {
                return Err(self.error("there are too many DOT statements"));
            }
            self.statement(defaults, depth, &mut members)?;
        }
        Ok(members)
    }

    fn statement(&mut self, defaults: &mut Defaults, depth: usize, members: &mut BTreeSet<usize>) -> Result<(), Error> {
        let left = if self.next == Token::LBrace || self.next.keyword("subgraph") {
            self.subgraph(defaults, depth)?
        } else {
            let target = ["graph", "node", "edge"].into_iter().position(|word| self.next.keyword(word));
            let name = self.text()?;
            if let Some(target) = target.filter(|_| self.next == Token::LBracket) {
                let attributes = self.attributes()?;
                let slot = match target {
                    0 => &mut defaults.graph,
                    1 => &mut defaults.node,
                    _ => &mut defaults.edge,
                };
                self.merge(slot, attributes)?;
                return Ok(());
            }
            if self.eat(Token::Equals)? {
                let value = self.text()?;
                self.merge(&mut defaults.graph, BTreeMap::from([(name, value)]))?;
                return Ok(());
            }
            let nodes = self.node_list(name, &defaults.node)?;
            if !matches!(self.next, Token::Edge(_)) {
                let attributes = self.attributes()?;
                let offset = self.lexer.offset();
                for id in nodes {
                    if !attributes.is_empty() {
                        let explicit = self.copy_attributes(&attributes)?;
                        if let Some(node) = self.graph.nodes.get_mut(id) {
                            merge(&mut node.attributes, explicit, offset)?;
                        }
                    }
                    self.member(members, id)?;
                }
                return Ok(());
            }
            nodes
        };
        self.edge_statement(left, defaults, depth, members)
    }

    fn subgraph(&mut self, parent: &Defaults, depth: usize) -> Result<BTreeSet<usize>, Error> {
        if self.keyword("subgraph")? && matches!(self.next, Token::Id(..) | Token::Html(_)) {
            let name = self.text()?;
            self.graph.clusters += usize::from(name.starts_with("cluster"));
        }
        let mut child = Defaults {
            graph: self.copy_attributes(&parent.graph)?,
            node: self.copy_attributes(&parent.node)?,
            edge: self.copy_attributes(&parent.edge)?,
        };
        self.body(&mut child, depth + 1)
    }

    fn member(&mut self, members: &mut BTreeSet<usize>, id: usize) -> Result<(), Error> {
        if !members.contains(&id) {
            self.charge(48)?;
            members.insert(id);
        }
        Ok(())
    }

    fn edge_statement(&mut self, mut left: BTreeSet<usize>, defaults: &Defaults, depth: usize, members: &mut BTreeSet<usize>) -> Result<(), Error> {
        for id in &left {
            self.member(members, *id)?;
        }
        let mut pairs = Vec::new();
        while let Token::Edge(directed) = self.next {
            self.take()?;
            if directed != self.graph.directed {
                return Err(self.error("an edge operator does not match the graph kind"));
            }
            let right = if self.next == Token::LBrace || self.next.keyword("subgraph") {
                self.subgraph(defaults, depth)?
            } else {
                let name = self.text()?;
                self.node_list(name, &defaults.node)?
            };
            for id in &right {
                self.member(members, *id)?;
            }
            let added = left.len().saturating_mul(right.len());
            if pairs.len().saturating_add(added) > MAX_EDGES {
                return Err(self.error("there are too many DOT edges"));
            }
            self.charge(added.saturating_mul(32))?;
            pairs.extend(left.iter().flat_map(|from| right.iter().map(move |to| (*from, *to))));
            left = right;
        }
        if pairs.is_empty() && self.next != Token::LBracket {
            return Ok(());
        }
        let attributes = self.attributes()?;
        for (from, to) in pairs {
            self.edge(from, to, &defaults.edge, &attributes)?;
        }
        Ok(())
    }

    fn port(&mut self) -> Result<(), Error> {
        if self.eat(Token::Colon)? {
            self.text()?;
            if self.eat(Token::Colon)? {
                self.text()?;
            }
            self.graph.ports += 1;
        }
        Ok(())
    }

    fn node_list(&mut self, mut name: String, defaults: &Attributes) -> Result<BTreeSet<usize>, Error> {
        let mut nodes = BTreeSet::new();
        loop {
            let id = self.node(name, defaults)?;
            self.port()?;
            self.member(&mut nodes, id)?;
            if !self.eat(Token::Comma)? {
                return Ok(nodes);
            }
            name = self.text()?;
        }
    }

    fn attributes(&mut self) -> Result<Attributes, Error> {
        let mut result = BTreeMap::new();
        while self.eat(Token::LBracket)? {
            while !self.eat(Token::RBracket)? {
                if self.eat(Token::Comma)? || self.eat(Token::Semicolon)? {
                    continue;
                }
                let key = self.text()?;
                self.need(Token::Equals, "an attribute needs a value")?;
                let html_label = key == "label" && matches!(self.next, Token::Html(_));
                let value = self.text()?;
                let value = if html_label { lex::plain(&value) } else { value };
                self.charge(64)?;
                result.insert(key, value);
                if result.len() > MAX_ATTRS {
                    return Err(self.error("there are too many attributes on a DOT element"));
                }
            }
        }
        Ok(result)
    }

    fn merge(&self, target: &mut Attributes, more: Attributes) -> Result<(), Error> {
        merge(target, more, self.lexer.offset())
    }

    fn copy_attributes(&mut self, attributes: &Attributes) -> Result<Attributes, Error> {
        let bytes = attributes.iter().map(|(key, value)| key.len().saturating_add(value.len()).saturating_add(128)).sum();
        self.charge(bytes)?;
        Ok(attributes.clone())
    }

    fn node(&mut self, name: String, defaults: &Attributes) -> Result<usize, Error> {
        if let Some(id) = self.nodes.get(&name) {
            return Ok(*id);
        }
        if self.graph.nodes.len() >= MAX_NODES {
            return Err(self.error("there are too many DOT nodes"));
        }
        self.charge(name.len().saturating_add(256))?;
        let attributes = self.copy_attributes(defaults)?;
        let id = self.graph.nodes.len();
        self.nodes.insert(name.clone(), id);
        self.graph.nodes.push(Node { name, attributes });
        Ok(id)
    }

    fn edge(&mut self, from: usize, to: usize, defaults: &Attributes, attributes: &Attributes) -> Result<(), Error> {
        let key = if !self.graph.directed && from > to { (to, from) } else { (from, to) };
        let explicit = self.copy_attributes(attributes)?;
        let offset = self.lexer.offset();
        if self.strict
            && let Some(edge) = self.edges.get(&key).and_then(|id| self.graph.edges.get_mut(*id))
        {
            return merge(&mut edge.attributes, explicit, offset);
        }
        if self.graph.edges.len() >= MAX_EDGES {
            return Err(self.error("there are too many DOT edges"));
        }
        self.charge(256)?;
        let mut attributes = self.copy_attributes(defaults)?;
        self.merge(&mut attributes, explicit)?;
        if self.strict {
            self.edges.insert(key, self.graph.edges.len());
        }
        self.graph.edges.push(Edge { from, to, attributes });
        Ok(())
    }
}

fn merge(target: &mut Attributes, more: Attributes, offset: usize) -> Result<(), Error> {
    target.extend(more);
    if target.len() > MAX_ATTRS { Err(Error { offset, reason: "there are too many attributes on a DOT element" }) } else { Ok(()) }
}

#[cfg(test)]
mod tests;
