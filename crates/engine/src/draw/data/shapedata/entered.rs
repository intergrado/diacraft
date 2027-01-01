//! Entering values into the fields a shape has, as the Shape Data window does (`shapedata.set`).
//!
//! The trigger or result of a BPMN event is in a general row and in one row for each type of event, of which the window shows one. A value entered into any of them goes to all in the same
//! step, so the marker follows what the window shows. A type of event entered takes the trigger with it, or every row takes None and the event keeps the trigger, and
//! an activity made a Task keeps nothing that a Task has not.

use std::borrow::Cow;

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::typed::not_an_amount;
use super::{Applied, Field, FieldSpec, Kind, Listed, MAX_FIELDS, apply_at, q, read_at};
use crate::draw::actions::Literal;
use crate::draw::{Problem, require_shape};
use crate::stencil::hooks::{Keep, TRIGGER_ROWS, TriggerPair, concerns, keep, kept, no_trigger, not_of_a_task, taking, trigger_back, trigger_change};

/// What a list of values becomes when one of them takes other rows with it.
struct Paired {
    /// The values to write.
    specs: Vec<FieldSpec>,
    /// Whether a value that was given is not among them as it was given, and so is not checked when they are written.
    unchecked: bool,
    /// What the values could not keep, in words.
    notes: Vec<String>,
    /// What the event is to keep of its trigger.
    keep: Keep,
}

/// Enters the values of `specs`, each a row of shape `id` of page `page` and its value: refused as [`apply`] refuses. Of two values given to rows of one trigger the later is the one all
/// take. A row that follows another by its own formula keeps the formula, and the value goes to the others.
pub fn enter(doc: &mut Document, page: u32, id: u32, specs: &[FieldSpec]) -> Result<Applied, Problem> {
    let at = require_shape(doc, page, id)?;
    enter_at(doc, &at, specs)
}

/// `number` without its commas, each of which stands where a mark of thousands can: after one to three digits that are not all 0, then after each three more, all before the
/// decimal point (`1,234,567.50`). `None` for a comma that stands anywhere else, as in `12,50`: what it means is not known, so no number is made of it.
pub fn without_thousands(number: &str) -> Option<Cow<'_, str>> {
    if !number.contains(',') {
        return Some(Cow::Borrowed(number));
    }
    let (whole, decimals) = number.split_once('.').unwrap_or((number, ""));
    let mut groups = whole.strip_prefix(['+', '-']).unwrap_or(whole).split(',');
    let is_digits = |group: &str| group.bytes().all(|b| b.is_ascii_digit());
    let first = groups.next().filter(|first| (1..=3).contains(&first.len()) && is_digits(first) && first.bytes().any(|b| b != b'0'));
    let stand = first.is_some() && groups.all(|group| group.len() == 3 && is_digits(group)) && !decimals.contains(',');
    stand.then(|| Cow::Owned(number.replace(',', "")))
}

/// What `shapedata.set` says when `text` is no amount for the field `row`: for the window, which reads the marks of the person's region before it sends an amount.
pub fn amount_refusal(row: &str, text: &str) -> String {
    format!("the value of {}: {}", q(row), not_an_amount(text))
}

/// [`enter`] to the shape at `at`, which the caller has found.
pub fn enter_at(doc: &mut Document, at: &ShapeRef, specs: &[FieldSpec]) -> Result<Applied, Problem> {
    if specs.len() > MAX_FIELDS || !specs.iter().any(|spec| spec.row.as_deref().is_some_and(concerns)) {
        return apply_at(doc, at, specs, false, true);
    }
    let current = read_at(doc, at)?;
    let sheet = SheetRef::Shape(at.clone());
    let mut paired = Paired { specs: specs.to_vec(), unchecked: false, notes: Vec::new(), keep: Keep::AsItIs };
    let before = kept(doc, &sheet);
    let event = event(&current, specs, before.as_deref(), &mut paired);
    let task = task(doc, &sheet, &current, &mut paired);
    if !event && !task {
        return apply_at(doc, at, specs, false, true);
    }
    if paired.unchecked {
        apply_at(&mut doc.clone(), at, specs, false, false)?;
    }
    let mut applied = apply_at(doc, at, &paired.specs, false, true)?;
    applied.changed |= keep(doc, at, &paired.keep)?;
    applied.notes.extend(paired.notes);
    Ok(applied)
}

fn field<'a>(current: &'a Listed, row: &str) -> Option<&'a Field> {
    current.fields.iter().find(|field| field.row.eq_ignore_ascii_case(row))
}

/// The value that `specs` give the row `row`, the last where they give several.
fn given<'a>(specs: &'a [FieldSpec], row: &str) -> Option<&'a str> {
    specs.iter().rev().find(|spec| spec.row.as_deref() == Some(row)).and_then(|spec| spec.value.as_deref())
}

/// The trigger rows of an event: a trigger given goes to each row that is to take it, and a type given takes the trigger it has or the kept one, or None. → whether `paired` was changed: not
/// for a shape that is no event with the rows.
fn event(current: &Listed, specs: &[FieldSpec], kept: Option<&str>, paired: &mut Paired) -> bool {
    // A type given in the same call is the type the event has after it.
    let Some(kind) = field(current, TriggerPair::TYPE) else { return false };
    let after = given(specs, &kind.row).unwrap_or(&kind.value);
    let rows: Vec<&Field> = TRIGGER_ROWS.iter().filter_map(|row| field(current, row).filter(holds_words)).collect();
    let of_trigger = |spec: &FieldSpec| spec.value.is_some() && rows.iter().any(|held| spec.row.as_ref() == Some(&held.row));
    let last = specs.iter().rev().find(|spec| of_trigger(spec));
    let general = field(current, TriggerPair::GENERAL).filter(holds_words);
    let retyped = !after.eq_ignore_ascii_case(&kind.value) && TriggerPair::of(after).is_some() && general.is_some();
    if last.is_none() && !retyped {
        return false;
    }
    let has = general.map_or("", |held| held.value.as_str());
    let change = trigger_change(retyped.then_some(after), last.and_then(|spec| spec.value.as_deref()), has, kept);
    let written = taking(|row| field(current, row).filter(holds_words).map(|held| held.formula.clone()));
    let written: Vec<&Field> = written.into_iter().filter_map(|row| field(current, row)).collect();
    let removed = paired.specs.len();
    paired.specs.retain(|spec| !of_trigger(spec));
    let removed = removed.saturating_sub(paired.specs.len());
    let last_row = last.and_then(|spec| spec.row.as_ref());
    let checked = written.iter().any(|held| last_row == Some(&held.row));
    paired.unchecked |= (last.is_some() && !checked) || removed > 1 || change.lost.is_some();
    let shown = TriggerPair::of(after).map(TriggerPair::typed);
    for held in written {
        let asked = specs.iter().any(|spec| of_trigger(spec) && spec.row.as_ref() == Some(&held.row));
        let is_shown = held.row.eq_ignore_ascii_case(TriggerPair::GENERAL) || shown.is_some_and(|row| held.row.eq_ignore_ascii_case(row));
        // A trigger given writes the general row and the one the window shows. Any other that no value is given to is left where it holds the word already or a GUARD holds it, as each is
        // in a change of type.
        if !asked && (retyped || !is_shown) && (held.value == change.takes || held.formula.as_deref().is_some_and(super::guards)) {
            continue;
        }
        paired.specs.push(FieldSpec {
            row: Some(held.row.clone()),
            value: Some(change.takes.to_owned()),
            off_list: change.lost.is_some() || last_row != Some(&held.row),
            ..FieldSpec::default()
        });
    }
    paired.notes.extend(change.lost.map(no_trigger));
    paired.notes.extend(change.back.map(trigger_back));
    paired.keep = change.keep;
    true
}

/// An activity made a Task: the rows that hold what a Task has not take what it has. → whether `paired` was changed.
fn task(doc: &Document, sheet: &SheetRef, current: &Listed, paired: &mut Paired) -> bool {
    let Some(kind) = field(current, "BpmnActivityType") else { return false };
    if !given(&paired.specs, &kind.row).is_some_and(|word| word.eq_ignore_ascii_case("Task")) {
        return false;
    }
    let after = |row: &str| given(&paired.specs, row).map(str::to_owned).or_else(|| field(current, row).map(|held| held.value.clone()));
    let rows = not_of_a_task(doc, sheet, &after);
    let mut any = false;
    for (row, value, guarded) in rows {
        let Some(held) = field(current, row).filter(|_| !guarded) else { continue };
        let word = match value {
            Literal::Text(word) => word.to_owned(),
            Literal::Bool(on) => u8::from(on).to_string(),
            Literal::Number(number) => number.to_string(),
        };
        let replaced = paired.specs.len();
        paired.specs.retain(|spec| spec.row.as_ref() != Some(&held.row));
        paired.unchecked |= paired.specs.len() < replaced;
        paired.specs.push(FieldSpec { row: Some(held.row.clone()), value: Some(word), off_list: true, ..FieldSpec::default() });
        any = true;
    }
    any
}

/// Whether the field holds words, which a trigger is. A row of numbers or of dates that a file calls by the name is left alone.
fn holds_words(field: &&Field) -> bool {
    matches!(field.kind, Kind::String | Kind::FixedList | Kind::VariableList)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/entered/tests.rs"]
mod tests;
