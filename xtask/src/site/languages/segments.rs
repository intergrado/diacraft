//! The pieces of a page that a translator is given: runs of text with their inline markup, and the attributes a reader hears or a search shows.

use std::ops::Range;

use roxmltree::{Document, Node};
use xtask::release::brands::{COMPARE_NOTICE, TRADEMARK};

use super::template::{Template, collapse, opaque};

/// The elements that are part of the sentence around them.
const INLINE: [&str; 30] = [
    "a", "abbr", "b", "bdi", "bdo", "br", "cite", "code", "data", "del", "dfn", "em", "i", "img", "ins", "kbd", "mark", "q", "s", "samp", "small",
    "span", "strong", "sub", "sup", "svg", "time", "u", "var", "wbr",
];

/// The attributes a reader hears or sees.
const ATTRIBUTES: [&str; 3] = ["alt", "aria-label", "title"];

/// The `<meta>` elements of the head whose `content` a reader of a result or of a card sees.
const HEAD_METAS: [(&str, &str, Field); 4] = [
    ("name", "description", Field::Description),
    ("property", "og:title", Field::Other),
    ("property", "og:description", Field::Other),
    ("property", "og:image:alt", Field::Other),
];

/// The names that are said as they are in every language.
const SAME: [&str; 1] = ["DiaCraft"];

/// What a piece is, where its length is held.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Field {
    Title,
    Description,
    Other,
}

/// One piece: where it is in the page, its English, and what fills it.
pub(super) struct Piece {
    pub(super) range: Range<usize>,
    pub(super) english: String,
    /// The markup of a run of text; an attribute's value has none.
    pub(super) template: Option<Template>,
    /// The release section it is in, by its place in [`Segments::sections`].
    pub(super) section: Option<usize>,
    pub(super) field: Field,
}

/// The pieces of a page, in its order.
#[derive(Default)]
pub(super) struct Segments {
    pub(super) pieces: Vec<Piece>,
    /// Where the start tag of each legal paragraph ends: its text stays English, and says so.
    pub(super) legal: Vec<(usize, bool)>,
    /// The sections of the releases, in the order of the page: the first is the current one.
    pub(super) sections: Vec<Range<usize>>,
}

impl Segments {
    /// The pieces of the page `doc`, whose text is `source`.
    pub(super) fn of(doc: &Document<'_>, source: &str) -> Segments {
        let mut found = Segments::default();
        let root = doc.root_element();
        for part in root.children().filter(Node::is_element) {
            match part.tag_name().name() {
                "head" => found.head(part, source),
                "body" => found.body(part, source),
                _ => {}
            }
        }
        found
    }

    /// The title, and the descriptions and titles that a result of a search and a card of a social site show.
    fn head(&mut self, head: Node<'_, '_>, source: &str) {
        for node in head.children().filter(Node::is_element) {
            if node.has_tag_name("title") {
                let run: Vec<Node<'_, '_>> = node.children().collect();
                self.text_run(&run, None, source, Field::Title);
            } else if node.has_tag_name("meta") {
                let held = HEAD_METAS.iter().find(|(key, value, _)| node.attribute(*key) == Some(*value));
                if let Some(&(_, _, field)) = held {
                    self.attribute(node, "content", None, field);
                }
            }
        }
    }

    /// Every piece below `body`, walked in the order of the page with no call to itself, so that no depth of markup can run the stack out.
    fn body(&mut self, body: Node<'_, '_>, source: &str) {
        let mut left: Vec<(Node<'_, '_>, Option<usize>)> = vec![(body, None)];
        while let Some((element, mut section)) = left.pop() {
            if opaque(element) {
                continue;
            }
            if element.has_tag_name("section") && element.attribute("id").is_some_and(|id| id.starts_with("release-")) {
                section = Some(self.sections.len());
                self.sections.push(element.range());
            }
            for name in ATTRIBUTES {
                self.attribute(element, name, section, Field::Other);
            }
            if legal(element, source) {
                if let Some(first) = element.first_child() {
                    self.legal.push((first.range().start.saturating_sub(1), element.has_attribute("lang")));
                }
                continue;
            }
            let below =
                if worded_text(element) { self.runs(element, section, source) } else { element.children().filter(Node::is_element).collect() };
            left.extend(below.into_iter().rev().map(|child| (child, section)));
        }
    }

    /// The runs of inline content of `element`, which holds words of its own; the elements that are walked on their own are given back.
    fn runs<'a, 's>(&mut self, element: Node<'a, 's>, section: Option<usize>, source: &str) -> Vec<Node<'a, 's>> {
        let mut below = Vec::new();
        let mut run: Vec<Node<'a, 's>> = Vec::new();
        for child in element.children() {
            if child.is_element() && !inline(child) {
                self.run(&run, section, source, &mut below);
                run.clear();
                below.push(child);
            } else {
                run.push(child);
            }
        }
        self.run(&run, section, source, &mut below);
        below
    }

    /// One run: a piece when it has words of its own, its elements to be walked when it has none.
    fn run<'a, 's>(&mut self, run: &[Node<'a, 's>], section: Option<usize>, source: &str, below: &mut Vec<Node<'a, 's>>) {
        if run.iter().any(|node| node.is_text() && node.text().is_some_and(worded)) {
            self.inner_attributes(run, section);
            self.text_run(run, section, source, Field::Other);
        } else {
            below.extend(run.iter().copied().filter(Node::is_element));
        }
    }

    /// The attributes of the elements inside a run, which the run's placeholders stand for.
    fn inner_attributes(&mut self, run: &[Node<'_, '_>], section: Option<usize>) {
        let mut left: Vec<Node<'_, '_>> = run.iter().rev().copied().filter(Node::is_element).collect();
        while let Some(element) = left.pop() {
            if element.attribute("translate") == Some("no") {
                continue;
            }
            for name in ATTRIBUTES {
                self.attribute(element, name, section, Field::Other);
            }
            left.extend(element.children().rev().filter(Node::is_element));
        }
    }

    /// The piece that a run of nodes is, when it has words to translate.
    fn text_run(&mut self, run: &[Node<'_, '_>], section: Option<usize>, source: &str, field: Field) {
        let template = Template::of(run);
        let (Some(first), Some(last)) = (run.first(), run.last()) else { return };
        if !worded(template.words()) {
            return;
        }
        let whole = first.range().start..last.range().end;
        let Some(raw) = source.get(whole.clone()) else { return };
        let start = whole.start.saturating_add(raw.len().saturating_sub(raw.trim_ascii_start().len()));
        let end = whole.end.saturating_sub(raw.len().saturating_sub(raw.trim_ascii_end().len()));
        let english = template.text().to_owned();
        self.pieces.push(Piece { range: start..end, english, template: Some(template), section, field });
    }

    /// The piece that the attribute `name` of `element` is, when it has words to translate.
    fn attribute(&mut self, element: Node<'_, '_>, name: &str, section: Option<usize>, field: Field) {
        let Some(found) = element.attributes().find(|attribute| attribute.namespace().is_none() && attribute.name() == name) else { return };
        let english = collapse(found.value());
        if worded(&english) {
            self.pieces.push(Piece { range: found.range_value(), english, template: None, section, field });
        }
    }
}

/// Whether `text` has something to translate: a letter, and not only a name that every language says as it is, or the ending of a file's name.
fn worded(text: &str) -> bool {
    let text = text.trim();
    let extension = text.starts_with('.') && !text.contains(char::is_whitespace);
    text.chars().any(char::is_alphabetic) && !SAME.contains(&text) && !extension
}

/// Whether `element` has words of its own, beside what its elements say.
fn worded_text(element: Node<'_, '_>) -> bool {
    element.children().any(|node| node.is_text() && node.text().is_some_and(worded))
}

/// Whether `element` is part of a sentence: an inline element, with nothing but inline elements in it.
fn inline(element: Node<'_, '_>) -> bool {
    element
        .descendants()
        .filter(Node::is_element)
        .all(|node| INLINE.contains(&node.tag_name().name()) || node.ancestors().any(|above| above.has_tag_name("svg")))
}

/// Whether `element` is a paragraph that holds a legal text, which is said in English only.
fn legal(element: Node<'_, '_>, source: &str) -> bool {
    element.has_tag_name("p") && source.get(element.range()).is_some_and(|text| text.contains(TRADEMARK) || text.contains(COMPARE_NOTICE))
}
