//! What one position of a chart gives to a file of its people: the six fields of the card, each in its own column, and every other Shape Data field.

use std::collections::HashMap;

use diacraft_doc::{Document, Resolver, ShapeRef, SheetRef};

use crate::draw::Problem;
use crate::draw::shapedata::{self, Field};
use crate::org_import::HEADINGS;

/// The Shape Data rows of a card's six fields, in the order of their headings.
const CARD_ROWS: [&str; 6] = ["Calendar", "Department", "Email", "Name", "Telephone", "Title"];

/// The fields of one position that the file may write.
pub(super) struct Person {
    /// Each of the card's six: what it shows and whether it is hidden. The rows `Name` and `Title` are written even when hidden, and count as shown.
    pub card: [Option<(String, bool)>; 6],
    /// Each other field: its column, what it shows, and whether it is hidden.
    pub fields: Vec<(Key, String, bool)>,
    /// The fields past the most a shape's data is read.
    pub unread: usize,
}

/// A column of Shape Data: the label, and which of a position's fields of that label it takes (0 for the first).
pub(super) type Key = (String, usize);

/// Reads the fields of the position at `at`. A field is a card's by its row, else by its label.
pub(super) fn read(doc: &Document, res: &Resolver<'_>, at: &ShapeRef) -> Result<Person, Problem> {
    let (listed, unread) = shapedata::read_capped(doc, res, &SheetRef::Shape(at.clone()))?;
    // The shown fields first, so that a card's column, and the first of two fields that share a label, takes a shown one.
    let shown = listed.fields.iter().filter(|f| !f.invisible);
    let ordered: Vec<&Field> = shown.chain(listed.fields.iter().filter(|f| f.invisible)).collect();
    let mut taken = vec![false; ordered.len()];
    let mut card: [Option<&Field>; 6] = [None; 6];
    claim(&ordered, &mut taken, &mut card, |field, row, _| field.row.eq_ignore_ascii_case(row));
    claim(&ordered, &mut taken, &mut card, |field, _, heading| label_of(field).eq_ignore_ascii_case(heading));
    let mut columns = HEADINGS.iter().skip(1);
    let card = card.map(|field| {
        let heading = columns.next().copied().unwrap_or_default();
        field.map(|f| {
            // Only the row `Name` or `Title` is written when hidden: a field that has the column by its label alone stays hidden.
            let always = (heading == "Name" || heading == "Title") && f.row.eq_ignore_ascii_case(heading);
            (f.shown.clone(), f.invisible && !always)
        })
    });
    let mut met: HashMap<String, usize> = HashMap::new();
    let fields = ordered
        .iter()
        .zip(&taken)
        .filter(|(_, used)| !**used)
        .map(|(f, _)| {
            let label = label_of(f).to_owned();
            // A label that one of the nine headings has is headed with a number from the second on.
            let first = usize::from(HEADINGS.iter().any(|h| h.eq_ignore_ascii_case(&label)));
            let nth = met.entry(label.clone()).or_insert(first);
            let key = (label, *nth);
            *nth = nth.saturating_add(1);
            (key, f.shown.clone(), f.invisible)
        })
        .collect();
    Ok(Person { card, fields, unread })
}

/// The label of a field, or its row's name when it has none.
fn label_of(field: &Field) -> &str {
    if field.label.is_empty() { &field.row } else { &field.label }
}

/// Gives each column of the card that has no field yet the first field not taken that `is` says is its own.
fn claim<'a>(ordered: &[&'a Field], taken: &mut [bool], card: &mut [Option<&'a Field>; 6], is: impl Fn(&Field, &str, &str) -> bool) {
    let columns = CARD_ROWS.iter().zip(HEADINGS.iter().skip(1));
    for (slot, (row, heading)) in card.iter_mut().zip(columns) {
        if slot.is_some() {
            continue;
        }
        if let Some((field, used)) = ordered.iter().zip(taken.iter_mut()).find(|(field, used)| !**used && is(field, row, heading)) {
            *used = true;
            *slot = Some(*field);
        }
    }
}
