//! **The 0 of `FillGradientEnabled` over a gradient** that a shape takes from above it (its master, a style sheet, a theme) is no default: it is the
//! "no gradient" a person chose. DiaCraft's data carries it and the markup says `draw:fill="solid"`, so that another program sees the solid fill and a
//! read gives no gradient back (`docs/diacraft-format.md` 7.3). And the switch that says whether a gradient turns with its shape, which a read gives the
//! gradients of other programs' files as 0 and DiaCraft's data says for its own.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Cells, FormulaSlot, Resolver, Section, Sheet, SheetRef, Source, Value, cell_info};

use crate::ext::fingerprint::{Key, cell_fp};
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::write::styling::stylemap::{Op, fill_ops};

const CELL: &str = "FillGradientEnabled";

/// The cell that says whether a gradient turns and flips with its shape: 1, the default, for one of DiaCraft's own, and 0 for one of
/// another program, which LibreOffice lays out in the upright box round the shape.
pub(crate) const ROTATES: &str = "RotateGradientWithShape";

/// The cells by which DiaCraft's data speaks of the gradient of a sheet, and the section of its stops.
const SPOKEN: [&str; 3] = [CELL, "FillGradientDir", "FillGradientAngle"];
const ROWS: &str = "FillGradient";

/// What a new shape takes from above it, as far as its tier 2 depends on it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Above {
    /// The shape takes a gradient, so its own 0 says something.
    pub(crate) gradient: bool,
    /// The markup says `draw:fill="solid"` for the 0.
    solid: bool,
    /// The markup says `draw:fill="solid"` for the 0 and the shape holds no `FillPattern`, where what it inherits is no constant 1: a read gives
    /// the shape the constant 1 for the markup, and the data says that the shape holds none.
    pattern_unsaid: bool,
}

impl Above {
    pub(crate) fn of(res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) -> Above {
        let gradient = gradient_above(res, at);
        let solid = says_solid(res, at, sheet);
        let pattern_unsaid = solid
            && sheet.cells.get("FillPattern").is_none()
            && res.resolve_or_root(at, &CellAddr::direct("FillPattern")).is_some_and(|found| number_of(found.value.cell) != Some(1.0));
        Above { gradient, solid, pattern_unsaid }
    }

    /// The item that says the shape holds no `FillPattern`, where the data is to say so.
    pub(super) fn pattern_unsaid(self) -> Option<Gone> {
        self.pattern_unsaid.then(|| Gone::Cell("FillPattern".to_owned()))
    }

    /// Stamps `FillPattern` with the constant 1 a read makes of `draw:fill="solid"`, so that another program's change of the fill wins over it: the
    /// item that says the shape holds none, and a pattern no attribute says (a hatch of no form of its own), whose stamp would else be of no attribute.
    pub(super) fn stamp_solid(self, t: &mut Tier2) {
        let key = Key::Cell("FillPattern".to_owned()).attr();
        let no_attribute = self.solid && t.fps.get(&key).is_some_and(|fp| *fp == cell_fp("FillPattern", None).text());
        if self.pattern_unsaid || no_attribute {
            let one = Value::from_number(1.0).map(Cell::constant);
            t.fps.insert(key, cell_fp("FillPattern", one.as_ref()).text());
        }
    }
}

/// Whether DiaCraft's data speaks of a gradient: by one of `cells`, by the rows of one among `sections`, or by a cell or a section among `gone`, the
/// names of those that it says are taken out. The data then says whether the gradient turns with its shape, and where it says nothing the default does.
pub(crate) fn is_spoken_of<'a>(cells: &Cells, sections: &[Arc<Section>], gone: impl IntoIterator<Item = &'a str>) -> bool {
    SPOKEN.iter().any(|name| cells.contains_key(*name))
        || sections.iter().any(|section| section.name.as_str() == ROWS)
        || gone.into_iter().any(|name| name == ROWS || SPOKEN.contains(&name))
}

/// Takes the switch of 0 that a read gives a gradient of the file out of `sheet` where DiaCraft's data, `cells`, `sections` and `gone`, speaks of that
/// gradient ([`is_spoken_of`]).
pub(crate) fn drop_the_markup_s_switch(sheet: &mut Sheet, cells: &Cells, sections: &[Arc<Section>], gone: &[Gone]) {
    if is_spoken_of(cells, sections, names_of(gone)) {
        sheet.remove_cell(&CellAddr::direct(ROTATES));
    }
}

/// Puts the switch that `model` holds into `data`, what DiaCraft's data is to say of the sheet beside `gone`, where that speaks of its gradient: a
/// reader takes the switch that the markup gives out of such a sheet ([`drop_the_markup_s_switch`]), so the data says it too where the markup says the
/// same.
pub(crate) fn keep_switch(data: &mut Sheet, gone: &[Gone], model: &Sheet) {
    if is_spoken_of(&data.cells, &data.sections, names_of(gone))
        && let Some(switch) = model.cells.get(ROTATES)
    {
        // (A sheet of a difference has room for one more cell.)
        let _ = data.set_cell(&CellAddr::direct(ROTATES), switch.clone());
    }
}

/// The names of the cells and the sections among `gone`.
fn names_of(gone: &[Gone]) -> impl Iterator<Item = &str> {
    gone.iter().filter_map(|gone| match gone {
        Gone::Cell(name) => Some(name.as_str()),
        Gone::Section(key) => Some(key.name.as_str()),
        Gone::Name | Gone::NameU | Gone::Text => None,
    })
}

/// Whether the cell `name` says no more than the default of `FillGradientEnabled`: no cell, or the constant 0, where the shape takes no gradient from
/// above (`above`). A read gives the cell as 0 to a solid fill, so a model that holds none, or the constant 0, is reproduced.
pub(crate) fn default_zero(name: &str, cell: Option<&Cell>, above: bool) -> bool {
    name == CELL && !above && cell.is_none_or(|c| super::constant_near(Some(c), 0.0))
}

/// Whether the shape or style sheet at `at` takes a gradient from what it inherits: its master shape, a style sheet, or a theme through them.
pub fn gradient_above(res: &Resolver<'_>, at: &SheetRef) -> bool {
    let Some(layers) = res.lookup_layers(at, cell_info(None, CELL).class) else { return false };
    let held = layers
        .into_iter()
        .filter(|(source, _)| !matches!(source, Source::Local))
        .find_map(|(_, sheet)| sheet.cells.get(CELL).filter(|c| c.value.is_some() || matches!(c.formula, FormulaSlot::Local(_))));
    held.is_some_and(|cell| match &cell.value {
        Some(v) if v.is_themed() || v.number().is_some_and(|n| n != 0.0) => true,
        _ => matches!(&cell.formula, FormulaSlot::Local(f) if f.calls("THEMEVAL")),
    })
}

/// The number the value of a resolved cell reads as.
pub(crate) fn number_of(cell: Option<&Cell>) -> Option<f64> {
    cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number)
}

/// Whether the markup is to say a solid fill for the sheet at `at`: it holds the constant 0 over a gradient, and it has a fill at all.
fn says_solid(res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) -> bool {
    sheet.cells.get(CELL).is_some_and(|c| super::constant_near(Some(c), 0.0))
        && res.resolve_or_root(at, &CellAddr::direct("FillPattern")).is_none_or(|found| number_of(found.value.cell) != Some(0.0))
        && gradient_above(res, at)
}

/// Adds `draw:fill="solid"` to the attributes `ops` of the new style of the sheet at `at`, where they say no `draw:fill` of their own and the sheet
/// turns off a gradient it would otherwise take.
pub(crate) fn say_solid(ops: &mut Vec<Op>, res: &Resolver<'_>, at: &SheetRef, sheet: &diacraft_doc::Sheet) {
    let said = ops.iter().any(|o| o.ns == crate::read::values::names::Ns::Draw && o.local == "fill");
    if !said && says_solid(res, at, sheet) {
        ops.extend(fill_ops("solid"));
    }
}
