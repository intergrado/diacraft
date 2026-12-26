//! What a row of Shape Data says, cell by cell, as the file gives it: the cells of a field, or of a row of a table, and the difference of two.

use diacraft_bpmn::write::model::{Row, Text};

use super::value;
use crate::draw::shapedata::{Field, Kind, is_language_tag};
use crate::stencil::dress::{FieldDef, FieldKind};

/// The cells of a row, each as the file says it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Said {
    label: String,
    /// The word of the kind, `None` for one that is none of the eight.
    kind: Option<&'static str>,
    value: String,
    unit: Option<String>,
    format: String,
    prompt: String,
    sort: String,
    hidden: bool,
    ask: bool,
    calendar: u32,
    language: Option<String>,
}

impl Said {
    pub(super) fn of_field(field: &Field) -> Said {
        let (value, unit) = value::plain(field);
        Said {
            label: field.label.clone(),
            kind: field.known.then(|| field.kind.word()),
            value,
            unit,
            format: field.format.clone(),
            prompt: field.prompt.clone(),
            sort: field.sort_key.clone(),
            hidden: field.invisible,
            ask: field.ask,
            calendar: field.calendar.unwrap_or_default(),
            language: field.lang_id.clone().filter(|tag| is_language_tag(tag)),
        }
    }

    /// The cells that a drop of a part of a pool makes of the row `def`, the `place`th of its table.
    pub(super) fn of_table(def: &FieldDef, place: usize, hidden: bool) -> Said {
        let (kind, format) = match def.kind {
            FieldKind::String => (Kind::String, ""),
            FieldKind::FixedList(items) => (Kind::FixedList, items),
            FieldKind::Boolean => (Kind::Boolean, ""),
            FieldKind::Number => (Kind::Number, ""),
            FieldKind::VariableList(items) => (Kind::VariableList, items),
            FieldKind::Date => (Kind::Date, ""),
            FieldKind::Currency => (Kind::Currency, ""),
        };
        let value = if kind == Kind::Boolean { value::truth_word(def.value) } else { def.value.to_owned() };
        Said {
            label: def.label.to_owned(),
            kind: Some(kind.word()),
            value,
            format: format.to_owned(),
            prompt: def.prompt.to_owned(),
            sort: format!("{:04}", place.saturating_add(1)),
            hidden,
            ..Said::default()
        }
    }

    pub(super) fn value(&self) -> &str {
        &self.value
    }

    /// The same row with the text `value` in it.
    pub(super) fn with_value(&self, value: &str) -> Said {
        Said { value: value.to_owned(), unit: None, ..self.clone() }
    }

    /// The same row, hidden or shown as `hidden` says when it says something.
    pub(super) fn with_hidden(self, hidden: Option<bool>) -> Said {
        Said { hidden: hidden.unwrap_or(self.hidden), ..self }
    }

    /// Whether the value is an item of the row's list, or the row has none.
    pub(super) fn is_an_item(&self) -> bool {
        self.format.is_empty() || self.format.split(';').any(|item| item == self.value)
    }

    /// The row `name` as the file says it, `None` for one that is empty or that says nothing its master does not.
    pub(super) fn row(&self, name: &str, master: Option<&Said>) -> Option<Row> {
        if self.value.is_empty() && master.is_none_or(|master| master.value.is_empty()) {
            return None;
        }
        match master {
            None => Some(self.whole(name)),
            Some(master) => self.changed(name, master),
        }
    }

    /// A row of a person's own: every cell that says something.
    fn whole(&self, name: &str) -> Row {
        let said = |text: &str| (!text.is_empty()).then(|| Text::from(text));
        Row {
            name: name.into(),
            label: said(&self.label),
            kind: self.kind.map(Text::from),
            value: said(&self.value),
            unit: self.unit.as_deref().map(Text::from),
            format: said(&self.format),
            prompt: said(&self.prompt),
            sort: said(&self.sort),
            is_hidden: self.hidden.then_some(true),
            asks: self.ask.then_some(true),
            calendar: (self.calendar != 0).then(|| self.calendar.to_string().into()),
            language: self.language.as_deref().map(Text::from),
        }
    }

    /// A row that the master has: its name and the cells that differ, `None` when none does. The value and its unit go together, for a number is read with its unit.
    fn changed(&self, name: &str, master: &Said) -> Option<Row> {
        let said = |mine: &str, theirs: &str| (mine != theirs).then(|| Text::from(mine));
        let value_differs = self.value != master.value || self.unit != master.unit;
        let row = Row {
            name: name.into(),
            label: said(&self.label, &master.label),
            kind: self.kind.filter(|_| self.kind != master.kind).map(Text::from),
            value: value_differs.then(|| self.value.as_str().into()),
            unit: self.unit.as_deref().filter(|_| value_differs).map(Text::from),
            format: said(&self.format, &master.format),
            prompt: said(&self.prompt, &master.prompt),
            sort: said(&self.sort, &master.sort),
            is_hidden: (self.hidden != master.hidden).then_some(self.hidden),
            asks: (self.ask != master.ask).then_some(self.ask),
            calendar: (self.calendar != master.calendar).then(|| self.calendar.to_string().into()),
            language: self.language.as_deref().filter(|_| self.language != master.language).map(Text::from),
        };
        let nothing = Row { name: row.name.clone(), ..Row::default() };
        (row != nothing).then_some(row)
    }
}
