//! What the levels of a list style say, as far as the row of a line asks: the kind of each, the indents it states, and where the tags that hold them are.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, ScanError, Tag, TagKind, scan_tags, tag_attributes};
use diacraft_doc::{RawElement, RawNode};

use super::place::LabelPlace;
use super::rows::Indents;
use super::tree::{local_of, split};
use crate::read::values::label_widths::{Mode, Widths, by_widths, lines_of, mode_of};
use crate::read::values::units;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{Fam, StyleDef};
use crate::write::paragraphs::runs::ListSpec;
use crate::write::{WriteError, WriteWork};

/// The family the reader keeps the list styles of `office:styles` under.
const COMMON_LISTS: &str = "common:list-style";

/// A start tag of a level: where it is, whether it is written empty, where the content of its element ends and where the element ends.
#[derive(Clone, Copy, Debug, Default)]
pub(in crate::write::paragraphs::text) struct LevelTag {
    pub(in crate::write::paragraphs::text) open: (usize, usize),
    pub(in crate::write::paragraphs::text) empty: bool,
    pub(in crate::write::paragraphs::text) close_start: usize,
    pub(in crate::write::paragraphs::text) end: usize,
}

/// One level of a list style.
#[derive(Clone, Debug)]
pub(in crate::write::paragraphs::text) struct Level {
    number: usize,
    /// It is a bullet's; else a number's.
    pub(in crate::write::paragraphs::text) bullet: bool,
    /// It is a picture's: its width serves lines of the level, though it shows no mark or number.
    image: bool,
    /// How the level places its label, told once all the levels of its style are read.
    pub(in crate::write::paragraphs::text) place: LabelPlace,
    said: Said,
    pub(in crate::write::paragraphs::text) tag: LevelTag,
    /// `style:list-level-properties`, which states the widths.
    pub(in crate::write::paragraphs::text) props: Option<LevelTag>,
    /// `style:list-level-label-alignment`, which states the indents.
    pub(in crate::write::paragraphs::text) align: Option<LevelTag>,
    /// `style:text-properties`, which states the face and the size of the mark.
    pub(in crate::write::paragraphs::text) text: Option<LevelTag>,
}

/// What a level's elements say of where its label is.
#[derive(Clone, Copy, Debug, Default)]
struct Said {
    mode: Mode,
    /// `text:space-before`, `text:min-label-width` and `text:min-label-distance`, in inches.
    widths: [Option<f64>; 3],
    /// The indents that its `style:list-level-label-alignment` states.
    aligned: Option<Indents>,
}

/// The levels of a list style that show a mark or a number.
#[derive(Clone, Debug, Default)]
pub(in crate::write::paragraphs::text) struct ListLevels {
    /// By their numbers, those of one number in the order written.
    levels: Vec<Level>,
    /// A level shows a number.
    pub(in crate::write::paragraphs::text) numbered: bool,
    /// The element being read is a level's, not another element of the style.
    in_level: bool,
}

/// The list styles a save has read and those it has copied.
#[derive(Default)]
pub(in crate::write::paragraphs::text) struct ListStyles {
    read: HashMap<String, Rc<ListLevels>>,
    /// The names of those that this save has written of the drawing's ([`Editor::note_list_levels`]).
    written: HashSet<String>,
    /// The common ones of the drawing by their names, each by its place among the styles that it keeps, once they are asked for.
    common: Option<HashMap<String, usize>>,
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
        self.numbered = self.levels.iter().any(|level| !level.bullet && !level.image);
        let alone = self.levels.iter().filter(|level| !level.image).count() == 1;
        for level in &mut self.levels {
            level.place = place_of(&level.said, alone && !level.image && level.props.is_none());
        }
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
        let here = LevelTag {
            open: (place(tag.start), place(tag.end)),
            empty: tag.kind == TagKind::Empty,
            close_start: place(tag.end),
            end: place(tag.end),
        };
        let local = split(tag.name).1;
        if tag.kind == TagKind::Close {
            if !self.in_level {
                return;
            }
            // The element that closes is the last of its kind read.
            let last = self.levels.last_mut();
            let closed = match (tag.depth, local) {
                (1, "list-level-style-bullet" | "list-level-style-number" | "list-level-style-image") => last.map(|level| &mut level.tag),
                (2, "text-properties") if self.in_level => last.and_then(|level| level.text.as_mut()),
                (2, "list-level-properties") if self.in_level => last.and_then(|level| level.props.as_mut()),
                (3, "list-level-label-alignment") if self.in_level => last.and_then(|level| level.align.as_mut()),
                _ => None,
            };
            if let Some(closed) = closed {
                closed.close_start = here.open.0;
                closed.end = here.open.1;
            }
            if tag.depth == 1 {
                self.in_level = false;
            }
            return;
        }
        match (tag.depth, local) {
            (1, "list-level-style-bullet" | "list-level-style-number" | "list-level-style-image") => {
                self.in_level = true;
                let number = value("level").and_then(|n| n.trim().parse().ok()).unwrap_or(1);
                let bullet = local == "list-level-style-bullet";
                let image = local == "list-level-style-image";
                let (place, said) = (LabelPlace::default(), Said::default());
                self.levels.push(Level { number, bullet, image, place, said, tag: here, props: None, align: None, text: None });
            }
            (1, _) => self.in_level = false,
            (2, "list-level-properties") if self.in_level => {
                if let Some(level) = self.levels.last_mut() {
                    level.props = Some(here);
                    say_widths(&mut level.said, value);
                }
            }
            (2, "text-properties") if self.in_level => {
                if let Some(level) = self.levels.last_mut() {
                    level.text = Some(here);
                }
            }
            (3, "list-level-label-alignment") if self.in_level => {
                if let Some(level) = self.levels.last_mut() {
                    level.align = Some(here);
                    level.said.aligned = Some(indents(value));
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
            let mut said = Said::default();
            let mut props = None;
            for properties in elements(level).filter(|el| split(&el.name).1 == "list-level-properties") {
                props = Some(LevelTag::default());
                say_widths(&mut said, &|name| attribute(properties, name));
                let stated = elements(properties).filter(|el| split(&el.name).1 == "list-level-label-alignment").last();
                said.aligned = stated.map(|el| indents(&|name| attribute(el, name)));
            }
            out.levels.push(Level {
                number,
                image: false,
                bullet: local == "list-level-style-bullet",
                place: LabelPlace::default(),
                said,
                tag: LevelTag::default(),
                props,
                align: None,
                text: None,
            });
        }
        out.sorted()
    }
}

impl<'w> Editor<'_, 'w> {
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

    /// The list style of `office:styles` called `name`, which stands in the file whatever text names it.
    pub(in crate::write) fn common_list_style(&mut self, name: &str) -> Result<Option<&'w RawElement>, WriteError> {
        let kept = self.doc.ext.get().map(|ext| ext.odf.styles.as_slice()).unwrap_or_default();
        if self.texts.list_styles.common.is_none() {
            self.work.charge_steps(kept.len())?;
            let lists = kept.iter().enumerate().filter(|(_, style)| &*style.family == COMMON_LISTS);
            self.texts.list_styles.common = Some(lists.map(|(at, style)| (style.name.to_string(), at)).collect());
        }
        let at = self.texts.list_styles.common.as_ref().and_then(|common| common.get(name));
        Ok(at.and_then(|at| kept.get(*at)).map(|style| &*style.element))
    }

    /// Whether the level `depth` of the list style `style`, which the model keeps whole, places its label by widths: `None` where there is no such level of bullets, and where its widths do not give the
    /// gap that `spec` asks for.
    pub(in crate::write) fn level_serves(&mut self, style: &RawElement, depth: usize, spec: &ListSpec) -> Result<Option<bool>, WriteError> {
        self.work.charge_steps(style.children.len())?;
        let levels = ListLevels::of_the_model(style);
        Ok(levels.level(depth).filter(|level| level.bullet).and_then(|level| match level.place {
            LabelPlace::Widths(widths) => widths.serves(lines_of(spec.ind_left, spec.ind_first, spec.gap)).then_some(true),
            LabelPlace::Aligned(_) => Some(false),
        }))
    }

    /// Notes what the levels of the list style `style` say for [`Editor::list_levels`], which this save has written under the name `name`: it is in no bytes of the part. A style that the part has is read
    /// of the part.
    pub(in crate::write) fn note_list_levels(&mut self, name: &str, style: &RawElement) -> Result<(), WriteError> {
        let is_there = self.book.as_ref().is_some_and(|book| book.find_def(name, Fam::List).is_some());
        if is_there || self.texts.list_styles.written.contains(name) {
            return Ok(());
        }
        self.work.charge_steps(style.children.len())?;
        self.texts.list_styles.written.insert(name.to_owned());
        self.texts.list_styles.read.insert(name.to_owned(), Rc::new(ListLevels::of_the_model(style)));
        Ok(())
    }
}

/// Puts into `said` the mode and the widths that the attributes of `style:list-level-properties` state.
fn say_widths(said: &mut Said, value: &dyn Fn(&str) -> Option<String>) {
    said.mode = mode_of(value("list-level-position-and-space-mode").as_deref());
    let length = |local: &str| value(local).and_then(|text| units::length(&text)).map(|length| length.inches);
    said.widths = [length("space-before"), length("min-label-width"), length("min-label-distance")];
}

/// How a level places its label: by widths, or by what its alignment states. `bare` is a level with no properties of a list style of one level.
fn place_of(said: &Said, bare: bool) -> LabelPlace {
    if by_widths(said.mode, said.widths.iter().any(Option::is_some), said.aligned.is_some(), bare) {
        let [space, width, distance] = said.widths.map(Option::unwrap_or_default);
        LabelPlace::Widths(Widths { space, width, distance })
    } else {
        LabelPlace::Aligned(said.aligned.unwrap_or_default())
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

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/lists/levels/tests.rs"]
mod tests;
