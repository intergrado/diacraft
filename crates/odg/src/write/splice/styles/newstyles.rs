//! New style sheets: a style sheet the model has that the file lacks is written as an empty common `graphic` style
//! at the end of `office:styles`, and the whole of its sheet goes in DiaCraft's document file (a `style` entry keyed by its name,
//! [`crate::ext::docfile`]): what it holds has no ODF property.
//!
//! The splice writer writes only appended style sheets, each with its `ID` (in the document file where it is not its place), its parent and the name of its `NameU`
//! ([`style_name`]); a sheet of the file goes by the name its own markup gives it. A file's style whose markup is empty may change its cells, carried
//! as for a new one, and an empty last style the model lacks is taken out; any other change is refused in words. The model writer widens these rules,
//! as every sheet is new to its package, the root's too: a sheet the markup cannot say is an empty style, and the document file carries its links,
//! `NameU`, cells and an `ID` that is not its place ([`places_of`]). **A sheet that lacks a name is written under one all the same** ([`own_name`]), since a
//! common style has one, and its entry says which it lacks. Two sheets of one `ID` ([`WORDS_DUP`]) are refused in words. What is written is read back ([`check`]).
mod expect;
mod links_read;
mod plan;
mod same;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use super::super::super::elements::frame::Editor;
use super::super::super::markup::emit::Pfx;
use super::super::super::markup::scan::{CommonStyleDef, CommonStyles, RootChild};
use super::super::super::model::strip_sheet;
use super::super::super::save::made_file::MadeFile;
use super::super::super::{WriteError, WriteWork};
use crate::ShapeIndex;
use crate::ext::docfile::NativeStyle;
use crate::ext::docfile::styleids::map_links;
use crate::ext::units::{Of, entries};
use diacraft_doc::{Document, Links, Sheet, Style};
pub(crate) use expect::Expect;
use links_read::{LinksRead, links_read};
pub(crate) use plan::Plan;
use same::held_same;
pub(crate) use same::{style_same, styles_same};

/// The most characters of a style's name a new style is written with.
const MOST_NAME_BYTES: usize = 1024;

/// The refusal of a change of the document's style sheets that is not an appended style.
pub(crate) const WORDS_CHANGED: &str = "a change of a style sheet the file holds, or a style sheet taken from it";

/// The refusal of a style sheet taken away that cannot be: it is the root, or its markup holds a property, so that the undo that took it back is the change to take back in
/// turn (a redo gives the drawing the file has: the engine says so).
pub(crate) const WORDS_TAKEN: &str =
    "a style sheet the file holds taken back by an undo, which this save cannot take out of the file (only an empty common style added last can be)";

/// The refusal of two style sheets of one `ID`: a link names a style sheet by its `ID`, and would name neither.
pub(crate) const WORDS_DUP: &str = "two style sheets with the same ID (a style sheet is named by its ID, and a link to it would name neither)";
/// The refusal of more style sheets than a drawing holds, which the reader would refuse in the file.
pub(crate) const WORDS_MANY: &str = "more style sheets than a drawing holds (65,536, the most the reader reads)";
/// The refusal of a new style sheet that does not have the form a save writes.
pub(crate) const WORDS_FORM: &str = "a new style sheet that is not an empty common style the file's own markup can say (its three links must name one style the file holds, and its name must be one that no other style has)";

/// A style sheet a save adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NewStyle {
    /// Its `ID`: the model's, which the reader gives it back (the document file carries it when it is not the place).
    pub id: u32,
    /// Its place among the style sheets of the model, which is the number the file gives it.
    pub place: u32,
    /// `style:name`.
    pub name: String,
    /// `style:display-name`, when the sheet's `Name` is not the name ([`shown_in_markup`]).
    pub display: Option<String>,
    /// `style:parent-style-name`, for a sheet whose links name a style but the root.
    pub parent: Option<String>,
}

/// The model, the file's own styles and what the plan of the style sheets is made from.
struct PlanInputs<'a> {
    doc: &'a Document,
    base: &'a Document,
    file: &'a [NativeStyle],
    n: usize,
    model_path: bool,
}

/// The links of each shape of a page read again, by the ordinal of the element it was read from.
type ReadLinks = (HashMap<u32, u32>, HashMap<u32, LinksRead>);

impl Editor<'_, '_> {
    /// Puts the elements of the new style sheets at the end of `office:styles` (`common`): an empty `style:style` of the `graphic` family each, with its display name
    /// and its parent. Each attribute is charged as the splice charges one. A part with no `office:styles` is refused in words.
    pub(crate) fn put_common_styles(&mut self, common: Option<&CommonStyles>, new: &[NewStyle]) -> Result<(), WriteError> {
        if new.is_empty() {
            return Ok(());
        }
        let Some(common) = common else {
            return Err(WriteError::Unsupported("a styles part with no office:styles to put a new style sheet in"));
        };
        let pfx = Pfx::of(&mut self.scopes, common.scope, self.work);
        let escape = |t: &str| super::super::escape_value(t, b'"');
        let mut text = String::new();
        for style in new {
            let before = text.len();
            self.work.charge_attribute(self.limits)?;
            self.work.charge_attribute(self.limits)?;
            text.push_str(&format!("<{0}:style{1} {0}:name=\"{2}\" {0}:family=\"graphic\"", pfx.style, pfx.declare, escape(&style.name)));
            if let Some(display) = &style.display {
                self.work.charge_attribute(self.limits)?;
                text.push_str(&format!(" {}:display-name=\"{}\"", pfx.style, escape(display)));
            }
            if let Some(parent) = &style.parent {
                self.work.charge_attribute(self.limits)?;
                text.push_str(&format!(" {}:parent-style-name=\"{}\"", pfx.style, escape(parent)));
            }
            text.push_str("/>");
            self.count_style(text.len().saturating_sub(before))?;
        }
        // Put in by `flush_common_styles`, after the markers the save adds.
        self.common_text.push_str(&text);
        Ok(())
    }

    /// Takes out of `office:styles` the common styles called `gone` (the file's last style sheets, which the model no longer has): the first element of that name, with the
    /// blank run before it. One that the part does not hold is refused in words (the baseline numbered it from another part).
    pub(crate) fn remove_common_styles(&mut self, defs: &[CommonStyleDef], gone: &[String]) -> Result<(), WriteError> {
        for name in gone {
            self.work.order_steps = self.work.order_steps.saturating_add(defs.len() as u64);
            let found = defs.iter().find(|d| d.name == *name && matches!(d.family.as_str(), "graphic" | "paragraph"));
            let Some(found) = found else {
                return Err(WriteError::Unsupported("a style sheet taken out that styles.xml does not hold as a common style"));
            };
            self.splicer.remove(found.lead, found.end);
        }
        Ok(())
    }

    /// Puts what the save added to `office:styles` (`common_text`) after the last element it holds, **in one edit**: at the end of it, or, for an empty element
    /// (`<office:styles/>`, whose last two bytes are `/>`), by writing the element whole with the text in it. Two edits of the same bytes would be refused.
    pub(crate) fn flush_common_styles(&mut self, common: Option<&CommonStyles>) {
        let text = std::mem::take(&mut self.common_text);
        let Some(common) = common.filter(|_| !text.is_empty()) else { return };
        if common.open.0 == common.open.1 {
            // The element is made ([`made_common`]): it goes before what else the save makes at its place.
            self.splicer.insert_first(common.close_start, format!("<{0}>{text}</{0}>", common.qname));
        } else if common.empty {
            self.splicer.replace(common.open.1.saturating_sub(2), common.open.1, format!(">{text}</{}>", common.qname));
        } else {
            self.splicer.insert(common.close_start, text);
        }
    }
}

/// The `office:styles` of a `styles.xml` that has none, made before `before`, its `office:automatic-styles` or `office:master-styles`, and only if the save puts something
/// in it. `None` where its place is not known for sure: the part has neither, or the one it has declares a prefix of its own.
pub(crate) fn made_common(before: Option<RootChild>) -> Option<CommonStyles> {
    let before = before.filter(|child| !child.declares)?;
    let prefix = before.qname.split_once(':').map_or_else(String::new, |(prefix, _)| format!("{prefix}:"));
    let at = before.start;
    Some(CommonStyles { open: (at, at), empty: false, close_start: at, end: at, scope: before.scope, qname: format!("{prefix}styles") })
}

/// Whether `ch` may start an `NCName` (XML 1.0, fifth edition, `NameStartChar` without the colon).
fn name_start(ch: char) -> bool {
    ch != ':' && diacraft_container::xml::name_start_char(ch)
}

/// Whether `ch` may stand in an `NCName` after its first character (`NameChar` without the colon).
fn name_char(ch: char) -> bool {
    ch != ':' && diacraft_container::xml::name_char(ch)
}

/// `NameU` as a `style:name`: each space is `_20_`, a character an `NCName` does not allow at its place is `_`, its code point in upper-case hexadecimal and
/// `_`, and every other character stays. **The characters are the ones XML 1.0 gives a name** (a leading digit, `-` or `.` is escaped; letters of any script stay, and
/// so do the digits of a name and the characters past U+FFFF that XML 1.0 allows; `ª`, `µ`, `²` and `½`, which a program's `is_alphanumeric` calls letters and digits and an
/// `NCName` does not allow, and the noncharacters U+FFFE and U+FFFF, are escaped).
pub(crate) fn style_name(name_u: &str) -> String {
    let mut out = String::with_capacity(name_u.len());
    for (at, ch) in name_u.chars().enumerate() {
        if ch == ' ' {
            out.push_str("_20_");
        } else if if at == 0 { name_start(ch) } else { name_char(ch) } {
            out.push(ch);
        } else {
            out.push_str(&format!("_{:X}_", u32::from(ch)));
        }
    }
    out
}

/// The `style:name` the file holds a style sheet by: for a sheet of the baseline **the name the file's own markup gave it** (`file`, the read's native styles: the model's
/// `NameU` is another when the document file restored one), the model's when the read kept none (a model that was never read), and for a new one the spec's.
fn odf_name(style: &Style, base: usize, at: usize, file: &[NativeStyle]) -> Option<String> {
    if at >= base {
        return Some(own_name(style, at));
    }
    let own = file.get(at).and_then(|n| n.name_u.as_deref());
    own.or(style.name_u.as_deref()).map(str::to_owned)
}

/// The `style:name` made of the names of the style sheet at place `at`: the of its `NameU`, of its `Name` where it has no `NameU`, and `Style_<place>` where it has neither.
fn own_name(style: &Style, at: usize) -> String {
    style.name_u.as_deref().or(style.name.as_deref()).map_or_else(|| format!("Style_{at}"), style_name)
}

/// The `Name` of a style sheet that its common style, written under `name`, says in `style:display-name`: none where it is that name, where it is longer than a name a file is given, and
/// where the sheet has none. The style's entry in DiaCraft's document file then says what the sheet is shown as.
pub(crate) fn shown_in_markup<'s>(style: &'s Style, name: &str) -> Option<&'s str> {
    style.name.as_deref().filter(|shown| *shown != name && shown.len() <= MOST_NAME_BYTES)
}

/// Whether the file's markup says nothing of the style sheet `at` but its links: no cell and no section. Its sheet is DiaCraft's, and the document file carries it.
fn markup_is_empty(file: &[NativeStyle], at: usize) -> bool {
    file.get(at).is_some_and(|n| n.sheet.cells.is_empty() && n.sheet.sections.is_empty())
}

/// Whether `now` is `old` but for the units of some lengths, which the style's entry names (`units`): a unit refuses no save.
fn differs_in_units_alone(old: &Style, now: &Style, steps: &mut u64) -> bool {
    if !differs_in_cells_alone(old, now) || !held_same(old, now) {
        return false;
    }
    let rows = old.sheet.sections.iter().flat_map(|section| section.rows.iter());
    let cells = rows.fold(old.sheet.cells.len().saturating_add(old.sheet.sections.len()), |sum, row| sum.saturating_add(row.cells.len()));
    *steps = steps.saturating_add(cells as u64);
    *entries::compared(&now.sheet, &old.sheet, Of::Style).1 == *now.sheet
}

/// Whether the model's `now` is the baseline's `old` but for the cells and sections of its sheet: the names, the links and what the model keeps of the element are as
/// they were.
fn differs_in_cells_alone(old: &Style, now: &Style) -> bool {
    differs_in_what_rides(old, now) && old.sheet.links == now.sheet.links && old.name == now.name && old.name_u == now.name_u
}

/// The `style:name` each style sheet of `doc` from place `from` on is written under, **the model writer's form** (see the module documentation): the name of its own ([`own_name`]), and where
/// that is empty, longer than a name may be or another style's (the names in `taken` and each earlier one), `Style_<place>` and, for another style's, the name with `_<n>` after it (the first
/// free). Pure; the plan and `Native::after` (the markup as it will be) both use it.
///
/// **The probes are linear.** A name that is taken is tried again with the next number, and **the next number to try for each base name is kept** (`next`), so the k-th style that wants a name
/// does not walk the k names before it: every probe either finds a free name (one for each style) or steps over a name that was in `taken` or was made here, and none is stepped over twice.
/// The probes are at most the styles plus the names in `taken`, and are counted in `probes` (the plan charges them to the save's steps).
pub(crate) fn model_names(doc: &Document, from: usize, taken: &mut HashSet<String>, probes: &mut u64) -> Vec<String> {
    let mut next: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    let mut out = Vec::new();
    for (at, style) in doc.styles.iter().enumerate().skip(from) {
        let wanted = Some(own_name(style, at)).filter(|n| !n.is_empty() && n.len() <= MOST_NAME_BYTES).unwrap_or_else(|| format!("Style_{at}"));
        *probes = probes.saturating_add(1);
        let name = if taken.insert(wanted.clone()) {
            wanted
        } else {
            let again = next.entry(wanted.clone()).or_insert(2);
            loop {
                let candidate = format!("{wanted}_{again}");
                *again = again.saturating_add(1);
                *probes = probes.saturating_add(1);
                if taken.insert(candidate.clone()) {
                    break candidate;
                }
            }
        };
        out.push(name);
    }
    out
}

/// The place of each style sheet of `doc` by its `ID` (the first of an `ID`), made once: a link names a style sheet by its `ID`, and the file numbers it by its place. `None` when the map
/// cannot be allocated. The map has one entry for each style sheet, so it is [`WORDS_DUP`]'s test too: it has fewer entries than there are style sheets when an `ID` is held twice.
pub(crate) fn places_of(doc: &Document) -> Option<HashMap<u32, usize>> {
    let mut places: HashMap<u32, usize> = HashMap::new();
    places.try_reserve(doc.styles.len()).ok()?;
    for (at, style) in doc.styles.iter().enumerate() {
        places.entry(style.id).or_insert(at);
    }
    Some(places)
}

/// `base`, the drawing that the package made for `doc` reads as, with its style sheets numbered as those of `doc` at their places, and with the links between them so: the package has no document file
/// yet, which says the numbers of the file. `None` when they are numbered so.
pub(crate) fn numbered_as(base: &Document, doc: &Document) -> Option<Document> {
    let ids: Vec<u32> = base.styles.iter().zip(doc.styles.iter()).map(|(_, style)| style.id).collect();
    if base.styles.iter().zip(&ids).all(|(style, id)| style.id == *id) {
        return None;
    }
    let mut numbered = base.clone();
    for (at, id) in ids.iter().enumerate() {
        let Some(slot) = numbered.styles.get_mut(at) else { continue };
        let style = Arc::make_mut(slot);
        style.id = *id;
        let links = map_links(style.sheet.links, &ids);
        if links != style.sheet.links {
            Arc::make_mut(&mut style.sheet).links = links;
        }
    }
    Some(numbered)
}

/// The links the file's markup gives the new style sheet at place `at` of `doc`: its three links are **the `ID` of the style the markup names as its parent**, which is the style the first link
/// of the model names when that style sheet is before it (`places`: [`places_of`]), and the root otherwise (the model writer's form: the true links ride in the document file).
pub(crate) fn markup_links(doc: &Document, at: usize, places: &HashMap<u32, usize>) -> Links {
    let links = doc.styles.get(at).map(|s| s.sheet.links).unwrap_or_default();
    let named = links.line.or(links.fill).or(links.text).unwrap_or(0);
    let parent = if places.get(&named).is_some_and(|p| *p < at) { named } else { 0 };
    Links { line: Some(parent), fill: Some(parent), text: Some(parent) }
}

/// [`differs_in_cells_alone`], the two names and the three links let differ too: the document file gives a style its `NameU` and its `Name` back when the file holds it by others, and its links
/// when they are not the one parent that a common style has.
fn differs_in_what_rides(old: &Style, now: &Style) -> bool {
    old.id == now.id
        && old.raw == now.raw
        && old.passthrough == now.passthrough
        && old.sheet.raw == now.sheet.raw
        && old.sheet.passthrough == now.sheet.passthrough
}

/// The style sheets `doc` has that the baseline `base` lacks, those it lacks that the baseline has, and those of the baseline whose cells it carries, in the form a save
/// writes them, or the refusal in words. **A package only**: a flat drawing has no document file for what the sheets hold, and compares its styles whole. `file` is
/// what the file's own markup gives each style of the baseline (empty for a model no read made). `steps` is the save's own count, charged for each style sheet looked at.
/// `model_path` says the model writer is writing (see the module documentation): the root's sheet is carried, a new style may have links, a name and a form the markup cannot say, and
/// **a style sheet of the baseline is the model's own**, written as the common style it was (`write/model/sheets.rs`), so one that differs in its cells or its names alone is carried.
///
/// **The numbering**: the places are the model's order and the `ID`s are the model's own, found by one map ([`places_of`]). The baseline's `ID`s are what the reader gave them
/// (the places, or the `ID`s a document file restored: a file this crate wrote from a drawing with gaps), and a new style sheet's are any that no other has: its entry in the document file says the
/// `ID` where it is not the place.
pub(crate) fn plan(doc: &Document, base: &Document, file: &[NativeStyle], steps: &mut u64, model_path: bool) -> Result<Plan, &'static str> {
    let n = base.styles.len();
    *steps = steps.saturating_add(doc.styles.len() as u64).saturating_add(1);
    if !has_base_style_sheets(doc, n)? {
        return Ok(Plan::default());
    }
    check_style_sheet_count(doc)?;
    let inputs = PlanInputs { doc, base, file, n, model_path };
    let mut plan = Plan::default();
    // The ones gone first: a model whose style sheets are all gone has the root the writer gives it (`changes::file_form`), and what is said is that they are gone, not that the root is another.
    let keep = plan_gone_styles(&mut plan, &inputs, steps)?;
    plan_changed_styles(&mut plan, &inputs, steps)?;
    let mut names: HashSet<String> = HashSet::new();
    names.try_reserve(doc.styles.len()).map_err(|_| WORDS_FORM)?;
    for (at, style) in doc.styles.iter().enumerate().take(keep) {
        if let Some(name) = odf_name(style, n, at, file) {
            names.insert(name);
        }
    }
    let model_named = model_style_names(&inputs, &mut names, steps);
    plan_new_styles(&mut plan, &inputs, &mut names, &model_named, steps)?;
    Ok(plan)
}

/// A document with no style sheet at all (the reader always makes the root, so a drawing read from a file is never one) has none to add them after.
fn has_base_style_sheets(doc: &Document, n: usize) -> Result<bool, &'static str> {
    if n == 0 {
        return if doc.styles.is_empty() { Ok(false) } else { Err(WORDS_CHANGED) };
    }
    Ok(true)
}

/// More style sheets than the reader reads are no file: said before anything is made of them.
fn check_style_sheet_count(doc: &Document) -> Result<(), &'static str> {
    if doc.styles.len() > diacraft_doc::MAX_STYLES {
        return Err(WORDS_MANY);
    }
    Ok(())
}

/// The file's own, in order, with the IDs the reader gave them: unchanged, or (the root excepted) changed in the cells and sections of a sheet the file's markup says nothing of.
fn plan_changed_styles(plan: &mut Plan, inputs: &PlanInputs<'_>, steps: &mut u64) -> Result<(), &'static str> {
    for (at, (old, now)) in inputs.base.styles.iter().zip(inputs.doc.styles.iter()).enumerate() {
        if Arc::ptr_eq(old, now) || style_same(old, now) {
            continue;
        }
        // The model writer carries the root's sheet and names: the package it made holds the root the reader makes of the file's defaults, which is nobody's.
        if inputs.model_path && at == 0 && now.id == 0 {
            plan.changed.push(0);
            *steps = steps.saturating_add(1);
            continue;
        }
        if !inputs.model_path && differs_in_units_alone(old, now, steps) {
            continue;
        }
        // On the model path the baseline's other style sheets are the model's own, written as the common styles they were (`write/model/sheets.rs`): a difference in
        // their cells, their links or the `NameU` the file holds them by is what that markup could not say, and the document file carries it whatever the markup says.
        let carried =
            if inputs.model_path { differs_in_what_rides(old, now) } else { markup_is_empty(inputs.file, at) && differs_in_cells_alone(old, now) };
        if at == 0 || !carried {
            return Err(WORDS_CHANGED);
        }
        plan.changed.push(u32::try_from(at).unwrap_or(u32::MAX));
        *steps = steps.saturating_add(1);
    }
    Ok(())
}

/// The last of the file's that the model no longer has: an undo of a style sheet a save added. The root is never taken.
fn plan_gone_styles(plan: &mut Plan, inputs: &PlanInputs<'_>, steps: &mut u64) -> Result<usize, &'static str> {
    let keep = inputs.doc.styles.len().min(inputs.n);
    for at in keep..inputs.n {
        let Some(name) = inputs.file.get(at).and_then(|f| f.name_u.as_deref()).filter(|_| at != 0 && markup_is_empty(inputs.file, at)) else {
            return Err(WORDS_TAKEN);
        };
        plan.gone.push(name.to_owned());
        *steps = steps.saturating_add(1);
    }
    Ok(keep)
}

/// The model writer's names, made once (the first free, by place).
fn model_style_names(inputs: &PlanInputs<'_>, names: &mut HashSet<String>, steps: &mut u64) -> Option<Vec<String>> {
    if inputs.model_path {
        let mut probes = 0u64;
        let list = model_names(inputs.doc, inputs.n, names, &mut probes);
        // Each probe is a step of the save, charged where it was made: the names are made once for the plan.
        *steps = steps.saturating_add(probes);
        Some(list)
    } else {
        None
    }
}

/// The places of the `ID`s, made once and charged by the style sheets, for the style sheets to add (a save that adds none needs none); two style sheets of one `ID` are no
/// numbering.
fn plan_new_styles(
    plan: &mut Plan,
    inputs: &PlanInputs<'_>,
    names: &mut HashSet<String>,
    model_named: &Option<Vec<String>>,
    steps: &mut u64,
) -> Result<(), &'static str> {
    let n = inputs.n;
    let doc = inputs.doc;
    let mut places: HashMap<u32, usize> = HashMap::new();
    if doc.styles.len() > n {
        places = places_of(doc).ok_or(WORDS_FORM)?;
        if places.len() != doc.styles.len() {
            return Err(WORDS_DUP);
        }
    }
    for (at, style) in doc.styles.iter().enumerate().skip(n) {
        let place = u32::try_from(at).map_err(|_| WORDS_FORM)?;
        let name = match model_named {
            Some(list) => list.get(at - n).cloned().ok_or(WORDS_FORM)?,
            None => {
                let links = style.sheet.links;
                let link = links.line.unwrap_or(0);
                let one = links.fill.unwrap_or(0) == link && links.text.unwrap_or(0) == link;
                // What the style's element held that no ODF markup says (`raw`, `passthrough`, its slot) rides in DiaCraft's document file. The style the links name is
                // one the file holds before this one (the root, or the style sheet at an earlier place).
                if !one || (link != 0 && !places.get(&link).is_some_and(|p| *p < at)) {
                    return Err(WORDS_FORM);
                }
                let name = own_name(style, at);
                if name.is_empty() || name.len() > MOST_NAME_BYTES || !names.insert(name.clone()) {
                    return Err(WORDS_FORM);
                }
                name
            }
        };
        if [&style.name, &style.name_u].into_iter().flatten().any(|name| super::super::has_bad_char(name)) {
            return Err(super::super::WORDS_XML_CHAR);
        }
        let link = if inputs.model_path { markup_links(doc, at, &places).line.unwrap_or(0) } else { style.sheet.links.line.unwrap_or(0) };
        let parent = match link {
            0 => None,
            link => {
                let at_parent = places.get(&link).copied().ok_or(WORDS_FORM)?;
                Some(match model_named {
                    Some(list) if at_parent >= n => list.get(at_parent - n).cloned().ok_or(WORDS_FORM)?,
                    _ => doc.styles.get(at_parent).and_then(|p| odf_name(p, n, at_parent, inputs.file)).ok_or(WORDS_FORM)?,
                })
            }
        };
        let display = shown_in_markup(style, &name).map(str::to_owned);
        plan.new.push(NewStyle { id: style.id, place, name, display, parent });
        *steps = steps.saturating_add(1);
    }
    Ok(())
}

/// The `style:name` of every style sheet of `doc` by its ID: what an edit of a shape's parent names. The file's own are named by the name the file holds them under, the new ones by the
/// name the save writes them under (`new`, the plan's: the name, and for the model writer the one it made free). A style whose name the file cannot say is left out.
pub(crate) fn names_by_id(doc: &Document, base: &Document, file: &[NativeStyle], new: &[NewStyle]) -> HashMap<u32, String> {
    let n = base.styles.len();
    let mut names: HashMap<u32, String> =
        doc.styles.iter().enumerate().take(n).filter_map(|(at, s)| odf_name(s, n, at, file).map(|name| (s.id, name))).collect();
    names.extend(new.iter().map(|s| (s.id, s.name.clone())));
    names
}

/// The IDs of the style sheets of `doc` that the file holds as paragraph styles (`base`, the drawing the file reads as): a shape's paragraph style can name one as its parent,
/// which a graphic style cannot.
pub(crate) fn paragraph_ids(doc: &Document, base: &Document) -> HashSet<u32> {
    let is_paragraph = |style: &Style| style.ext.get().is_some_and(|data| data.odf.family.as_deref() == Some("paragraph"));
    doc.styles.iter().zip(base.styles.iter()).filter(|(_, held)| is_paragraph(held)).map(|(style, _)| style.id).collect()
}

/// Reads the bytes made back: each style sheet the save added or carried the cells of is there as the model has it (its `ID`, names, links and the whole of its sheet),
/// found by the number the reader gives it, the file reads with as many style sheets as the model has, **and each shape whose parent the save wrote reads with the links
/// the model has** (a parent that named no style was read back as the root, and the save said nothing). A difference is a refused save and never
/// a lost sheet. **A package of more than [`super::super::super::MOST_READ_BACK`] bytes is not read again, nor one that the memory left does not hold** (the read is counted:
/// [`WriteWork::read_back_bytes`]).
pub(crate) fn check(
    made: &mut MadeFile<'_>,
    doc: &Document,
    expect: &Expect<'_>,
    index: &ShapeIndex,
    limits: &crate::Limits,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // A package past the most the read back reads is left unchecked, as the checks of the paragraphs and of tier 2 leave it (the writer builds no model of
    // its file beside the drawing for one near the reader's caps). Most saves of a themed drawing write a parent (every shape put on it), so this read is no rare one.
    if expect.is_empty() || made.is_past_the_most() {
        return Ok(());
    }
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let Some((read, report)) = made.get(limits, work)? else { return Ok(()) };
    if read.styles.len() != doc.styles.len() {
        return Err(failed("the file made holds another number of style sheets than the model"));
    }
    if let Some(plan) = expect.plan {
        let places = plan.new.iter().map(|s| s.place).chain(plan.changed.iter().copied());
        for place in places {
            let at = place as usize;
            let (Some(wanted), Some(back)) = (doc.styles.get(at), read.styles.get(at)) else {
                return Err(failed("a new style sheet is not read again"));
            };
            work.cells_compared = work.cells_compared.saturating_add(1);
            if back.id != wanted.id || back.name != wanted.name || back.name_u != wanted.name_u || back.sheet.links != wanted.sheet.links {
                return Err(failed("a new style sheet is not read back with the names and links the model has"));
            }
            if !read_as_wanted(&back.sheet, &wanted.sheet, work.model_path) {
                return Err(failed("a new style sheet is not read back with the cells the model has"));
            }
        }
    }
    check_links(read, &report.index, expect, index, work)
}

/// Whether the sheet `back` of a style sheet read again is the one the drawing has. **The model writer hands the splice each sheet without the VSDX data that DiaCraft's document file carries of it**
/// ([`strip_sheet`]: what a VSDX file held beside the cells, the places of the cells that stood after a section among it), and the read gives that back: on its path the rest is compared.
fn read_as_wanted(back: &Arc<Sheet>, wanted: &Sheet, model_path: bool) -> bool {
    let mut rest = Arc::clone(back);
    if model_path {
        strip_sheet(&mut rest);
    }
    *rest == *wanted
}

/// Each shape whose parent the save wrote is read back with the links the model has: its element is the one the index the save made gives it, and the shape read
/// from that element has them.
fn check_links(read: &Document, read_index: &ShapeIndex, expect: &Expect<'_>, index: &ShapeIndex, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let mut pages: HashMap<usize, ReadLinks> = HashMap::new();
    for (page_at, id, links) in &expect.links {
        work.order_steps = work.order_steps.saturating_add(1);
        if !pages.contains_key(page_at) {
            let shapes = read_index.page(*page_at).ok_or_else(|| failed("a page whose shape has a parent is not read again"))?;
            let page = read.pages.get(*page_at).ok_or_else(|| failed("a page whose shape has a parent is not read again"))?;
            let held = shapes.ordinal_map().len();
            work.order_steps = work.order_steps.saturating_add(held as u64);
            work.charge_steps(held.saturating_mul(2))?;
            let ids: HashMap<u32, u32> = shapes.ordinal_map().iter().map(|(id, o)| (*o, *id)).collect();
            pages.insert(*page_at, (ids, links_read(read, page)));
        }
        let (ids, by_id) = pages.get(page_at).ok_or_else(|| failed("a page whose shape has a parent is not read again"))?;
        let ordinal = index.ordinal(*page_at, *id).ok_or_else(|| failed("a shape whose parent was written has no element in the file made"))?;
        let read_links =
            ids.get(&ordinal).and_then(|read_id| by_id.get(read_id)).ok_or_else(|| failed("a shape whose parent was written is not read again"))?;
        work.cells_compared = work.cells_compared.saturating_add(1);
        if !read_links.are(*links) {
            return Err(failed("a shape is not read back with the links the model has (the style its parent names is not a style the file holds)"));
        }
    }
    Ok(())
}

/// The shapes of the save whose three links name a style sheet that the save wrote as their parent: a shape of the file whose links changed, and a new shape on a
/// style sheet. Each is read back by [`check`].
pub(crate) fn links_written(diff: &super::super::super::changes::compare::Diff) -> Vec<(usize, u32, Links)> {
    let mut out: Vec<(usize, u32, Links)> = Vec::new();
    for page in &diff.pages {
        for change in &page.shapes {
            if let Some(parent) = change.style.as_ref().and_then(|s| s.parent) {
                out.push((page.page_at, change.id, Links { line: Some(parent), fill: Some(parent), text: Some(parent) }));
            }
        }
        for new in &page.new {
            let l = new.shape.sheet.links;
            if [l.line, l.fill, l.text].iter().any(|k| k.is_some_and(|id| id != 0)) {
                // A paragraph style sheet for the text alone is no link of the file: the paragraphs say what it gives, and the text is read on the sheet of the line and fill.
                let text = if l.text.is_some_and(|id| diff.styles.paragraph.contains(&id)) { l.line } else { l.text };
                out.push((page.page_at, new.shape.id, Links { text, ..l }));
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/styles/newstyles/tests.rs"]
mod tests;
