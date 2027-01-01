//! The ends of a connector: the formulas the file's glue rebuilds, the glue onto shapes with two ends, and the refusal of an end formula beside a glue that is as it was.

use crate::ext::payload::Glue;
use crate::write::WriteError;
use crate::write::changes::compare::{END_PAIRS, GlueTo, Pair, glue::missing_point};
use crate::write::elements::own;

/// Whether a formula, an error or an attribute of an end cell of a shape with two ends is not the baseline's: what makes the page's connections asked whether an element glues the end ([`Pair::glued`]).
pub(in crate::write::changes::compare) fn end_cells_differ(base: &diacraft_doc::Shape, doc: &diacraft_doc::Shape) -> bool {
    own::is_segment(base) && !own::pose_extras_same(&base.sheet, &doc.sheet, END_PAIRS.iter().flatten())
}

/// Refuses an end formula set beside a glue that is as it was.
pub(in crate::write::changes::compare) fn check_end_formula(pair: &Pair<'_>, connector: bool) -> Result<(), WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    // The formula of a connector's end cell is the glue's: it changes when the glue does, and then the connection says so. A formula set on an end with the glue as it was is not written (the file
    // would rebuild the end from its glue), so it is refused in words and not dropped. **An end is judged by its own glue**: the other end of a connector whose one end was glued anew keeps the
    // rule. An end that no element glues (it is free, or a guide holds it) has the formula the model gives it, which is DiaCraft's data ([`rebuilt_ends`]).
    if connector {
        let held: Vec<&'static str> = END_PAIRS
            .iter()
            .zip(pair.glue.iter().zip(pair.glued))
            .filter(|(_, (glue, glued))| glue.is_none() && *glued)
            .flat_map(|(cells, _)| cells.iter().copied())
            .collect();
        // The formula, the attributes and the content beside the value are what a person may have set. An error beside the value is a recalculation's: an end glued to a point that
        // its shape does not have holds one once the drawing is worked out.
        let same = held.iter().copied().all(|name| match (b.sheet.cells.get(name), d.sheet.cells.get(name)) {
            (Some(x), Some(y)) => x.formula.text() == y.formula.text() && x.raw == y.raw && x.extra == y.extra,
            (None, Some(y)) => !matches!(y.formula, diacraft_doc::FormulaSlot::Local(_)),
            _ => true,
        });
        if !same {
            return Err(WriteError::Unsupported(missing_point::words_of(pair, &held)));
        }
    }
    Ok(())
}

/// The cells of the ends of a connector whose glue the model changed (`glue`: the begin's, then the end's) that the file's glue rebuilds, so that nothing of them is carried: for an end
/// glued to a connection point, a cell holding the formula the reader gives an end glued there ([`crate::read::glue_formula`]); for an end glued to the whole of a shape or to nothing,
/// a plain value; in either case with no error, no attribute of its own and no content beside the value. A cell that is otherwise (a formula of the person's own) is carried as before.
fn rebuilt_end_cells(sheet: &diacraft_doc::Sheet, glue: &[Option<Option<GlueTo>>; 2]) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = Vec::new();
    for (cells, now) in END_PAIRS.iter().zip(glue) {
        let Some(now) = now else { continue };
        for name in cells {
            let Some(cell) = sheet.cell(name) else { continue };
            let plain = cell.error.is_none() && cell.raw.is_empty() && cell.extra.is_none();
            let formula_ok = match now {
                Some(GlueTo { target, part, .. }) if *part >= 100 => {
                    cell.formula.text() == Some(crate::read::glue_formula(*target, *part - 100).as_str())
                }
                _ => matches!(cell.formula, diacraft_doc::FormulaSlot::Absent),
            };
            if plain && formula_ok {
                out.push(*name);
            }
        }
    }
    out
}

/// The ends of the connector of the file that the model glued anew to a shape that has two ends: the glue the save carries in the connector's data if that shape is a connector in
/// the file (the markup of LibreOffice cannot hold glue to one).
fn glued_onto_one_d(pair: &Pair<'_>) -> Vec<Glue> {
    pair.glue_now
        .iter()
        .flatten()
        .filter(|g| {
            let anew = pair.glue[usize::from(!g.begin)].flatten().is_some_and(|to| to.target == g.to_sheet);
            anew && pair.one_d_targets.contains(&g.to_sheet)
        })
        .cloned()
        .collect()
}

/// The cells the file's glue rebuilds, the glue onto shapes with two ends, and the delta without the rebuilt cells.
pub(in crate::write::changes::compare) fn rebuilt_ends(
    pair: &Pair<'_>,
    connector: bool,
    delta: Option<own::Tier2Delta>,
) -> (Vec<&'static str>, Vec<Glue>, Option<own::Tier2Delta>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if !connector {
        return (Vec::new(), Vec::new(), delta);
    }
    // An end no element glues whose formula changed is one whose glue went, whatever held it: a plain place is the element's, and a formula rides in DiaCraft's data.
    let changed = |cells: &[&'static str; 2]| !own::pose_extras_same(&b.sheet, &d.sheet, cells);
    let mut ends = pair.glue;
    for ((end, glued), cells) in ends.iter_mut().zip(pair.glued).zip(&END_PAIRS) {
        if !glued && changed(cells) {
            *end = Some(None);
        }
    }
    // **What the file's glue rebuilds is not carried**: the cells of an end that is glued to a point by the formula the reader gives it, or glued to no point (or to none)
    // and a plain place, are what the reader makes of the glue and the end's place written in the file. A copy in DiaCraft's extension would name a shape by the `ID` it has in the
    // session, which the file may number otherwise, so it is left out of what an edit carries and out of what the style carried before.
    let rebuilt: Vec<&'static str> = rebuilt_end_cells(&d.sheet, &ends);
    // What it does not rebuild of an end glued anew or let go is carried, also where nothing else of the sheet changed (an end glued to the whole of the shape it was glued to before).
    let mut carried = delta.unwrap_or_default();
    for (cells, end) in END_PAIRS.iter().zip(&ends) {
        for name in cells.iter().filter(|name| end.is_some() && !rebuilt.contains(name) && !own::pose_extras_same(&b.sheet, &d.sheet, [*name])) {
            let key = diacraft_doc::CellName::new(name);
            own::carry(&mut carried, &key, d.sheet.cells.get(&key));
        }
    }
    for name in &rebuilt {
        carried.cells.remove(*name);
        carried.removed_cells.retain(|n| n != name);
    }
    (rebuilt, glued_onto_one_d(pair), (!carried.is_empty()).then_some(carried))
}
