//! What the parents of a paragraph's style state of its lines and a row it is put on does not.
//!
//! A row that only loses cells shows what its style's parents say again. A paragraph put on **another** row has its old row's attributes taken out of its style, and what the parents state would show
//! through it where the drawing shows what the shape, its master, its style sheet and the root give. The style then states that value.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, RowKey, SectionKey, ShapeRef, SheetRef, Value};

use super::super::ParaAt;
use super::super::lists::rows::LineRows;
use crate::read::MAX_CHAIN;
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::{self, Part, Props, View};
use crate::write::splice::attrs::TagEdit;

/// The groups of a paragraph's attributes ([`runs::owned`]), each named by the cell of its row that feeds it.
const GROUPS: [&str; 8] = ["HorzAlign", "Flags", "IndLeft", "IndRight", "IndFirst", "SpBefore", "SpAfter", "SpLine"];

/// What the style of a paragraph and its parents state, by group.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Chain {
    /// The style states it itself.
    own: [bool; 8],
    /// The nearest parent that states it, with the number its cell holds. A parent the model holds as no sheet states it with a number not read.
    parents: [Option<Option<f64>>; 8],
}

/// What a style says of the groups, and the name of its parent.
type Said = ([Option<Option<f64>>; 8], Option<String>);

/// The groups a style of the part states itself, and its parent.
type Stated = ([bool; 8], Option<String>);

impl Editor<'_, '_> {
    /// `rows` with what the parents of the style of the paragraph at `at` of the shape `shape` state, when it is put on another row than it was (`was`, `now`) and it is no list's.
    pub(in crate::write::paragraphs::text) fn say_over_parents(
        &mut self,
        at: &ParaAt,
        shape: Option<&ShapeRef>,
        (was, now): (&View, &View),
        rows: &mut LineRows,
    ) -> Result<(), WriteError> {
        let Some(shape) = shape.filter(|_| was.pp_row != now.pp_row && at.item.is_none()) else { return Ok(()) };
        let Some(new) = rows.now.as_ref().filter(|row| !row.bullet) else { return Ok(()) };
        let Some(style) = self.style_name_of(at)? else { return Ok(()) };
        if let Some(said) = self.over_parents(&style, shape, (&rows.was, new, now.pp_row))?.and_then(Arc::into_inner) {
            rows.now = Some(said);
        }
        Ok(())
    }

    /// The row `now`, number `ix` of the shape `shape`, **with what the parents of the style `style` state and it does not**, as the drawing shows it there; `was` is the row it had. `None` when
    /// that is nothing: a value the parent says as the drawing shows it is not said again.
    fn over_parents(&mut self, style: &str, shape: &ShapeRef, (was, now, ix): (&Props, &Props, u32)) -> Result<Option<Arc<Props>>, WriteError> {
        let Some(chain) = self.paragraph_chain(style)? else { return Ok(None) };
        let sheet = SheetRef::Shape(shape.clone());
        let writes = |props: &Props, id: &str| props.parts.iter().any(|part| part.id == id);
        let mut said: Vec<Part> = Vec::new();
        for ((id, own), parent) in GROUPS.into_iter().zip(chain.own).zip(chain.parents) {
            // What the style says itself stays in it while neither row says it.
            let Some(parent) = parent.filter(|_| !writes(now, id) && (!own || writes(was, id))) else { continue };
            let Some(value) = self.shown_value(&sheet, "Paragraph", ix, id) else { continue };
            if parent.zip(value.number()).is_some_and(|(stated, shown)| (stated - shown).abs() < 1e-9) {
                continue;
            }
            said.extend(self.shown_part(&sheet, ix, id, value));
        }
        Ok((!said.is_empty()).then(|| runs::with_groups(Some(now), said)))
    }

    /// The attributes of the group `id` for the value `value` of its cell, the direction of the row `ix` of `sheet` beside an alignment. `None` for a value no attribute says.
    fn shown_part(&self, sheet: &SheetRef, ix: u32, id: &str, value: Value) -> Option<Part> {
        let mut row = Row::default();
        row.cells.insert(CellName::new(id), Cell::constant(value));
        if id == "HorzAlign"
            && let Some(flags) = self.shown_value(sheet, "Paragraph", ix, "Flags")
        {
            row.cells.insert(CellName::new("Flags"), Cell::constant(flags));
        }
        let props = runs::row_props(&row, true, &|_| None).ok()??;
        props.parts.iter().find(|part| part.id == id && !part.ops.is_empty()).cloned()
    }

    /// What the paragraph style `name` of the part and its parents state, by the walk of [`Editor::stated_in`]: **up to [`MAX_CHAIN`] styles, and one met again ends it**. `None` when `name` is no
    /// automatic style of the part. Worked out once for each style.
    fn paragraph_chain(&mut self, name: &str) -> Result<Option<Chain>, WriteError> {
        if let Some(known) = self.texts.unstated.paragraphs.get(name) {
            return Ok(*known);
        }
        let found = self.walk_paragraphs(name)?;
        let paragraphs = &mut self.texts.unstated.paragraphs;
        paragraphs.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        paragraphs.insert(name.to_owned(), found);
        Ok(found)
    }

    /// [`Editor::paragraph_chain`], walked.
    fn walk_paragraphs(&mut self, name: &str) -> Result<Option<Chain>, WriteError> {
        let Some((own, mut next)) = self.paragraph_attributes(name)? else { return Ok(None) };
        let mut chain = Chain { own, ..Chain::default() };
        let mut seen: Vec<String> = vec![name.to_owned()];
        while let Some(parent) = next.take().filter(|parent| seen.len() < MAX_CHAIN && !seen.contains(parent)) {
            self.work.charge_steps(GROUPS.len())?;
            let (states, above) = match self.paragraph_attributes(&parent)? {
                Some((states, above)) => (states.map(|stated| stated.then_some(None)), above),
                None => self.common_paragraph(&parent)?.unwrap_or_default(),
            };
            for (slot, value) in chain.parents.iter_mut().zip(states) {
                *slot = slot.or(value);
            }
            seen.push(parent);
            next = above;
        }
        Ok(Some(chain))
    }

    /// The groups the automatic paragraph style `name` of the part states itself, and its parent.
    fn paragraph_attributes(&mut self, name: &str) -> Result<Option<Stated>, WriteError> {
        let Some(def) = self.book.as_ref().and_then(|book| book.find_def(name, Fam::Paragraph).and_then(|at| book.defs.get(at)).cloned()) else {
            return Ok(None);
        };
        let tag = TagEdit::untracked(self.bytes, def.open, def.scope, self.work)?;
        let parent = tag.find(&mut self.scopes, Ns::Style, "parent-style-name", self.work).map(|at| tag.text(at)).filter(|name| !name.is_empty());
        let own = match def.props.get(1).copied().flatten() {
            None => [false; 8],
            Some(props) => {
                let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
                GROUPS.map(|id| runs::owned(id).iter().any(|(ns, local)| tag.find(&mut self.scopes, *ns, local, self.work).is_some()))
            }
        };
        Ok(Some((own, parent)))
    }

    /// What the common paragraph style `name` states, and its parent, as the model holds it: a style sheet, whose cells say it.
    fn common_paragraph(&mut self, name: &str) -> Result<Option<Said>, WriteError> {
        let doc = self.doc;
        let Some(style) = self.common_place(Fam::Paragraph, name)?.and_then(|at| doc.styles.get(at)) else { return Ok(None) };
        let row = style.sheet.section(&SectionKey::new("Paragraph", None)).and_then(|section| section.row(&RowKey::Ix(0)));
        let states = GROUPS.map(|cell| row.and_then(|row| row.cells.get(cell)).map(|cell| cell.value.as_ref().and_then(Value::number)));
        Ok(Some((states, style.ext.get().and_then(|ext| ext.odf.parent.as_deref()).map(str::to_owned))))
    }
}
