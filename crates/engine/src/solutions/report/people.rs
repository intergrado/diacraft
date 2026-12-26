//! The people of an org chart written as a workbook or a CSV table that `orgchart.import` reads back ( `docs/commands/diagrams.md`, "Exporting the people").
//!
//! The drawing is read twice. The first pass gathers, page by page, the chart, the order of its records, the identifiers the positions keep and the columns of
//! the Shape Data they show; the second writes the records, so that no value is held twice. One [`Resolver`] reads every position, a position is looked up by
//! the chart's own map. `person.rs` reads the fields of one position and `file.rs` makes the file.

mod file;
mod form;
mod person;

use std::collections::{HashMap, HashSet};

use diacraft_data::{Error as DataError, MAX_BOOK_CELLS, MAX_COLUMNS};
use diacraft_doc::{Document, Page, Resolver};

use super::export::{Limits, Scope};
use crate::draw::Problem;
use crate::draw::relayout::MAX_NODES;
use crate::draw::relayout::org::{self, Chart, Position};
use crate::org_import::{HEADINGS, MAX_EMPLOYEES, MAX_PAGES, MAX_PROPERTIES, Mapping, number_of, recognized};

use file::Sink;
pub(crate) use form::Form;
use person::{Key, Person};

/// The most columns of Shape Data a file holds beside [`HEADINGS`].
const MAX_DATA_COLUMNS: usize = MAX_COLUMNS - HEADINGS.len();
/// The most columns told apart while gathering, past which the rest are only counted.
const MAX_GATHERED: usize = 4 * MAX_DATA_COLUMNS;
/// The most left-out columns a note names, and the longest a name in it is.
const NAMED_LEFT_OUT: usize = 5;
const NAME_IN_NOTE: usize = 40;

/// The columns as the first pass meets them: the shown fields' and then the hidden fields', each in the order of first appearance.
#[derive(Default)]
struct Columns {
    shown: Vec<Key>,
    hidden: Vec<Key>,
    seen_shown: HashSet<Key>,
    seen_hidden: HashSet<Key>,
}

/// What an export of the people made.
#[derive(Debug)]
pub(crate) struct People {
    /// The file: empty when there is no position.
    pub bytes: Vec<u8>,
    /// The pages read.
    pub pages: usize,
    /// The records written, the heading not counted.
    pub positions: usize,
    /// The headings.
    pub columns: Vec<String>,
    /// The choice of columns with which `orgchart.import` reads the file back.
    pub mapping: Mapping,
    /// Whether a cap stopped the export.
    pub cut: bool,
    pub notes: Vec<String>,
}

/// What the first pass found of one page.
struct PageChart {
    chart: Chart,
    /// The places of the chart's positions, in the order of the records.
    order: Vec<usize>,
}

/// What the first pass gathered.
#[derive(Default)]
struct Gathered {
    pages: Vec<PageChart>,
    columns: Columns,
    /// Every identifier a position keeps, so that a made one never takes one.
    own: HashSet<String>,
    /// Positions that report to more than one, and positions in a loop or under one.
    second_managers: usize,
    in_loops: usize,
    hidden_fields: usize,
    unread_fields: usize,
}

impl Columns {
    fn add(&mut self, key: &Key, hidden: bool) {
        let (list, seen) = if hidden { (&mut self.hidden, &mut self.seen_hidden) } else { (&mut self.shown, &mut self.seen_shown) };
        if seen.len() < MAX_GATHERED && !seen.contains(key) {
            seen.insert(key.clone());
            list.push(key.clone());
        }
    }

    /// The columns of the file: the shown ones, then those only hidden fields have.
    fn ordered(&self) -> Vec<Key> {
        let hidden = self.hidden.iter().filter(|k| !self.seen_shown.contains(*k));
        self.shown.iter().chain(hidden).cloned().collect()
    }
}

/// The people of the pages `scope` reads, as a file of the form `form`. With `hidden` the hidden fields are written too, in columns after the shown ones.
pub(crate) fn people(doc: &Document, scope: Scope, form: Form, hidden: bool, limits: Limits) -> Result<People, Problem> {
    let pages = pages_of(doc, scope)?;
    let res = Resolver::new(doc);
    let gathered = gather(doc, &res, &pages, hidden)?;
    let mut keys = gathered.columns.ordered();
    let left_out: Vec<Key> = keys.split_off(keys.len().min(MAX_DATA_COLUMNS));
    let columns: Vec<String> = HEADINGS.iter().map(|h| (*h).to_owned()).chain(keys.iter().map(heading)).collect();
    let mapping = recognized(&columns).ok_or_else(|| Problem::failed("the headings of the file are not those an import reads"))?;
    let mut out = People { bytes: Vec::new(), pages: pages.len(), positions: 0, columns, mapping, cut: false, notes: Vec::new() };
    write(doc, &res, &gathered, &keys, form, hidden, limits, &mut out)?;
    notes(&gathered, &left_out, &mut out);
    Ok(out)
}

/// The pages `scope` reads: the one named, or every page that is not a background, in the drawing's order.
fn pages_of(doc: &Document, scope: Scope) -> Result<Vec<&Page>, Problem> {
    match scope {
        Scope::Page(id) => Ok(vec![doc.page(id).ok_or_else(|| Problem::bad(format!("there is no page {id}")))?]),
        Scope::AllPages => Ok(doc.pages.iter().filter(|p| !p.background).map(|p| &**p).collect()),
    }
}

/// The heading of a column: its label, with ` 2`, ` 3`... for the second and later field of that label of a position.
fn heading((label, nth): &Key) -> String {
    if *nth == 0 { label.clone() } else { format!("{label} {}", nth.saturating_add(1)) }
}

/// The first pass: the chart and order of each page, the identifiers kept and the columns.
fn gather(doc: &Document, res: &Resolver<'_>, pages: &[&Page], hidden: bool) -> Result<Gathered, Problem> {
    let mut found = Gathered::default();
    for page in pages {
        let chart = org::chart(doc, page.id)?;
        if chart.positions.len() > MAX_NODES {
            return Err(Problem::failed(format!(
                "page {} has {} positions, more than the {MAX_NODES} an export reads: split the chart over pages",
                page.id,
                chart.positions.len()
            )));
        }
        let order = org::listed_order(doc, page.id, &chart)?;
        for position in order.iter().filter_map(|&i| chart.positions.get(i)) {
            if let Some(own) = org::identifier_of(res, &position.at) {
                found.own.insert(own);
            }
            gather_fields(&mut found, &person::read(doc, res, &position.at)?, hidden);
        }
        found.second_managers = found.second_managers.saturating_add(second_managers(&chart));
        found.in_loops = found.in_loops.saturating_add(chart.in_loops());
        found.pages.push(PageChart { chart, order });
    }
    Ok(found)
}

/// Adds the columns of one person, and counts what is left out of it.
fn gather_fields(found: &mut Gathered, person: &Person, hidden: bool) {
    found.unread_fields = found.unread_fields.saturating_add(person.unread);
    if !hidden {
        found.hidden_fields = found.hidden_fields.saturating_add(person.card.iter().flatten().filter(|(_, invisible)| *invisible).count());
    }
    for (key, _, invisible) in &person.fields {
        if *invisible && !hidden {
            found.hidden_fields = found.hidden_fields.saturating_add(1);
        } else {
            found.columns.add(key, *invisible);
        }
    }
}

/// How many positions of `chart` more than one other position reports-to link reaches.
fn second_managers(chart: &Chart) -> usize {
    let mut first: HashMap<u32, u32> = HashMap::new();
    let mut second: HashSet<u32> = HashSet::new();
    for link in &chart.links {
        if *first.entry(link.report).or_insert(link.manager) != link.manager {
            second.insert(link.report);
        }
    }
    second.len()
}

/// The identifier of each position of a page, by its `ID`: the one it keeps, unless an earlier record has it, else `ID` and the next
/// number after `last` that nobody has.
fn identifiers(res: &Resolver<'_>, page: &PageChart, own: &HashSet<String>, used: &mut HashSet<String>, last: &mut u64) -> HashMap<u32, String> {
    let mut out = HashMap::new();
    for position in page.order.iter().filter_map(|&i| page.chart.positions.get(i)) {
        let kept = org::identifier_of(res, &position.at).filter(|k| !used.contains(k));
        let id = kept.unwrap_or_else(|| made_identifier(own, used, last));
        used.insert(id.clone());
        out.insert(position.id, id);
    }
    out
}

fn made_identifier(own: &HashSet<String>, used: &HashSet<String>, last: &mut u64) -> String {
    // Ends: each pass finds another taken identifier, and the two sets are finite.
    loop {
        *last = last.saturating_add(1);
        let id = format!("ID{last}");
        if !own.contains(&id) && !used.contains(&id) {
            return id;
        }
    }
}

/// Whether a record was written, or a cap stopped the export.
fn record(sink: &mut Sink, fields: &[String], limits: Limits, out: &mut People) -> Result<bool, Problem> {
    if out.positions >= limits.records {
        out.cut = true;
        out.notes.push(format!(
            crate::said!("The drawing has more than {max} positions: the file holds the first {first}."),
            max = limits.records,
            first = limits.records
        ));
        return Ok(false);
    }
    match sink.record(fields) {
        Ok(()) => {
            out.positions = out.positions.saturating_add(1);
            Ok(true)
        }
        Err(DataError::Limit("file bytes")) => {
            out.cut = true;
            out.notes.push(format!(
                crate::said!("The file reached its limit of {max} MiB: it holds the positions before that."),
                max = limits.bytes >> 20
            ));
            Ok(false)
        }
        Err(e) => Err(Problem::failed(format!("the file could not be made: {e}"))),
    }
}

/// The number of the kind of card of a position, when it is known.
fn kind_number(position: &Position) -> String {
    number_of(&position.kind).map_or_else(String::new, |number| number.to_string())
}

/// The record of a position: the identifier, the card's six fields, the manager's identifier, the kind of card, then the other fields in their columns.
fn fields_of(person: Person, identity: [String; 3], column: &HashMap<&Key, usize>, width: usize, hidden: bool) -> Vec<String> {
    let [id, manager, kind] = identity;
    let card = person.card.into_iter().map(|c| c.filter(|(_, invisible)| hidden || !invisible).map_or_else(String::new, |(shown, _)| shown));
    let mut fields: Vec<String> = std::iter::once(id).chain(card).chain([manager, kind]).collect();
    fields.resize(width, String::new());
    for (key, shown, invisible) in person.fields {
        if (hidden || !invisible)
            && let Some(slot) = column.get(&key).and_then(|&i| fields.get_mut(i))
        {
            *slot = shown;
        }
    }
    fields
}

/// The second pass: the heading and a record for each position, page by page.
#[expect(clippy::too_many_arguments, reason = "the two passes share one set of readings and the answer they fill")]
fn write(
    doc: &Document,
    res: &Resolver<'_>,
    gathered: &Gathered,
    keys: &[Key],
    form: Form,
    hidden: bool,
    limits: Limits,
    out: &mut People,
) -> Result<(), Problem> {
    let failed = |e: DataError| Problem::failed(format!("the file could not be made: {e}"));
    let mut sink = Sink::new(form, &out.columns, limits.bytes).map_err(failed)?;
    // A workbook holds a bounded number of cells, the heading's among them.
    let cells = (MAX_BOOK_CELLS / out.columns.len().max(1)).saturating_sub(1);
    let limits = if form == Form::Xlsx { Limits { records: limits.records.min(cells), ..limits } } else { limits };
    let column: HashMap<&Key, usize> = keys.iter().enumerate().map(|(i, k)| (k, HEADINGS.len().saturating_add(i))).collect();
    let mut used = HashSet::new();
    let mut last = 0;
    let mut without_manager = 0_usize;
    'pages: for page in &gathered.pages {
        let ids = identifiers(res, page, &gathered.own, &mut used, &mut last);
        for position in page.order.iter().filter_map(|&i| page.chart.positions.get(i)) {
            let person = person::read(doc, res, &position.at)?;
            let manager = page.chart.manager_and_reports(position.id).0.and_then(|m| ids.get(&m));
            let identity = [ids.get(&position.id).cloned().unwrap_or_default(), manager.cloned().unwrap_or_default(), kind_number(position)];
            let fields = fields_of(person, identity, &column, out.columns.len(), hidden);
            if !record(&mut sink, &fields, limits, out)? {
                break 'pages;
            }
            without_manager = without_manager.saturating_add(usize::from(manager.is_none()));
        }
    }
    let written = sink.finish().map_err(failed)?;
    writer_notes(written.guarded, written.cut, out);
    import_notes(out, without_manager, gathered.in_loops);
    if out.positions > 0 {
        out.bytes = written.bytes;
    }
    Ok(())
}

/// What the writer did to the fields.
fn writer_notes(guarded: usize, cut: usize, out: &mut People) {
    if guarded > 0 {
        out.notes.push(crate::counted!(
            guarded,
            "{n} field was given a quote, so that a spreadsheet shows the text and does not run it: an import takes it off.",
            "{n} fields were given a quote, so that a spreadsheet shows the text and does not run it: an import takes it off.",
        ));
    }
    if cut > 0 {
        out.notes.push(crate::counted!(
            cut,
            "{n} field was longer than {max} characters and cut.",
            "{n} fields were longer than {max} characters and cut.",
            max = diacraft_data::MAX_FIELD_CHARS
        ));
    }
}

/// Why `orgchart.import` would refuse the file.
fn import_notes(out: &mut People, without_manager: usize, in_loops: usize) {
    if out.positions > MAX_EMPLOYEES {
        out.notes.push(format!(
            crate::said!("The file holds {positions} people: an import takes at most {max}."),
            positions = out.positions,
            max = MAX_EMPLOYEES
        ));
    }
    if without_manager > MAX_PAGES {
        out.notes.push(format!(
            crate::said!("{without_manager} people have no manager: an import takes at most {max}."),
            without_manager = without_manager,
            max = MAX_PAGES
        ));
    }
    if in_loops > 0 {
        out.notes.push(crate::counted!(
            in_loops,
            "{n} person is in a loop of reporting lines, or under one: an import cannot place them.",
            "{n} people are in a loop of reporting lines, or under one: an import cannot place them.",
        ));
    }
}

/// What is left out of the file or of its mapping.
fn notes(gathered: &Gathered, left_out: &[Key], out: &mut People) {
    if !left_out.is_empty() {
        let names: Vec<String> = left_out.iter().take(NAMED_LEFT_OUT).map(|k| heading(k).chars().take(NAME_IN_NOTE).collect()).collect();
        let list = names.join(", ");
        out.notes.push(if left_out.len() > names.len() {
            format!(crate::said!("The file holds at most {max} fields of data: left out are {list} and more."), max = MAX_DATA_COLUMNS, list = list)
        } else {
            format!(crate::said!("The file holds at most {max} fields of data: left out are {list}."), max = MAX_DATA_COLUMNS, list = list)
        });
    }
    // The identifier, the manager and the kind of card are not Shape Data.
    let beyond = out.columns.len().saturating_sub(3).saturating_sub(MAX_PROPERTIES);
    if beyond > 0 {
        out.notes.push(format!("An import takes at most {MAX_PROPERTIES} columns of data: {beyond} later columns of the file are not in `mapping`."));
    }
    if gathered.second_managers > 0 {
        let n = gathered.second_managers;
        out.notes.push(crate::counted!(
            n,
            "{n} person has a second manager, which a table cannot hold: it was left out.",
            "{n} people have a second manager, which a table cannot hold: it was left out.",
        ));
    }
    if gathered.hidden_fields > 0 {
        let n = gathered.hidden_fields;
        out.notes.push(crate::counted!(n, "{n} hidden Shape Data field was left out.", "{n} hidden Shape Data fields were left out."));
    }
    if gathered.unread_fields > 0 {
        out.notes.push(crate::counted!(
            gathered.unread_fields,
            "{n} fields past the most a shape holds were not read.",
            "{n} fields past the most a shape holds were not read.",
        ));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/report/people/tests.rs"]
mod tests;
