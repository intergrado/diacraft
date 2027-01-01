//! The widths of the columns of a table the file holds: each column that the save gives a width names an automatic style that says it.

use super::rows::hundredths;
use super::tags::{self, count};
use crate::ns::TABLE;
use crate::table::kept_tracks::COLUMNS;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::ColumnTag;
use crate::write::splice::escape_value;

impl Editor<'_, '_> {
    /// Gives each column of a table the file holds that has a width in `widths`, in inches by the column's place, a style that says it; `columns` are the column elements the scan noted. The
    /// columns that rows have and that no element declares get elements after the last.
    pub(super) fn write_column_widths(&mut self, columns: &[ColumnTag], widths: &[Option<f64>]) -> Result<(), WriteError> {
        if widths.iter().all(Option::is_none) {
            return Ok(());
        }
        self.index_row_styles()?;
        let mut first = 0usize;
        for column in columns {
            self.work.charge_steps(1)?;
            let wanted = widths.get(first).copied().flatten().and_then(hundredths);
            first = first.saturating_add(count(self.bytes, column.open, "number-columns-repeated") as usize);
            let Some(wanted) = wanted else { continue };
            let named = tags::attribute(self.bytes, column.open, "style-name");
            let style = named.as_ref().map(|attr| crate::package::unescape(attr.value.as_bytes()));
            if self.track_says(&COLUMNS, style.as_deref(), wanted) {
                continue;
            }
            if let Some(name) = self.track_style(&COLUMNS, style.as_deref(), wanted)? {
                self.drop_column_style(style.as_deref());
                self.name_track_style((column.open, Some(column.scope)), named, &name)?;
            }
        }
        match (columns.last(), widths.get(first..)) {
            (Some(last), Some(extra)) if !extra.is_empty() => self.declare_columns(last, extra),
            _ => Ok(()),
        }
    }

    /// Puts an element for each width of `extra` after the column element `last`.
    fn declare_columns(&mut self, last: &ColumnTag, extra: &[Option<f64>]) -> Result<(), WriteError> {
        let element = self.name_at(last.open).into_owned();
        let (prefix, declare) = self.attribute_prefix(&element, Some(last.scope), (TABLE, "table"));
        let mut added = String::new();
        for width in extra {
            self.work.charge_steps(1)?;
            let style = match width.and_then(hundredths) {
                Some(wanted) => self.track_style(&COLUMNS, None, wanted)?,
                None => None,
            };
            let style = style.map(|name| format!("{declare} {prefix}:style-name=\"{}\"", escape_value(&name, b'"'))).unwrap_or_default();
            // The file decides how long the name of the element is, so each element is counted before it is kept: it, its style and `<` and `/>`.
            self.take_room(element.len().saturating_add(style.len()).saturating_add(3))?;
            added.push_str(&format!("<{element}{style}/>"));
        }
        self.splicer.insert(last.end, added);
        Ok(())
    }
}
