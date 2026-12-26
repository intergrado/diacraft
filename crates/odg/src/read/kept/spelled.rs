//! What a run's or a paragraph's automatic style **stated** of its text properties, held beside the cells that read it (
//! "Paragraph and run styles"). The cells say more than a style stated, and in other forms (a `Character` row of `IX` 1 or more holds every cell its
//! chain resolves, and `Style` is one number of five bits), so a writer that says the attributes from the cells alone would write what the file never
//! stated. Two kinds of value are held, each only in the slots no writer holds a value of another kind in:
//!
//! * **a run's statement of a group** ([`run_values`]), where the automatic text style's statement and the cells part ways, stamped by the group;
//! * **a paragraph's own text properties** ([`paragraph_values`]), stamped by the whole `Character` row of the paragraph's own text.
//!
//! [`Spelling::hold_list_indents`] keeps a bullet paragraph's own horizontal indents, and [`Spelling::hold_inherited`] says which groups of a paragraph's row its
//! style itself stated none of, where a parent has them, and the alignment and the line spacing where nothing has. **Cost**: [`Spelling`] looks at a style once for each row it is
//! used with, and each use is charged by the number of values it is given, before they are copied.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use diacraft_doc::{HeldStyleValue, Passthrough, RawAttrs, Row, TextGroup, stamp_text_group, stamp_text_row};

use crate::error::OdgError;
use crate::read::styling::styles::{Family, Kind, P, StyleSet, paragraph_attribute, text_attribute};
use crate::read::styling::typed::Typed;
use crate::read::values::names::Ns;
use crate::read::values::units;
use crate::read::{Reader, cost};
use crate::scripts;

use super::stamps::{Of, TextStamps};

/// The groups of a run's row a statement is held for, and whether the value says the **whole** of the group (the cells' attributes for it are then not written) or, with attributes, adds to
/// what the cells write, as the values of the other kinds do.
const RUN_GROUPS: [(TextGroup, bool); 13] = [
    (TextGroup::Size, true),
    (TextGroup::Style, true),
    (TextGroup::Color, true),
    (TextGroup::FontScale, true),
    (TextGroup::Underline, false),
    (TextGroup::Strike, false),
    (TextGroup::Overline, false),
    (TextGroup::Case, false),
    (TextGroup::Pos, false),
    (TextGroup::Letterspace, false),
    (TextGroup::Font, false),
    (TextGroup::AsianFont, false),
    (TextGroup::ComplexScriptFont, false),
];

/// What the held spellings made so far are, by the style and the row they are for: a style used with a row a million times is looked at once.
#[derive(Default)]
pub(crate) struct Spelling {
    runs: HashMap<(usize, Option<u32>), Vec<HeldStyleValue>>,
    paragraphs: HashMap<(Option<usize>, Option<u32>), Vec<HeldStyleValue>>,
    list_indents: HashMap<usize, Vec<HeldStyleValue>>,
    /// By the style, the row's number, and whether the row says the left alignment and the single line.
    inherited: HashMap<(usize, u32, bool, bool), Vec<HeldStyleValue>>,
}

impl Spelling {
    /// What a paragraph's automatic style at `at` stated that the cells of the paragraph's row `ix` (`row`) do not tell: the groups it has from its parent, and the indents of a paragraph `in_list`
    /// whose row has a bullet.
    pub(crate) fn hold_of_the_row(
        &mut self,
        r: &mut Reader,
        stamps: &mut TextStamps,
        (set, at): (&StyleSet, usize),
        (ix, row): (u32, &Row),
        in_list: bool,
        held: &mut Vec<HeldStyleValue>,
    ) -> Result<(), OdgError> {
        self.hold_inherited(r, stamps, (set, at), (ix, row), held)?;
        let has_bullet = || row.cells.get("Bullet").and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
        if in_list && has_bullet() { self.hold_list_indents(r, set, at, row, held) } else { Ok(()) }
    }

    /// A bullet row writes its horizontal indents on a generated list level. When reusing the source list, its paragraph
    /// style needs its own declarations too. The level may give the same cell a different value, so retain the stated length.
    fn hold_list_indents(&mut self, r: &mut Reader, set: &StyleSet, at: usize, row: &Row, held: &mut Vec<HeldStyleValue>) -> Result<(), OdgError> {
        let templates = match self.list_indents.entry(at) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(slot) => {
                let Some(style) = set.get(at).filter(|s| s.family == Family::Paragraph && !s.common) else { return Ok(()) };
                r.style_step();
                let mut made = Vec::new();
                for (p, prop) in style.props(Kind::Paragraph) {
                    let (group, name) = match p {
                        P::MarginLeft => (TextGroup::IndLeft, "fo:margin-left"),
                        P::TextIndent => (TextGroup::IndFirst, "fo:text-indent"),
                        _ => continue,
                    };
                    if matches!(prop.typed, Typed::Length(Some(_))) {
                        made.push(HeldStyleValue {
                            group,
                            stamp: None,
                            attrs: RawAttrs::from_pairs([(name, prop.text.as_str())]),
                            kept: Passthrough::new(),
                        });
                    }
                }
                charge_once(r, &made)?;
                slot.insert(made)
            }
        };
        r.take_items(templates.len().saturating_mul(cost::HELD))?;
        held.extend(templates.iter().cloned().map(|mut value| {
            value.stamp = Some(stamp_text_group(row, value.group));
            value
        }));
        Ok(())
    }

    /// **What a paragraph's automatic style has from its parent is the parent's to say**: for each group the paragraph's row `ix` (`row`) writes that the style at `at` states no attribute of, a
    /// value with no attribute, which is the statement "the style stated none". The writer names the parent again and leaves those groups out of the style. A style with no parent has such a group from
    /// the shape's own style, and the row says it for the paragraph. **Its alignment and line spacing alone are held, where the row says the left one and the single line**: these are what the reader
    /// gives a paragraph from the second on when nothing in the file states them.
    fn hold_inherited(
        &mut self,
        r: &mut Reader,
        stamps: &mut TextStamps,
        (set, at): (&StyleSet, usize),
        (ix, row): (u32, &Row),
        held: &mut Vec<HeldStyleValue>,
    ) -> Result<(), OdgError> {
        let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        // A style is used with rows of other shapes, which may say the two alone otherwise: each pair is looked at of its own.
        let (left, single) = (number("HorzAlign") == Some(0.0), number("SpLine") == Some(-1.0));
        let made = match self.inherited.entry((at, ix, left, single)) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(slot) => {
                let automatic = set.get(at).filter(|s| s.family == Family::Paragraph && !s.common);
                let Some(style) = automatic.filter(|s| s.parent.is_some() || left || single) else { return Ok(()) };
                r.style_step();
                let stated: Vec<(Ns, &str)> = style.props(Kind::Paragraph).iter().filter_map(|(p, _)| paragraph_attribute(*p)).collect();
                let mut made = Vec::new();
                for id in crate::write::paragraphs::runs::groups_of_paragraph(row) {
                    let of_the_group = |attribute: &(Ns, &str)| crate::write::paragraphs::runs::owned(id).contains(attribute);
                    let Some(group) = TextGroup::ALL.into_iter().find(|group| group.id() == id) else { continue };
                    // The values the reader gave where nothing states another: the alignment at the left and the single line.
                    let given = (group == TextGroup::HorzAlign && left) || (group == TextGroup::SpLine && single);
                    if style.parent.is_none() && !given {
                        continue;
                    }
                    // A template of the line spacing (`style:line-spacing`, `style:line-height-at-least`) is no line height: a single line given beside it is not the file's.
                    let templated = style.text_templates.iter().any(|t| t.group == group) && !(group == TextGroup::SpLine && single);
                    if !stated.iter().any(of_the_group) && !templated {
                        made.push(value(group, Some(stamps.group(r, row, group)?), &[]));
                    }
                }
                charge_once(r, &made)?;
                slot.insert(made)
            }
        };
        r.take_items(made.len().saturating_mul(cost::HELD))?;
        held.extend(made.iter().cloned());
        Ok(())
    }

    /// The values a run whose automatic text style is the one at `at` and whose own `Character` row is `ix` (`row`, as the sheet holds it) is given:
    /// a value for each group of the row where the style's statement and the cells part ways. A group [`RUN_GROUPS`] calls **whole** (`Size`,
    /// `Style`, `Color`, `FontScale`) holds the attributes the style stated, as written, while its stamp ([`stamp_text_group`]) holds; any other
    /// group holds **no attribute** when the style stated none of it and the cells write some, which is the statement "the style stated none".
    /// Nothing is held when the cells write what the file stated. A row of no cell (the run shows what is under it) is given the groups in which the style says something of the words of another
    /// script type ([`scripts::first_of`]), since no cell says that. A style used with a row is looked at once ([`Reader::style_step`]) and its values
    /// are charged then, by their attributes and bytes; the caller charges each use by their number.
    pub(crate) fn run(
        &mut self,
        r: &mut Reader,
        stamps: &mut TextStamps,
        set: &StyleSet,
        at: usize,
        ix: Option<u32>,
        row: &Row,
    ) -> Result<&[HeldStyleValue], OdgError> {
        let values = match self.runs.entry((at, ix)) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(slot) => {
                r.style_step();
                let made = stamps.values(r, (set, Some(at)), Of::Run(at), Some(row), || run_values(set, at, row))?;
                charge_once(r, &made)?;
                slot.insert(made)
            }
        };
        Ok(values.as_slice())
    }

    /// The values a paragraph whose style is the one at `at` (when it names one the file holds) and whose own text is on the `Character` row `ix`
    /// (`row`) is given: the mapped attributes of its automatic paragraph style's `style:text-properties`, one value for each group, as written, each
    /// stamped by that whole row ([`stamp_text_row`]). The writer says the style's attributes as they were, and takes a stretch of the paragraph's
    /// text on that row for the paragraph's own, which needs no span. A face is named as the file named it: the part's declarations of faces are
    /// written back as they were read.
    pub(crate) fn paragraph(
        &mut self,
        r: &mut Reader,
        stamps: &mut TextStamps,
        set: &StyleSet,
        at: Option<usize>,
        own: Option<(u32, &Row)>,
    ) -> Result<&[HeldStyleValue], OdgError> {
        let values = match self.paragraphs.entry((at, own.map(|(ix, _)| ix))) {
            Entry::Occupied(found) => found.into_mut(),
            Entry::Vacant(slot) => {
                r.style_step();
                let row = own.map(|(_, row)| row);
                let made = stamps.values(r, (set, at), Of::Paragraph(at), row, || paragraph_values(set, at, row))?;
                charge_once(r, &made)?;
                slot.insert(made)
            }
        };
        Ok(values.as_slice())
    }
}

/// The group of cells a mapped text property feeds.
fn group_of(p: P) -> Option<TextGroup> {
    Some(match p {
        P::FontSize | P::FontSizeAsian | P::FontSizeComplex => TextGroup::Size,
        P::FontWeight | P::FontStyle | P::FontVariant | P::FontWeightAsian | P::FontStyleAsian | P::FontWeightComplex | P::FontStyleComplex => {
            TextGroup::Style
        }
        P::UnderlineStyle | P::UnderlineType => TextGroup::Underline,
        P::LineThroughStyle | P::LineThroughType => TextGroup::Strike,
        P::OverlineStyle => TextGroup::Overline,
        P::TextTransform => TextGroup::Case,
        P::TextPosition => TextGroup::Pos,
        P::Color | P::WindowFontColor => TextGroup::Color,
        P::LetterSpacing => TextGroup::Letterspace,
        P::TextScale => TextGroup::FontScale,
        P::FontName | P::FontFamily => TextGroup::Font,
        P::FontNameAsian | P::FontFamilyAsian => TextGroup::AsianFont,
        P::FontNameComplex | P::FontFamilyComplex => TextGroup::ComplexScriptFont,
        _ => return None,
    })
}

/// The mapped attributes the style at `at` stated in its `style:text-properties`, as the standard's own qualified names with the values as written, each with the group it feeds.
fn stated(set: &StyleSet, at: usize) -> Vec<(TextGroup, String, String)> {
    let Some(style) = set.get(at) else { return Vec::new() };
    style
        .props(Kind::Text)
        .iter()
        .filter_map(|(p, prop)| {
            let group = group_of(*p)?;
            let (ns, local) = text_attribute(*p)?;
            let prefix = match ns {
                Ns::Fo => "fo",
                Ns::Style => "style",
                _ => return None,
            };
            Some((group, format!("{prefix}:{local}"), prop.text.clone()))
        })
        .collect()
}

/// A value of `group`, made of the attributes of `stated` that feed it.
fn value(group: TextGroup, stamp: Option<diacraft_doc::Stamp>, stated: &[(TextGroup, String, String)]) -> HeldStyleValue {
    let pairs = stated.iter().filter(|(g, _, _)| *g == group).map(|(_, name, text)| (name.as_str(), text.as_str()));
    HeldStyleValue { group, stamp, attrs: RawAttrs::from_pairs(pairs), kept: Passthrough::new() }
}

/// Charges the values of a style used with a row, once, when they are first made: the entry that holds them, and each value's attributes (two items each) and bytes.
fn charge_once(r: &mut Reader, made: &[HeldStyleValue]) -> Result<(), OdgError> {
    let (items, bytes) = once(made);
    r.take_items(items)?;
    r.take_bytes(bytes)
}

/// The items and the bytes that [`charge_once`] takes for `made`.
pub(super) fn once(made: &[HeldStyleValue]) -> (usize, usize) {
    let (mut items, mut bytes) = (1usize, 0usize);
    for value in made {
        items = items.saturating_add(value.attrs.len().saturating_mul(2));
        for (name, text) in value.attrs.iter() {
            bytes = bytes.saturating_add(name.len()).saturating_add(text.len());
        }
    }
    (items, bytes)
}

/// Whether a font size as the file spelled it is one ODF 1.4 takes: a length or a percentage above 0.
pub(crate) fn size_is_positive(text: &str) -> bool {
    match text.strip_suffix('%') {
        Some(number) => units::decimal(number).is_some_and(|n| n > 0.0),
        None => units::length(text).is_some_and(|length| length.inches > 0.0),
    }
}

/// The run values: see [`Spelling::run`].
fn run_values(set: &StyleSet, at: usize, row: &Row) -> Vec<HeldStyleValue> {
    let Some(style) = set.get(at) else { return Vec::new() };
    if style.common || style.family != Family::Text {
        return Vec::new();
    }
    let stated = stated(set, at);
    // What the cells of the row write: a row the writer cannot say holds no statement (the writer refuses it, or leaves its cell out and says so), and a row of no cell writes nothing.
    let is_bare = row.cells.is_empty();
    let written = if is_bare { Some(Vec::new()) } else { crate::write::paragraphs::runs::written_groups(row) };
    let Some(written) = written else { return Vec::new() };
    let mut out = Vec::new();
    for (group, whole) in RUN_GROUPS {
        let said: Vec<(&str, &str)> = stated.iter().filter(|(g, _, _)| *g == group).map(|(_, name, text)| (name.as_str(), text.as_str())).collect();
        let wrote: &[(String, String)] = written.iter().find(|(id, _)| *id == group.id()).map_or(&[], |(_, attrs)| attrs.as_slice());
        if whole {
            // A run on a row of no cell shows what is under it, and its style is needed for what it says of the words of another script type alone.
            if is_bare && !said.iter().any(|(name, _)| is_of_another_script(name)) {
                continue;
            }
            // A size that ODF 1.4 refuses is not said back: the cells write the least size and the writer carries the 0.
            if group == TextGroup::Size && said.iter().any(|(_, text)| !size_is_positive(text)) {
                continue;
            }
            let same = said.len() == wrote.len() && said.iter().all(|(name, text)| wrote.iter().any(|(n, t)| n == name && t == text));
            if !same {
                out.push(value(group, Some(stamp_text_group(row, group)), &stated));
            }
        } else if said.is_empty() && !style.text_templates.iter().any(|t| t.group == group) && wrote.iter().any(|(_, text)| text != "none") {
            // The row holds a group the style stated none of (it read it through its chain): the statement is that none was stated. A line that is off (`none`) is no attribute the file's style
            // would have, and the writer says it of no run that holds no underline cell.
            out.push(value(group, Some(stamp_text_group(row, group)), &[]));
        }
    }
    out
}

/// Whether the attribute `name` says for the words of another script type what an attribute of `fo:` says for Latin words ([`scripts::first_of`]).
fn is_of_another_script(name: &str) -> bool {
    name.strip_prefix("style:").is_some_and(|local| scripts::first_of(Ns::Style, local).is_some())
}

/// The paragraph values: see [`Spelling::paragraph`]. **A paragraph with text of its own on a row that holds cells is always given a value** (a paragraph of a style that states no text property reads
/// through the shape's chain, and its row holds the size all the same): when its style states none, the value has no attribute, and its stamp is what the writer knows the row by.
fn paragraph_values(set: &StyleSet, at: Option<usize>, own: Option<&Row>) -> Vec<HeldStyleValue> {
    let stated = match at.and_then(|at| set.get(at).map(|style| (at, style))) {
        Some((at, style)) if !style.common && style.family == Family::Paragraph => stated(set, at),
        _ => Vec::new(),
    };
    // A size ODF 1.4 refuses is not said back (see [`size_is_positive`]): the text is written from its cells.
    if stated.iter().any(|(group, _, text)| *group == TextGroup::Size && !size_is_positive(text)) {
        return Vec::new();
    }
    let stamp = own.map(stamp_text_row);
    if stated.is_empty() {
        return match own {
            Some(row) if !row.cells.is_empty() => vec![value(TextGroup::Size, stamp, &stated)],
            _ => Vec::new(),
        };
    }
    let mut groups: Vec<TextGroup> = Vec::new();
    for (group, _, _) in &stated {
        if !groups.contains(group) {
            groups.push(*group);
        }
    }
    groups.into_iter().map(|group| value(group, stamp, &stated)).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/spelled/tests.rs"]
mod tests;
