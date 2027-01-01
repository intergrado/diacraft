//! The caption of a milestone or an interval: its date or dates and its description, as its menu shows them.

use diacraft_doc::{Shape, SheetRef};
use jiff::civil::Date;

use super::super::dates;
use super::super::parts::{held_number, own_words, prop, user};
use super::{DateForm, Role};
use crate::draw::Reader;

/// The caption of a milestone or an interval: its date or dates and its description, as its menu shows them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(in crate::solutions::schedule) struct Caption {
    start: Option<Date>,
    /// The other date of an interval.
    finish: Option<Date>,
    description: String,
    /// The form of its dates, which is that of the timeline it stands on.
    form: DateForm,
    shows_date: bool,
    shows_description: bool,
    /// Whether the description stands under the date.
    is_below: bool,
    /// Whether the shape shows its dates and its description in a block each, whose places and whose hiding follow the menu; one of an earlier release has one block for both.
    has_two: bool,
}

impl Caption {
    /// What the rows of the shape `sheet` of the role `role` say. A shape that holds no choice shows the date over the description.
    pub(in crate::solutions::schedule) fn read(reader: &Reader<'_>, sheet: &SheetRef, role: Role) -> Caption {
        let day = |row: &str| held_number(reader, sheet, &prop(row)).filter(|day| *day > 1.0).and_then(dates::date_of);
        let is_on = |row: &str| held_number(reader, sheet, &user(row)).is_none_or(|on| on != 0.0);
        // The answer for a row that no sheet holds has neither cell.
        let is_held =
            |row: &str| reader.resolver().resolve(sheet, &user(row)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some());
        let description = reader.resolver().resolve(sheet, &prop("TaskName")).and_then(|found| found.value.cell);
        Caption {
            start: day("Start"),
            finish: day("Finish").filter(|_| role.is_interval()),
            description: description.and_then(|cell| cell.value.as_ref()).map(|text| text.text().to_owned()).unwrap_or_default(),
            form: DateForm::beside(reader, sheet),
            shows_date: is_on("ShowDate"),
            shows_description: is_on("ShowDescription"),
            is_below: is_on("DescriptionBelow"),
            has_two: is_held("WordsLow"),
        }
    }

    /// The date of a milestone, or both dates of an interval.
    fn days(&self) -> String {
        match (self.start, self.finish) {
            (Some(start), Some(finish)) => format!("{} – {}", self.form.words(start), self.form.words(finish)),
            (Some(start), None) => self.form.words(start),
            _ => String::new(),
        }
    }

    fn description(&self) -> &str {
        &self.description
    }

    /// The members of the group `shape` that show the caption, by their places in its list, each with its words.
    pub(in crate::solutions::schedule) fn blocks(&self, shape: &Shape) -> Vec<(u32, String)> {
        let from_the_end = |back: usize| shape.children.len().checked_sub(back).and_then(|place| u32::try_from(place).ok());
        let (last, before) = (from_the_end(1), from_the_end(2));
        if self.has_two {
            let texts = [(before, self.days()), (last, self.description.clone())];
            texts.into_iter().filter_map(|(member, words)| Some((member?, words))).collect()
        } else {
            last.map(|member| (member, self.words())).into_iter().collect()
        }
    }

    /// The members of the group `shape` that this caption gives other words, each with those. A member keeps the words that a person wrote: it is given others only where it shows what `was`, the caption
    /// before, said, in any form of a date.
    pub(in crate::solutions::schedule) fn retold(&self, was: &Caption, shape: &Shape) -> Vec<(u32, String)> {
        let says = self.blocks(shape);
        if says == was.blocks(shape) {
            return Vec::new();
        }
        let said: Vec<Vec<(u32, String)>> = DateForm::every().map(|form| Caption { form, ..was.clone() }.blocks(shape)).collect();
        let shows = |member: u32| usize::try_from(member).ok().and_then(|place| shape.children.get(place)).and_then(|shape| own_words(shape));
        says.into_iter()
            .filter(|(member, words)| {
                let shown = shows(*member).unwrap_or_default();
                shown != words.trim() && said.iter().flatten().any(|(of, old)| of == member && old.trim() == shown)
            })
            .collect()
    }

    /// The words in one block, a line for the dates and one for the description, as the menu shows them.
    fn words(&self) -> String {
        let days = if self.shows_date { self.days() } else { String::new() };
        let description = if self.shows_description { self.description() } else { "" };
        let lines = if self.is_below { [days.as_str(), description] } else { [description, days.as_str()] };
        lines.into_iter().filter(|line| !line.is_empty()).collect::<Vec<_>>().join("\n")
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/schedule/timeline/caption/tests.rs"]
mod tests;
