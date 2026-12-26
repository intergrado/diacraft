//! The choices of a process report, and the record of them that a drawing keeps.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, RowKey, SectionKey, SheetRef, WriteOrigin, WriteOutcome};
use serde_json::{Map, Value};

use crate::draw::Problem;
use crate::stencil::Units;

/// The User row of the document's sheet that keeps the record.
const ROW: &str = "DiaCraftProcessDocument";

/// The longest record that is read or written, in bytes.
const MAX_RECORD_BYTES: usize = 64 * 1024;

/// The most characters of a title and of a subtitle.
const MAX_TITLE_CHARS: usize = 500;

/// The most characters of a key that a refusal repeats.
const MAX_SAID_CHARS: usize = 100;

/// The key of a record's version, and the version written. A reader passes over what it does not know, so it reads a later version too.
const VERSION: (&str, u8) = ("v", 1);

const EVERY_KIND: Kinds = Kinds { activities: true, gateways: true, events: true, data: true };

const ORDERS: [(&str, Order); 3] = [("flow", Order::Flow), ("name", Order::Name), ("drawing", Order::Drawing)];

const PAPERS: [(&str, Paper); 2] = [("a4", Paper::A4), ("letter", Paper::Letter)];

/// What a person chose of a process report. A choice that is `None` was not made here: one kept in the drawing counts then, and after it the default.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The title. `None` or blank: the document's title, else the drawing's name.
    pub title: Option<String>,
    /// The second line; an empty one leaves the line out. `None`: the document's subject.
    pub subtitle: Option<String>,
    /// `None`: every foreground page that holds a BPMN element, and when there is none every foreground page.
    pub pages: Option<Pages>,
    /// The kinds of element told, by default all four.
    pub kinds: Option<Kinds>,
    /// The order of the elements of a chapter, by default as the process flows.
    pub order: Option<Order>,
    /// Whether the diagram asks for a landscape page, by default true.
    pub landscape: Option<bool>,
    /// Whether text annotations are told and drawn, by default true.
    pub annotations: Option<bool>,
    /// Whether the pictures are in greys, by default false.
    pub black_and_white: Option<bool>,
    /// Whether a resource that no activity names is told, by default true.
    pub unused_resources: Option<bool>,
    /// Whether the report has a table of contents, by default true.
    pub contents: Option<bool>,
    /// Whether an element's other Shape Data rows are told, by default true.
    pub shape_data: Option<bool>,
    /// The paper of a PDF and of a Word document, by default A4 for a drawing in metric units, else Letter.
    pub paper: Option<Paper>,
}

/// The pages of the drawing a report tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pages {
    /// Every foreground page.
    All,
    /// The pages of these `ID`s, told in the drawing's page order. A background page is told only when it is asked for so.
    These(Vec<u32>),
}

/// The kinds of element a report tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kinds {
    /// Tasks, sub-processes and calls.
    pub activities: bool,
    /// Gateways.
    pub gateways: bool,
    /// Events.
    pub events: bool,
    /// Data objects, data stores and messages that are shapes of their own.
    pub data: bool,
}

/// The order of the elements of a chapter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Order {
    /// As the process flows.
    #[default]
    Flow,
    /// By name, without regard to letter case.
    Name,
    /// As the shapes were added.
    Drawing,
}

/// The paper of a PDF and of a Word document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paper {
    /// 210 by 297 mm.
    A4,
    /// 8.5 by 11 in.
    Letter,
}

/// The choices that say what a report tells, each made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Settled {
    pub(super) kinds: Kinds,
    pub(super) order: Order,
    pub(super) landscape: bool,
    pub(super) annotations: bool,
    pub(super) unused_resources: bool,
    pub(super) contents: bool,
    pub(super) shape_data: bool,
}

impl Options {
    /// The choices `doc` keeps. A record that is too long or no JSON object counts as none. In a good one a key that is not known, a value that its choice does not take and a page
    /// that is gone are passed over.
    pub fn saved(doc: &Document) -> Options {
        let mut saved = Options::default();
        for (choice, value) in record_of(doc) {
            let value = if choice == "pages" { without_gone(doc, value) } else { value };
            // A value that is refused leaves the choice as not made.
            let _ = saved.take(doc, &choice, &value);
        }
        saved
    }

    /// The choices of a call without any on a drawing that keeps none: those that do not hang on what the drawing holds.
    pub fn defaults(doc: &Document) -> Options {
        let paper = if Units::of_drawing(Some(doc)) == Units::Metric { Paper::A4 } else { Paper::Letter };
        Options {
            title: None,
            subtitle: None,
            pages: None,
            kinds: Some(EVERY_KIND),
            order: Some(Order::Flow),
            landscape: Some(true),
            annotations: Some(true),
            black_and_white: Some(false),
            unused_resources: Some(true),
            contents: Some(true),
            shape_data: Some(true),
            paper: Some(paper),
        }
    }

    /// These choices, and those of `under` where none was made here.
    pub fn over(self, under: Options) -> Options {
        Options {
            title: self.title.or(under.title),
            subtitle: self.subtitle.or(under.subtitle),
            pages: self.pages.or(under.pages),
            kinds: self.kinds.or(under.kinds),
            order: self.order.or(under.order),
            landscape: self.landscape.or(under.landscape),
            annotations: self.annotations.or(under.annotations),
            black_and_white: self.black_and_white.or(under.black_and_white),
            unused_resources: self.unused_resources.or(under.unused_resources),
            contents: self.contents.or(under.contents),
            shape_data: self.shape_data.or(under.shape_data),
            paper: self.paper.or(under.paper),
        }
    }

    /// Makes the choice of the key `choice` as `value` says; `null` takes it back. A key that is not known, a value the choice does not take and a page that `doc` lacks are refused in
    /// words and change nothing.
    pub fn take(&mut self, doc: &Document, choice: &str, value: &Value) -> Result<(), Problem> {
        let is_taken = match choice {
            "title" => put(&mut self.title, value, title_of),
            "subtitle" => put(&mut self.subtitle, value, title_of),
            "pages" => put(&mut self.pages, value, |value| pages_of(doc, value)),
            "kinds" => put(&mut self.kinds, value, kinds_of),
            "order" => put(&mut self.order, value, |value| item_of(value, &ORDERS)),
            "landscape" => put(&mut self.landscape, value, Value::as_bool),
            "annotations" => put(&mut self.annotations, value, Value::as_bool),
            "black_and_white" => put(&mut self.black_and_white, value, Value::as_bool),
            "unused_resources" => put(&mut self.unused_resources, value, Value::as_bool),
            "contents" => put(&mut self.contents, value, Value::as_bool),
            "shape_data" => put(&mut self.shape_data, value, Value::as_bool),
            "paper" => put(&mut self.paper, value, |value| item_of(value, &PAPERS)),
            _ => {
                let said: String = choice.chars().take(MAX_SAID_CHARS).collect();
                return Err(Problem::bad(format!("A process document has no choice \"{said}\".")));
            }
        };
        if is_taken { Ok(()) } else { Err(Problem::bad(format!("The choice \"{choice}\" takes {}.", taken_by(choice)))) }
    }

    /// The choices made, by key, as [`Options::take`] reads them.
    pub fn to_json(&self) -> Map<String, Value> {
        let made = [
            ("title", self.title.as_deref().map(Value::from)),
            ("subtitle", self.subtitle.as_deref().map(Value::from)),
            ("pages", self.pages.as_ref().map(pages_json)),
            ("kinds", self.kinds.map(kinds_json)),
            ("order", self.order.map(|order| item_json(order, &ORDERS))),
            ("landscape", self.landscape.map(Value::from)),
            ("annotations", self.annotations.map(Value::from)),
            ("black_and_white", self.black_and_white.map(Value::from)),
            ("unused_resources", self.unused_resources.map(Value::from)),
            ("contents", self.contents.map(Value::from)),
            ("shape_data", self.shape_data.map(Value::from)),
            ("paper", self.paper.map(|paper| item_json(paper, &PAPERS))),
        ];
        made.into_iter().filter_map(|(choice, value)| Some((choice.to_owned(), value?))).collect()
    }

    /// Keeps these choices in `doc` in place of those it keeps, and says whether that changed anything. A record of more than 64 KiB is refused in words.
    pub fn write(&self, doc: &mut Document) -> Result<bool, Problem> {
        if *self == Options::saved(doc) {
            return Ok(false);
        }
        let mut record = self.to_json();
        record.insert(VERSION.0.to_owned(), Value::from(VERSION.1));
        let text = Value::Object(record).to_string();
        if text.len() > MAX_RECORD_BYTES {
            return Err(Problem::bad("The choices take more than 64 KiB, the most a drawing keeps of them."));
        }
        let addr = CellAddr::in_row("User", None, RowKey::name(ROW), "Value");
        let edit = CellEdit::Cell(Cell::text_constant(&text).with_unit("STR"));
        match doc.write_cell(&SheetRef::Document, &addr, edit, WriteOrigin::Drawing) {
            Ok(WriteOutcome::Written) => Ok(true),
            Ok(WriteOutcome::KeptGuarded | WriteOutcome::Skipped) => {
                Err(Problem::failed("The row that keeps the choices of a process document is guarded."))
            }
            Err(e) => Err(Problem::failed(format!("The choices could not be kept in the drawing: {e}"))),
        }
    }

    /// What the report tells, with the default for each choice that was not made.
    pub(super) fn settled(&self) -> Settled {
        Settled {
            kinds: self.kinds.unwrap_or(EVERY_KIND),
            order: self.order.unwrap_or_default(),
            landscape: self.landscape.unwrap_or(true),
            annotations: self.annotations.unwrap_or(true),
            unused_resources: self.unused_resources.unwrap_or(true),
            contents: self.contents.unwrap_or(true),
            shape_data: self.shape_data.unwrap_or(true),
        }
    }
}

/// Puts what `read` finds in `value` in `slot`, and nothing for `null`. Gives whether it did: a value that `read` does not take leaves the slot as it was.
fn put<T>(slot: &mut Option<T>, value: &Value, read: impl FnOnce(&Value) -> Option<T>) -> bool {
    let found = read(value);
    let is_taken = value.is_null() || found.is_some();
    if is_taken {
        *slot = found;
    }
    is_taken
}

/// What the choice `choice` takes, in words.
fn taken_by(choice: &str) -> &'static str {
    match choice {
        "title" | "subtitle" => "a text of at most 500 characters",
        "pages" => "\"all\" or a list of the ids of pages of the drawing",
        "kinds" => "a list of \"activities\", \"gateways\", \"events\" and \"data\"",
        "order" => "\"flow\", \"name\" or \"drawing\"",
        "paper" => "\"a4\" or \"letter\"",
        _ => "true or false",
    }
}

/// The choices of the record that `doc` keeps, by key.
fn record_of(doc: &Document) -> Map<String, Value> {
    let row = doc.sheet.section(&SectionKey::new("User", None)).and_then(|section| section.row(&RowKey::name(ROW))).filter(|row| !row.del);
    let text = row.and_then(|row| row.cells.get("Value")?.value.as_ref()).map(|value| value.text());
    text.filter(|text| text.len() <= MAX_RECORD_BYTES).and_then(|text| serde_json::from_str(text).ok()).unwrap_or_default()
}

/// The list of pages `value` without those that `doc` has no more.
fn without_gone(doc: &Document, value: Value) -> Value {
    match value {
        Value::Array(pages) => Value::Array(pages.into_iter().filter(|page| page_of(doc, page).is_some()).collect()),
        other => other,
    }
}

fn title_of(value: &Value) -> Option<String> {
    value.as_str().filter(|title| title.chars().nth(MAX_TITLE_CHARS).is_none()).map(str::to_owned)
}

fn pages_of(doc: &Document, value: &Value) -> Option<Pages> {
    if value.as_str() == Some("all") {
        return Some(Pages::All);
    }
    let mut pages: Vec<u32> = value.as_array()?.iter().map(|page| page_of(doc, page)).collect::<Option<_>>()?;
    pages.sort_unstable();
    pages.dedup();
    (!pages.is_empty()).then_some(Pages::These(pages))
}

/// The page of `doc` whose `ID` is `value`.
fn page_of(doc: &Document, value: &Value) -> Option<u32> {
    let id = u32::try_from(value.as_u64()?).ok()?;
    doc.pages.iter().any(|page| page.id == id).then_some(id)
}

fn pages_json(pages: &Pages) -> Value {
    match pages {
        Pages::All => Value::from("all"),
        Pages::These(pages) => Value::from(pages.as_slice()),
    }
}

fn kinds_of(value: &Value) -> Option<Kinds> {
    let mut kinds = Kinds { activities: false, gateways: false, events: false, data: false };
    for kind in value.as_array()? {
        match kind.as_str()? {
            "activities" => kinds.activities = true,
            "gateways" => kinds.gateways = true,
            "events" => kinds.events = true,
            "data" => kinds.data = true,
            _ => return None,
        }
    }
    Some(kinds)
}

fn kinds_json(kinds: Kinds) -> Value {
    let told = [("activities", kinds.activities), ("gateways", kinds.gateways), ("events", kinds.events), ("data", kinds.data)];
    told.into_iter().filter(|(_, is_told)| *is_told).map(|(kind, _)| Value::from(kind)).collect()
}

/// The item of `items` whose word is `value`.
fn item_of<T: Copy>(value: &Value, items: &[(&str, T)]) -> Option<T> {
    let word = value.as_str()?;
    items.iter().find(|(name, _)| *name == word).map(|(_, item)| *item)
}

fn item_json<T: PartialEq>(item: T, items: &[(&str, T)]) -> Value {
    items.iter().find(|(_, of)| *of == item).map_or(Value::Null, |(word, _)| Value::from(*word))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process_doc/options/tests.rs"]
mod tests;
