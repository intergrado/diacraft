//! Employee-file selection and relationship validation shared by File > New and Org Chart > Import.
mod columns;
mod preview;
mod watch;

pub use columns::recognized;
pub use preview::Preview;

pub(crate) use columns::{HEADINGS, number_of};

use crate::cmd::ReadHalf;
use crate::draw::{
    self,
    relayout::{org, org_family, org_group},
    shapedata::{self, FieldSpec, Kind},
};
use crate::error::{bad, failed};
use crate::stencil::{
    MasterSpec,
    hooks::{Kind as PositionKind, Look},
};
use crate::{Result, Session};
use diacraft_data::{Cell, Encoding, Format, MAX_INPUT_BYTES, Source, Table, unguarded_in};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::Path;
use watch::Watch;

const ID: &str = "orgchart.import";
/// Each report creates a position and up to one routed connector. Bound the layout and data work.
pub const MAX_EMPLOYEES: usize = 512;
pub(crate) const MAX_PROPERTIES: usize = 32;
pub(crate) const MAX_PAGES: usize = 64;
/// The most characters of the name or the title written into a member of a position whose words are its members' (Compact's).
const MAX_MEMBER_WORDS: usize = 512;
/// The masters of the cards of a chart: the head, a manager with reports and a position with none.
const CARD_MASTERS: [&str; 3] = ["orgchart.executive", "orgchart.manager", "orgchart.position"];

pub struct EmployeeSource {
    pub source: Source,
    /// Detect a changed source between choosing indexed columns and finishing the import.
    pub fingerprint: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mapping {
    pub identifier: usize,
    pub reports_to: usize,
    pub name: usize,
    pub title: Option<usize>,
    #[serde(default)]
    pub properties: Vec<usize>,
    /// The column of the kind of card, `Master_Shape`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub master_shape: Option<usize>,
}

#[derive(Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Disconnected {
    #[default]
    Reject,
    Yes,
    No,
    Cancel,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input<'a> {
    path: &'a str,
    format: Option<&'a str>,
    #[serde(default)]
    choice: usize,
    headers: Option<bool>,
    fingerprint: Option<&'a str>,
    mapping: Option<Mapping>,
    #[serde(default)]
    disconnected: Disconnected,
    page: Option<u32>,
}

/// A workbook text identifier "1" and a numeric 1 are distinct. Only a genuinely empty key is absent.
#[derive(Hash, Eq, PartialEq)]
enum Key<'a> {
    Text(&'a str),
    Number(u64),
    Boolean(bool),
    Date(&'a str),
}

struct Forest {
    /// Source rows in manager-first order, grouped by executive. Unreachable cycles and their descendants are omitted.
    branches: Vec<Vec<usize>>,
    managers: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    missing: usize,
    unreachable: usize,
}

/// What `orgchart.import` read of the employee file: the positions it makes, before the page they go on is looked at.
pub(crate) struct ChartRead {
    mapping: Mapping,
    table: Table,
    forest: Forest,
    /// The page the call names.
    page: Option<u32>,
}

impl EmployeeSource {
    /// Mapping requires distinct employee and supervisor columns, including when a text
    /// file was read as one compound column.
    /// A text file's cells and headings lose the quote an export put before a text a spreadsheet would run; a workbook's are read as they are.
    pub fn table(&self, choice: usize, headers: bool) -> Result<Table> {
        let mut table = self.source.table(choice, headers).map_err(|e| bad(ID, e.to_string()))?;
        if let Some(encoding) = self.source.encoding() {
            unquote(&mut table, encoding);
        }
        if table.headers.len() < 2 {
            return Err(bad(ID, "an employee table needs at least two columns for the employee and supervisor"));
        }
        Ok(table)
    }
}

/// Takes the guard's quote off each heading and each text cell of `table`.
fn unquote(table: &mut Table, encoding: Encoding) {
    for heading in &mut table.headers {
        let plain = unguarded_in(heading, encoding).into_owned();
        *heading = plain;
    }
    for cell in table.rows.iter_mut().flatten() {
        let Cell::Text(text) = cell else { continue };
        let plain = unguarded_in(text, encoding);
        if plain.len() < text.len() {
            *text = plain.into();
        }
    }
}

pub fn open_source(path: &str, format: Option<&str>) -> Result<EmployeeSource> {
    if path.is_empty() || path.len() > 4096 {
        return Err(bad(ID, "choose an employee file with a path of at most 4096 bytes"));
    }
    let path = Path::new(path);
    let extension = format.or_else(|| path.extension().and_then(|v| v.to_str())).unwrap_or_default();
    if extension.len() > 4 {
        return Err(bad(ID, "choose CSV, TSV or XLSX"));
    }
    let format = match extension.to_ascii_lowercase().as_str() {
        "csv" | "txt" => Format::Csv,
        "tsv" => Format::Tsv,
        "xlsx" => Format::Xlsx,
        _ => return Err(bad(ID, "choose CSV, TSV or XLSX, or specify csv or tsv for a text file")),
    };
    let bytes = crate::file::read_file(path, MAX_INPUT_BYTES as u64).map_err(|e| failed(ID, e.to_string()))?;
    let mut hash = DefaultHasher::new();
    bytes.hash(&mut hash);
    Ok(EmployeeSource { source: Source::open(format, &bytes).map_err(|e| bad(ID, e.to_string()))?, fingerprint: format!("{:016x}", hash.finish()) })
}

fn key(cell: &Cell) -> Result<Option<Key<'_>>> {
    Ok(match cell {
        Cell::Blank => None,
        Cell::Text(text) if text.is_empty() => None,
        Cell::Text(text) => Some(Key::Text(text)),
        Cell::Date(text) => Some(Key::Date(text)),
        Cell::Boolean(b) => Some(Key::Boolean(*b)),
        Cell::Number(n) if n.is_finite() => Some(Key::Number(if *n == 0.0 { 0 } else { n.to_bits() })),
        _ => return Err(bad(ID, "an employee or supervisor key contains a cell error")),
    })
}

fn column(row: &[Cell], index: usize) -> Result<&Cell> {
    row.get(index).ok_or_else(|| bad(ID, "a mapped column is outside the selected table"))
}

fn forest(table: &Table, map: &Mapping) -> Result<Forest> {
    if table.rows.is_empty() || table.rows.len() > MAX_EMPLOYEES {
        return Err(bad(ID, format!("select between 1 and {MAX_EMPLOYEES} employee rows")));
    }
    if map.identifier == map.reports_to {
        return Err(bad(ID, "choose different employee and supervisor columns"));
    }
    if map.properties.len() > MAX_PROPERTIES || map.properties.iter().collect::<HashSet<_>>().len() != map.properties.len() {
        return Err(bad(ID, format!("choose at most {MAX_PROPERTIES} distinct Shape Data columns")));
    }
    for column in [map.identifier, map.reports_to, map.name].iter().chain(map.title.iter()).chain(&map.master_shape).chain(&map.properties) {
        if *column >= table.headers.len() {
            return Err(bad(ID, "a mapped column is outside the selected table"));
        }
    }
    let mut ids = HashMap::new();
    for (i, row) in table.rows.iter().enumerate() {
        let cell = column(row, map.identifier)?;
        let id = key(cell)?.ok_or_else(|| bad(ID, format!("employee row {} has an empty identifier", i + 1)))?;
        if let Some(previous) = ids.insert(id, i) {
            return Err(bad(
                ID,
                format!("duplicate employee identifier '{}' in rows {} and {}", crate::error::shown(&cell.display()), previous + 1, i + 1),
            ));
        }
    }
    let mut roots = Vec::new();
    let mut orphan_roots = Vec::new();
    let mut managers = Vec::new();
    let mut children = vec![Vec::new(); table.rows.len()];
    for (i, row) in table.rows.iter().enumerate() {
        let supervisor = key(column(row, map.reports_to)?)?;
        let parent = supervisor.as_ref().and_then(|k| ids.get(k)).copied();
        match (supervisor, parent) {
            (_, Some(p)) => children.get_mut(p).ok_or_else(|| failed(ID, "missing manager row"))?.push(i),
            (None, None) => roots.push(i),
            (Some(_), None) => orphan_roots.push(i),
        }
        managers.push(parent);
    }
    let missing = orphan_roots.len();
    roots.extend(orphan_roots);
    if roots.len() > MAX_PAGES {
        return Err(bad(ID, format!("at most {MAX_PAGES} executive pages can be created")));
    }
    let mut branches = Vec::new();
    let mut reached = 0;
    for root in roots {
        let mut branch = Vec::new();
        let mut queue = VecDeque::from([root]);
        while let Some(i) = queue.pop_front() {
            branch.push(i);
            queue.extend(children.get(i).into_iter().flatten().copied());
        }
        reached += branch.len();
        branches.push(branch);
    }
    Ok(Forest { branches, managers, children, missing, unreachable: table.rows.len() - reached })
}

/// Check duplicate keys before pagination and describe exactly what choosing Yes will place.
pub fn preview(table: &Table, map: &Mapping) -> Result<Preview> {
    let f = forest(table, map)?;
    Ok(Preview { employees: table.rows.len() - f.unreachable, pages: f.branches.len(), missing: f.missing, unreachable: f.unreachable })
}

fn cell_field(cell: &Cell) -> Result<FieldSpec> {
    let kind = match cell {
        Cell::Number(_) => Kind::Number,
        Cell::Boolean(_) => Kind::Boolean,
        Cell::Date(_) => Kind::Date,
        Cell::Error(_) => return Err(bad(ID, "a selected employee field contains a cell error")),
        _ => Kind::String,
    };
    Ok(FieldSpec { kind: Some(kind), value: Some(cell.display().into_owned()), ..Default::default() })
}

/// Makes each field of `fields` that names a row the card at `at` lacks a new row of that name: a Compact card comes with no Shape Data.
fn add_missing_rows(doc: &diacraft_doc::Document, at: &diacraft_doc::ShapeRef, fields: &mut [FieldSpec]) -> Result<()> {
    let held = shapedata::read_at(doc, at).map_err(|e| e.into_engine(ID))?.fields;
    for field in fields {
        if field.row.as_ref().is_some_and(|row| !held.iter().any(|one| one.row == *row)) {
            field.name = field.row.take();
        }
    }
    Ok(())
}

/// Writes the row `i` of `table` to the card `id`: its Shape Data, its identifier and the words it shows. → how many of its values were longer than a value holds and were cut.
fn write_fields(doc: &mut diacraft_doc::Document, page: u32, id: u32, table: &Table, map: &Mapping, i: usize) -> Result<usize> {
    let row = table.rows.get(i).ok_or_else(|| failed(ID, "missing employee row"))?;
    let mut fields = Vec::new();
    // The place in `fields` of the field the identifier's column is written to, when it is one of them.
    let mut identifier_at = None;
    let shared_display = map.title == Some(map.name);
    let heading = |n: usize| -> Result<String> {
        let name = table.headers.get(n).ok_or_else(|| bad(ID, "missing field heading"))?;
        Ok(if name.is_empty() { format!("Column {}", n + 1) } else { name.clone() })
    };
    for (label, index) in [("Name", Some(map.name)), ("Title", map.title)] {
        if label == "Title" && shared_display {
            continue;
        }
        let mut field = match index {
            Some(n) => cell_field(column(row, n)?)?,
            None => cell_field(&Cell::Blank)?,
        };
        field.row = Some(label.to_owned());
        let selected = index.filter(|n| map.properties.contains(n));
        field.invisible = Some(selected.is_none());
        field.label = selected.map(heading).transpose()?;
        if index == Some(map.identifier) {
            identifier_at.get_or_insert(fields.len());
        }
        fields.push(field);
    }
    for &n in &map.properties {
        if n == map.name || Some(n) == map.title {
            continue;
        }
        let mut field = cell_field(column(row, n)?)?;
        field.label = Some(heading(n)?);
        if n == map.identifier {
            identifier_at.get_or_insert(fields.len());
        }
        fields.push(field);
    }
    let at = org_group::position_of(doc, page, id).map_err(|e| e.into_engine(ID))?.at;
    add_missing_rows(doc, &at, &mut fields)?;
    // The fields and words are written and not worked out: the import settles each page once, when every card and link is on it.
    let applied = shapedata::apply_at(doc, &at, &fields, true, false).map_err(|e| e.into_engine(ID))?;
    // The identifier reads the Shape Data row that holds its column, when one does, else it holds the text.
    let identifier = column(row, map.identifier)?.display();
    let from = identifier_at.and_then(|i: usize| applied.rows.get(i)).map_or(org::Identifier::Text(&identifier), |name| org::Identifier::Field(name));
    org::write_identifier(doc, &at, &from).map_err(|e| e.into_engine(ID))?;
    if shared_display {
        shared_title(doc, page, id)?;
    }
    write_member_words(doc, page, id, row, map)?;
    Ok(applied.cut_values)
}

/// The shared display (one column for the name and the title): the title's field, found by its formula in the title's home (the group, a member at any depth, or
/// the single shape), shows the name, read where the title was read from (`Prop.Name`, or `Sheet.<group>!Prop.Name` for a member). A home with no title field is left.
fn shared_title(doc: &mut diacraft_doc::Document, page: u32, id: u32) -> Result<()> {
    let position = org_group::position_of(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let home = org_group::text_homes(doc, &position.at).title.at;
    let Some((ix, formula)) = org_group::field_row(doc, &home, org_group::Role::Title) else { return Ok(()) };
    // The sheet the title's field read, kept: `Sheet.7!` for a member's tie to its group.
    let sheet = formula.trim().trim_start_matches('=').split_once('!').map(|(sheet, _)| format!("{}!", sheet.trim())).unwrap_or_default();
    let cell = diacraft_doc::CellAddr::in_row("Field", None, diacraft_doc::RowKey::Ix(ix), "Value");
    let shows = diacraft_doc::CellEdit::Cell(diacraft_doc::Cell::with_formula(&format!("{sheet}Prop.Name"), None));
    draw::write_cells(doc, vec![(diacraft_doc::SheetRef::Shape(home), cell, shows)]).map_err(|e| e.into_engine(ID))
}

/// A home of a position's word that is a member and holds no field of that data row (Compact's `name` and `title` members, which hold no
/// data) is given the word as its text, beside the group's Shape Data; a home that shows its word by a field (the group's title, Belt's nested name) follows the data and gets
/// nothing here, nor does the position's own text. A text longer than [`MAX_MEMBER_WORDS`] characters is refused in words.
fn write_member_words(doc: &mut diacraft_doc::Document, page: u32, id: u32, row: &[Cell], map: &Mapping) -> Result<()> {
    let position = org_group::position_of(doc, page, id).map_err(|e| e.into_engine(ID))?;
    let homes = org_group::text_homes(doc, &position.at);
    for (role, home) in homes.members(&position.at) {
        let index = match role {
            org_group::Role::Name => Some(map.name),
            org_group::Role::Title => map.title,
        };
        let (false, Some(n)) = (home.field, index) else { continue };
        let home = home.at.clone();
        let words = column(row, n)?.display();
        if words.chars().nth(MAX_MEMBER_WORDS).is_some() {
            return Err(bad(ID, format!("a name or a title of position {id} is longer than the {MAX_MEMBER_WORDS} characters its card holds")));
        }
        let member = doc.shape(&home).map(|s| s.id).ok_or_else(|| failed(ID, "a member of the position went away"))?;
        draw::text_edit::write_text(doc, page, member, &words).map_err(|e| e.into_engine(ID))?;
    }
    Ok(())
}

/// The cards and lines made on each page of `made` take its theme, or keep their own look.
fn theme_made(doc: &mut diacraft_doc::Document, made: &[(u32, u32)], follow: bool) -> Result<()> {
    made.iter().try_for_each(|&(page, floor)| crate::theme::new_shapes_above(doc, page, floor, follow).map_err(|e| e.into_engine(ID)))
}

/// Imports the chart of the employee file `params` names. The file is read here, or was read beside the session before the command ran ([`FileWork`](crate::FileWork)).
pub(crate) fn import(s: &mut Session, params: &Value) -> Result<Value> {
    Watch::new(s).reading();
    let read = match s.data_files_mut().take_held(ID, params) {
        Some(ReadHalf::Chart(read)) => read?,
        _ => read_chart(params)?,
    };
    let Some(ChartRead { mapping, table, forest, page }) = read else {
        return Ok(json!({"cancelled":true,"positions":0,"links":0}));
    };
    let doc = s.document().ok_or_else(|| failed(ID, "no drawing open"))?;
    let base = page.or_else(|| doc.first_foreground_page().map(|p| p.id)).ok_or_else(|| bad(ID, "no foreground page"))?;
    let first = doc.page(base).filter(|p| !p.background).ok_or_else(|| bad(ID, "choose a foreground page"))?;
    let reuse = first.shapes.is_empty();
    place_chart(s, base, reuse, &mapping, &table, &forest)
}

/// The half of `orgchart.import` that reads the file. It needs nothing of the session. `None` when the call says not to import a file with disconnected employees.
pub(crate) fn read_chart(params: &Value) -> Result<Option<ChartRead>> {
    // Files travel through the bounded reader. Only a path, choices and column indices belong here.
    const PARAM_BYTES: usize = 64 * 1024;
    if crate::journal::entry_bytes(ID, params, PARAM_BYTES) > PARAM_BYTES {
        return Err(bad(ID, "employee mapping parameters exceed 64 KiB"));
    }
    if params.get("mapping").and_then(|m| m.get("properties")).and_then(Value::as_array).is_some_and(|a| a.len() > MAX_PROPERTIES) {
        return Err(bad(ID, format!("choose at most {MAX_PROPERTIES} Shape Data columns")));
    }
    let input: Input<'_> = Input::deserialize(params).map_err(|e| bad(ID, crate::error::shown(&e.to_string())))?;
    let source = open_source(input.path, input.format)?;
    if input.fingerprint.is_some_and(|f| f != source.fingerprint) {
        return Err(bad(ID, "the employee file changed; select it again and check the mapped fields"));
    }
    let table = source.table(input.choice, input.headers.unwrap_or(true))?;
    let mapping = match input.mapping {
        Some(mapping) => mapping,
        None => recognized(&table.headers).ok_or_else(|| {
            bad(ID, "give `mapping`: a file is read without one only when it has the headings `Unique_ID`, `Reports_To` and `Name`")
        })?,
    };
    let forest = forest(&table, &mapping)?;
    let incomplete = forest.missing != 0 || forest.unreachable != 0;
    if incomplete {
        match input.disconnected {
            Disconnected::Reject => {
                return Err(bad(
                    ID,
                    format!(
                        "{} missing supervisor keys and {} employees outside rooted branches; choose a disconnected action",
                        forest.missing, forest.unreachable
                    ),
                ));
            }
            Disconnected::No | Disconnected::Cancel => return Ok(None),
            Disconnected::Yes => {}
        }
    }
    if forest.branches.is_empty() {
        return Err(bad(ID, "no executive or branch can be placed"));
    }
    Ok(Some(ChartRead { mapping, table, forest, page: input.page }))
}

/// The family of the chart an import that starts on the page `base` adds to, as a drop finds it; `None` for a page past what the chart reads.
fn chart_look(doc: &diacraft_doc::Document, base: u32) -> Option<crate::stencil::hooks::Look> {
    org::positions(doc, base).ok().map(|positions| org_family::chart_family(doc, base, &positions))
}

/// The master a card of `role` is made of in a chart of the family `look`.
fn card_master(role: &str, look: Option<crate::stencil::hooks::Look>) -> Option<&'static crate::stencil::MasterSpec> {
    let master = crate::stencil::find_master(role)?;
    Some(look.and_then(|look| org_family::in_family(master, look)).unwrap_or(master))
}

/// The stencils whose files `orgchart.import` onto the page `page` (the first foreground page when `None`) needs: those of the cards of the page's chart family. In the browser the window waits
/// for them before it runs the import; the desktop, the command line and MCP read the files inside the command. Empty for a drawing with no page to import into.
pub fn needs(doc: &diacraft_doc::Document, page: Option<u32>) -> Vec<&'static str> {
    let Some(base) = page.or_else(|| doc.first_foreground_page().map(|p| p.id)) else { return Vec::new() };
    let look = chart_look(doc, base);
    let mut found: Vec<&'static str> = Vec::new();
    // A file may name any of the positions in `Master_Shape`.
    for master in PositionKind::POSITIONS.iter().filter_map(|&kind| card_master(&master_id(kind), look)) {
        for stencil in crate::stencil::store::files_of_master(master.id) {
            if !found.contains(&stencil) {
                found.push(stencil);
            }
        }
    }
    found
}

fn place_chart(s: &mut Session, base: u32, reuse: bool, mapping: &Mapping, table: &Table, forest: &Forest) -> Result<Value> {
    // add_page assigns consecutive IDs above the drawing’s highest page. Those pages can
    // have high-water marks from an earlier import which was undone.
    let highest = s.document().and_then(|doc| doc.pages.iter().map(|p| p.id).max()).unwrap_or(0);
    let mut floors = HashMap::from([(base, s.id_floor(base))]);
    for offset in 1..=forest.branches.len() {
        if let Some(id) = u32::try_from(offset).ok().and_then(|n| highest.checked_add(n)) {
            floors.insert(id, s.id_floor(id));
        }
    }
    let watch = Watch::new(s);
    let follow = s.apply_theme_to_new_shapes();
    // The employees who have a place in the chart.
    let total = table.rows.len() - forest.unreachable;
    let (answer, marks) = s.edit("Import Organization Chart", |doc| {
        // Each page that takes cards, with the highest `ID` it had before they were made.
        let mut made = Vec::new();
        let previous_pages = (!reuse || forest.branches.len() > 1).then(|| doc.clone());
        let mut pages = Vec::new();
        let mut marks = Vec::new();
        let mut rows = Vec::new();
        let (mut links, mut cut) = (0, 0_usize);
        // The positions are of the chart family of the page the import starts on, the rule of a drop (its pages are one chart); a page past what the chart reads
        // keeps the masters asked for.
        let family = chart_look(doc, base);
        for (b, branch) in forest.branches.iter().enumerate() {
            // A Stop asked for begins no further page.
            if watch.stops_after(rows.len()) {
                break;
            }
            let page = if b == 0 && reuse {
                base
            } else {
                let id = doc.add_page(None).map_err(|e| crate::cmd::from_doc(ID, e))?;
                draw::copy_setup(doc, base, id).map_err(|e| e.into_engine(ID))?;
                id
            };
            pages.push(page);
            made.push((page, crate::theme::shapes_floor(doc, page)));
            // Nothing is worked out until every card and link is on the page: the page is settled once for them all.
            let start = doc.clone();
            let mut floor = floors.get(&page).copied().unwrap_or(0);
            let mut shape_ids = HashMap::new();
            for &i in branch {
                watch.still_wanted()?;
                if watch.stops_after(rows.len()) {
                    break;
                }
                watch.placing(rows.len(), total, shape_ids.is_empty());
                let parent = forest.managers.get(i).copied().flatten();
                let master = position_master(forest, i, family, kind_of_row(table, mapping, i))?;
                let k = draw::units_per_inch(doc, page);
                // Each card has a place of its own, further along than the one before it: the layout reads the order of a manager's reports from their places.
                let n = f64::from(u32::try_from(shape_ids.len()).unwrap_or(u32::MAX));
                let place = (4.0 * k + n, 5.0 * k - n);
                let pos = draw::drop_shape_following(doc, page, master, place, floor, draw::Follow::Unsettled).map_err(|e| e.into_engine(ID))?;
                floor = pos.id;
                cut = cut.saturating_add(write_fields(doc, page, pos.id, table, mapping, i)?);
                if let Some(p) = parent {
                    // A link of a new position replaces none and closes no loop, so the chart is not read for it (`org::link` reads it).
                    let manager = shape_ids.get(&p).copied().ok_or_else(|| failed(ID, "missing manager position"))?;
                    let (from, to) = draw::facing_ends(doc, page, manager, pos.id).map_err(|e| e.into_engine(ID))?;
                    floor = draw::attach_connector_above(doc, page, &from, &to, floor).map_err(|e| e.into_engine(ID))?.id;
                    links += 1;
                }
                shape_ids.insert(i, pos.id);
                rows.push(json!({"row":i,"page":page,"id":pos.id}));
                crate::fault::position_placed();
            }
            watch.laying_out(b + 1, forest.branches.len())?;
            // A card that is to keep its own look says so before it is worked out: a face worked out from the theme would stay on it, for with no theme nothing answers in its place. One that
            // follows the theme is linked at the end, with the cards of every page.
            if !follow {
                theme_made(doc, made.get(b..).unwrap_or_default(), follow)?;
            }
            draw::settle(doc, &start, page, &[], &[]).map_err(|e| e.into_engine(ID))?;
            org::lay_out(doc, page, &org::ChartRequest { layout: Some(org::ChartLayout::TopToBottom), spacing: None })
                .map_err(|e| e.into_engine(ID))?;
            marks.push((page, floor));
        }
        if let Some(before) = previous_pages {
            draw::settle_pages(doc, &before).map_err(|e| e.into_engine(ID))?;
            draw::fields::refresh_all_after_edit(doc, &draw::fields::Env::none());
        }
        theme_made(doc, &made, follow)?;
        // The names of a list state no language: each new card gets that of its letters.
        crate::draw::give_letter_languages(doc, |page, id| made.iter().any(|&(of, floor)| of == page && id > floor));
        Ok((answer_of(&rows, links, &pages, forest.unreachable, total, cut), marks))
    })?;
    for (page, id) in marks {
        s.note_id(page, id);
    }
    s.stencils_mut().open_builtin("orgchart").ok_or_else(|| failed(ID, "organization chart stencil is unavailable"))?;
    Ok(answer)
}

/// The answer of the import: the positions and links made, the employees with no place in the chart and, when Stop ended it early, those it left out of `total`. A note says how many
/// values were `cut`.
fn answer_of(rows: &[Value], links: usize, pages: &[u32], omitted: usize, total: usize, cut: usize) -> Value {
    let mut answer = json!({"positions":rows.len(),"links":links,"pages":pages,"rows":rows,"omitted":omitted});
    let left_out = total.saturating_sub(rows.len());
    if left_out > 0 {
        answer["stopped"] = json!(true);
        answer["left_out"] = json!(left_out);
    }
    if cut > 0 {
        answer["notes"] = json!([shapedata::values_cut_note(cut)]);
    }
    answer
}

/// The kind that row `i`'s `Master_Shape` names, when the file has the column and the number is known.
fn kind_of_row(table: &Table, map: &Mapping, i: usize) -> Option<PositionKind> {
    columns::kind_of(table.rows.get(i)?.get(map.master_shape?)?)
}

/// The id of the master of the position of `kind`.
fn master_id(kind: PositionKind) -> String {
    format!("orgchart.{}", kind.key())
}

/// The master of the position of row `i`: the one `named`, else by its place (an executive has no manager, a manager has reports). It is of the family
/// of the drawing's chart, where it has one.
fn position_master(forest: &Forest, i: usize, family: Option<Look>, named: Option<PositionKind>) -> Result<&'static MasterSpec> {
    let [executive, manager, position] = CARD_MASTERS;
    let named = named.map(master_id);
    let role = if let Some(named) = named.as_deref() {
        named
    } else if forest.managers.get(i).copied().flatten().is_none() {
        executive
    } else if forest.children.get(i).is_some_and(|v| !v.is_empty()) {
        manager
    } else {
        position
    };
    card_master(role, family).ok_or_else(|| failed(ID, "organization position master is unavailable"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/import/org_import/tests.rs"]
mod tests;
