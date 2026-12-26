//! A maker of settings of other programs that nobody planned, and of the elements of the standard that they stand on.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_container::xml::{El, Node};
use diacraft_testkit_base::rng::SplitMix;

use super::meaning::{Bound, INSTANCE, declaration, declares, flat, uri_of, words};

const MODEL: &str = "http://www.omg.org/spec/BPMN/20100524/MODEL";

/// The prefixes and the namespaces of the settings. Some of the prefixes are those that DiaCraft writes for something else.
const PREFIXES: [&str; 12] = ["a", "b", "c", "x.y", "dc", "bpmn", "di", "bpsim", "color", "ns1", "ns2", "ns7"];
const URIS: [&str; 4] = ["urn:a", "urn:b", "urn:c?d=1&e", "http://purl.org/dc/elements/1.1/"];
const DEFAULTS: [&str; 3] = ["", "urn:a", "urn:default"];

const NAMES: [&str; 4] = ["x", "kind", "value-1", "topic"];
const VALUES: [&str; 12] = ["", " ", "x", "a:b", "b:T c:U", "ns1:T", "<&\">'", "1\n2\t3\r", "é", "12:30", "http://x", "s3cret"];

/// How deep a setting goes.
const DEPTH: usize = 4;

/// The settings that were put on the elements of a file, with the words that a failure needs.
pub(super) struct Maker {
    random: SplitMix,
    held: BTreeMap<String, Settings>,
    /// The namespaces of the settings, without those of `xml:`, which is no program's.
    spaces: BTreeSet<String>,
}

/// What a drawing of a file keeps of it.
pub(in crate::io::formats::bpmnfile) struct Wanted {
    /// The settings of each holder, as the tests' own reader calls it.
    pub(in crate::io::formats::bpmnfile) held: BTreeMap<String, Settings>,
    /// How many namespaces they have.
    pub(super) spaces: usize,
}

impl Maker {
    pub(super) fn new(seed: u64) -> Maker {
        Maker { random: SplitMix(seed), held: BTreeMap::new(), spaces: BTreeSet::new() }
    }

    pub(super) fn below(&mut self, count: usize) -> usize {
        self.random.below(count)
    }

    /// Whether it is one time in `count`.
    pub(super) fn chance(&mut self, count: usize) -> bool {
        self.random.below(count) == 0
    }

    pub(super) fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.random.below(of.len())]
    }

    /// What was put on the elements, each holder's parts in the order of an entry.
    pub(super) fn finish(self) -> Wanted {
        let mut held = self.held;
        held.values_mut().for_each(|settings| settings.parts.sort_by_key(|part| part.of));
        Wanted { held, spaces: self.spaces.len() }
    }

    /// Declares up to `most` prefixes on `el`, and with `has_default` now and then the default namespace. `scope` takes them in.
    pub(super) fn declare(&mut self, el: &mut El, most: usize, has_default: bool, scope: &mut Vec<Bound>) {
        for _ in 0..self.below(most + 1) {
            let (prefix, uri) = match self.below(8) {
                0 => ("xsi", INSTANCE),
                1 if has_default => ("", self.one(&DEFAULTS)),
                _ => (self.one(&PREFIXES), self.one(&URIS)),
            };
            let name = declaration(prefix);
            if el.attr(&name).is_none() {
                el.attrs.push((name, uri.to_owned()));
                scope.push((prefix.to_owned(), uri.to_owned()));
            }
        }
    }

    /// Puts settings on `el` every other time, an element of the standard that is the part `of` what `holder` holds. `scope` is what stands round it. → what is in scope in it.
    pub(super) fn dress(&mut self, el: &mut El, (holder, of): (&str, Of), scope: &[Bound]) -> Vec<Bound> {
        let mut scope = scope.to_vec();
        if self.chance(4) {
            self.declare(el, 2, false, &mut scope);
        }
        if self.chance(2) {
            return scope;
        }
        let attributes = self.attributes(3, false, &scope);
        let has_extension = !["definitions", "pd:BPMNDiagram"].contains(&el.name.as_str());
        let content = if has_extension { self.content(&scope) } else { Vec::new() };
        if attributes.is_empty() && content.is_empty() {
            return scope;
        }
        let prefixes = attributes.iter().filter_map(|(name, _)| name.split_once(':')).filter(|(prefix, _)| *prefix != "xml");
        self.spaces.extend(prefixes.map(|(prefix, _)| uri_of(&scope, prefix).unwrap().to_owned()));
        self.spaces.extend(content.iter().filter_map(|node| if let Node::El(el) = node { Some(space_of(el, &scope)) } else { None }));
        let part = Part {
            attributes: [flat(&scope), attributes.clone()].concat(),
            content: content.iter().map(|node| standing_alone(node, &scope)).collect(),
            ..Part::new(of)
        };
        self.held.entry(holder.to_owned()).or_default().parts.push(part);

        el.attrs.extend(attributes);
        if !content.is_empty() {
            let name = if el.name.starts_with("pd:") { "pi:extension" } else { "extensionElements" };
            // The blanks between the settings are nobody's.
            let children = content.into_iter().flat_map(|node| [Node::Text("\n  ".to_owned()), node]).collect();
            el.children.insert(0, Node::El(El { name: name.to_owned(), attrs: Vec::new(), children }));
        }
        scope
    }

    /// Up to two elements of other programs, with a comment before some.
    fn content(&mut self, scope: &[Bound]) -> Vec<Node> {
        let mut made = Vec::new();
        for _ in 0..self.below(3) {
            if self.chance(3) {
                made.push(Node::Comment("beside a:b".to_owned()));
            }
            made.push(Node::El(self.element(1, scope)));
        }
        made
    }

    /// An element with what stands in it. One at the depth 1 is another program's; further in every name may stand.
    fn element(&mut self, depth: usize, scope: &[Bound]) -> El {
        let mut scope = scope.to_vec();
        let mut el = El::default();
        self.declare(&mut el, if depth == 1 { 4 } else { 1 }, true, &mut scope);
        let prefix = self.prefix_of_element(depth, &mut el, &mut scope);
        el.name = named(&prefix, self.one(&NAMES));
        let attributes = self.attributes(3, true, &scope);
        el.attrs.extend(attributes);
        el.children = (0..self.below(4)).map(|_| self.child(depth, &scope)).collect();
        el
    }

    /// A prefix for the element `el`. When nothing in `scope` is another program's, `el` declares a default namespace for itself.
    fn prefix_of_element(&mut self, depth: usize, el: &mut El, scope: &mut Vec<Bound>) -> String {
        let is_open = |prefix: &str| uri_of(scope, prefix).is_some_and(|uri| uri != INSTANCE && (depth > 1 || uri != MODEL));
        let open: Vec<String> =
            flat(scope).iter().filter_map(|(name, _)| declares(name)).filter(|prefix| is_open(prefix)).map(str::to_owned).collect();
        if !open.is_empty() {
            return open[self.below(open.len())].clone();
        }
        let (name, uri) = (declaration(""), self.one(&DEFAULTS));
        el.attrs.push((name, uri.to_owned()));
        scope.push((String::new(), uri.to_owned()));
        String::new()
    }

    fn child(&mut self, depth: usize, scope: &[Bound]) -> Node {
        match self.below(8) {
            0..=2 if depth < DEPTH => Node::El(self.element(depth + 1, scope)),
            3 => Node::CData(self.text(&["<b>", "]]>", "", "b:T\r"], scope).to_owned()),
            4 => Node::Comment(self.one(&["", " a:b ", "s3cret"]).to_owned()),
            5 => Node::Pi { target: "go".to_owned(), data: self.one(&["", "now a:b"]).to_owned() },
            _ => Node::Text(self.text(&VALUES, scope).to_owned()),
        }
    }

    /// Up to `most` attributes, no two of one name and namespace. Those of an element of another program may have no prefix, and may name a type.
    fn attributes(&mut self, most: usize, is_inside: bool, scope: &[Bound]) -> Vec<(String, String)> {
        let mut met: Vec<(String, &str)> = Vec::new();
        let mut made = Vec::new();
        for _ in 0..self.below(most + 1) {
            let prefix = self.prefix_of_attribute(is_inside, scope);
            let space = uri_of(scope, &prefix).filter(|_| !prefix.is_empty()).unwrap_or(&prefix).to_owned();
            let is_type = space == INSTANCE;
            let local = if is_type { "type" } else { self.one(&NAMES) };
            let value = self.text(if is_type { &["Kind", "a:Kind", "bpmn:Kind"] } else { &VALUES }, scope);
            if !met.contains(&(space.clone(), local)) {
                met.push((space, local));
                made.push((named(&prefix, local), value.to_owned()));
            }
        }
        made
    }

    /// A prefix that stands for something in `scope`, `xml`, or none.
    fn prefix_of_attribute(&mut self, is_inside: bool, scope: &[Bound]) -> String {
        let is_open = |bound: &&Bound| !bound.0.is_empty() && (is_inside || uri_of(scope, &bound.0) != Some(INSTANCE));
        let open: Vec<&str> = scope.iter().filter(is_open).map(|(prefix, _)| prefix.as_str()).collect();
        if is_inside && (open.is_empty() || self.chance(4)) {
            String::new()
        } else if open.is_empty() || self.chance(12) {
            "xml".to_owned()
        } else {
            self.one(&open).to_owned()
        }
    }

    /// One of `of`. A word in it before a colon stands for something in `scope`, or is no prefix of any setting. Otherwise another setting's prefix would come into scope for it in the file that
    /// is written, and a reader could not tell the two.
    fn text(&mut self, of: &[&'static str], scope: &[Bound]) -> &'static str {
        let text = self.one(of);
        if words(text).iter().any(|word| PREFIXES.contains(word) && uri_of(scope, word).is_none()) { "x" } else { text }
    }
}

fn named(prefix: &str, local: &str) -> String {
    if prefix.is_empty() { local.to_owned() } else { format!("{prefix}:{local}") }
}

/// The namespace of the element `el`, round which is `scope`.
fn space_of(el: &El, scope: &[Bound]) -> String {
    let own = el.attr(&declaration(el.prefix()));
    own.or_else(|| uri_of(scope, el.prefix())).unwrap_or_default().to_owned()
}

/// `node` with everything in `scope` declared on it, but for what it declares itself.
fn standing_alone(node: &Node, scope: &[Bound]) -> Node {
    let Node::El(el) = node else { return node.clone() };
    let round = flat(scope).into_iter().filter(|(name, _)| el.attr(name).is_none());
    Node::El(El { attrs: round.chain(el.attrs.iter().cloned()).collect(), ..el.clone() })
}
