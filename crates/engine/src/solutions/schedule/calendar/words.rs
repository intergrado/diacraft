//! The words of an appointment and of a multi-day event: fields of its Shape Data, so that a subject or a time changed there shows at once. Words that a person
//! typed over them are left.

use diacraft_doc::{Document, TextPart};

use crate::draw::fields::{Env, Placing, insert_fields, plan};
use crate::draw::{self, Problem};

/// The picture of a time of day, as `9:00 AM`.
const TIME: &str = "h:mm tt";
/// The picture of a text as it is.
const TEXT: &str = "@";

/// The time of day `minutes` as `8:00 AM`.
fn clock(minutes: u32) -> String {
    let (h, m) = (minutes / 60 % 24, minutes % 60);
    let (twelve, half) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    format!("{twelve}:{m:02} {half}")
}

/// The words an appointment from `from` to `to`, in minutes of the day, was given as plain text.
pub(super) fn of_appointment(from: u32, to: u32, subject: &str) -> String {
    format!("{}–{} {subject}", clock(from), clock(to))
}

/// Makes the words on `member` of the group `id` the fields of its Shape Data: of its times and subject for an appointment, of its subject for an event. A member that shows fields
/// already keeps them. One that shows words other than `built`, the plain words of what the group held, keeps them: a person typed them.
pub(super) fn follow(doc: &mut Document, page: u32, id: u32, member: u32, appointment: bool, built: &str) -> Result<(), Problem> {
    let at = draw::require_shape(doc, page, member)?;
    let parts = draw::shown_parts(doc, &at);
    if parts.iter().any(|part| matches!(part, TextPart::Fld { .. })) {
        return Ok(());
    }
    let shown = draw::text_edit::displayed(&parts);
    if !shown.is_empty() && shown != built {
        return Ok(());
    }
    draw::set_text(doc, page, member, "")?;
    let rows: &[(&str, &str, &str)] =
        if appointment { &[("", "StartTime", TIME), ("–", "EndTime", TIME), (" ", "Subject", TEXT)] } else { &[("", "Subject", TEXT)] };
    let mut placings = Vec::with_capacity(rows.len());
    for (lead, row, picture) in rows {
        let formula = format!("Sheet.{id}!Prop.{row}");
        let plan = plan(doc, &at, "custom", None, Some(&formula), Some(picture))?;
        placings.push(Placing { at: at.clone(), lead: (*lead).to_owned(), at_char: None, to_char: None, plan });
    }
    insert_fields(doc, page, &placings, &Env::none())?;
    Ok(())
}
