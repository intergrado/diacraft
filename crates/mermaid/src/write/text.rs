//! The text of a flowchart: its header, its title and description, its nodes and subgraphs, its links and their styles, in this order.

use super::meant::{Meant, Step, Wire};
use super::{Form, Item, dress, escape, forms, guard};
use crate::arrow::{Mark, Stroke};
use crate::error::Error;
use crate::header::Direction;
use crate::limits::{MAX_FILE_BYTES, MAX_LIST_BYTES};

/// The blanks before a statement, and before each more subgraph it stands in.
const INDENT: &str = "    ";

/// The bytes of the braces after `@` beside the name and the text.
const BRACES: usize = 32;

/// The text so far, and how many subgraphs are open.
struct Lines {
    text: String,
    depth: usize,
}

impl Lines {
    /// Adds one line, indented by the subgraphs it stands in and `deeper` more. Nothing longer than a reader takes is made.
    fn push(&mut self, deeper: usize, line: &str) -> Result<(), Error> {
        if !line.is_empty() {
            (0..self.depth.saturating_add(deeper).saturating_add(1)).for_each(|_| self.text.push_str(INDENT));
        }
        self.text.push_str(line);
        self.text.push('\n');
        if self.text.len() > MAX_FILE_BYTES {
            return Err(guard::too_large(format!("it is larger than the {} KiB a flowchart may hold", MAX_FILE_BYTES / 1024)));
        }
        Ok(())
    }

    fn alt_text(&mut self, meant: &Meant) -> Result<(), Error> {
        if !meant.title.is_empty() {
            self.push(0, &format!("accTitle: {}", escape::label(&meant.title)))?;
        }
        if !meant.description.is_empty() {
            self.push(0, "accDescr {")?;
            for line in escape::description(&meant.description).split('\n') {
                self.push(1, line)?;
            }
            self.push(0, "}")?;
        }
        Ok(())
    }

    fn items(&mut self, meant: &Meant) -> Result<(), Error> {
        for step in &meant.steps {
            let Step::Enter(at) = *step else {
                self.depth = self.depth.saturating_sub(1);
                self.push(0, "end")?;
                continue;
            };
            let Some((item, label)) = meant.page.items.get(at).zip(meant.labels.get(at)) else { continue };
            self.push(0, &statement(item, label)?)?;
            if item.form == Form::Subgraph {
                self.depth = self.depth.saturating_add(1);
            }
        }
        Ok(())
    }

    fn link(&mut self, meant: &Meant, wire: &Wire) -> Result<(), Error> {
        let id = |at: usize| meant.page.items.get(at).map_or("", |item| item.id.as_str());
        let bars = if wire.label.is_empty() { String::new() } else { format!("|\"{}\"|", escape::label(&wire.label)) };
        self.push(0, &format!("{} {}{bars} {}", id(wire.from), arrow(wire.stroke, wire.begin, wire.end), id(wire.to)))
    }

    /// The `style` lines in the order of the items, then the `linkStyle` lines in that of the links.
    fn styles(&mut self, meant: &Meant) -> Result<(), Error> {
        for step in &meant.steps {
            let Step::Enter(at) = *step else { continue };
            let Some(item) = meant.page.items.get(at) else { continue };
            if let Some(properties) = dress::properties(&item.style, true) {
                self.push(0, &format!("style {} {properties}", item.id))?;
            }
        }
        for (place, link) in meant.page.links.iter().enumerate() {
            if let Some(properties) = dress::properties(&link.style, false) {
                self.push(0, &format!("linkStyle {place} {properties}"))?;
            }
        }
        Ok(())
    }
}

/// The text of `meant`, refused as soon as it is past the most a reader takes.
pub(super) fn make(meant: &Meant) -> Result<String, Error> {
    let mut lines = Lines { text: format!("flowchart {}\n", word(meant.page.direction)), depth: 0 };
    lines.alt_text(meant)?;
    lines.items(meant)?;
    for wire in &meant.links {
        lines.link(meant, wire)?;
    }
    lines.styles(meant)?;
    Ok(lines.text)
}

/// The statement of one item. A shape with no text has a blank in quotes, because Mermaid shows the id of a node without brackets and refuses an empty pair.
fn statement(item: &Item, label: &str) -> Result<String, Error> {
    let quoted = if label.is_empty() { " ".to_owned() } else { escape::label(label) };
    let id = &item.id;
    let name = match item.form {
        Form::Subgraph => return Ok(format!("subgraph {id} [\"{quoted}\"]")),
        Form::Named(name) => name,
        Form::Outline(outline) => match forms::of(outline) {
            forms::Spelling::Brackets(open, close) => return Ok(format!("{id}{open}\"{quoted}\"{close}")),
            forms::Spelling::Name(name) => name,
        },
    };
    if quoted.len().saturating_add(name.len()).saturating_add(BRACES) > MAX_LIST_BYTES {
        return Err(guard::too_large(format!("the braces of a node of a named shape would hold more than {MAX_LIST_BYTES} bytes")));
    }
    Ok(format!("{id}@{{ shape: {name}, label: \"{quoted}\" }}"))
}

fn word(direction: Direction) -> &'static str {
    match direction {
        Direction::TopToBottom => "TB",
        Direction::BottomToTop => "BT",
        Direction::LeftToRight => "LR",
        Direction::RightToLeft => "RL",
    }
}

/// The link of `stroke` with these marks, a mark at the beginning only with the same at the end.
fn arrow(stroke: Stroke, begin: Option<Mark>, end: Option<Mark>) -> String {
    let (line, bare) = match stroke {
        Stroke::Normal => ("--", "---"),
        Stroke::Thick => ("==", "==="),
        Stroke::Dotted => ("-.-", "-.-"),
        Stroke::Invisible => return "~~~".to_owned(),
    };
    let Some(end) = end else { return bare.to_owned() };
    let at_begin = begin.map_or("", |mark| match mark {
        Mark::Point => "<",
        Mark::Circle => "o",
        Mark::Cross => "x",
    });
    let at_end = match end {
        Mark::Point => ">",
        Mark::Circle => "o",
        Mark::Cross => "x",
    };
    format!("{at_begin}{line}{at_end}")
}
