//! The phases of writing a shape's rich text from the model.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{OdfText, Row, Shape, ShapeRef, Sheet, SheetRef, Text};

use super::link_runs::LinkRuns;
use super::lists::Level;
use super::lists_round::ListsRound;
use super::{Ctx, Facts, Held, Rich, Tables, inherited_run_size};
use crate::ext::payload::text_rides;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::last_line;
use crate::write::model::runs_model::{ModelPara, ModelRows, ModelText, model_paragraphs};
use crate::write::paragraphs::runs::{Above, ColouredStyles};
use crate::write::paragraphs::stop_gap;
use crate::write::paragraphs::tab_paragraphs::{Paragraphs, Rows};
use crate::write::paragraphs::tab_stops::Tabs;
use crate::write::{SaveNote, WriteError, WriteWork};

/// The state of the walk over a shape's paragraphs.
pub(super) struct ParagraphWalk<'a, 'm, 'r, 'h> {
    pub(super) model: &'a ModelText<'m>,
    /// How many paragraphs the file's text had.
    pub(super) held_paragraphs: usize,
    /// What a paragraph of the shape's text shows where nothing states another alignment or line spacing.
    pub(super) shown: super::held_style::TextDefaults,
    pub(super) matched: &'a [Option<Held<'h>>],
    pub(super) links: &'a LinkRuns,
    pub(super) lists: &'a mut ListsRound<'h>,
    pub(super) para_rows: &'a mut ModelRows<'r>,
    pub(super) char_rows: &'a mut ModelRows<'r>,
    pub(super) field_rows: &'a HashMap<u32, &'r Row>,
    pub(super) page: &'a ScanPage,
    pub(super) pfx: &'a Pfx,
    pub(super) facts: &'a mut Facts,
    pub(super) out: &'a mut String,
    pub(super) read: &'a mut Vec<(usize, String)>,
    pub(super) plain: &'a mut String,
    pub(super) stack: &'a mut Vec<Level>,
}

impl Editor<'_, '_> {
    /// The styles of the file that give the letters under them a colour, found once for a part.
    fn coloured_styles(&mut self, steps: &mut u64) -> Arc<ColouredStyles> {
        let Some(book) = self.book.as_mut() else { return Arc::new(ColouredStyles::of(self.doc, steps)) };
        Arc::clone(book.coloured.get_or_insert_with(|| Arc::new(ColouredStyles::of(self.doc, steps))))
    }

    /// Whether a style of the drawing holds a `Tabs` section: asked once for a save, since none does in nearly every drawing.
    fn styles_hold_tabs(&mut self) -> bool {
        let doc = self.doc;
        let holds = || doc.styles.iter().any(|style| style.sheet.sections.iter().any(|section| section.name.as_str() == "Tabs"));
        *self.work.tab_styles.get_or_insert_with(holds)
    }

    /// The text of `shape` ([`Editor::rich_text`]), its rows read through the tables of the document. **In a save into a file** the text takes none of the names it was read with
    /// ([`Editor::copied_markup`]), and one that its plain characters are refused for is left to be refused as they are.
    pub(super) fn rich_text_with(
        &mut self,
        shape: &Shape,
        page: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
        tables: &Tables,
        fitted: Option<&ShapeRef>,
    ) -> Result<Option<Rich>, WriteError> {
        let Some(text) = shape.text.as_ref() else { return Ok(None) };
        let palette = |index: i64| tables.palette.get(&index).cloned();
        let fonts = |place: i64| tables.fonts.get(&place).cloned();
        let mut steps = 0u64;
        let model = match shown_paragraphs(text, &mut steps) {
            Ok(model) => model,
            Err(_) if !self.work.model_path => return Ok(None),
            Err(words) => return Err(WriteError::Unsupported(words)),
        };
        self.work.charge_steps(usize::try_from(steps).unwrap_or(usize::MAX))?;
        if has_only_empty_paragraph(&model) {
            return Ok(None);
        }
        let sheet: &Sheet = &shape.sheet;
        let mut steps = 0u64;
        let mut para_rows = ModelRows::of(sheet, true, &palette, &fonts, &mut steps);
        para_rows.say_the_tab(stop_gap::tab_of(&self.resolver, sheet));
        let mut char_rows = ModelRows::of(sheet, false, &palette, &fonts, &mut steps);
        // The rows of a shape read from a file show what the styles of the file say over its words, which may be that they are see-through.
        let of_file = shape.ext.get().map(|_| sheet);
        let above = Above::of((&self.resolver, &SheetRef::Style(sheet.links.text.unwrap_or(0))), (sheet, of_file), &mut steps);
        char_rows.say_under(above.with_styles(sheet, || of_file.is_some() && self.coloured_styles(&mut steps).are_over(shape, &mut steps)));
        if let Some(at) = fitted {
            self.supply_sizes(&model, &mut char_rows, at)?;
        }
        let field_rows = field_rows(sheet, &mut steps, self.work)?;
        let read: Option<&OdfText> = text.ext.get().map(|e| &e.odf);
        let copied = read.filter(|_| !self.work.model_path).map(|read| self.copied_markup(read, page, pfx)).transpose()?;
        let held = copied.as_ref().map(|(copied, _)| copied).or(read);
        let (matched, mut facts) = matched_paragraphs(&model, held, &mut para_rows, self.work)?;
        let links = LinkRuns::of_text((text, held), &model, &matched, self.work)?;
        let listed = match read.filter(|_| copied.is_some()) {
            Some(read) => Some(self.standing_in_lists(&matched, read, (&model, &mut para_rows))?),
            None => None,
        };
        let listed = listed.as_deref().unwrap_or(&matched);
        let used = model.paras.iter().map(tab_rows);
        let mut walked = 0u64;
        let rows_of_styles = self.styles_hold_tabs();
        para_rows.say_the_tabs(Paragraphs::of(Tabs::of(sheet, Some(&self.resolver), rows_of_styles), used, &mut walked));
        self.work.charge_steps(usize::try_from(walked).unwrap_or(usize::MAX))?;
        let rows = model.paras.iter().map(|para| para_rows.stamp(para.pp));
        let mut lists = ListsRound::of(held.map_or(&[], |odf| &odf.paragraphs), listed, rows, self.work)?;
        self.texts.unbound = 0;
        let mut out = String::new();
        let mut read: Vec<(usize, String)> = Vec::new();
        let mut plain = String::new();
        let mut stack: Vec<Level> = Vec::new();
        let shown = self.text_defaults(sheet)?;
        self.write_paragraphs(ParagraphWalk {
            model: &model,
            held_paragraphs: held.map_or(0, |odf| odf.paragraphs.len()),
            shown,
            matched: &matched,
            links: &links,
            lists: &mut lists,
            para_rows: &mut para_rows,
            char_rows: &mut char_rows,
            field_rows: &field_rows,
            page,
            pfx,
            facts: &mut facts,
            out: &mut out,
            read: &mut read,
            plain: &mut plain,
            stack: &mut stack,
        })?;
        self.close_open_lists(&mut out, &mut stack, &pfx.text)?;
        self.kept.beside.in_lists = copied.is_some() && lists.hold_the_bullets();
        facts.crossing = facts.crossing.saturating_add(lists.left_out()).saturating_add(copied.as_ref().map_or(0, |(_, left)| *left));
        all_rows_used(&mut facts, &para_rows, &char_rows, &field_rows);
        self.note_what_is_left((page_at, shape.id), text_rides(text), &facts);
        if links.lost > 0 {
            self.notes.push(SaveNote::TextLinksLeftOut { page: page_at, shape: shape.id, links: links.lost });
        }
        Ok(Some(Rich { xml: out, read, plain, native: facts.native && self.work.model_path, look: facts.look }))
    }

    /// Gives each run of a fitted block's text that states no size the one it has from the root or the master of the shape `at`.
    fn supply_sizes(&mut self, model: &ModelText<'_>, char_rows: &mut ModelRows<'_>, at: &ShapeRef) -> Result<(), WriteError> {
        let at = SheetRef::Shape(at.clone());
        for para in &model.paras {
            self.work.charge_steps(para.stretches.len())?;
            for run in &para.stretches {
                char_rows
                    .supply_run_size(run.row, || inherited_run_size(&self.resolver, &at, run.row))
                    .map_err(|_| WriteError::Limit { what: "cells in a fitted text run", max: diacraft_doc::MAX_CELLS_PER_CONTAINER as u64 })?;
            }
        }
        Ok(())
    }

    /// Says what of the text of the shape `shape` the markup does not hold. (What a save into a file says of the fields, it says once for the drawing, and of a text that does not ride in DiaCraft's
    /// data the save says that.)
    fn note_what_is_left(&mut self, (page, shape): (usize, u32), rides: bool, facts: &Facts) {
        if facts.as_text > 0 && self.work.model_path && rides {
            self.notes.push(SaveNote::FieldAsText { page, shape, fields: facts.as_text });
        }
        if facts.crossing > 0 {
            self.notes.push(SaveNote::TextElementsNotWritten { page, shape, elements: facts.crossing });
        }
        if self.texts.unbound > 0 {
            self.notes.push(SaveNote::TextMarkupUnbound { page, shape, elements: std::mem::take(&mut self.texts.unbound) });
        }
    }

    /// The paragraphs, each with the lists round it, and what the file's element held beside them (`self.kept.beside`) at its place: before the paragraph it stood before.
    pub(super) fn write_paragraphs(&mut self, walk: ParagraphWalk<'_, '_, '_, '_>) -> Result<(), WriteError> {
        let ParagraphWalk {
            model,
            held_paragraphs,
            shown,
            matched,
            links,
            lists,
            para_rows,
            char_rows,
            field_rows,
            page,
            pfx,
            facts,
            out,
            read,
            plain,
            stack,
        } = walk;
        // The list the last paragraph was an item of that its row made, so that the paragraphs of one row at one place are the items of one list.
        let mut made_list: Option<String> = None;
        for (k, para) in model.paras.iter().enumerate() {
            self.work.charge_steps(1 + para.stretches.len() + para.inlines.len())?;
            let before = self.starts_paragraph(out);
            let h = matched.get(k).and_then(Option::as_ref);
            if k > 0 {
                plain.push('\n');
            }
            // The paragraph's characters are copied twice more, for what the file reads as and for the check of the bytes made.
            self.work.charge_copy(para.chars.len().saturating_mul(2), self.limits)?;
            plain.push_str(&para.chars);
            // The row of the paragraph, and whether the file said what the model says of it.
            let first = char_rows.row(para.stretches.first().map_or(0, |run| run.row));
            let pp = para_rows.props_of_paragraph(tab_rows(para), first);
            facts.used_para.insert(para.pp);
            // (Also for a row that is as it was read: DiaCraft's data may have said it, and the style of the file then does not.)
            facts.native &= !pp.as_ref().is_some_and(|(_, lossy)| *lossy);
            // (A row from 1 that says nothing shows another alignment than a paragraph of the file that says none.)
            if (pp.is_some() || para.pp > 0) && !h.is_some_and(|h| h.row_holds) {
                facts.native = false;
            }
            let pp_props = pp.as_ref().map(|(p, _)| p);
            facts.look |= pp_props.is_some_and(|p| p.writes() || p.bullet);
            let of_the_file = lists.wanted(k);
            let list_depth = match &of_the_file {
                Some(wanted) => wanted.len(),
                None => usize::from(pp_props.is_some_and(|p| p.bullet)),
            };
            // A paragraph of the file whose row is as it was read keeps the style it had.
            let placed = self.row_in_lists(lists, of_the_file.as_deref(), pp_props.filter(|_| !h.is_some_and(|h| h.row_holds)))?;
            let written = self.paragraph(
                &Ctx {
                    para,
                    held: h,
                    pp: placed.as_ref().or(pp_props),
                    pp_row: para_rows.row(para.pp),
                    page,
                    pfx,
                    text_prefix: &pfx.text,
                    list_depth,
                    at: k,
                    links,
                    shown,
                },
                char_rows,
                field_rows,
                facts,
            )?;
            // What stood before it, which no list goes round. A paragraph that is none of the file's is taken for the one at its place while the text has as many as the file's.
            if let Some(at) = h.map(|h| h.at).or((model.paras.len() == held_paragraphs).then_some(k)) {
                while let Some(child) = self.kept.beside.next_before(Some(at)) {
                    self.lists(out, stack, Vec::new(), &pfx.text)?;
                    lists.closed();
                    made_list = None;
                    self.push_fitting(out, &child)?;
                }
            }
            // The lists round it.
            let want = self.lists_wanted(lists, (k, of_the_file), pp_props, (page, pfx), &mut made_list)?;
            self.lists(out, stack, want, &pfx.text)?;
            if let Some(level) = stack.last_mut() {
                level.next_paragraph(out);
            }
            if written.checked {
                read.push((k, para.chars.clone()));
            }
            self.ends_paragraph(out, &written.xml, before)?;
        }
        Ok(())
    }

    /// Starts the markup of a paragraph on `out`: what was held for the one before is written. Gives where it starts, for [`Editor::ends_paragraph`].
    fn starts_paragraph(&mut self, out: &str) -> usize {
        self.texts.held_markup = 0;
        out.len()
    }

    /// Puts the paragraph `xml` after `out`, and counts what the paragraph put there from `from` on, with the lists and the kept elements round it.
    fn ends_paragraph(&mut self, out: &mut String, xml: &str, from: usize) -> Result<(), WriteError> {
        out.push_str(xml);
        self.count_markup(out.len().saturating_sub(from))
    }

    /// The lists still open are closed, and what stood after the last paragraph is written.
    pub(super) fn close_open_lists(&mut self, out: &mut String, stack: &mut Vec<Level>, text_prefix: &str) -> Result<(), WriteError> {
        let before = out.len();
        self.lists(out, stack, Vec::new(), text_prefix)?;
        while let Some(child) = self.kept.beside.next_before(None) {
            self.push_fitting(out, &child)?;
        }
        self.count_markup(out.len().saturating_sub(before))?;
        Ok(())
    }
}

/// The rows that say the tabs of the paragraph `para`.
fn tab_rows(para: &ModelPara<'_>) -> Rows {
    (para.pp, para.tp, para.chars.contains('\t'))
}

/// The paragraphs of `text` that the file shows: **the line break that ends the text has none**, unless the file the text was read from has one there, an empty paragraph that
/// another program draws. A row that the line after the last line break alone is on is said by the text, which is carried whole.
pub(super) fn shown_paragraphs<'t>(text: &'t Text, steps: &mut u64) -> Result<ModelText<'t>, &'static str> {
    let mut model = model_paragraphs(text, steps)?;
    let ends = model.paras.len() > 1 && model.paras.last().is_some_and(|last| last.chars.is_empty() && last.inlines.is_empty());
    if ends
        && !last_line::is_the_files(text, &model.paras, steps)
        && let Some(last) = model.paras.pop()
    {
        model.unsaid_parts |= model.paras.last().is_none_or(|before| before.pp != last.pp);
    }
    Ok(model)
}

/// A text of one empty paragraph is no text: the plain path writes the one empty paragraph.
pub(super) fn has_only_empty_paragraph(model: &ModelText<'_>) -> bool {
    model.paras.len() == 1 && model.paras.first().is_none_or(|p| p.chars.is_empty() && p.inlines.is_empty())
}

/// The `Field` rows by `IX`, once for the shape: a field finds its row by one probe.
pub(super) fn field_rows<'s>(sheet: &'s Sheet, steps: &mut u64, work: &mut WriteWork) -> Result<HashMap<u32, &'s Row>, WriteError> {
    let mut field_rows: HashMap<u32, &Row> = HashMap::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Field") {
        for row in section.rows.iter() {
            *steps = steps.saturating_add(1);
            if let Some(ix) = row.ix {
                field_rows.entry(ix).or_insert(row);
            }
        }
    }
    work.charge_steps(usize::try_from(*steps).unwrap_or(usize::MAX))?;
    Ok(field_rows)
}

/// Which paragraph of the model is which paragraph of the file.
pub(super) fn matched_paragraphs<'h>(
    model: &ModelText<'_>,
    held: Option<&'h OdfText>,
    para_rows: &mut ModelRows<'_>,
    work: &mut WriteWork,
) -> Result<(Vec<Option<Held<'h>>>, Facts), WriteError> {
    let mut ignored_runs = 0usize;
    let matched = super::match_held(&model.paras, held, para_rows, work, &mut ignored_runs)?;
    let facts = Facts {
        native: !model.carriage_returns && !model.unsaid_parts && model.fields_as_text == 0,
        look: false,
        used_para: HashSet::new(),
        used_char: HashSet::new(),
        used_field: HashSet::new(),
        said: HashMap::new(),
        as_text: model.fields_as_text,
        crossing: ignored_runs,
    };
    Ok((matched, facts))
}

/// Every row of the three sections is one a paragraph, run or field uses, or the file does not say all of the text.
pub(super) fn all_rows_used(facts: &mut Facts, para_rows: &ModelRows<'_>, char_rows: &ModelRows<'_>, field_rows: &HashMap<u32, &Row>) {
    facts.native &= para_rows.ixs().all(|ix| facts.used_para.contains(&ix));
    facts.native &= char_rows.ixs().all(|ix| facts.used_char.contains(&ix));
    facts.native &= field_rows.keys().all(|ix| facts.used_field.contains(ix));
}
