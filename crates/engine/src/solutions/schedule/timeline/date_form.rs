//! The form that a timeline shows its dates in (`docs/commands/diagrams.md`).

use std::iter::once;

use diacraft_calc::{Value, field_text};
use diacraft_doc::{Owner, SheetRef};
use jiff::civil::Date;

use super::super::dates;
use super::super::parts::{held_number, id_of, user};
use crate::draw::fields::SHAPE_DATE_PICTURES;
use crate::draw::{Reader, page_index};

/// The form of a timeline that was given none: `28 Nov 2026`.
const OF_A_DROP: &str = "d MMM yyyy";

/// The form that a timeline shows its dates in: one of those that Shape Data has for a date, or that of a drop. The marks, the milestones and the intervals of the timeline show theirs in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateForm(&'static str);

impl DateForm {
    /// Every form, that of a drop first.
    pub fn every() -> impl Iterator<Item = DateForm> {
        once(DateForm::default()).chain(SHAPE_DATE_PICTURES.into_iter().map(|(_, picture)| DateForm(picture)))
    }

    /// The form that is written `picture`, `yyyy-MM-dd` for one.
    pub fn of_picture(picture: &str) -> Option<DateForm> {
        DateForm::every().find(|form| form.0 == picture)
    }

    pub fn picture(self) -> &'static str {
        self.0
    }

    /// `date` in this form, in English.
    pub(in crate::solutions::schedule) fn words(self, date: Date) -> String {
        if self == DateForm::default() {
            return dates::date_words(date);
        }
        field_text(&Value::date(dates::serial(date)), &format!("{{{{{}}}}}", self.0), None).unwrap_or_else(|| dates::date_words(date))
    }

    /// The form of the timeline `sheet`: that of a drop for one of an earlier release, which holds none, and for one whose row holds other words.
    fn of(reader: &Reader<'_>, sheet: &SheetRef) -> DateForm {
        let held = reader.resolver().resolve(sheet, &user("DateFormat")).and_then(|found| found.value.cell);
        held.and_then(|cell| cell.value.as_ref()).and_then(|text| DateForm::of_picture(text.text())).unwrap_or_default()
    }

    /// The form of the timeline that the shape `sheet` of a page stands on; that of a drop for a shape on none.
    pub(super) fn beside(reader: &Reader<'_>, sheet: &SheetRef) -> DateForm {
        let SheetRef::Shape(at) = sheet else { return DateForm::default() };
        let Owner::Page(page) = at.owner else { return DateForm::default() };
        let named = held_number(reader, sheet, &user("Timeline")).and_then(id_of);
        let timeline = named.and_then(|id| page_index::find_shape(reader.doc(), page, id));
        timeline.map(|at| DateForm::of(reader, &SheetRef::Shape(at))).unwrap_or_default()
    }
}

impl Default for DateForm {
    fn default() -> DateForm {
        DateForm(OF_A_DROP)
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/schedule/timeline/date_form/tests.rs"]
mod tests;
