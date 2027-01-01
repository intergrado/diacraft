//! The rows of a section a shape resolves to, found once for a command and held by `IX`; and the rows the root style adds for a shape with no style link, which the renderer reads in their place.

use super::super::runs::{Kind, rows_named};
use diacraft_doc::{Cell, CellName, EffectiveRow, Resolver, RowKey, SectionKey, SheetRef, TextPart};
use std::collections::{BTreeMap, HashMap};

/// The rows of a section a shape resolves to, found once for a command and held by `IX`; and the rows the root style adds for a shape with no
/// style link, which the renderer reads in their place.
pub(crate) struct Rows<'d> {
    pub(super) own: HashMap<u32, EffectiveRow<'d>>,
    pub(super) root: HashMap<u32, EffectiveRow<'d>>,
    /// The highest `IX` of a row that the shape itself holds deleted (`Del`), 0 where it holds none. Such a row is in neither map, and a write into it would be lost.
    deleted: u32,
}

impl<'d> Rows<'d> {
    pub(super) fn new(res: &Resolver<'d>, sheet: &SheetRef, kind: Kind) -> Rows<'d> {
        Rows::of_section(res, sheet, kind.section())
    }

    /// [`Rows::new`] of the section named `section`, for a section that is no run's or paragraph's (`Tabs`).
    pub(crate) fn of_section(res: &Resolver<'d>, sheet: &SheetRef, section: &str) -> Rows<'d> {
        let key = SectionKey::new(section, None);
        let by_ix = |at: &SheetRef| -> HashMap<u32, EffectiveRow<'d>> {
            let rows = res.effective_rows(at, &key).unwrap_or_default();
            rows.into_iter().filter_map(|row| if let RowKey::Ix(ix) = row.key { Some((ix, row)) } else { None }).collect()
        };
        let root = if matches!(sheet, SheetRef::Shape(_)) { by_ix(&SheetRef::Style(0)) } else { HashMap::new() };
        let held = res.sheet(sheet).and_then(|held| held.section(&key));
        let gone = held.into_iter().flat_map(|held| held.rows.iter()).filter(|row| row.del);
        let deleted = gone.filter_map(|row| if let Some(RowKey::Ix(ix)) = row.key(section) { Some(ix) } else { None }).max().unwrap_or(0);
        Rows { own: by_ix(sheet), root, deleted }
    }

    /// The first `IX` above every row of the section the shape resolves or holds deleted, and every row the text names.
    pub(super) fn next_free(&self, parts: &[TextPart], kind: Kind) -> u32 {
        let named = rows_named(parts, kind).into_iter().max().unwrap_or(0);
        named.max(self.highest()).saturating_add(1)
    }

    /// The highest `IX` of a row the shape reads or holds deleted, 0 where there is none.
    pub(crate) fn highest(&self) -> u32 {
        self.own.keys().chain(self.root.keys()).copied().max().unwrap_or(0).max(self.deleted)
    }

    /// Whether the shape itself holds a row past the first deleted: what a master or a style gives there is not read.
    pub(super) fn holds_a_deleted_row(&self) -> bool {
        self.deleted > 0
    }

    /// Whether the shape reads a row `ix`.
    pub(crate) fn holds(&self, ix: u32) -> bool {
        self.own.contains_key(&ix) || self.root.contains_key(&ix)
    }

    /// The cells the row `ix` resolves to, as local cells: the formulas as written and the values saved. An automatic colour stays one.
    pub(crate) fn copy(&self, ix: u32) -> BTreeMap<CellName, Cell> {
        let mut out: BTreeMap<CellName, Cell> = BTreeMap::new();
        for row in [self.own.get(&ix), self.root.get(&ix)].into_iter().flatten() {
            for (name, found) in &row.cells {
                if out.contains_key(name) {
                    continue;
                }
                if let Some(cell) = found.own_cell() {
                    out.insert(name.clone(), cell);
                }
            }
        }
        out
    }
}
