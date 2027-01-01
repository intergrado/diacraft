//! What a shape or a page keeps of its element: its documentation, its rows of Shape Data and who works on it. A row the master has, or the table of a pool's part,
//! says what differs from it.

mod said;
mod value;

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_bpmn::MAX_FILE_BYTES;
use diacraft_bpmn::write::model::{Row, Text};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, ShapeRef, SheetRef, Source};

use self::said::Said;
use super::holder::Holder;
use crate::bpmnfile::write::shape_words::ShapeWords;
use crate::draw::shapedata::read_capped;
use crate::draw::{Problem, Reader, name_in_summary, require_shape_indexed};
use crate::stencil::hooks::TRIGGER_ROWS;
use crate::stencil::pool_data::rows_of_part;

/// The row of the text that documents an element.
const DOCUMENTATION: &str = "BpmnDocumentation";

/// The row of an element's name. It is no text that a person reads, and it may say something else than the shape does.
const NAME: &str = "BpmnName";

/// The rows that name who works on an activity, in the order of the roles.
const WHO: [&str; 4] = ["BpmnResponsible", "BpmnAccountable", "BpmnConsulted", "BpmnInformed"];

/// Why a drawing whose documentation and Shape Data are more than a file holds is refused.
const TOO_MUCH: &str = "the documentation and the Shape Data of this drawing are more than a process model holds, which is 16 MiB";

/// Reads what the shapes and the pages of a drawing keep of their elements.
pub(super) struct Elements<'a> {
    doc: &'a Document,
    reader: Reader<'a>,
    /// The rows of each master shape that has been asked for.
    masters: HashMap<(u32, Vec<u32>), MasterRows>,
    /// The bytes kept so far.
    held: usize,
    tally: Tally,
}

/// What a shape or a page keeps of its element.
#[derive(Debug, Default)]
pub(super) struct Kept {
    pub documentation: Text,
    pub rows: Vec<Row>,
    /// The values of the rows of Responsible, Accountable, Consulted and Informed, empty for a row the shape lacks.
    pub who: [String; 4],
}

/// The names of what was cut or left out, for the summary.
#[derive(Debug, Default)]
pub(super) struct Tally {
    pub cut_documentation: Vec<String>,
    pub cut_rows: Vec<String>,
    pub rows_left_out: Vec<String>,
}

/// The rows of a master shape, by name, kept once for all the shapes that stand for it.
type MasterRows = Rc<HashMap<String, Said>>;

impl<'a> Elements<'a> {
    pub(super) fn new(doc: &'a Document) -> Elements<'a> {
        Elements { doc, reader: Reader::new(doc), masters: HashMap::new(), held: 0, tally: Tally::default() }
    }

    /// What the shape `shape` of the page `page` keeps of the element it stands for, which the file calls `name`. `None` when the page has no such shape.
    pub(super) fn shape(&mut self, page: u32, shape: u32, holder: Holder, name: &str) -> Result<Option<Kept>, Problem> {
        let Ok(at) = require_shape_indexed(self.doc, page, shape) else { return Ok(None) };
        let master = self.master_of(&at, holder);
        let case = name_in_summary(&self.reader, &at);
        // An association has no name in the file, and a data object's is its text without its state.
        let shown = ShapeWords::new(&self.reader, &at).name();
        self.kept(&SheetRef::Shape(at), &case, holder, &master, &["", name, &shown]).map(Some)
    }

    /// What the sheet of the page `page` keeps of its process.
    pub(super) fn page(&mut self, page: u32) -> Result<Kept, Problem> {
        let case = self.doc.page(page).map_or_else(String::new, |found| found.name.to_string());
        self.kept(&SheetRef::Page(page), &case, Holder::Page, &HashMap::new(), &[])
    }

    pub(super) fn into_tally(self) -> Tally {
        self.tally
    }

    /// What the sheet `sheet` keeps. A row of the name that says one of `names` says nothing of its own.
    fn kept(&mut self, sheet: &SheetRef, case: &str, holder: Holder, master: &HashMap<String, Said>, names: &[&str]) -> Result<Kept, Problem> {
        // A sheet whose fields cannot be read at all gives none of them.
        let Ok((listed, past)) = read_capped(self.doc, self.reader.resolver(), sheet) else {
            self.tally.rows_left_out.push(case.to_owned());
            return Ok(Kept::default());
        };
        if past > 0 {
            self.tally.rows_left_out.push(case.to_owned());
        }
        let cut: HashSet<&str> = listed.cut_values.iter().map(String::as_str).collect();
        let mut kept = Kept::default();
        for field in &listed.fields {
            let is_cut = cut.contains(field.row.as_str());
            if field.row == DOCUMENTATION {
                kept.documentation = field.value.as_str().into();
                if is_cut {
                    self.tally.cut_documentation.push(case.to_owned());
                }
                continue;
            }
            if let Some(who) = WHO.iter().position(|row| *row == field.row).and_then(|at| kept.who.get_mut(at)) {
                who.clone_from(&field.value);
            }
            let said = Said::of_field(field);
            let is_made_again =
                if field.row == NAME && !names.is_empty() { names.contains(&said.value()) } else { holder.makes_again(&field.row, said.value()) };
            // The trigger goes into its rows whatever their lists hold, and a reader takes no other word that is no item.
            if is_made_again || TRIGGER_ROWS.contains(&field.row.as_str()) && !said.is_an_item() {
                continue;
            }
            // A row that a reader fills has its word and no longer its master's, and one that its master's formula hides for what the shape is says nothing of its own by that.
            let of_master = master.get(&field.row).map(|of_master| {
                let filled = holder.fills(&field.row).map(|word| of_master.with_value(word));
                let hidden = (!self.hides_itself(sheet, &field.row)).then_some(field.invisible);
                filled.unwrap_or_else(|| of_master.clone()).with_hidden(hidden)
            });
            if let Some(row) = said.row(&field.row, of_master.as_ref()) {
                if is_cut {
                    self.tally.cut_rows.push(case.to_owned());
                }
                kept.rows.push(row);
            }
        }
        self.charge(&kept)?;
        Ok(kept)
    }

    /// Whether the sheet `sheet` says itself if its row `row` is hidden. A row whose master says so by a formula is hidden by what the shape is, and a reader's shape has it so again.
    fn hides_itself(&self, sheet: &SheetRef, row: &str) -> bool {
        let addr = CellAddr::in_row("Property", None, RowKey::name(row), "Invisible");
        self.reader.resolver().resolve(sheet, &addr).is_none_or(|found| found.formula.source == Source::Local)
    }

    /// The rows of the master shape that the shape at `at` stands for, by name. A pool's frame and lanes have no master, so their table stands for one.
    fn master_of(&mut self, at: &ShapeRef, holder: Holder) -> MasterRows {
        let Ok(Some(step)) = self.reader.resolver().master_step(at) else {
            return Rc::new(match holder {
                Holder::Pool => of_part(false),
                Holder::Lane => of_part(true),
                _ => HashMap::new(),
            });
        };
        let Owner::Master(id) = step.shape.owner else { return Rc::default() };
        let key = (id, step.shape.path.clone());
        if let Some(known) = self.masters.get(&key) {
            return Rc::clone(known);
        }
        // A master whose fields cannot be read gives none to compare with.
        let read = read_capped(self.doc, self.reader.resolver(), &SheetRef::Shape(step.shape));
        let rows = read.map(|(listed, _)| listed.fields).unwrap_or_default();
        let said: MasterRows = Rc::new(rows.iter().map(|field| (field.row.clone(), Said::of_field(field))).collect());
        self.masters.insert(key, Rc::clone(&said));
        said
    }

    /// Counts the bytes of `kept` against what a file holds, before the file holds them.
    fn charge(&mut self, kept: &Kept) -> Result<(), Problem> {
        let rows = kept.rows.iter().map(bytes_of).fold(0usize, usize::saturating_add);
        self.held = self.held.saturating_add(kept.documentation.len()).saturating_add(rows);
        if self.held > MAX_FILE_BYTES { Err(Problem::failed(TOO_MUCH)) } else { Ok(()) }
    }
}

/// The rows that a pool's part has when it is dropped, by name.
fn of_part(lane: bool) -> HashMap<String, Said> {
    let (rows, hidden) = rows_of_part(lane);
    rows.iter().enumerate().map(|(place, row)| (row.row.to_owned(), Said::of_table(row, place, hidden.contains(&row.row)))).collect()
}

/// The bytes of the texts of a row.
fn bytes_of(row: &Row) -> usize {
    let texts = [&row.label, &row.kind, &row.value, &row.unit, &row.format, &row.prompt, &row.sort, &row.calendar, &row.language];
    texts.into_iter().flatten().map(|text| text.len()).fold(row.name.len(), usize::saturating_add)
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/io/formats/bpmnfile/write/own/rows/tests.rs"]
mod tests;
