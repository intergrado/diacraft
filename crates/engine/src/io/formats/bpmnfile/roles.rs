//! The resources of a BPMN file as the drawing's list, and who works on each activity (item 6).
//!
//! The list is in User-defined Cells of the document's sheet. A resource of the file goes by the name that the list takes: blanks at its ends go, a semicolon becomes a comma, a control
//! character a blank, and more than 100 characters are cut. Two names that differ only in letter case are one resource, but one that the simulation of the file names stays apart, with
//! a number after its name. The list holds 256, and a resource keeps the number that its id says ([`numbers`]). An activity has the four rows of its roles when one of them names a resource, each a variable list of the drawing's names.

mod entry;
mod names;
mod numbers;

use std::sync::Arc;

use diacraft_bpmn::Notes;
use diacraft_bpmn::model::{Page, Resource, Role, RoleKind};
use diacraft_bpmn::notes::class;
use diacraft_doc::{Cell, CellAddr, Document, Owner, RowKey, Sheet, SheetRef, Value};

use crate::draw::shape_mut;
use crate::draw::shapedata::Kind;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::plain;
use entry::Entry;
use names::Names;
use numbers::Numbers;

/// The rows of the list on the document's sheet.
const JOINED: &str = "BpmnResources";
const NUMBERED: &str = "BpmnResource_";
const NEXT: &str = "BpmnResourceNext";

/// The most resources a list holds, the most characters of a name and the most names of a role of an activity.
const MOST_RESOURCES: usize = 256;
const MOST_CHARS: usize = 100;
const MOST_NAMES: usize = 32;

/// The roles of an activity, in the order of their rows, each with the name and the label of its row.
const ROWS: [(RoleKind, &str, &str); 4] = [
    (RoleKind::Responsible, "BpmnResponsible", "Responsible"),
    (RoleKind::Accountable, "BpmnAccountable", "Accountable"),
    (RoleKind::Consulted, "BpmnConsulted", "Consulted"),
    (RoleKind::Informed, "BpmnInformed", "Informed"),
];

/// What the model holds for the four rows of an activity beside the list that each offers, and how often it holds the list: in the format and as its value, in each row.
const ROWS_BYTES: usize = 32_768;
const LIST_COPIES: usize = 8;

/// The formula of the `Format` of a row of a role, which offers the drawing's list.
const LIST: &str = "GUARD(TheDoc!User.BpmnResources)";

/// The list of the drawing made of the file's resources.
pub(super) struct Listed {
    /// The resources of the list, in its order.
    entries: Vec<Entry>,
    /// For each resource of the file, its place in the list. `None` for one that the list does not take.
    places: Vec<Option<usize>>,
}

impl Listed {
    /// The number in the drawing of the file's resource at `place`. `None` for one that the list does not take, and for one that it holds without a number.
    pub(super) fn number(&self, place: usize) -> Option<u32> {
        self.entries.get(self.places.get(place).copied().flatten()?)?.number
    }

    /// The names at `places` of the list, apart at semicolons.
    fn joined(&self, places: impl IntoIterator<Item = usize>) -> String {
        let names = places.into_iter().filter_map(|place| self.entries.get(place)).map(|entry| entry.name.as_ref());
        names.collect::<Vec<_>>().join(";")
    }

    /// The numbers in the drawing of the resources that the row Responsible of an activity with these roles names.
    pub(super) fn responsible(&self, roles: &[Role]) -> Vec<u32> {
        self.held_by(roles, RoleKind::Responsible).into_iter().filter_map(|place| self.entries.get(place)?.number).collect()
    }

    /// The names that the role `kind` of `roles` has.
    fn role(&self, roles: &[Role], kind: RoleKind) -> String {
        self.joined(self.held_by(roles, kind))
    }

    /// The places in the list of the resources that the role `kind` of `roles` has, each once, no more than a row holds.
    fn held_by(&self, roles: &[Role], kind: RoleKind) -> Vec<usize> {
        let mut places: Vec<usize> = Vec::new();
        for role in roles.iter().filter(|role| role.kind == kind) {
            if let Some(Some(place)) = self.places.get(role.resource)
                && places.len() < MOST_NAMES
                && !places.contains(place)
            {
                places.push(*place);
            }
        }
        places
    }
}

/// The list of the drawing for the resources `resources` of a file. `apart` says of the place of each whether the simulation of the file names it, for such a one is never one with an
/// earlier one. One that the list does not take is told in `notes`.
pub(super) fn list(resources: &[Resource], apart: impl Fn(usize) -> bool, notes: &mut Notes) -> Listed {
    let mut listed = Listed { entries: Vec::new(), places: Vec::with_capacity(resources.len()) };
    let given: Vec<Arc<str>> =
        if (0..resources.len()).any(&apart) { resources.iter().filter_map(|resource| taken(&resource.name)).collect() } else { Vec::new() };
    let mut names = Names::beside(given.iter().map(AsRef::as_ref));
    let mut numbers = Numbers::beside(resources.iter().map(|resource| &*resource.id));
    for (at, resource) in resources.iter().enumerate() {
        let next = Some(listed.entries.len()).filter(|next| *next < MOST_RESOURCES);
        let found = taken(&resource.name).and_then(|name| names.place(name, apart(at), next));
        let place = found.map(|(place, new)| {
            // What the simulation or a setting of another program names needs a number to be found by.
            let needs_one = apart(at) || !resource.settings.parts.is_empty() || !resource.settings.names.is_empty();
            match new {
                Some(name) => {
                    let number = numbers.give(&resource.id, needs_one);
                    listed.entries.push(Entry { name, is_entity: resource.is_entity, number });
                }
                None => {
                    if let Some(entry) = listed.entries.get_mut(place).filter(|entry| needs_one && entry.number.is_none()) {
                        entry.number = numbers.give(&resource.id, needs_one);
                    }
                }
            }
            place
        });
        if place.is_none() {
            notes.add(class::NOT_CARRIED, &format!("resource {}", resource.name));
        }
        listed.places.push(place);
    }
    listed
}

/// Charges `meter` for the rows of the roles of every activity of `page`, before one of them is made.
pub(super) fn charge(page: &Page, listed: &Listed, meter: &mut Meter) -> Result<(), NoMemory> {
    if listed.entries.is_empty() {
        return Ok(());
    }
    let offered = listed.entries.iter().map(|entry| entry.name.len().saturating_add(1)).fold(0, usize::saturating_add);
    let each = ROWS_BYTES.saturating_add(offered.saturating_mul(LIST_COPIES));
    page.nodes.iter().filter(|node| !node.roles.is_empty()).try_for_each(|_| meter.charge(each))
}

/// Writes the list on the sheet of the document.
pub(super) fn of_drawing(sheet: &mut Sheet, listed: &Listed) {
    if listed.entries.is_empty() {
        return;
    }
    text(sheet, JOINED, &listed.joined(0..listed.entries.len()));
    let mut highest = 0_u32;
    for entry in &listed.entries {
        let Some(number) = entry.number else { continue };
        highest = highest.max(number);
        text(sheet, &format!("{NUMBERED}{number}"), &entry.name);
        text(sheet, &format!("{NUMBERED}{number}_Kind"), if entry.is_entity { "Entity" } else { "Role" });
    }
    put_user(sheet, NEXT, Cell::constant(Value::from_text(&highest.saturating_add(1).to_string())));
}

/// Makes the four rows of the roles of each of `activities`, the shapes of the page `page` by their `ID`s, when one of its roles names a resource of the list. → the cells it wrote.
pub(super) fn put(doc: &mut Document, page: u32, activities: &[(u32, Vec<Role>)], listed: &Listed) -> Vec<(SheetRef, CellAddr)> {
    let mut written = Vec::new();
    if listed.entries.is_empty() {
        return written;
    }
    let offered = listed.joined(0..listed.entries.len());
    let format = Cell::with_formula(LIST, Some(Value::from_text(&offered))).with_unit("STR");
    for (id, roles) in activities {
        let values = ROWS.map(|(kind, _, _)| listed.role(roles, kind));
        if values.iter().all(String::is_empty) {
            continue;
        }
        let Some(at) = doc.find_shape(Owner::Page(page), *id) else { continue };
        let Some(shape) = shape_mut(doc, page, &at.path) else { continue };
        let sheet = SheetRef::Shape(at);
        for addr in rows(Arc::make_mut(&mut shape.sheet), values, &format) {
            written.push((sheet.clone(), addr));
        }
    }
    written
}

/// The name that the list takes for `name`: `None` for one of nothing but blanks.
fn taken(name: &str) -> Option<Arc<str>> {
    let mended: String = name
        .trim()
        .chars()
        .map(|c| {
            if c == ';' {
                ','
            } else if c.is_control() {
                ' '
            } else {
                c
            }
        })
        .take(MOST_CHARS)
        .collect();
    let mended = mended.trim();
    (!mended.is_empty()).then(|| Arc::from(mended))
}

fn rows(sheet: &mut Sheet, values: [String; 4], format: &Cell) -> Vec<CellAddr> {
    let mut written = Vec::new();
    for ((_, row, label), value) in ROWS.into_iter().zip(values) {
        let cells = [
            ("Label", Cell::constant(Value::from_text(label)).with_unit("STR")),
            ("Type", plain(f64::from(Kind::VariableList.code()))),
            ("Format", format.clone()),
            ("Value", Cell::constant(Value::from_text(&value)).with_unit("STR")),
        ];
        for (name, cell) in cells {
            let addr = CellAddr::in_row("Property", None, RowKey::name(row), name);
            // A sheet made for this shape takes every row.
            if sheet.set_cell(&addr, cell).is_ok() {
                written.push(addr);
            }
        }
    }
    written
}

fn text(sheet: &mut Sheet, row: &str, held: &str) {
    put_user(sheet, row, Cell::constant(Value::from_text(held)).with_unit("STR"));
}

fn put_user(sheet: &mut Sheet, row: &str, cell: Cell) {
    // A sheet made for this file takes every row.
    let _ = sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell);
}
