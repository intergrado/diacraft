//! What lies under the runs of a paragraph written again and their rows say nothing of.
//!
//! The characters of a run read through its paragraph's style and through the parents of its own. A row that holds no cell of an attribute shows what the shape, its master, its style sheet and
//! the root give, so where a style under the run states that attribute, a style of the row's attributes alone would show the run as that style says and not as the model does. The run's style then
//! states the value the model shows.

mod paragraph;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, KeptStyle, RawElement, RawNode, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value, local_name, root_text,
};
use diacraft_fonts::script::FontSlot;

use super::super::runs::{self, Part, Props, Run, View};
use super::base::Base;
use super::{MEMORY_WORDS, ParaAt};
use crate::lang::Letters;
use crate::read::MAX_CHAIN;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::zero::Zero;
use crate::write::splice::attrs::TagEdit;

/// The groups of a run's attributes ([`runs::owned`]), each with the cells of its row that feed it.
const GROUPS: [(&str, &[&str]); 16] = [
    ("Size", &["Size"]),
    ("Style", &["Style"]),
    ("Underline", &["Style", "DblUnderline"]),
    ("Strike", &["Strikethru", "DoubleStrikethrough"]),
    ("Overline", &["Overline"]),
    ("Case", &["Case"]),
    ("Pos", &["Pos"]),
    ("Color", &["Color"]),
    ("Letterspace", &["Letterspace"]),
    ("FontScale", &["FontScale"]),
    ("Font", &["Font"]),
    ("AsianFont", &["AsianFont"]),
    ("ComplexScriptFont", &["ComplexScriptFont"]),
    ("LangLatin", &["LangID"]),
    ("LangAsian", &["LangID"]),
    ("LangComplex", &["LangID"]),
];

/// The bytes of memory a run of a paragraph holds in a list of them.
const RUN_BYTES: u64 = 40;

/// A set of the groups of [`GROUPS`], a bit for each.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Groups(u16);

/// What a style states of a run's attributes: itself, and what the styles above it state for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Stated {
    own: Groups,
    above: Groups,
}

/// What the runs of a paragraph of the file written whole are written over.
pub(super) struct Ground {
    /// What the style the paragraph is given states of its runs' attributes.
    pub under: Groups,
    /// The paragraph leaves a style that states some for one that states none: what its spans say was said over that style.
    pub leaves: bool,
}

/// What a save has found of the styles under runs, and the rows it has completed.
#[derive(Default)]
pub(crate) struct Unstated {
    stated: HashMap<(Fam, String), Stated>,
    /// What each paragraph style and its parents state of its lines.
    paragraphs: HashMap<String, Option<paragraph::Chain>>,
    common: Option<CommonStyles>,
    /// The shape the rows of `rows` are of.
    at: Option<ShapeRef>,
    /// By the row, the script type of the run's letters and the groups the row says nothing of.
    rows: HashMap<(u32, u8, Groups), Option<Arc<Props>>>,
}

/// The common styles of the drawing's file by family and name: a paragraph's by its place among the model's style sheets, and a text's among the styles the document keeps whole.
type CommonStyles = HashMap<(Fam, String), usize>;

impl Groups {
    pub(super) const NONE: Groups = Groups(0);

    /// The groups `is_in` says yes to, by name.
    fn that(mut is_in: impl FnMut(&str) -> bool) -> Groups {
        Groups((0u32..).zip(&GROUPS).filter(|(_, (id, _))| is_in(id)).fold(0, |all, (at, _)| all | (1 << at)))
    }

    /// The groups a row writes.
    fn of(props: Option<&Props>) -> Groups {
        let parts = props.map(|p| p.parts.as_slice()).unwrap_or_default();
        Groups::that(|id| parts.iter().any(|part| part.id == id))
    }

    /// The groups that a row fed by the cells `is_held` says yes to writes.
    fn fed_by(is_held: impl Fn(&str) -> bool) -> Groups {
        let fed = |cells: &[&str]| cells.iter().any(|cell| is_held(cell));
        Groups((0u32..).zip(&GROUPS).filter(|(_, (_, cells))| fed(cells)).fold(0, |all, (at, _)| all | (1 << at)))
    }

    pub(super) fn is_empty(self) -> bool {
        self == Groups::NONE
    }

    fn without(self, other: Groups) -> Groups {
        Groups(self.0 & !other.0)
    }

    fn with(self, other: Groups) -> Groups {
        Groups(self.0 | other.0)
    }

    fn iter(self) -> impl Iterator<Item = &'static (&'static str, &'static [&'static str])> {
        (0u32..).zip(&GROUPS).filter(move |(at, _)| self.0 & (1 << at) != 0).map(|(_, group)| group)
    }
}

impl Editor<'_, '_> {
    /// What the style `name` of `family` states, and what its parents do. One that is found nowhere states nothing. Worked out once for each style.
    fn stated_in(&mut self, family: Fam, name: &str) -> Result<Stated, WriteError> {
        let mut chain: Vec<((Fam, String), Groups)> = Vec::new();
        let mut found = Stated::default();
        let mut next = Some(name.to_owned());
        while let Some(name) = next.take().filter(|_| chain.len() < MAX_CHAIN) {
            let key = (family, name);
            if let Some(known) = self.texts.unstated.stated.get(&key) {
                found = *known;
                break;
            }
            if chain.iter().any(|(below, _)| *below == key) {
                break;
            }
            let (own, parent) = match self.automatic_style(family, &key.1)? {
                Some(style) => style,
                None => self.common_style(family, &key.1)?.unwrap_or_default(),
            };
            chain.push((key, own));
            next = parent;
        }
        let stated = &mut self.texts.unstated.stated;
        stated.try_reserve(chain.len()).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        for (key, own) in chain.into_iter().rev() {
            found = Stated { own, above: found.own.with(found.above) };
            stated.insert(key, found);
        }
        Ok(found)
    }

    /// What the automatic style `name` of the part states itself, and its parent.
    fn automatic_style(&mut self, family: Fam, name: &str) -> Result<Option<(Groups, Option<String>)>, WriteError> {
        let Some(def) = self.book.as_ref().and_then(|book| book.find_def(name, family).and_then(|at| book.defs.get(at)).cloned()) else {
            return Ok(None);
        };
        let tag = TagEdit::untracked(self.bytes, def.open, def.scope, self.work)?;
        let parent = tag.find(&mut self.scopes, Ns::Style, "parent-style-name", self.work).map(|at| tag.text(at)).filter(|name| !name.is_empty());
        let own = match def.props.get(2).copied().flatten() {
            None => Groups::NONE,
            Some(props) => {
                let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
                Groups::that(|id| runs::owned(id).iter().any(|(ns, local)| tag.find(&mut self.scopes, *ns, local, self.work).is_some()))
            }
        };
        Ok(Some((own, parent)))
    }

    /// What the common style `name` states itself, and its parent, as the model holds it: a paragraph's is a style sheet, whose cells say it, and a text's is kept whole.
    fn common_style(&mut self, family: Fam, name: &str) -> Result<Option<(Groups, Option<String>)>, WriteError> {
        let doc = self.doc;
        let kept = doc.ext.get().map(|ext| ext.odf.styles.as_slice()).unwrap_or_default();
        let Some(at) = self.common_place(family, name)? else { return Ok(None) };
        if family == Fam::Paragraph {
            let Some(style) = doc.styles.get(at) else { return Ok(None) };
            let row = style.sheet.section(&SectionKey::new("Character", None)).and_then(|section| section.row(&RowKey::Ix(0)));
            let own = Groups::fed_by(|cell| row.is_some_and(|row| row.cells.contains_key(cell)));
            return Ok(Some((own, style.ext.get().and_then(|ext| ext.odf.parent.as_deref()).map(str::to_owned))));
        }
        let Some(style) = kept.get(at) else { return Ok(None) };
        self.work.charge_steps(attributes_of(&style.element))?;
        Ok(Some((stated_whole(&style.element), parent_of(&style.element))))
    }

    /// The place of the common style `name` of `family` in its list ([`CommonStyles`]), the lists made once.
    fn common_place(&mut self, family: Fam, name: &str) -> Result<Option<usize>, WriteError> {
        if self.texts.unstated.common.is_none() {
            let doc = self.doc;
            let kept = doc.ext.get().map(|ext| ext.odf.styles.as_slice()).unwrap_or_default();
            self.work.charge_steps(doc.styles.len().saturating_add(kept.len()))?;
            self.texts.unstated.common = Some(common_styles(doc, kept));
        }
        Ok(self.texts.unstated.common.as_ref().and_then(|common| common.get(&(family, name.to_owned()))).copied())
    }

    /// What the runs of a paragraph read from its style, `name`: nothing for a paragraph that names none.
    pub(super) fn under_paragraph(&mut self, name: Option<&str>) -> Result<Groups, WriteError> {
        let Some(name) = name else { return Ok(Groups::NONE) };
        let stated = self.stated_in(Fam::Paragraph, name)?;
        Ok(stated.own.with(stated.above))
    }

    /// What the runs of the paragraph at `at`, `old` in the file and `new` in the model, are written over: the style it names when its row is the same or its new style is made from that one
    /// ([`Editor::derived_paragraph_style`]), and else a style of its row's attributes alone, which states nothing of its runs.
    pub(super) fn ground_of(&mut self, at: &ParaAt, old: &View, new: &View) -> Result<Ground, WriteError> {
        let name = self.style_name_of(at)?;
        let under = self.under_paragraph(name.as_deref())?;
        let of_the_part = |name: &str| self.book.as_ref().is_some_and(|book| book.find_def(name, Fam::Paragraph).is_some());
        let stays = old.pp_same(new) || (new.pp.is_some() && name.as_deref().is_some_and(of_the_part));
        Ok(if stays { Ground { under, leaves: false } } else { Ground { under: Groups::NONE, leaves: !under.is_empty() } })
    }

    /// The runs of `view`, a paragraph of the shape `at` written in a style that states `under`, **each with what is stated under it and its row says nothing of**: `None` when that is nothing for
    /// any of them. A run whose style is one the file has for its row (`reuse`) is as the file has it. One made from the style of a run of the file (`base`) reads what that style's parents state,
    /// which its style then says too **when it is on another row or its row says more than it did**: a row that only lost cells takes theirs out of the style, and what the parents state shows
    /// again.
    /// **A run on the row that the style of an empty paragraph gives (`beside`, the paragraph of the file whose style this one is written in) has no span of its own**: the style says all of it.
    /// The runs given are held until [`Editor::release_runs`]. The letters that an element of a field among `zeros` holds are no letters of its run.
    pub(super) fn whole_runs(
        &mut self,
        view: &View,
        (at, under, beside, zeros): (Option<&ShapeRef>, Groups, Option<&View>, &[Zero]),
        reuse: &[&HashMap<String, String>],
        base: Option<&Base<'_>>,
    ) -> Result<Option<Vec<Run>>, WriteError> {
        let Some(at) = at.filter(|_| !view.chars.is_empty()) else { return Ok(None) };
        let unstyled = [Run { start: 0, end: view.chars.chars().count(), row: view.row, props: None }];
        let runs: &[Run] = if view.runs.is_empty() { &unstyled } else { &view.runs };
        let mut out: Option<Vec<Run>> = None;
        let mut chars = view.chars.chars();
        let (fields, mut next) = (field_places(zeros), 0);
        for (k, run) in runs.iter().enumerate() {
            self.work.order_steps = self.work.order_steps.saturating_add(1);
            let letters = own_letters(&mut chars, (run.start, run.end), (&fields, &mut next));
            let props = run.props.as_deref();
            if let Some(typed_on) = beside.and_then(|old| old.typed_on.as_deref())
                && props.is_some_and(|p| p.key == typed_on.key)
            {
                self.put_run(&mut out, (runs, k), None)?;
                continue;
            }
            let as_the_file_has_it = |name: &String| self.book.as_ref().is_some_and(|book| book.find_def(name, Fam::Text).is_some());
            if props.is_some_and(|p| reuse.iter().filter_map(|names| names.get(&p.key)).any(as_the_file_has_it)) {
                continue;
            }
            let said = Groups::of(props);
            let mut unsaid = under.without(said);
            let moved = base.and_then(|base| base.row_at(run.start)) != Some(run.row);
            if let Some((name, old)) = base.and_then(|base| base.run_at(run.start))
                && (!unsaid.is_empty() || props.filter(|new| new.writes()).is_some_and(|new| moved || gains(old, new)))
            {
                unsaid = unsaid.with(self.stated_in(Fam::Text, name)?.above.without(said));
            }
            if unsaid.is_empty() {
                continue;
            }
            let shown = letters.has_asian().then(|| self.shown_cell(&SheetRef::Shape(at.clone()), "Character", run.row, "LangID")).flatten();
            let slot = letters.slot_for(shown.as_ref().and_then(|cell| cell.value.as_ref()).map(Value::text));
            let Some(whole) = self.row_with(at, run, slot, unsaid)? else { continue };
            self.put_run(&mut out, (runs, k), Some(whole))?;
        }
        Ok(out)
    }

    /// Gives the run at `k` of `runs` the row `props` in `out`, the runs made again: held once the first of them is.
    fn put_run(&mut self, out: &mut Option<Vec<Run>>, (runs, k): (&[Run], usize), props: Option<Arc<Props>>) -> Result<(), WriteError> {
        if out.is_none() {
            self.work.hold((runs.len() as u64).saturating_mul(RUN_BYTES), MEMORY_WORDS)?;
        }
        if let Some(slot) = out.get_or_insert_with(|| runs.to_vec()).get_mut(k) {
            slot.props = props;
        }
        Ok(())
    }

    /// Gives back the room of the runs [`Editor::whole_runs`] made, once the paragraph is written.
    pub(super) fn release_runs(&mut self, runs: Option<Vec<Run>>) {
        if let Some(runs) = runs {
            self.work.release((runs.len() as u64).saturating_mul(RUN_BYTES));
        }
    }

    /// What the row of `run` comes to with the groups `unsaid` as the shape `at` shows them, for letters of the script type `slot`. Made once for a row, a type and a set of groups. `None` when
    /// none of them has a value an attribute says (the document's own face has none).
    fn row_with(&mut self, at: &ShapeRef, run: &Run, slot: FontSlot, unsaid: Groups) -> Result<Option<Arc<Props>>, WriteError> {
        if self.texts.unstated.at.as_ref() != Some(at) {
            self.texts.unstated.rows.clear();
            self.texts.unstated.at = Some(at.clone());
        }
        let key = (run.row, runs::slot_number(slot), unsaid);
        if let Some(made) = self.texts.unstated.rows.get(&key) {
            return Ok(made.clone());
        }
        self.build_tables()?;
        self.work.charge_steps(GROUPS.len())?;
        let sheet = SheetRef::Shape(at.clone());
        let mut said: Vec<Part> = Vec::new();
        for (id, cells) in unsaid.iter() {
            let mut row = Row::default();
            for cell in *cells {
                if let Some(shown) = self.shown_cell(&sheet, "Character", run.row, cell) {
                    row.cells.insert(CellName::new(cell), shown);
                }
            }
            let tables = self.texts.tables.as_ref();
            let palette = |index: i64| tables.and_then(|tables| tables.palette.get(&index).cloned());
            // A value that no attribute says is left to what is under the run.
            let Ok(Some(props)) = runs::shown_props(&row, &palette, slot) else { continue };
            // A style under the run states the group, so an automatic colour is said over it.
            let props = if runs::is_automatic(&props) { runs::said_in_full(&props) } else { props };
            said.extend(props.parts.iter().filter(|part| part.id == *id && !(part.ops.is_empty() && part.faces.is_empty())).cloned());
        }
        let made = (!said.is_empty()).then(|| runs::with_groups(run.props.as_deref(), said));
        let rows = &mut self.texts.unstated.rows;
        rows.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        rows.insert(key, made.clone());
        Ok(made)
    }

    /// What row `ix` of the `section` of the shape `sheet` shows for `cell`, which the row does not hold, as a cell of its own ([`Editor::shown_value`]).
    fn shown_cell(&self, sheet: &SheetRef, section: &str, ix: u32, cell: &str) -> Option<Cell> {
        let found = self.resolver.resolve_or_root(sheet, &CellAddr::in_row(section, None, RowKey::Ix(ix), cell))?;
        found.value.cell.and_then(Cell::as_shown).or_else(|| self.shown_value(sheet, section, ix, cell).map(Cell::constant))
    }

    /// The value row `ix` of the `section` of the shape `sheet` shows for `cell`, which the row does not hold: what the shape's master, its style sheet or the root gives, else the one every reader
    /// takes ([`root_text::CELLS`]).
    fn shown_value(&self, sheet: &SheetRef, section: &str, ix: u32, cell: &str) -> Option<Value> {
        let ix = crate::ext::hidden_runs::row_of(ix);
        let found = self.resolver.resolve_or_root(sheet, &CellAddr::in_row(section, None, RowKey::Ix(ix), cell))?;
        found.value.cell.and_then(|cell| cell.value.clone()).or_else(|| {
            let assumed = root_text::CELLS.iter().find(|c| c.section == Some(section) && c.name == cell)?;
            Some(Value::from_text(assumed.value))
        })
    }
}

/// The places of the characters that the elements of fields among `zeros` hold, in order.
fn field_places(zeros: &[Zero]) -> Vec<(usize, usize)> {
    let fields = zeros.iter().filter(|zero| zero.field.is_some() && zero.len > 0);
    let mut places: Vec<(usize, usize)> = fields.map(|zero| (zero.at, zero.at.saturating_add(zero.len))).collect();
    places.sort_unstable();
    places
}

/// The letters of the characters `start..end`, which `chars` stands at the start of, that are no field's: those in none of the places `fields`, from the one at `next`.
fn own_letters(chars: &mut std::str::Chars<'_>, (start, end): (usize, usize), (fields, next): (&[(usize, usize)], &mut usize)) -> Letters {
    let mut letters = Letters::default();
    for (at, c) in (start..).zip(chars.take(end.saturating_sub(start))) {
        while fields.get(*next).is_some_and(|&(_, to)| to <= at) {
            *next = next.saturating_add(1);
        }
        if !fields.get(*next).is_some_and(|&(from, _)| from <= at) {
            letters.add_char(c);
        }
    }
    letters
}

/// The places of the common styles of the paragraph and the text family, the first of a name standing for it.
fn common_styles(doc: &Document, kept: &[KeptStyle]) -> CommonStyles {
    let mut common = CommonStyles::new();
    for (at, style) in doc.styles.iter().enumerate() {
        if let Some(odf) = style.ext.get().map(|ext| &ext.odf)
            && odf.family.as_deref() == Some("paragraph")
            && let Some(name) = odf.name.as_deref()
        {
            common.entry((Fam::Paragraph, name.to_owned())).or_insert(at);
        }
    }
    for (at, style) in kept.iter().enumerate().filter(|(_, style)| &*style.family == "common:text") {
        common.entry((Fam::Text, style.name.to_string())).or_insert(at);
    }
    common
}

/// The text properties of a style kept whole.
fn text_properties(style: &RawElement) -> impl Iterator<Item = &RawElement> {
    style.children.iter().filter_map(|child| match child {
        RawNode::Element(props) if local_name(&props.name) == "text-properties" => Some(props),
        _ => None,
    })
}

fn attributes_of(style: &RawElement) -> usize {
    text_properties(style).fold(style.attrs.len().saturating_add(style.children.len()), |all, props| all.saturating_add(props.attrs.len()))
}

/// The groups that the text properties of a style kept whole state. (No two attributes of a run have one local name.)
fn stated_whole(style: &RawElement) -> Groups {
    let names: HashSet<&str> = text_properties(style).flat_map(|props| props.attrs.iter().map(|(name, _)| local_name(name))).collect();
    Groups::that(|id| runs::owned(id).iter().any(|(_, name)| names.contains(name)))
}

fn parent_of(style: &RawElement) -> Option<String> {
    style.attrs.iter().find(|(name, value)| local_name(name) == "parent-style-name" && !value.is_empty()).map(|(_, value)| value.to_owned())
}

/// Whether the row `new` writes anything that the row `old` does not.
fn gains(old: &Props, new: &Props) -> bool {
    new.parts.iter().any(|part| !old.parts.iter().any(|had| had.id == part.id && had.sig == part.sig))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/unstated/tests.rs"]
mod tests;
