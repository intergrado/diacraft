//! The colour of words that a shape holds as what the theme's call came to.
//!
//! The groups with words of their own have a master whose `Color` cell is `THEMEVAL()` with a colour saved beside it, and an instance holds what the call came to on it: `V="#14232b" F="Inh"`. Another
//! program draws that value as it stands and never works it out again, whatever the fill, the numbers or the theme. DiaCraft works the master's call out on a shape that holds no value of its own.
//!
//! So a file holds no such cell on the shape, and the marker `Themed` beside the call itself, as the `Theme` style has it.

use std::collections::BTreeMap;

use diacraft_calc::names_no_property;
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Resolver, RowKey, SectionKey, Shape, ShapeRef, SheetRef, Source, Value};

use super::Told;

/// What the theme's marker is as the value of a cell.
const MARKER: &str = "Themed";

/// A run whose colour is what the theme's call came to, by its row in `Character`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Call {
    /// The shape inherits the call and holds what it came to: it goes without the cell.
    Repeated(u32),
    /// The shape holds the call itself, and inherits none.
    Own(u32),
    /// The shape inherits the call and holds no colour, and its master has a colour beside the call.
    Inherited(u32),
}

/// What the calls of a drawing ask of a file.
pub(super) struct Changes {
    /// The cells of calls that get the marker, on the shapes and on the masters that they inherit from.
    pub(super) marked: Vec<(SheetRef, CellAddr, Cell)>,
    /// The cells that go.
    pub(super) taken: Vec<(SheetRef, CellAddr)>,
}

/// The runs of the shape at `at` whose colour is saved beside a call of the theme that names nothing.
pub(super) fn on(res: &Resolver<'_>, shape: &Shape, at: &ShapeRef) -> Vec<Call> {
    let sheet = SheetRef::Shape(at.clone());
    let is_saved = |cell: &Cell| cell.value.as_ref().is_some_and(|value| !value.is_themed());
    let saved = colours_on(shape).filter(|(_, cell)| is_saved(cell));
    let call = |(run, cell): (u32, &Cell)| {
        let inherits_a_call = res.resolve_inherited(&sheet, &colour_of(run)).is_some_and(|found| names_no_property(&found));
        let is_a_call = || res.resolve(&sheet, &colour_of(run)).is_some_and(|found| names_no_property(&found));
        match cell.formula {
            FormulaSlot::Inherit if inherits_a_call => Some(Call::Repeated(run)),
            FormulaSlot::Local(_) if is_a_call() => Some(if inherits_a_call { Call::Repeated(run) } else { Call::Own(run) }),
            _ => None,
        }
    };
    let mut calls: Vec<Call> = saved.filter_map(call).collect();
    let has_a_master = shape.master.is_some() || shape.master_shape.is_some();
    if has_a_master && colours_on(shape).all(|(run, _)| run != 0) {
        let found = res.resolve_inherited(&sheet, &colour_of(0));
        let of_a_master = found.filter(|found| matches!(found.formula.source, Source::Master(_)) && names_no_property(found));
        calls.extend(of_a_master.and_then(|found| found.formula.cell).filter(|cell| is_saved(cell)).map(|_| Call::Inherited(0)));
    }
    calls
}

/// What the calls of `told` ask of a file.
pub(super) fn changes(doc: &Document, told: &[Told]) -> Changes {
    let res = Resolver::new(doc);
    let (mut marked, mut taken) = (BTreeMap::new(), Vec::new());
    for (one, call) in told.iter().flat_map(|one| one.calls.iter().map(move |call| (one, *call))) {
        let sheet = SheetRef::Shape(one.at.clone());
        let (Call::Repeated(run) | Call::Own(run) | Call::Inherited(run)) = call;
        let addr = colour_of(run);
        let holder = match call {
            Call::Own(_) => Some((one.at.clone(), addr.clone())),
            Call::Repeated(_) | Call::Inherited(_) => {
                let from = res.resolve_inherited(&sheet, &addr).map(|found| found.formula.source);
                if matches!(call, Call::Repeated(_)) {
                    taken.push((sheet, addr.clone()));
                }
                if let Some(Source::Master(at)) = from { Some((at, addr.clone())) } else { None }
            }
        };
        if let Some((at, addr)) = holder
            && let Some(cell) = doc.shape(&at).and_then(|shape| colours_on(shape).find(|(ix, _)| *ix == run)).map(|(_, cell)| cell)
            && !cell.value.as_ref().is_some_and(Value::is_themed)
        {
            let marked_cell = Cell { value: Some(Value::from_text(MARKER)), ..cell.clone() };
            marked.insert((at.owner, at.path.clone(), run), (SheetRef::Shape(at), addr, marked_cell));
        }
    }
    Changes { marked: marked.into_values().collect(), taken }
}

/// The `Color` cells that the shape holds itself, each with the number of its run.
pub(super) fn colours_on(shape: &Shape) -> impl Iterator<Item = (u32, &Cell)> {
    let section = shape.sheet.section(&SectionKey::new("Character", None)).filter(|section| !section.del);
    let rows = section.into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del);
    rows.filter_map(|row| Some((row.ix?, row.cells.get("Color")?)))
}

pub(super) fn colour_of(run: u32) -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(run), "Color")
}
