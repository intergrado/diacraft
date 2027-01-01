//! The blocks of a text, from what the shared reader made of it.

use craft_flow::{FBlock, FTable, Inline, Kind, Para};

use super::limits::{MAX_BLOCKS, MAX_CELLS};
use super::numbers::Numbers;
use super::runs::Held;
use super::{Documentation, lines};
use crate::block::Block;
use crate::limits::MAX_LIST_LEVEL;
use crate::run::{Run, Style};
use crate::table::{Align, Cell, Column, Table};
use crate::text_kind::TextKind;

/// The blocks read so far.
#[derive(Default)]
pub(super) struct Blocks {
    made: Vec<Block>,
    /// The code block being read, of which the reader gives each line as a paragraph.
    code: Option<String>,
    numbers: Numbers,
    held: Held,
    cells: usize,
}

impl Blocks {
    /// The blocks of `flow`.
    pub(super) fn of(flow: &[FBlock]) -> Blocks {
        let mut blocks = Blocks::default();
        for block in flow {
            match block {
                FBlock::Para(para) if is_code(para) => blocks.code_line(para),
                FBlock::Para(para) => {
                    blocks.end_code();
                    blocks.para(para);
                }
                FBlock::Table(table) => {
                    blocks.end_code();
                    blocks.table(table);
                }
            }
        }
        blocks.end_code();
        blocks
    }

    /// Whether the text holds no more blocks and table cells than one that is formatted.
    pub(super) fn are_within_limits(&self) -> bool {
        self.made.len() <= MAX_BLOCKS && self.cells <= MAX_CELLS
    }

    pub(super) fn into_documentation(self) -> Documentation {
        Documentation { blocks: self.made, plain: false, links_dropped: self.held.links_dropped, pictures: self.held.pictures }
    }

    /// Adds a paragraph, heading, quote, list item or line across the page. One with nothing to show is left out, but for a list item, whose mark shows.
    fn para(&mut self, para: &Para) {
        // A list item has one text, whatever the block in it is: a heading there stays bold, and code stays code.
        let is_in_item = para.list.is_some() || para.item.is_some();
        let base =
            Style { bold: is_in_item && matches!(para.kind, Kind::Heading(_)), code: is_in_item && para.kind == Kind::Code, ..Style::default() };
        let runs = self.held.runs(&para.inlines, base);
        if let Some(item) = &para.list {
            let (level, number) = self.numbers.item(item);
            self.made.push(Block::Text { kind: TextKind::ListItem { level, number }, runs });
            return;
        }
        let kind = match (para.item, para.kind) {
            // It goes on with the item above, whose list stays open.
            (Some(level), _) => TextKind::ListMore { level: level.min(MAX_LIST_LEVEL) },
            (None, kind) => {
                self.numbers.close();
                match kind {
                    Kind::Rule => {
                        self.made.push(Block::Rule);
                        return;
                    }
                    Kind::Heading(level) => TextKind::Heading { level: level.clamp(1, 6), anchor: None, listed: false },
                    Kind::Quote => TextKind::Quote,
                    _ => TextKind::Paragraph,
                }
            }
        };
        if !runs.is_empty() {
            self.made.push(Block::Text { kind, runs });
        }
    }

    /// Adds a table, whose first row is its header. The numbers of a list go on after it: the reader does not say whether the table stood in the list's item, and there it often does.
    fn table(&mut self, table: &FTable) {
        let mut rows = table.rows.iter();
        let Some(head) = rows.next() else { return };
        self.cells = self.cells.saturating_add(head.len().saturating_mul(table.rows.len()));
        let columns = head.iter().map(|cell| Column { share: 0, align: align(cell) }).collect();
        let header = head.iter().map(|cell| self.cell(cell)).collect();
        let rows = rows.map(|row| row.iter().map(|cell| self.cell(cell)).collect()).collect();
        self.made.push(Block::Table(Table { columns, header, rows, row_heads: false }));
    }

    /// The text of a cell, with a line break between its paragraphs.
    fn cell(&mut self, cell: &craft_flow::Cell) -> Cell {
        let mut runs = Vec::new();
        for block in &cell.blocks {
            let FBlock::Para(para) = block else { continue };
            if !runs.is_empty() {
                runs.push(Run::plain("\n"));
            }
            runs.extend(self.held.runs(&para.inlines, Style::default()));
        }
        Cell { runs }
    }

    /// Adds a line to the code block being read, or begins one with it.
    fn code_line(&mut self, para: &Para) {
        self.numbers.close();
        let line: String =
            para.inlines.iter().filter_map(|inline| if let Inline::Text(text, _) = inline { Some(text.as_str()) } else { None }).collect();
        if lines::starts_code(&line) {
            self.end_code();
        }
        let line = lines::unmarked(lines::unpadded(&line));
        match &mut self.code {
            Some(code) => {
                code.push('\n');
                code.push_str(&line);
            }
            None => self.code = Some(line.into_owned()),
        }
    }

    /// Ends the code block being read. One of blank lines alone shows nothing.
    fn end_code(&mut self) {
        if let Some(code) = self.code.take().filter(|code| !code.trim().is_empty()) {
            self.made.push(Block::Text { kind: TextKind::Code, runs: vec![Run::plain(code)] });
        }
    }
}

/// Whether `para` is a line of a code block that stands for itself, not in a list item.
fn is_code(para: &Para) -> bool {
    para.kind == Kind::Code && para.list.is_none() && para.item.is_none()
}

/// Where the text of the column under `head` stands.
fn align(head: &craft_flow::Cell) -> Align {
    let set = head.blocks.first().and_then(|block| if let FBlock::Para(para) = block { para.align } else { None });
    match set {
        Some(craft_wordmodel::Align::Center) => Align::Center,
        Some(craft_wordmodel::Align::Right) => Align::Right,
        _ => Align::Left,
    }
}
