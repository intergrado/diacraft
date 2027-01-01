//! DiaCraft's own Shape Data of a BPMN file, which its extension holds, back on the shapes and the pages of the drawing.
//!
//! What a person added to a shape, and what BPMN has no place for, comes back as it was. A row that says what kind of thing a shape is must not undo what another program changed since: the
//! file's own elements are asked first, and such a row is taken only where they leave open what it says. A row goes on when `shapedata.define` would take it, and nothing in a file reaches
//! anything but Shape Data: no other section, and no formula.

use std::sync::Arc;

use diacraft_bpmn::model::{DataRole, Form, Gateway, Kind, Label, Leaves, Node, Page, Position, Row, Task, Trigger};
use diacraft_doc::{Cell, CellAddr, Document, Owner, ShapeRef, Sheet, SheetRef};

use super::rows::TRIGGER;
use crate::draw::shapedata::{Carried, Kind as FieldKind, cells_of};
use crate::draw::{page_mut, shape_mut};
use crate::graphpage::{Meter, NoMemory};
use crate::solutions::process::words::Word;
use crate::stencil::hooks::TriggerPair;

/// What the model holds for a row beside its texts, and how often it holds each of them.
const ROW_BYTES: usize = 4_096;
const TEXT_COPIES: usize = 4;

/// The shapes a pool has before its lanes: the frame and the list.
const BEFORE_LANES: usize = 2;

/// What holds rows of DiaCraft's own.
#[derive(Clone, Copy)]
enum Holder<'a> {
    Page,
    /// The frame of a pool, with whether the file names its process and says what type it is.
    Pool {
        is_named: bool,
        is_typed: bool,
    },
    Lane,
    Node(&'a Node),
    /// A connector, with whether the file names categories of it.
    Link {
        has_categories: bool,
    },
    Envelope,
}

impl Holder<'_> {
    /// Whether the row `row` is taken here, whose value is `word`. A row of a person's own is, and so is one that this kind of thing does not read.
    fn takes(self, row: &str, word: &str) -> bool {
        // The id and the notes are the element's own in the file, whatever holds them. The name shown is too, and the row of the name says something else when it is written.
        if matches!(row, "BpmnId" | "BpmnDocumentation" | "BpmnElementType") {
            return false;
        }
        match self {
            Holder::Page => true,
            Holder::Pool { is_named, is_typed } => {
                !is_of_the_pool(row) && !(is_named && row == "BpmnProcessRef_Name") && !(is_typed && row == "BpmnProcessRef_ProcessType")
            }
            Holder::Lane => !is_of_the_pool(row),
            Holder::Link { has_categories } => {
                !matches!(row, "BpmnConnectingObjectType" | "BpmnConditionType" | "BpmnDirection") && !(has_categories && row == "BpmnCategories")
            }
            // The edge of its flow says which kind of envelope it is.
            Holder::Envelope => row != "BpmnInitiating",
            // What the file's own elements say of the categories and the roles wins over the extension.
            Holder::Node(node) if row == "BpmnCategories" && !node.categories.is_empty() || is_who(row) && !node.roles.is_empty() => false,
            Holder::Node(node) => match &node.kind {
                Kind::Activity { form, .. } => is_open_activity(form, node.leaves, row, word),
                Kind::Event { position, trigger } => is_open_event(*position, *trigger, node.leaves, row, word),
                Kind::Gateway(gateway) => match row {
                    "BpmnGatewayType" => false,
                    // An exclusive gateway and one that waits for events say by what they choose, and only the first whether it shows its mark.
                    "BpmnExclusiveType" => !matches!(gateway, Gateway::Exclusive | Gateway::EventBased),
                    "BpmnMarkerVisible" => *gateway != Gateway::Exclusive,
                    _ => true,
                },
                Kind::Data { role, .. } => match row {
                    "BpmnDataRole" => *role == DataRole::Plain,
                    _ => !matches!(row, "BpmnCollection" | "BpmnState"),
                },
                Kind::Annotation => row != "BpmnText",
                Kind::Group => row != "BpmnCategoryRef",
                Kind::Store | Kind::Message => true,
            },
        }
    }
}

/// Settles what the elements of `pages` leave open and a row of theirs says, before any shape is made: whether a call activity that names nothing it calls is a task or a
/// sub-process, which have not the same mark, and whether a throwing event stands for all of its triggers, which each of its rows says.
pub(super) fn settle(pages: &mut [Page]) {
    for node in pages.iter_mut().flat_map(|page| &mut page.nodes) {
        let rows = &node.label.rows;
        let says = |name: &str, word: &str| rows.iter().find(|row| &*row.name == name).is_some_and(|row| row.value.as_deref() == Some(word));
        match &mut node.kind {
            Kind::Activity { form, .. } if node.leaves == Leaves::Callee && says("BpmnActivityType", "Sub-Process") => *form = Form::CallOfProcess,
            Kind::Event { position: Position::IntermediateThrowing, trigger }
                if *trigger == Trigger::Multiple && says(TRIGGER, Trigger::ParallelMultiple.word()) =>
            {
                *trigger = Trigger::ParallelMultiple;
            }
            _ => {}
        }
    }
}

/// Charges `meter` for the rows of `page` and of all its shapes, before one of them is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    if !page.documentation.is_empty() {
        meter.charge(ROW_BYTES.saturating_add(page.documentation.len().saturating_mul(TEXT_COPIES)))?;
    }
    holders(page).map(|(_, rows, _)| rows).chain([&*page.rows]).flatten().try_for_each(|row| {
        let texts = [&row.label, &row.kind, &row.value, &row.unit, &row.format, &row.prompt, &row.sort, &row.calendar, &row.language];
        let texts = texts.into_iter().flatten().map(|text| text.len()).fold(row.name.len(), usize::saturating_add);
        meter.charge(ROW_BYTES.saturating_add(texts.saturating_mul(TEXT_COPIES)))
    })
}

/// Puts the rows of `page` on the page `id` and on its shapes, once all of them are made. [`charge`] has charged for them.
pub(super) fn put(doc: &mut Document, id: u32, page: &Page) {
    for (at, rows, holder) in holders(page).filter(|(_, rows, _)| !rows.is_empty()) {
        let Ok(at) = u32::try_from(at) else { continue };
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(id), path: vec![at] });
        let cells = cells(doc, &sheet, rows, holder);
        if let Some(shape) = shape_mut(doc, id, &[at]) {
            write(Arc::make_mut(&mut shape.sheet), cells);
        }
    }
    if !page.rows.is_empty() || !page.documentation.is_empty() {
        let mut cells = cells(doc, &SheetRef::Page(id), &page.rows, Holder::Page);
        cells.extend(description(doc, id, &page.documentation));
        if let Some(held) = page_mut(doc, id) {
            write(Arc::make_mut(&mut held.sheet), cells);
        }
    }
}

/// The cells of the row of the description of the page `id`, `held` as the file has it on what the plane names.
fn description(doc: &Document, id: u32, held: &str) -> Vec<(CellAddr, Cell)> {
    if held.is_empty() {
        return Vec::new();
    }
    let row = Carried {
        name: "BpmnDocumentation",
        label: Some("Documentation"),
        kind: Some(FieldKind::String.word()),
        value: Some(held),
        ..Carried::default()
    };
    // A sheet whose fields cannot be read keeps none.
    cells_of(doc, &SheetRef::Page(id), std::iter::once(row)).unwrap_or_default()
}

/// What on `page` may hold rows: its place among the shapes of the page, its rows and what it is. The page lists its pools, each with a frame, a list and its lanes, then its shapes, then its
/// connectors, and then the envelopes on them.
fn holders(page: &Page) -> impl Iterator<Item = (usize, &[Row], Holder<'_>)> {
    let mut first = 0_usize;
    let pools = page.pools.iter().flat_map(move |pool| {
        let frame = first;
        let lanes = frame.saturating_add(BEFORE_LANES);
        first = lanes.saturating_add(pool.lanes.len());
        let lanes = pool.lanes.iter().zip(lanes..).map(move |(lane, at)| (at, rows_of(&lane.label), Holder::Lane));
        let holder = Holder::Pool { is_named: !pool.process_name.is_empty(), is_typed: pool.is_public.is_some() };
        std::iter::once((frame, rows_of(&pool.label), holder)).chain(lanes)
    });
    let nodes = page.pools.iter().map(|pool| pool.lanes.len().saturating_add(BEFORE_LANES)).fold(0, usize::saturating_add);
    let links = nodes.saturating_add(page.nodes.len());
    let envelopes = links.saturating_add(page.links.len());
    let nodes = page.nodes.iter().zip(nodes..).map(move |(node, at)| (at, rows_of(&node.label), Holder::Node(node)));
    let links = page
        .links
        .iter()
        .zip(links..)
        .map(move |(link, at)| (at, rows_of(&link.label), Holder::Link { has_categories: !link.categories.is_empty() }));
    let envelopes = page.links.iter().filter_map(|link| link.envelope.as_ref()).zip(envelopes..);
    pools.chain(nodes).chain(links).chain(envelopes.map(|(envelope, at)| (at, rows_of(&envelope.label), Holder::Envelope)))
}

fn rows_of(label: &Label) -> &[Row] {
    &label.rows
}

/// The cells that `rows` come to on the sheet `sheet` of `holder`.
fn cells(doc: &Document, sheet: &SheetRef, rows: &[Row], holder: Holder<'_>) -> Vec<(CellAddr, Cell)> {
    let taken = rows.iter().filter(|row| holder.takes(&row.name, row.value.as_deref().unwrap_or_default()));
    // A sheet whose fields cannot be read keeps what the file's own elements gave it.
    cells_of(doc, sheet, taken.map(carried)).unwrap_or_default()
}

fn write(sheet: &mut Sheet, cells: Vec<(CellAddr, Cell)>) {
    for (addr, cell) in cells {
        // A sheet made for this file takes every row of Shape Data.
        let _ = sheet.set_cell(&addr, cell);
    }
}

fn carried(row: &Row) -> Carried<'_> {
    Carried {
        name: &row.name,
        label: row.label.as_deref(),
        kind: row.kind.as_deref(),
        value: row.value.as_deref(),
        unit: row.unit.as_deref(),
        format: row.format.as_deref(),
        prompt: row.prompt.as_deref(),
        sort_key: row.sort.as_deref(),
        invisible: row.is_hidden,
        ask: row.asks,
        calendar: row.calendar.as_deref(),
        lang_id: row.language.as_deref(),
    }
}

/// Whether the row `row` repeats a pool on its lanes or its frame, and so is made of the pool.
fn is_of_the_pool(row: &str) -> bool {
    matches!(row, "BpmnPoolId" | "BpmnPoolName" | "BpmnPoolDocumentation" | "BPMNPoolLanes" | "BPMNLanes" | "BpmnMultiInstance")
}

/// Whether the row `row` says who works on an activity, which the file says by its roles.
fn is_who(row: &str) -> bool {
    matches!(row, "BpmnResponsible" | "BpmnAccountable" | "BpmnConsulted" | "BpmnInformed")
}

/// Whether an activity whose element says `form` leaves open what `row` says.
fn is_open_activity(form: &Form, leaves: Leaves, row: &str, word: &str) -> bool {
    let is_task = matches!(form, Form::Task { .. });
    let is_call = matches!(form, Form::CallOfTask(_) | Form::CallOfProcess);
    match row {
        // A plain task has no mark, and two words for that. A sub-process and a call of no task have no place for the type of one.
        "BpmnTaskType" => match form {
            Form::CallOfTask(_) if leaves == Leaves::Callee => true,
            Form::Task { task: Task::Plain, .. } | Form::CallOfTask(Task::Plain) => matches!(word, "None" | "Abstract"),
            Form::Task { .. } | Form::CallOfTask(_) => false,
            Form::SubProcess | Form::EventSubProcess | Form::Transaction | Form::AdHoc { .. } | Form::CallOfProcess => true,
        },
        "BpmnAdHoc" => is_task || is_call || matches!(form, Form::Transaction),
        "BpmnAdHocOrdering" => !matches!(form, Form::AdHoc { .. }),
        "BpmnBoundaryType" => is_task && word != "Call" || leaves == Leaves::Boundary && word == "Event",
        "BpmnIsATransaction" => is_task,
        // `settle` has asked for this one.
        "BpmnActivityType" | "BpmnIsCollapsed" | "BpmnLoopType" | "BpmnIsForCompensation" => false,
        "BpmnScript" => !matches!(form, Form::Task { task: Task::Script, .. }),
        "BpmnInstantiate" => !matches!(form, Form::Task { task: Task::Receive | Task::InstantiatingReceive, .. }),
        _ => true,
    }
}

/// Whether an event whose element says `position` and `trigger` leaves open what `row` says.
fn is_open_event(position: Position, trigger: Trigger, leaves: Leaves, row: &str, word: &str) -> bool {
    if row == TriggerPair::TYPE {
        return match leaves {
            Leaves::Position => matches!(word, "Intermediate" | "Intermediate (Throwing)" | "Intermediate (Non-Interrupting)"),
            Leaves::Interruption => word == "Intermediate (Non-Interrupting)",
            Leaves::Nothing | Leaves::Callee | Leaves::Boundary => false,
        };
    }
    if row == TRIGGER {
        // Only a catching event says in BPMN that it waits for all of its triggers.
        let throws = matches!(position, Position::IntermediateThrowing | Position::End);
        return throws && trigger == Trigger::Multiple && word == Trigger::ParallelMultiple.word();
    }
    // The row of the event's type holds the trigger once more. Those of the other types are not read.
    TriggerPair::of(position.word()).is_none_or(|pair| pair.typed() != row)
}
