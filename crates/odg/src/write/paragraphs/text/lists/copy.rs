//! The copy of a list style of the file with one level changed: the mark, its face, its size, or the widths that give the gap after the
//! mark. A level placed by its label alignment is placed by widths in the copy. Every other byte of the style is the file's, so that the label keeps its place and its size.

use diacraft_container::xml_scan::{AttrSpan, tag_attributes};

use super::super::WORDS_BULLET_STR;
use super::levels::{Level, LevelTag};
use super::place::LabelPlace;
use super::rows::stated;
use super::shape_lists::LevelAt;
use super::tree::local_of;
use crate::ext::names::{BULLET_NUMBER_ATTR, PREFIX};
use crate::read::values::label_widths::{SYMBOL_CHARSET, SYMBOL_FACE, Widths, lines_of, says_a_size_of_its_own, size_text};
use crate::read::values::names::Ns;
use crate::scripts;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::lengths::length_text;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::list_markup::number_word;
use crate::write::paragraphs::runs::ListSpec;
use crate::write::splice::{Splicer, escape_value};
use crate::write::styling::styles::{Written, rename_copy};

/// The attributes that say which face a mark is in, which go with the face.
const FACE: [&str; 6] = ["font-name", "font-family", "font-family-generic", "font-pitch", "font-style-name", "font-charset"];

/// The most items a change of one level adds to a style: an element and its attributes.
const MOST_ADDED: u64 = 8;

/// What is written on the tags of a level.
#[derive(Default)]
struct Changes {
    level: Vec<Change>,
    properties: Vec<Change>,
    text: Vec<Change>,
}

/// The elements a level is given that it had none of.
#[derive(Default)]
struct Added {
    properties: String,
    text: String,
}

/// An attribute of a tag and the value it is given: `None` takes it out.
type Change = (Ns, &'static str, Option<String>);

impl Editor<'_, '_> {
    /// The name of a copy of the list style that `at` is a level of, with that level saying what `new` says in place of `old`, and how that level places its label: made once for a style, a level and what it
    /// says. `None` when the style is not one of the part's own or the level shows no mark: there is nothing to copy.
    pub(in crate::write::paragraphs::text) fn changed_list_style(
        &mut self,
        at: &LevelAt,
        old: &ListSpec,
        new: &ListSpec,
    ) -> Result<Option<(String, LabelPlace)>, WriteError> {
        let widths = widths_for(at.place, new);
        let place = widths.map_or(at.place, LabelPlace::Widths);
        let (old, new) = (stated(old, at.place), stated(new, at.place));
        let levels = self.list_levels(&at.style)?;
        let Some(level) = levels.level(at.number).filter(|level| level.bullet) else { return Ok(None) };
        let Some(def) = self.book.as_ref().and_then(|book| book.find_def(&at.style, Fam::List).and_then(|at| book.defs.get(at)).cloned()) else {
            return Ok(None);
        };
        if new.bullet.chars().count() != 1 {
            return Err(WriteError::Unsupported(WORDS_BULLET_STR));
        }
        let key = format!("{new:?}@{widths:?}@{}@{}", at.number, at.style);
        if let Some(made) = self.texts.list_styles.copies.get(&key) {
            return Ok(Some((made.clone(), place)));
        }
        let changes = self.level_changes(level, (&old, &new), widths)?;
        // DiaCraft's word that the mark is a number, for a size that a person chose.
        let number = new.symbol && says_a_size_of_its_own(new.size);
        if number {
            self.work.charge_attribute(self.limits)?;
        }
        let pfx = Pfx::of(&mut self.scopes, def.scope, self.work);
        let source = self.bytes.get(def.lead..def.end).ok_or(WriteError::Mismatch("a list style that is not in the part"))?;
        let mut sub = Splicer::new(source);
        let shifted = |tag: LevelTag| LevelTag {
            open: (tag.open.0.saturating_sub(def.lead), tag.open.1.saturating_sub(def.lead)),
            close_start: tag.close_start.saturating_sub(def.lead),
            end: tag.end.saturating_sub(def.lead),
            ..tag
        };
        let tag = shifted(level.tag);
        set_attributes(&mut sub, source, tag.open, &changes.level, None, &pfx)?;
        // LibreOffice takes no indent from a label alignment: the copy is placed by widths.
        if let Some(align) = level.align {
            let align = shifted(align);
            sub.remove(align.open.0, align.end);
        }
        // An element the level has is changed where it stands; one that it lacks is put in, the properties before the text properties.
        let mut added = Added::default();
        match level.props {
            Some(props) => set_attributes(&mut sub, source, shifted(props).open, &changes.properties, None, &pfx)?,
            None => added.properties = element("list-level-properties", &changes.properties, "", &pfx),
        }
        match level.text {
            Some(text) => set_attributes(&mut sub, source, shifted(text).open, &changes.text, Some(number), &pfx)?,
            None => added.text = element("text-properties", &changes.text, &if number { number_word(false) } else { String::new() }, &pfx),
        }
        add_elements(&mut sub, source, tag, added)?;
        let items = self.style_items(&def)?.saturating_add(MOST_ADDED);
        self.work.charge_tree_items(items, self.limits)?;
        let copy = String::from_utf8(sub.apply(self.work, self.limits)?).map_err(|_| WriteError::Mismatch("a list style that is not text"))?;
        let name = self.book.as_mut().ok_or(WriteError::Mismatch("a list style without the styles of the part"))?.names.next(Fam::List);
        let copy = rename_copy(&copy, source, &def, &name)?;
        self.count_style_copy(copy.len())?;
        self.work.charge_style_key(key.len().saturating_add(name.len()), self.limits)?;
        self.splicer.insert(def.end, copy);
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a list style without the styles of the part"))?;
        book.written.push(Written { name: name.clone(), family: Fam::List, attrs: Vec::new(), prop: 0 });
        let copies = &mut self.texts.list_styles.copies;
        copies.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        copies.insert(key, name.clone());
        Ok(Some((name, place)))
    }

    /// What a level that says `old` is written with to say `new`, and the widths `widths` that the level is to have, when they change.
    fn level_changes(&mut self, level: &Level, (old, new): (&ListSpec, &ListSpec), widths: Option<Widths>) -> Result<Changes, WriteError> {
        let mut out = Changes::default();
        if old.bullet != new.bullet {
            out.level.push((Ns::Text, "bullet-char", Some(new.bullet.clone())));
        }
        // A level that is given another mark of the table, or one for the first time, takes the face the mark is in. One that keeps its mark keeps what it says.
        if new.symbol && (!old.symbol || old.bullet != new.bullet) {
            let others = FACE.into_iter().filter(|local| !matches!(*local, "font-family" | "font-charset"));
            out.text.extend(others.map(|local| (Ns::Style, local, None)));
            out.text.push((Ns::Fo, "font-family", Some(SYMBOL_FACE.to_owned())));
            out.text.push((Ns::Style, "font-charset", Some(SYMBOL_CHARSET.to_owned())));
        } else if !new.symbol && (old.symbol || old.font != new.font) {
            match &new.font {
                Some(family) => {
                    let name = self.face_name(family.trim().trim_matches(|c| c == '\'' || c == '"').trim())?;
                    out.text.extend([(Ns::Style, "font-name", Some(name)), (Ns::Fo, "font-family", None), (Ns::Style, "font-charset", None)]);
                }
                None => out.text.extend(FACE.map(|local| (Ns::Style, local, None))),
            }
        }
        let unit = self.unit;
        let length = |inches: f64| length_text(inches, unit).ok_or(WriteError::Unsupported("a length too large to write"));
        // A level that was placed by its alignment may state no size or a length, and as a level of widths it would be drawn at 45 %.
        if old.size != new.size || matches!(level.place, LabelPlace::Aligned(_)) {
            let size = Some(size_text(new.size));
            out.text.extend(scripts::each("font-size").map(|(ns, local)| (ns, local, size.clone())));
        }
        if let Some(widths) = widths {
            out.properties.push((Ns::Text, "space-before", Some(length(widths.space)?)));
            out.properties.push((Ns::Text, "min-label-width", Some(length(widths.width)?)));
            out.properties.push((Ns::Text, "min-label-distance", None));
            out.properties.push((Ns::Text, "list-level-position-and-space-mode", None));
        }
        for _ in out.level.iter().chain(&out.properties).chain(&out.text) {
            self.work.charge_attribute(self.limits)?;
        }
        Ok(out)
    }
}

/// Makes `changes` on the start tag at `open` of `source`: each in place of the attribute the tag has under that local name, or after its last. `number` says, for the text properties of a
/// level, whether the tag has to hold DiaCraft's word that the mark is a number, which it then gets or loses.
fn set_attributes(
    sub: &mut Splicer<'_>,
    source: &[u8],
    open: (usize, usize),
    changes: &[Change],
    number: Option<bool>,
    pfx: &Pfx,
) -> Result<(), WriteError> {
    if changes.is_empty() && number.is_none() {
        return Ok(());
    }
    let mut spans: Vec<AttrSpan> = Vec::new();
    let parts = tag_attributes(source, open.0, open.1, &mut spans).ok_or(WriteError::Mismatch("a style tag the writer cannot read"))?;
    let mut added = String::new();
    for (ns, local, value) in changes {
        match (spans.iter().find(|a| local_of(source, a) == Some(local)), value) {
            (Some(a), Some(value)) => sub.replace(a.value.0, a.value.1, escape_value(value, a.quote)),
            (Some(a), None) => sub.remove(a.lead, a.end),
            (None, Some(value)) => added.push_str(&pfx.attr(*ns, local, value)),
            (None, None) => {}
        }
    }
    let said = spans.iter().find(|a| local_of(source, a) == Some(BULLET_NUMBER_ATTR));
    let mut word = String::new();
    match (said, number) {
        (Some(said), Some(false)) => sub.remove(said.lead, said.end),
        (None, Some(true)) => {
            let declaration = format!("xmlns:{PREFIX}");
            let declared = spans.iter().any(|a| source.get(a.name.0..a.name.1) == Some(declaration.as_bytes()));
            word = number_word(declared);
        }
        _ => {}
    }
    if !added.is_empty() {
        sub.insert(parts.attrs_end, format!("{}{added}{word}", pfx.declare));
    } else if !word.is_empty() {
        sub.insert(parts.attrs_end, word);
    }
    Ok(())
}

/// The element `style:{local}` with the values of `changes` and the attributes `more`, empty when there are none.
fn element(local: &str, changes: &[Change], more: &str, pfx: &Pfx) -> String {
    let attributes: String = changes.iter().filter_map(|(ns, local, value)| value.as_ref().map(|value| pfx.attr(*ns, local, value))).collect();
    if attributes.is_empty() && more.is_empty() {
        return String::new();
    }
    format!("<{}:{local}{}{attributes}{more}/>", pfx.style, pfx.declare)
}

/// Puts the elements `added` into the level at `level` of `source`, which lacks them.
fn add_elements(sub: &mut Splicer<'_>, source: &[u8], level: LevelTag, added: Added) -> Result<(), WriteError> {
    if added.properties.is_empty() && added.text.is_empty() {
        return Ok(());
    }
    if level.empty {
        let (name, _) = super::tree::name_at(source, level.open.0).ok_or(WriteError::Mismatch("a style tag the writer cannot read"))?;
        sub.replace(level.open.1.saturating_sub(2), level.open.1, format!(">{}{}</{name}>", added.properties, added.text));
    } else {
        if !added.properties.is_empty() {
            sub.insert(level.open.1, added.properties);
        }
        if !added.text.is_empty() {
            sub.insert(level.close_start, added.text);
        }
    }
    Ok(())
}

/// The widths that a level is to have for the row `spec`, when it is to get others: a level placed by its label alignment, and a level of widths whose own do not give the gap the row asks for.
fn widths_for(place: LabelPlace, spec: &ListSpec) -> Option<Widths> {
    let lines = lines_of(spec.ind_left, spec.ind_first, spec.gap);
    match place {
        LabelPlace::Widths(widths) if widths.serves(lines) => None,
        _ => Some(Widths::for_lines(lines)),
    }
}
