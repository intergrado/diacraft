//! The entries of a drawing that bytes stand for: settings with any names, values and texts, among them what no file may hold and what is no other program's, and technical details
//! (`write/details.rs`).

use std::sync::Arc;

use diacraft_bpmn::KEEP_LIMITS;
use diacraft_bpmn::model::{Of, Part, Settings};
use diacraft_bpmn::write::model::{File, Trigger};
use diacraft_container::xml::{El, Node};

use super::bytes::Bytes;
use super::holders::holders;

/// What a setting may say, and nothing that is told of a file.
pub(super) const SECRET: &str = "s3cret";

/// The parts, those that most holders have a place for more often.
const PARTS: [Of; 24] = [
    Of::Element,
    Of::Element,
    Of::Element,
    Of::Element,
    Of::Shape,
    Of::Shape,
    Of::Label,
    Of::Behind,
    Of::Process,
    Of::Lanes,
    Of::Loop,
    Of::State,
    Of::Condition,
    Of::Output,
    Of::Input,
    Of::Multiplicity,
    Of::Diagram,
    Of::Plane,
    Of::Collaboration,
    Of::Root,
    Of::Definition { n: 1, kind: Trigger::Message },
    Of::Definition { n: 1, kind: Trigger::Timer },
    Of::Definition { n: 2, kind: Trigger::Signal },
    Of::Definition { n: u32::MAX, kind: Trigger::Error },
];

/// The declarations that most settings have.
const USUAL: [(&str, &str); 2] = [("xmlns:a", "urn:a"), ("xmlns:b", "urn:b")];
/// The names that those are for.
const NAMES: [&str; 5] = ["a:one", "a:two", "b:one", "b:id", "plain"];
/// Names that are none, that are declarations, that nothing declares, or that are the standard's and DiaCraft's own.
const ODD_NAMES: [&str; 30] = [
    "",
    ":",
    "a:",
    ":a",
    "a:b:c",
    "9",
    "a b",
    "a:<",
    "id",
    "name",
    "none:x",
    "ns1:x",
    "xml:lang",
    "xml:space",
    "xmlns",
    "xmlns:",
    "xmlns:a",
    "xmlns:b",
    "xmlns:bpmn",
    "xmlns:ns1",
    "xmlns:xml",
    "xmlns:xmlns",
    "bpmn:task",
    "bpmn:extensionElements",
    "task",
    "xsi:type",
    "diacraft:shapeData",
    "color:background-color",
    "color:color",
    "bpsim:BPSimData",
];
/// What a prefix may stand for.
const SPACES: [&str; 14] = [
    "urn:a",
    "urn:b",
    "urn:b",
    "urn:<&\">",
    "",
    "urn:\u{1}",
    "http://www.omg.org/spec/BPMN/20100524/MODEL",
    "http://www.omg.org/spec/BPMN/20100524/DI",
    "http://www.omg.org/spec/BPMN/non-normative/color/1.0",
    "http://www.w3.org/2001/XMLSchema-instance",
    "http://www.w3.org/XML/1998/namespace",
    "http://www.w3.org/2000/xmlns/",
    "http://www.bpsim.org/schemas/2.0",
    "urn:app.diacraft:extension",
];
/// Values and texts. Some are ids and colors, some need care in a file, and some may not stand in one.
const TEXTS: [&str; 13] =
    ["", "v", SECRET, "a:one b:two", "T1", "T1_di", "activity_1_3", "#ff0000", "red", "<&\">]]>\r\n\t", " ", "--", "\u{0}\u{FFFE}"];

/// What makes an entry. Once the bytes end each is 0, which stands for nothing more.
pub(super) struct Maker<'d> {
    bytes: Bytes<'d>,
    /// Whether it may still make a setting at a limit.
    may_be_large: bool,
}

/// Gives the entry that `data` stands for to one to four things of `file` in a row: the first byte says from which on, and the second how many. `may_be_large` says whether a setting in it may
/// be as large as one may be.
pub(super) fn give(file: &mut File, data: &[u8], may_be_large: bool) {
    let mut maker = Maker { bytes: Bytes::new(data), may_be_large };
    let (first, more, parts) = (maker.byte(), maker.byte() % 4, maker.byte() % 3);
    let parts = (0..=parts).map(|_| maker.part()).collect();
    let names = maker.names(file.roots.len());
    let settings = Arc::new(Settings { parts, names });
    let mut all = holders(file);
    let first = usize::from(first).checked_rem(all.len()).unwrap_or_default();
    all.iter_mut().skip(first).take(usize::from(more).saturating_add(1)).for_each(|held| **held = Arc::clone(&settings));
}

/// Gives `file` a root element for each of `data`, which its entries and the root elements themselves may name.
pub(super) fn give_roots(file: &mut File, data: &[&[u8]]) {
    file.roots = data.iter().enumerate().map(|(at, data)| Maker { bytes: Bytes::new(data), may_be_large: false }.root(at, data.len())).collect();
}

impl Maker<'_> {
    pub(super) fn byte(&mut self) -> u8 {
        self.bytes.byte().unwrap_or_default()
    }

    pub(super) fn word(&mut self, words: &[&str]) -> String {
        self.bytes.one_of(words).unwrap_or_default().to_owned()
    }

    /// Up to 15 bytes as they are.
    fn raw(&mut self) -> String {
        let bytes: Vec<u8> = (0..self.byte() % 16).map(|_| self.byte()).collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }

    pub(super) fn name(&mut self) -> String {
        match self.byte() % 8 {
            0..=4 => self.word(&NAMES),
            5 | 6 => self.word(&ODD_NAMES),
            _ => self.raw(),
        }
    }

    pub(super) fn text(&mut self) -> String {
        if self.byte() % 8 == 7 { self.raw() } else { self.word(&TEXTS) }
    }

    /// Up to three attributes, with the usual declarations before them or without.
    fn attributes(&mut self) -> Vec<(String, String)> {
        let mut attributes = if self.byte() % 8 == 7 { Vec::new() } else { usual() };
        for _ in 0..self.byte() % 4 {
            let name = self.name();
            let value = if name.starts_with("xmlns") { self.word(&SPACES) } else { self.text() };
            attributes.push((name, value));
        }
        attributes
    }

    /// A part with settings, with details or with both.
    pub(super) fn part(&mut self) -> Part {
        let mut part = Part::new(self.bytes.one_of(&PARTS).unwrap_or(Of::Element));
        let has = self.byte() % 4;
        if has != 1 {
            part.attributes = self.attributes();
            part.content = (0..self.byte() % 4).map(|_| self.node(4)).collect();
        }
        if has != 0 {
            self.give_details(&mut part);
        }
        part
    }

    /// Something in a part or in an element, with at most `depth` elements in each other.
    pub(super) fn node(&mut self, depth: u8) -> Node {
        match self.byte() % 12 {
            0..=6 => Node::El(self.element(depth)),
            7 => Node::Text(self.text()),
            8 => Node::CData(self.text()),
            9 => Node::Comment(self.text()),
            10 => Node::Pi { target: self.name(), data: self.text() },
            _ if self.byte() % 32 == 1 && self.may_be_large => Node::El(self.large()),
            _ => Node::Comment("c".to_owned()),
        }
    }

    fn element(&mut self, depth: u8) -> El {
        let (name, attrs) = (self.name(), self.attributes());
        let children = depth.checked_sub(1).map_or_else(Vec::new, |depth| (0..self.byte() % 4).map(|_| self.node(depth)).collect());
        El { name, attrs, children }
    }

    /// A setting at one of the limits of one, or past it by the least there is.
    fn large(&mut self) -> El {
        self.may_be_large = false;
        let (which, more) = (self.byte(), usize::from(self.byte() % 2));
        let named = |name: &str, children: Vec<Node>| El { name: name.to_owned(), attrs: Vec::new(), children };
        let mut large = match which % 3 {
            // A name of three bytes and a text.
            0 => named("a:n", vec![Node::Text("x".repeat(KEEP_LIMITS.bytes_each.saturating_sub(3).saturating_add(more)))]),
            // An element and those in it.
            1 => named("a:n", vec![Node::El(named("b:n", Vec::new())); KEEP_LIMITS.items_each.saturating_sub(1).saturating_add(more)]),
            _ => (1..KEEP_LIMITS.depth.saturating_add(more)).fold(named("a:n", Vec::new()), |inner, _| named("a:n", vec![Node::El(inner)])),
        };
        large.attrs = usual();
        large
    }
}

fn usual() -> Vec<(String, String)> {
    USUAL.iter().map(|(name, uri)| ((*name).to_owned(), (*uri).to_owned())).collect()
}
