//! The lists open around the block being written, so that a flat list of items becomes nested lists.

use super::out::Out;
use crate::error::Error;
use crate::limits::MAX_LIST_LEVEL;

/// The open lists, the outermost first: the list at index n is at level n, inside the open item of the list before it.
#[derive(Default)]
pub(super) struct Lists {
    open: Vec<Open>,
}

/// One open list.
#[derive(Clone, Copy)]
struct Open {
    numbered: bool,
    /// The number its next item has unless the item says another.
    next: u32,
}

/// What an item does to the open lists.
struct Step {
    /// The lists closed, the innermost first.
    close: usize,
    /// The bullet lists opened for levels that are skipped, each with one item that has no marker.
    wrappers: usize,
    /// Whether a list is opened for the item itself.
    opens: bool,
}

impl Lists {
    /// Opens an item at `level`, with `number` for a numbered list. Its content is written after.
    pub(super) fn item(&mut self, out: &mut Out<'_>, level: u8, number: Option<u32>) -> Result<(), Error> {
        let step = step(&self.open, usize::from(level.min(MAX_LIST_LEVEL)), number.is_some());
        for _ in 0..step.close {
            self.pop(out)?;
        }
        if step.opens {
            for _ in 0..step.wrappers {
                self.begin(out, None)?;
                out.push("<li style=\"list-style-type:none\">")?;
            }
            self.begin(out, number)?;
            out.push("<li>")?;
        } else {
            out.push("</li>\n")?;
            match (self.open.last(), number) {
                (Some(list), Some(number)) if number != list.next => out.push(&format!("<li value=\"{number}\">"))?,
                _ => out.push("<li>")?,
            }
        }
        if let (Some(list), Some(number)) = (self.open.last_mut(), number) {
            list.next = number.saturating_add(1);
        }
        Ok(())
    }

    /// Closes the lists below `level`, so that a further paragraph stands inside the item above.
    pub(super) fn more(&mut self, out: &mut Out<'_>, level: u8) -> Result<(), Error> {
        while self.open.len() > usize::from(level.min(MAX_LIST_LEVEL)) + 1 {
            self.pop(out)?;
        }
        out.fresh_line()
    }

    /// Closes every list.
    pub(super) fn close(&mut self, out: &mut Out<'_>) -> Result<(), Error> {
        while !self.open.is_empty() {
            self.pop(out)?;
        }
        Ok(())
    }

    /// Opens a list, numbered when `number` is given.
    fn begin(&mut self, out: &mut Out<'_>, number: Option<u32>) -> Result<(), Error> {
        out.fresh_line()?;
        match number {
            None => out.push("<ul>\n")?,
            Some(1) => out.push("<ol>\n")?,
            Some(start) => out.push(&format!("<ol start=\"{start}\">\n"))?,
        }
        self.open.push(Open { numbered: number.is_some(), next: number.unwrap_or(0) });
        Ok(())
    }

    /// Closes the innermost list and its item.
    fn pop(&mut self, out: &mut Out<'_>) -> Result<(), Error> {
        match self.open.pop() {
            Some(list) if list.numbered => out.push("</li>\n</ol>\n"),
            Some(_) => out.push("</li>\n</ul>\n"),
            None => Ok(()),
        }
    }
}

/// What an item at index `depth` does to the lists `open`.
fn step(open: &[Open], depth: usize, numbered: bool) -> Step {
    let close = open.len().saturating_sub(depth.saturating_add(1));
    match open.get(depth) {
        Some(list) if list.numbered == numbered => Step { close, wrappers: 0, opens: false },
        Some(_) => Step { close: close.saturating_add(1), wrappers: 0, opens: true },
        None => Step { close, wrappers: depth.saturating_sub(open.len()), opens: true },
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/report/src/html/lists/tests.rs"]
mod tests;
