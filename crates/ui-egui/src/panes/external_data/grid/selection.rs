//! The rows selected on one tab: which, the focus row, which the keys move and the entries of the row menu that act on one row act on, and
//! the row a run with Shift begins at.

use std::collections::BTreeSet;

/// The rows selected on one tab.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Selection {
    pub(crate) rows: BTreeSet<u32>,
    /// The focus row: the row the keys move from and the menu is about.
    pub(crate) focus: Option<u32>,
    /// The row a run with Shift begins at: the focus row of the last press or key that was no run.
    anchor: Option<u32>,
    /// A focus row and the line it was last drawn on, from which the nearest row is taken when the focus row is gone.
    pub(crate) place: Option<(u32, usize)>,
}

impl Selection {
    /// A click: the row alone.
    pub(crate) fn only(&mut self, row: u32) {
        self.rows = BTreeSet::from([row]);
        self.focus = Some(row);
        self.anchor = Some(row);
    }

    /// Ctrl+click: the row joins the others, or leaves them.
    pub(crate) fn toggle(&mut self, row: u32) {
        if !self.rows.remove(&row) {
            self.rows.insert(row);
        }
        self.focus = Some(row);
        self.anchor = Some(row);
    }

    /// Shift+click: the run of rows from the anchor to `row` as `lines` shows them, top to bottom, in place of what was selected, or with it when `add`. With no anchor
    /// among the lines it is a click. The focus row is the anchor, so that another Shift+click runs from it again.
    pub(crate) fn run_to(&mut self, lines: &[u32], row: u32, add: bool) {
        if self.run(lines, row, add) {
            self.focus = self.anchor;
        }
    }

    /// Shift with a key: the same run, with `row` as the new focus row. A run that has no anchor among the lines begins at `from`, the current row.
    pub(crate) fn extend_to(&mut self, lines: &[u32], from: u32, row: u32, add: bool) {
        if !self.anchor.is_some_and(|anchor| lines.contains(&anchor)) {
            self.anchor = Some(from);
        }
        if self.run(lines, row, add) {
            self.focus = Some(row);
        }
    }

    /// Selects the run from the anchor to `row`; where there is none, `row` alone. → whether it was a run.
    fn run(&mut self, lines: &[u32], row: u32, add: bool) -> bool {
        let place = |id: u32| lines.iter().position(|&line| line == id);
        let (Some(from), Some(to)) = (self.anchor.and_then(place), place(row)) else {
            self.only(row);
            return false;
        };
        if !add {
            self.rows.clear();
        }
        self.rows.extend(lines.iter().skip(from.min(to)).take(from.abs_diff(to) + 1).copied());
        true
    }

    /// Ctrl with a key: `row` is the focus row, and what is selected stays.
    pub(crate) fn move_to(&mut self, row: u32) {
        self.focus = Some(row);
    }

    /// Exactly the rows `rows`. The focus row and the anchor stay when they are among them, else they are the first of them.
    pub(crate) fn take(&mut self, rows: &[u32]) {
        self.rows = rows.iter().copied().collect();
        self.focus = self.focus.filter(|focus| self.rows.contains(focus)).or_else(|| rows.first().copied());
        self.anchor = self.anchor.filter(|anchor| self.rows.contains(anchor)).or(self.focus);
    }

    /// Brings the selection in line with `lines`, the rows there are now: those that are gone leave it, and a focus row that is gone gives way to the row on the line it
    /// stood on, or on the last one.
    pub(crate) fn keep(&mut self, lines: &[u32]) {
        let there: BTreeSet<u32> = lines.iter().copied().collect();
        self.rows.retain(|row| there.contains(row));
        if let Some(focus) = self.focus {
            match lines.iter().position(|&row| row == focus) {
                Some(line) => self.place = Some((focus, line)),
                None => {
                    let stood = self.place.filter(|&(row, _)| row == focus).map_or(0, |(_, line)| line);
                    self.focus = lines.get(stood.min(lines.len().saturating_sub(1))).copied();
                }
            }
        }
        self.anchor = self.anchor.filter(|anchor| there.contains(anchor)).or(self.focus);
    }

    /// A right click: a row that is selected keeps the selection and becomes the focus row; another is selected alone first.
    pub(crate) fn context(&mut self, row: u32) {
        if self.rows.contains(&row) {
            self.focus = Some(row);
            self.anchor = Some(row);
        } else {
            self.only(row);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/panes/external_data/grid/selection/tests.rs"]
mod tests;
