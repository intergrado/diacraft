//! The drawing's list of resources as the User-defined Cells of its document sheet keep it: the numbered rows are the truth, and the joined row gives their order.

use std::collections::{HashMap, HashSet};

use diacraft_bpmn::write::model::Text;
use diacraft_doc::{Document, SectionKey};

/// The joined names of the list, in its order.
const JOINED: &str = "BpmnResources";

/// What a numbered row of the list begins with.
const NUMBERED: &str = "BpmnResource_";

/// What the row of a resource's kind ends with.
const KIND: &str = "_Kind";

/// The kind that says a resource is no person's role.
const ENTITY: &str = "Entity";

/// The most resources a list holds, the highest number one has and the most characters of a name.
const MOST_RESOURCES: usize = 256;
const MOST_NUMBER: u32 = 1_000_000;
const MOST_CHARS: usize = 100;

/// A resource of the list. One that the joined row names and no numbered row has no number.
pub(super) struct Entry {
    pub number: Option<u32>,
    pub name: Text,
    pub is_entity: bool,
}

/// The list of the drawing, in its order: the names of the joined row, and then the numbered rows that it lacks. Each name is in it once, without regard to letter case.
pub(super) fn read(doc: &Document) -> Vec<Entry> {
    let held = user_rows(doc);
    let numbered = numbered_of(&held);
    // The lowest number of each name, so that a name of the joined row is found at once.
    let mut by_name: HashMap<String, (u32, &str)> = HashMap::new();
    for (number, name) in &numbered {
        by_name.entry(name.to_lowercase()).or_insert((*number, name));
    }
    let mut listed: Vec<Entry> = Vec::new();
    let mut known = HashSet::new();
    let joined = held.get(JOINED).map_or("", String::as_str);
    for name in joined.split(';').map(str::trim).filter(|name| is_a_name(name)) {
        let lower = name.to_lowercase();
        if listed.len() >= MOST_RESOURCES || !known.insert(lower.clone()) {
            continue;
        }
        listed.push(match by_name.get(&lower) {
            Some((number, name)) => entry(&held, Some(*number), name),
            None => entry(&held, None, name),
        });
    }
    for (number, name) in &numbered {
        if listed.len() < MOST_RESOURCES && known.insert(name.to_lowercase()) {
            listed.push(entry(&held, Some(*number), name));
        }
    }
    listed
}

/// The values of the User rows of the document's sheet, by name.
fn user_rows(doc: &Document) -> HashMap<String, String> {
    let Some(section) = doc.sheet.section(&SectionKey::new("User", None)) else { return HashMap::new() };
    let rows = section.rows.iter().filter(|row| !row.del);
    rows.filter_map(|row| Some((row.name.as_deref()?.to_owned(), row.cells.get("Value")?.value.as_ref()?.text().to_owned()))).collect()
}

/// The numbered rows whose numbers and names are allowed, the lowest number first.
fn numbered_of(held: &HashMap<String, String>) -> Vec<(u32, String)> {
    let mut numbered: Vec<(u32, String)> =
        held.iter().filter_map(|(row, name)| Some((number_of(row)?, name.trim().to_owned()))).filter(|(_, name)| is_a_name(name)).collect();
    numbered.sort_unstable_by_key(|(number, _)| *number);
    numbered
}

/// The number of the row `row` when it is a resource's: digits after the prefix, from 1 to the highest.
fn number_of(row: &str) -> Option<u32> {
    let digits = row.strip_prefix(NUMBERED).filter(|rest| !rest.is_empty() && rest.bytes().all(|byte| byte.is_ascii_digit()))?;
    digits.parse().ok().filter(|number| (1..=MOST_NUMBER).contains(number))
}

fn is_a_name(name: &str) -> bool {
    !name.is_empty() && name.chars().nth(MOST_CHARS).is_none() && !name.chars().any(|c| c == ';' || c.is_control())
}

fn entry(held: &HashMap<String, String>, number: Option<u32>, name: &str) -> Entry {
    let kind = number.and_then(|number| held.get(&format!("{NUMBERED}{number}{KIND}")));
    Entry { number, name: Text::from(name), is_entity: kind.is_some_and(|kind| kind.trim().eq_ignore_ascii_case(ENTITY)) }
}
