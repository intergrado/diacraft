//! A piece of a page as a translator sees it: its words, with the inline markup as numbered placeholders, and the way back to the page's markup.

use std::collections::BTreeMap;
use std::ops::Range;

use roxmltree::Node;

/// The elements whose content is code, a picture or must not change: each stands in a piece as one placeholder.
const OPAQUE: [&str; 7] = ["code", "kbd", "samp", "svg", "pre", "script", "style"];

/// The words of a piece with its inline markup as placeholders.
pub(super) struct Template {
    text: String,
    words: String,
    inlines: Vec<Inline>,
}

/// An inline element of a piece: its placeholder's name, where its start tag (or all of it) is in the page, and where its end tag is.
struct Inline {
    name: String,
    open: Range<usize>,
    close: Option<Range<usize>>,
}

/// What a translation is made of.
enum Part<'a> {
    Text(&'a str),
    Open(&'a str),
    Close(&'a str),
}

/// What is left to read of a piece.
enum Step<'a, 's> {
    Node(Node<'a, 's>),
    End(usize),
}

impl Template {
    /// The piece the nodes `run` make, in the order of the page.
    pub(super) fn of(run: &[Node<'_, '_>]) -> Template {
        let mut made = Template { text: String::new(), words: String::new(), inlines: Vec::new() };
        let mut numbers: BTreeMap<String, usize> = BTreeMap::new();
        let mut left: Vec<Step<'_, '_>> = run.iter().rev().map(|node| Step::Node(*node)).collect();
        while let Some(step) = left.pop() {
            match step {
                Step::End(at) => {
                    if let Some(inline) = made.inlines.get(at) {
                        made.text.push_str(&format!("{{/{}}}", inline.name));
                    }
                }
                Step::Node(node) if node.is_text() => {
                    let text = node.text().unwrap_or_default();
                    made.words.push_str(text);
                    made.text.push_str(&text.replace('{', "{{").replace('}', "}}"));
                }
                Step::Node(node) if node.is_element() => made.element(node, &mut numbers, &mut left),
                Step::Node(_) => {}
            }
        }
        made.text = collapse(&made.text);
        made.words = collapse(&made.words);
        made
    }

    /// The piece's text: what the translator reads, and the row's English.
    pub(super) fn text(&self) -> &str {
        &self.text
    }

    /// The words of the piece without its markup.
    pub(super) fn words(&self) -> &str {
        &self.words
    }

    /// The markup of `translation`: each placeholder, which the piece holds once and nests as the page does, is the page's own tag (`slice` gives it), and the text is escaped.
    pub(super) fn fill(&self, translation: &str, slice: impl Fn(Range<usize>) -> String) -> Result<String, String> {
        let mut out = String::with_capacity(translation.len());
        let mut used = vec![false; self.inlines.len()];
        let mut open: Vec<usize> = Vec::new();
        for part in parts(translation)? {
            match part {
                Part::Text(text) => out.push_str(&escape(text)),
                Part::Open(name) => {
                    let (at, inline) = self.find(name)?;
                    if used.get(at).copied() != Some(false) {
                        return Err(format!("{{{name}}} is there twice"));
                    }
                    if let Some(used) = used.get_mut(at) {
                        *used = true;
                    }
                    out.push_str(&slice(inline.open.clone()));
                    if inline.close.is_some() {
                        open.push(at);
                    }
                }
                Part::Close(name) => {
                    let (at, inline) = self.find(name)?;
                    let Some(close) = inline.close.clone() else { return Err(format!("{{/{name}}} closes nothing: {{{name}}} stands alone")) };
                    match open.pop() {
                        Some(last) if last == at => out.push_str(&slice(close)),
                        Some(last) => {
                            let other = self.inlines.get(last).map_or("", |inline| inline.name.as_str());
                            return Err(format!("{{/{name}}} stands before {{/{other}}}: the placeholders nest as the page's tags do"));
                        }
                        None => return Err(format!("{{/{name}}} stands before {{{name}}}")),
                    }
                }
            }
        }
        if let Some(missing) = self.inlines.iter().zip(&used).find(|(_, used)| !**used) {
            return Err(format!("the translation lacks {{{}}}", missing.0.name));
        }
        match open.last().and_then(|at| self.inlines.get(*at)) {
            Some(inline) => Err(format!("the translation lacks {{/{}}}", inline.name)),
            None => Ok(out),
        }
    }

    /// Adds the element `node`: a pair of placeholders around what it holds, or one placeholder for all of it.
    fn element<'a, 's>(&mut self, node: Node<'a, 's>, numbers: &mut BTreeMap<String, usize>, left: &mut Vec<Step<'a, 's>>) {
        let tag = node.tag_name().name();
        let number = numbers.entry(tag.to_owned()).or_insert(0);
        *number = number.saturating_add(1);
        let name = format!("{tag}{number}");
        self.text.push_str(&format!("{{{name}}}"));
        let ends = node.first_child().zip(node.last_child()).filter(|_| !opaque(node));
        let Some((first, last)) = ends else {
            self.inlines.push(Inline { name, open: node.range(), close: None });
            return;
        };
        let open = node.range().start..first.range().start;
        let close = last.range().end..node.range().end;
        left.push(Step::End(self.inlines.len()));
        self.inlines.push(Inline { name, open, close: Some(close) });
        left.extend(node.children().rev().map(Step::Node));
    }

    /// The placeholder `name` of the piece.
    fn find(&self, name: &str) -> Result<(usize, &Inline), String> {
        let found = self.inlines.iter().enumerate().find(|(_, inline)| inline.name == name);
        found.ok_or_else(|| format!("{{{name}}} is no placeholder of the English text"))
    }
}

/// Whether what `node` holds is not for a translator: code, a picture, `translate="no"`, or the address of the app.
pub(super) fn opaque(node: Node<'_, '_>) -> bool {
    OPAQUE.contains(&node.tag_name().name()) || node.attribute("translate") == Some("no") || node.has_attribute("data-app-host")
}

/// `text` with every run of white space one space, and none at the ends. A space that does not break (`&#160;`) is a character, not white space.
pub(super) fn collapse(text: &str) -> String {
    text.split_ascii_whitespace().collect::<Vec<_>>().join(" ")
}

/// `text` as the text of an element or of an attribute in double quotes.
pub(super) fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The text and placeholders of `translation`: `{name}`, `{/name}`, and `{{` and `}}` for a brace.
fn parts(translation: &str) -> Result<Vec<Part<'_>>, String> {
    let mut found = Vec::new();
    let mut rest = translation;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("{{") {
            found.push(Part::Text("{"));
            rest = after;
        } else if let Some(after) = rest.strip_prefix("}}") {
            found.push(Part::Text("}"));
            rest = after;
        } else if let Some(after) = rest.strip_prefix('{') {
            let (name, after) = after.split_once('}').ok_or("a { that no } closes: write {{ for a brace")?;
            found.push(name.strip_prefix('/').map_or(Part::Open(name), Part::Close));
            rest = after;
        } else if rest.starts_with('}') {
            return Err("a single }: write }} for a brace".into());
        } else {
            let (text, after) = rest.split_at(rest.find(['{', '}']).unwrap_or(rest.len()));
            found.push(Part::Text(text));
            rest = after;
        }
    }
    Ok(found)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/site/languages/template/tests.rs"]
mod tests;
