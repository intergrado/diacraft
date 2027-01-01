//! The words of one cell: the changed paragraphs of its own `text:p`, and of the covered cells whose words are drawn with its own, as a shape's text is written.

use std::collections::HashMap;

use diacraft_doc::{Resolver, Shape, TextPart};

use super::WORDS_NO_TABLE;
use super::tags::{self, Columns, attributes, holding};
use super::words::holds_words;
use crate::table::edit::{CellEdit, TableEdit};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{CellTag, Kid, Kind, RowTag, ScanShape};
use crate::write::paragraphs::stop_gap;
use crate::write::paragraphs::text::{TextEdit, text_edit_in_markup};

/// The attributes of a cell that say a value the new words are not: their prefix is `office`.
const VALUE_ATTRIBUTES: [&str; 7] = ["value-type", "value", "string-value", "boolean-value", "date-value", "time-value", "currency"];

/// The places of the rows of a table ([`tags::rows_of`]), each with the places of its cells.
type Places<'t> = [(u32, u32, Columns<'t>)];

impl Editor<'_, '_> {
    /// Writes the words of each cell of `edit` whose words differ from the file's.
    pub(super) fn write_cells(&mut self, rows: &[RowTag], edit: &TableEdit, who: (usize, u32)) -> Result<(), WriteError> {
        if !edit.cells.iter().any(|cell| cell.differs) {
            return Ok(());
        }
        let bytes = self.bytes;
        let places: Vec<(u32, u32, Columns<'_>)> =
            tags::rows_of(bytes, rows).into_iter().map(|(first, repeated, row)| (first, repeated, tags::columns_of(bytes, row))).collect();
        self.work.charge_steps(places.iter().map(|(_, _, cells)| cells.len().saturating_add(1)).sum())?;
        for cell in edit.cells.iter().filter(|cell| cell.differs) {
            self.work.charge_steps(1)?;
            self.write_cell(&places, cell, who)?;
        }
        Ok(())
    }

    fn write_cell(&mut self, places: &Places<'_>, cell: &CellEdit, who: (usize, u32)) -> Result<(), WriteError> {
        let (anchor, covered) = self.elements_of(places, (cell.row, cell.column), cell.spans)?;
        let shape = self.shape_of_cell(anchor, &covered)?;
        self.drop_value(anchor);
        if !shows_words(&cell.new) {
            self.remove_paragraphs(&shape);
            return Ok(());
        }
        let has_paragraphs = !self.holds_no_paragraph(&shape);
        let old = cell.old.as_deref().filter(|_| has_paragraphs);
        let Some(mut edit) = self.edit_of(old, &cell.new)? else { return Ok(()) };
        if old.is_some() && !self.has_spans(&shape) {
            edit.keep_plain();
        }
        if old.is_some() {
            self.retext(&shape, &edit, who, None)?;
            return Ok(());
        }
        self.remove_paragraphs(&shape);
        let (text, done) = self.first_paragraphs(&shape, &edit)?;
        self.note_links_left(done.links_left, who)?;
        if anchor.end == anchor.open.1 {
            let name = self.name_at(anchor.open).into_owned();
            self.splicer.replace(anchor.open.1.saturating_sub(2), anchor.open.1, format!(">{text}</{name}>"));
        } else {
            self.splicer.insert(anchor.close_start, text);
        }
        Ok(())
    }

    /// Whether a paragraph of the cell holds a `text:span`.
    fn has_spans(&self, shape: &ScanShape) -> bool {
        self.kids_of(shape).iter().any(|kid| match *kid {
            Kid::Para { open, close_start, empty: false, .. } => {
                self.bytes.get(open.1..close_start).is_some_and(|content| content.windows(6).any(|at| at == b":span "))
            }
            _ => false,
        })
    }

    /// The change from the words of `old`, or from none, to those of `new`.
    pub(super) fn edit_of(&mut self, old: Option<&Shape>, new: &Shape) -> Result<Option<TextEdit>, WriteError> {
        let mut empty = Shape::clone(new);
        empty.text = None;
        let doc = self.doc;
        let palette = |index: i64| doc.color(index).map(|colour| format!("#{}", colour.hex().to_ascii_lowercase()));
        let room = (&mut self.work.cells_compared, &mut self.work.memory_room);
        let old = old.unwrap_or(&empty);
        let mut edit = text_edit_in_markup(old, new, &palette, room, false).map_err(WriteError::Unsupported)?;
        stop_gap::say_edit_gaps(&Resolver::new(doc), (old, new), edit.as_mut());
        Ok(edit)
    }

    /// The element of the cell at `place`, which covers `spans`, and the kids of the cells under it that are drawn with its own.
    fn elements_of<'t>(
        &mut self,
        places: &Places<'t>,
        (row, column): (u32, u32),
        (rows, columns): (u32, u32),
    ) -> Result<(&'t CellTag, Vec<usize>), WriteError> {
        let cell_at = |row: u32, column: u32| holding(places, row).and_then(|(_, _, cells)| holding(cells, column)).map(|&(_, _, cell)| cell);
        let Some(anchor) = cell_at(row, column) else { return Err(WriteError::Mismatch(WORDS_NO_TABLE)) };
        let mut covered = Vec::new();
        let grid = places.last().map_or(0, |(first, repeated, _)| first.saturating_add(*repeated));
        for down in 0..rows.min(grid) {
            for right in u32::from(down == 0)..columns {
                let Some(cell) = cell_at(row.saturating_add(down), column.saturating_add(right)) else { break };
                self.work.charge_steps(1)?;
                self.drawn_kids(cell, &mut covered);
            }
        }
        Ok((anchor, covered))
    }

    /// Adds the places of the kids of a covered cell that are drawn: each paragraph and each list that holds words, with all that is in the list.
    fn drawn_kids(&self, cell: &CellTag, out: &mut Vec<usize>) {
        let mut is_drawn = false;
        for at in cell.kids.0 as usize..cell.kids.1 as usize {
            match self.kids.get(at) {
                Some(&(Kid::Para { lead, end, list: None, .. } | Kid::List { lead, end, .. })) => {
                    is_drawn = holds_words(self.bytes.get(lead..end).unwrap_or_default())
                }
                Some(Kid::Item { .. } | Kid::Para { .. }) => {}
                _ => continue,
            }
            if is_drawn {
                out.push(at);
            }
        }
    }

    /// The shape that stands for a cell to the writer of a shape's text: the kids of its element, and after them the kids `covered` of those under it.
    fn shape_of_cell(&mut self, anchor: &CellTag, covered: &[usize]) -> Result<ScanShape, WriteError> {
        let kids = if covered.is_empty() {
            anchor.kids
        } else {
            let start = self.kids.len();
            let mut moved: HashMap<usize, usize> = HashMap::new();
            for at in (anchor.kids.0 as usize..anchor.kids.1 as usize).chain(covered.iter().copied()) {
                let Some(mut kid) = self.kids.get(at).cloned() else { continue };
                self.work.charge_steps(1)?;
                if let Kid::Para { item, list, .. } = &mut kid {
                    *item = item.and_then(|of| moved.get(&of).copied());
                    *list = list.and_then(|of| moved.get(&of).copied());
                }
                moved.insert(at, self.kids.len());
                self.kids.push(kid);
            }
            (u32::try_from(start).unwrap_or(u32::MAX), u32::try_from(self.kids.len()).unwrap_or(u32::MAX))
        };
        Ok(ScanShape {
            kids,
            kind: Kind::Custom,
            open: anchor.open,
            close_start: anchor.close_start,
            end: anchor.end,
            lead: anchor.lead,
            link: None,
            parent: 0,
            scope: anchor.scope,
        })
    }

    /// Takes out every paragraph and list of the cell: an empty cell keeps none.
    fn remove_paragraphs(&mut self, shape: &ScanShape) {
        let units: Vec<(usize, usize)> = self
            .kids_of(shape)
            .iter()
            .filter_map(|kid| match *kid {
                Kid::Para { lead, end, list: None, .. } | Kid::List { lead, end, .. } => Some((lead, end)),
                _ => None,
            })
            .collect();
        for (lead, end) in units {
            self.splicer.remove(lead, end);
        }
    }

    /// Takes out what the cell says of a value: the words it had are no longer it, and neither is a formula.
    fn drop_value(&mut self, cell: &CellTag) {
        let gone: Vec<(usize, usize)> =
            attributes(self.bytes, cell.open).iter().filter(|attr| says_value(attr.name)).map(|attr| (attr.span.lead, attr.span.end)).collect();
        for (lead, end) in gone {
            self.splicer.remove(lead, end);
        }
    }
}

/// Whether an attribute of a cell says a value, or a formula, which the words had.
pub(super) fn says_value(name: &str) -> bool {
    name.split_once(':')
        .is_some_and(|(prefix, local)| prefix == "office" && VALUE_ATTRIBUTES.contains(&local) || prefix == "table" && local == "formula")
}

/// Whether the text of the shape shows anything.
pub(super) fn shows_words(shape: &Shape) -> bool {
    shape.text.as_deref().is_some_and(|text| {
        text.parts.iter().any(|part| match part {
            TextPart::Chars(chars) => !chars.is_empty(),
            TextPart::Fld { .. } => true,
            _ => false,
        })
    })
}
