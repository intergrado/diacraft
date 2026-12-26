//! What the levels of a list style say, as far as the row of a line asks: the kind of each, the indents it states, and where the tags that hold them are.

use std::collections::HashMap;
use std::rc::Rc;

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, ScanError, Tag, TagKind, scan_tags, tag_attributes};
use diacraft_doc::{RawElement, RawNode};

use super::rows::Indents;
use super::tree::{local_of, split};
use crate::read::values::units;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{Fam, StyleDef};
use crate::write::{WriteError, WriteWork};

/// The family the reader keeps the list styles of `office:styles` under.
const COMMON_LISTS: &str = "common:list-style";

/// A start tag of a level: where it is, whether it is written empty, and where the content of its element ends.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::write::paragraphs::text) struct LevelTag {
    pub(in crate::write::paragraphs::text) open: (usize, usize),
    pub(in crate::write::paragraphs::text) empty: bool,
    pub(in crate::write::paragraphs::text) close_start: usize,
}

/// One level of a list style.
#[derive(Clone, Debug)]
pub(in crate::write::paragraphs::text) struct Level {
    number: usize,
    /// It is a bullet's; else a number's.
    pub(in crate::write::paragraphs::text) bullet: bool,
    pub(in crate::write::paragraphs::text) indents: Indents,
    pub(in crate::write::paragraphs::text) tag: LevelTag,
    /// `style:list-level-label-alignment`, which states the indents.
    pub(in crate::write::paragraphs::text) align: Option<LevelTag>,
    /// `style:text-properties`, which states the face and the size of the mark.
    pub(in crate::write::paragraphs::text) text: Option<LevelTag>,
}

/// The levels of a list style that show a mark or a number.
#[derive(Clone, Debug, Default)]
pub(in crate::write::paragraphs::text) struct ListLevels {
    /// By their numbers, those of one number in the order written.
    levels: Vec<Level>,
    /// A level shows a number.
    pub(in crate::write::paragraphs::text) numbered: bool,
}

/// The list styles a save has read and those it has copied.
#[derive(Default)]
pub(in crate::write::paragraphs::text) struct ListStyles {
    read: HashMap<String, Rc<ListLevels>>,
    /// The copies made of a style of the file with a level changed, by the style, the level and what the level says.
    pub(in crate::write::paragraphs::text) copies: HashMap<String, String>,
}

impl ListLevels {
    /// The level that lists `number` deep take: the first written of that number, as the reader takes it.
    pub(in crate::write::paragraphs::text) fn level(&self, number: usize) -> Option<&Level> {
        let at = self.levels.partition_point(|level| level.number < number);
        self.levels.get(at).filter(|level| level.number == number)
    }

    /// The levels as they are looked for.
    fn sorted(mut self) -> ListLevels {
        self.levels.sort_by_key(|level| level.number);
        self.numbered = self.levels.iter().any(|level| !level.bullet);
        self
    }

    /// The levels of the automatic list style `def` of the part, read from its bytes.
    fn of_the_part(bytes: &[u8], def: &StyleDef, work: &mut WriteWork, limits: &crate::limits::Limits) -> Result<ListLevels, WriteError> {
        let unreadable = || WriteError::Mismatch("a list style the writer cannot read");
        let style = bytes.get(def.open.0..def.end).ok_or_else(unreadable)?;
        work.charge_scan(style.len(), limits)?;
        let mut out = ListLevels::default();
        let mut container = Work::default();
        let mut spans: Vec<AttrSpan> = Vec::new();
        let scanned = scan_tags(style, &limits.container.xml, &mut container, |tag| {
            spans.clear();
            if tag.kind != TagKind::Close {
                tag_attributes(style, tag.start, tag.end, &mut spans).ok_or_else(unreadable)?;
            }
            let value = |local: &str| {
                let found = spans.iter().find(|a| local_of(style, a) == Some(local))?;
                Some(crate::package::unescape(style.get(found.value.0..found.value.1)?))
            };
            out.tag(tag, def.open.0, &value);
            Ok(())
        });
        work.order_steps = work.order_steps.saturating_add(container.xml_events);
        match scanned {
            Ok(()) => Ok(out.sorted()),
            Err(ScanError::Visit(e)) => Err(e),
            Err(ScanError::Xml(_)) => Err(unreadable()),
        }
    }

    /// One tag of the style, which stands `base` bytes into the part: `value` gives its attributes by their local names.
    fn tag(&mut self, tag: &Tag<'_>, base: usize, value: &dyn Fn(&str) -> Option<String>) {
        let place = |at: usize| base.saturating_add(at);
        let here = LevelTag { open: (place(tag.start), place(tag.end)), empty: tag.kind == TagKind::Empty, close_start: place(tag.end) };
        let local = split(tag.name).1;
        if tag.kind == TagKind::Close {
            // The element that closes is the last of its kind read.
            let last = self.levels.last_mut();
            let closed = match (tag.depth, local) {
                (1, "list-level-style-bullet" | "list-level-style-number") => last.map(|level| &mut level.tag),
                (2, "text-properties") => last.and_then(|level| level.text.as_mut()),
                _ => None,
            };
            if let Some(closed) = closed {
                closed.close_start = here.open.0;
            }
            return;
        }
        match (tag.depth, local) {
            (1, "list-level-style-bullet" | "list-level-style-number") => {
                let number = value("level").and_then(|n| n.trim().parse().ok()).unwrap_or(1);
                let bullet = local == "list-level-style-bullet";
                self.levels.push(Level { number, bullet, indents: Indents::default(), tag: here, align: None, text: None });
            }
            (2, "text-properties") => {
                if let Some(level) = self.levels.last_mut() {
                    level.text = Some(here);
                }
            }
            (3, "list-level-label-alignment") => {
                if let Some(level) = self.levels.last_mut() {
                    level.align = Some(here);
                    level.indents = indents(value);
                }
            }
            _ => {}
        }
    }

    /// The levels of a list style the model keeps whole (one of `office:styles`): it is in no bytes of the part, so its tags have no place.
    fn of_the_model(style: &RawElement) -> ListLevels {
        let mut out = ListLevels::default();
        for level in elements(style) {
            let local = split(&level.name).1;
            if !matches!(local, "list-level-style-bullet" | "list-level-style-number") {
                continue;
            }
            let number = attribute(level, "level").and_then(|n| n.trim().parse().ok()).unwrap_or(1);
            let aligned = elements(level).filter(|el| split(&el.name).1 == "list-level-properties").flat_map(elements);
            let stated = aligned.filter(|el| split(&el.name).1 == "list-level-label-alignment").last();
            out.levels.push(Level {
                number,
                bullet: local == "list-level-style-bullet",
                indents: stated.map(|el| indents(&|name| attribute(el, name))).unwrap_or_default(),
                tag: LevelTag::default(),
                align: None,
                text: None,
            });
        }
        out.sorted()
    }
}

impl Editor<'_, '_> {
    /// Whether a level of the list style `name` shows a number.
    pub(in crate::write) fn is_numbered(&mut self, name: &str) -> Result<bool, WriteError> {
        Ok(self.list_levels(name)?.numbered)
    }

    /// What the levels of the list style `name` say, read once for a save: an automatic style of the part, else a common one of the drawing. A style found nowhere has none.
    pub(in crate::write::paragraphs::text) fn list_levels(&mut self, name: &str) -> Result<Rc<ListLevels>, WriteError> {
        if let Some(read) = self.texts.list_styles.read.get(name) {
            return Ok(Rc::clone(read));
        }
        let def = self.book.as_ref().and_then(|book| book.find_def(name, Fam::List).and_then(|at| book.defs.get(at)).cloned());
        let read = match def {
            Some(def) => ListLevels::of_the_part(self.bytes, &def, self.work, self.limits)?,
            None => {
                let kept = self.doc.ext.get().map(|ext| ext.odf.styles.as_slice()).unwrap_or_default();
                self.work.charge_steps(kept.len())?;
                let found = kept.iter().find(|style| &*style.family == COMMON_LISTS && &*style.name == name);
                found.map(|style| ListLevels::of_the_model(&style.element)).unwrap_or_default()
            }
        };
        let read = Rc::new(read);
        self.texts.list_styles.read.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        self.texts.list_styles.read.insert(name.to_owned(), Rc::clone(&read));
        Ok(read)
    }
}

/// The indents that a label alignment states: those of its attributes that read as a length.
fn indents(value: &dyn Fn(&str) -> Option<String>) -> Indents {
    let stated = |local: &str| value(local).is_some_and(|text| units::length(&text).is_some());
    Indents { left: stated("margin-left"), first: stated("text-indent") }
}

/// The elements in an element the model keeps whole.
fn elements(el: &RawElement) -> impl Iterator<Item = &RawElement> {
    el.children.iter().filter_map(|node| if let RawNode::Element(child) = node { Some(child) } else { None })
}

/// The attribute `local` of an element the model keeps whole.
fn attribute(el: &RawElement, local: &str) -> Option<String> {
    el.attrs
        .iter()
        .find(|(name, _)| name.split_once(':').is_some_and(|(prefix, l)| prefix != "xmlns" && l == local))
        .map(|(_, value)| value.to_owned())
}
