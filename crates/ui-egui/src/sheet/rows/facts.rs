//! What the selection is, for the controls: the section it is in, the row it is or is a cell of, and whether it is a cell.

use diacraft_engine::doc::RowKey;
use diacraft_i18n::filled;

use super::{Add, Op, SectionFact};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Facts {
    pub section: Option<SectionFact>,
    pub row: Option<RowKey>,
    pub cell: bool,
}

impl Facts {
    /// The section of rows the selection is in, or the reason there is none.
    fn table(&self, none: &str) -> std::result::Result<&SectionFact, String> {
        let section = self.section.as_ref().ok_or_else(|| none.to_owned())?;
        if section.rows {
            Ok(section)
        } else {
            // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
            Err(format!("{} is a group of cells, not a section of rows: select a row of a section of rows", section.label))
        }
    }

    /// Whether `op` can be done on the selection, or why not in words.
    pub fn verdict(&self, op: Op) -> std::result::Result<(), String> {
        match op {
            Op::InsertSection => Ok(()),
            Op::EditFormula => {
                if self.cell {
                    Ok(())
                } else {
                    Err("select a cell to edit its formula".to_owned())
                }
            }
            Op::InsertRow => {
                let section = self.table("select a cell or a row of a section of rows first")?;
                if !section.can_add_rows {
                    return Err(section.rows_words.clone());
                }
                match &section.alone {
                    Some(kind) => Err(filled(
                        diacraft_engine::said!(
                            // i18n: kind = Ellipse | InfiniteLine
                            // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
                            "{label} holds an {kind} row, and a Geometry section that holds an Ellipse or an Infinite Line row holds that row alone: insert another Geometry section instead"
                        ),
                        &[("label", section.label.as_str()), ("kind", kind.as_str())],
                    )),
                    None => Ok(()),
                }
            }
            Op::DeleteRow => {
                // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
                let section = self.table("select a row first: a press on its number selects it")?;
                if self.row.is_none() {
                    // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
                    return Err("select a row first: a press on its number selects it".to_owned());
                }
                if section.can_add_rows { Ok(()) } else { Err(section.rows_words.clone()) }
            }
            Op::DeleteSection => {
                let section = self.section.as_ref().ok_or_else(|| "select a cell of the section to delete first".to_owned())?;
                if section.can_delete { Ok(()) } else { Err(section.section_words.clone()) }
            }
            Op::Add(Add::Action) => match &self.section {
                Some(section) if section.name == Add::Action.section() => Ok(()),
                // i18n: A row is a row of the ShapeSheet, the table of the cells of a shape.
                _ => Err("select a cell or a row of the Actions section first: Shape Action adds a row to it".to_owned()),
            },
            Op::Add(_) => Ok(()),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/sheet/rows/facts/tests.rs"]
mod tests;
