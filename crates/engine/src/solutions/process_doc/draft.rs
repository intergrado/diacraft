//! A report while it is written: it takes chapters, texts and tables, and counts what a documentation loses on the way.

use diacraft_report::limits::MAX_HEADING_LEVEL;
use diacraft_report::markdown::Documentation;
use diacraft_report::{Anchor, Block, Cell, Column, Picture, Report, Run, Style, Table, TextKind};

use crate::draw::Problem;

/// A report while it is written.
#[derive(Debug, Default)]
pub(super) struct Draft {
    pub(super) report: Report,
    pub(super) links_dropped: u32,
    pub(super) documentation_plain: u32,
}

impl Draft {
    /// Begins a chapter: a heading with a number, which links reach by `anchor`. A level past the deepest is the deepest.
    pub(super) fn chapter(&mut self, level: usize, heading: &str, anchor: Anchor) -> Result<(), Problem> {
        self.heading(level, heading, Some(anchor))
    }

    /// Adds a heading without a number, which the table of contents does not list.
    pub(super) fn plain_heading(&mut self, level: usize, heading: &str) -> Result<(), Problem> {
        self.heading(level, heading, None)
    }

    pub(super) fn paragraph(&mut self, runs: Vec<Run>) -> Result<(), Problem> {
        self.push(Block::Text { kind: TextKind::Paragraph, runs })
    }

    /// Adds a documentation of the chapter of the level `below`. Its headings have no number and stand below the chapter's.
    pub(super) fn documentation(&mut self, read: Documentation, below: usize) -> Result<(), Problem> {
        self.links_dropped = self.links_dropped.saturating_add(read.links_dropped);
        self.documentation_plain = self.documentation_plain.saturating_add(u32::from(read.plain));
        for mut block in read.blocks {
            if let Block::Text { kind: TextKind::Heading { level, anchor, listed }, .. } = &mut block {
                *level = deepest_at(below.saturating_add(usize::from(*level)));
                (*anchor, *listed) = (None, false);
            }
            self.push(block)?;
        }
        Ok(())
    }

    /// Adds a table, but for one without a row.
    pub(super) fn table(&mut self, table: Table) -> Result<(), Problem> {
        if table.rows.is_empty() { Ok(()) } else { self.push(Block::Table(table)) }
    }

    pub(super) fn picture(&mut self, picture: Picture) -> Result<(), Problem> {
        self.push(Block::Picture(picture))
    }

    fn heading(&mut self, level: usize, heading: &str, anchor: Option<Anchor>) -> Result<(), Problem> {
        let kind = TextKind::Heading { level: deepest_at(level), listed: anchor.is_some(), anchor };
        self.push(Block::Text { kind, runs: vec![Run::plain(heading)] })
    }

    fn push(&mut self, block: Block) -> Result<(), Problem> {
        self.report.push(block).map_err(|e| Problem::failed(format!("The process document cannot be made: {e}.")))
    }
}

/// `level` as a heading takes it: from 1 to the deepest there is.
fn deepest_at(level: usize) -> u8 {
    u8::try_from(level).unwrap_or(MAX_HEADING_LEVEL).clamp(1, MAX_HEADING_LEVEL)
}

/// A table whose columns have the parts `shares` of the width, with the heads `header` over them; none for no heads.
pub(super) fn table_of(shares: &[u16], header: &[&str], rows: Vec<Vec<Cell>>) -> Table {
    let columns = shares.iter().map(|share| Column { share: *share, ..Column::default() }).collect();
    Table { columns, header: header.iter().map(|head| cell(head)).collect(), rows, row_heads: header.is_empty() }
}

/// A cell of `text` alone.
pub(super) fn cell(text: &str) -> Cell {
    Cell { runs: if text.is_empty() { Vec::new() } else { vec![Run::plain(text)] } }
}

/// `text` in bold.
pub(super) fn bold(text: &str) -> Run {
    Run { style: Style { bold: true, ..Style::default() }, ..Run::plain(text) }
}

/// A cell of the names `names`, each with its link, parted by commas.
pub(super) fn listed(names: Vec<Run>) -> Cell {
    let mut runs = Vec::with_capacity(names.len().saturating_mul(2));
    for name in names {
        if !runs.is_empty() {
            runs.push(Run::plain(", "));
        }
        runs.push(name);
    }
    Cell { runs }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process_doc/draft/tests.rs"]
mod tests;
