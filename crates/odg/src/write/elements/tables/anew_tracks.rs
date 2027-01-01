//! The rows and columns of a table that a save writes anew take the sizes the save asks for: each one whose style says another size names an automatic style that says it.

use diacraft_doc::{RawElement, RawNode, local_name};

use super::anew::{charge_element, row_mut};
use super::made_styles::{prefix_of, set_attribute};
use super::room::Room;
use super::rows::hundredths;
use super::tags::column_in;
use crate::ns::TABLE;
use crate::table::counts::stated_in;
use crate::table::kept_tracks::{COLUMNS, ROWS, attribute};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;

impl Editor<'_, '_> {
    /// Gives each row of `table` a style that says its height in `heights`, in inches, by the row's place; none when `heights` is empty.
    pub(super) fn row_heights_anew(&mut self, table: &mut RawElement, heights: &[f64], room: &mut Room) -> Result<(), WriteError> {
        for (at, height) in heights.iter().enumerate() {
            let Some(wanted) = hundredths(*height) else { continue };
            self.work.charge_steps(table.children.len())?;
            let at = u32::try_from(at).unwrap_or(u32::MAX);
            let Some(row) = row_mut(table, at, (&mut *room, &mut *self.work, self.limits))? else { continue };
            let named = attribute(row, "style-name").map(str::to_owned);
            if self.track_says(&ROWS, named.as_deref(), wanted) {
                continue;
            }
            if let Some(name) = self.track_style(&ROWS, named.as_deref(), wanted)? {
                let prefix = prefix_of(&row.name, "table").to_owned();
                set_attribute(row, "style-name", &name, &prefix);
            }
        }
        Ok(())
    }

    /// Gives each column of `table` that has a width in `widths`, in inches by the column's place, a style that says it. The columns that rows have and that no element declares get elements.
    pub(super) fn column_widths_anew(&mut self, table: &mut RawElement, widths: &[Option<f64>], room: &mut Room) -> Result<(), WriteError> {
        if widths.iter().all(Option::is_none) {
            return Ok(());
        }
        let paths = column_paths(table);
        let mut first = 0usize;
        for path in &paths {
            self.work.charge_steps(1)?;
            let Some(column) = element_at(table, path) else { continue };
            let repeated = stated_in(column, "number-columns-repeated") as usize;
            let wanted = widths.get(first).copied().flatten().and_then(hundredths);
            first = first.saturating_add(repeated);
            let Some(wanted) = wanted else { continue };
            let named = attribute(column, "style-name").map(str::to_owned);
            if self.track_says(&COLUMNS, named.as_deref(), wanted) {
                continue;
            }
            if let Some(name) = self.track_style(&COLUMNS, named.as_deref(), wanted)? {
                set_style_name(column, &name);
            }
        }
        self.columns_declared_anew(table, (paths.last(), first), widths, room)
    }

    /// Adds an element for each column of `widths` from `declared` on, after the last column element.
    fn columns_declared_anew(
        &mut self,
        table: &mut RawElement,
        (last, declared): (Option<&Vec<usize>>, usize),
        widths: &[Option<f64>],
        room: &mut Room,
    ) -> Result<(), WriteError> {
        let (Some(last), Some(extra)) = (last, widths.get(declared..)) else { return Ok(()) };
        if extra.is_empty() {
            return Ok(());
        }
        let Some((at, above)) = last.split_last() else { return Ok(()) };
        let Some(column) = element_at(table, last) else { return Ok(()) };
        let name = column.name.clone();
        let mut made = Vec::new();
        for width in extra {
            let mut element = RawElement { name: column_in(&name).into(), attrs: diacraft_doc::RawAttrs::default(), children: Vec::new() };
            charge_element(&element, room, self.work, self.limits)?;
            if let Some(wanted) = width.and_then(hundredths)
                && let Some(style) = self.track_style(&COLUMNS, None, wanted)?
            {
                set_style_name(&mut element, &style);
            }
            made.push(RawNode::Element(element));
        }
        let holder = if above.is_empty() { Some(table) } else { element_at(table, above) };
        if let Some(holder) = holder {
            let after = at.saturating_add(1).min(holder.children.len());
            holder.children.splice(after..after, made);
        }
        Ok(())
    }
}

/// Gives `element` its `style-name` attribute under the prefix of its name, or under one declared for the table namespace where its name has none.
fn set_style_name(element: &mut RawElement, name: &str) {
    if let Some((prefix, _)) = element.name.split_once(':') {
        let prefix = prefix.to_owned();
        set_attribute(element, "style-name", name, &prefix);
        return;
    }
    if !element.attrs.iter().any(|(key, _)| key == "xmlns:table") {
        element.attrs.push("xmlns:table", TABLE);
    }
    set_attribute(element, "style-name", name, "table");
}

/// The places among the nodes, from `table` down, of each column element, in the order of the table.
fn column_paths(table: &RawElement) -> Vec<Vec<usize>> {
    let mut paths = Vec::new();
    let mut open = vec![(Vec::new(), table.children.iter().enumerate())];
    while let Some((above, nodes)) = open.last_mut() {
        let Some((at, node)) = nodes.next() else {
            open.pop();
            continue;
        };
        let RawNode::Element(child) = node else { continue };
        let mut path = above.clone();
        path.push(at);
        match local_name(&child.name) {
            "table-column" => paths.push(path),
            "table-columns" | "table-header-columns" | "table-column-group" => open.push((path, child.children.iter().enumerate())),
            _ => {}
        }
    }
    paths
}

/// The element at `path` below `table`.
fn element_at<'a>(table: &'a mut RawElement, path: &[usize]) -> Option<&'a mut RawElement> {
    path.iter().try_fold(table, |element, &at| match element.children.get_mut(at) {
        Some(RawNode::Element(child)) => Some(child),
        _ => None,
    })
}
