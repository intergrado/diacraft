//! What DiaCraft's data says of the style cells that the engine holds as inherited, for the markup alone.

use diacraft_doc::{CellAddr, CellName, Document, FormulaSlot, Links, Resolver, Shape, ShapeRef, SheetRef, Value};

use crate::ext::fingerprint::Key;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;

/// **What DiaCraft's data says of the style cells the engine holds as inherited**. The engine's copy holds a cell of the look that a master gives by a formula, and each cell of the look of a line
/// or a connector that its master or the root style gives, as an inherited cell (`F="Inh"`) with the value it shows, so that the writer writes the attribute that draws the shape and carries the cell
/// ([`super::tier2_with`]). **A 2-D shape is read again with that cell**, which holds no formula of its own: a save of it from the model alone then writes the attribute again.
///
/// **A line or a connector holds none of the cells**, and none is added to it: one that shows what the shape reads with no cell of its own is said to be **gone**, so that the file read again
/// inherits it (the engine works the look out again for a save from the model alone), and one that shows another value (the cached value of a master's formula that reads the shape's data) is
/// carried whole. Each is stamped with the fingerprint of what the markup gives, so that a value another program changes stands. One that is carried and not judged (a display form) stays as it
/// is. `shape` is at `at` in `doc`. Returns the steps it took.
pub(crate) fn restore_inherited(t: &mut Tier2, doc: &Document, at: &ShapeRef, shape: &Shape) -> usize {
    if !shape.sheet.cells.has_end("BeginX") {
        return 1;
    }
    let held: Vec<&CellName> = shape
        .sheet
        .cells
        .iter()
        .filter(|(name, cell)| cell.formula == FormulaSlot::Inherit && crate::ext::fingerprint::CELLS.contains(&name.as_str()))
        .map(|(name, _)| name)
        .collect();
    let steps = shape.sheet.cells.len().saturating_add(held.len());
    if held.is_empty() {
        return steps;
    }
    let res = Resolver::new(doc);
    let master = res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape));
    let links = shape.sheet.links;
    for name in held {
        let key = Key::Cell(name.as_str().to_owned()).attr();
        let Some(shown) = t.cells.get(name).filter(|_| t.fps.contains_key(&key)).and_then(|cell| cell.value.as_ref()) else { continue };
        if master.is_some_and(|master| shows_the_inherited(&res, doc, (master, links), name.as_str(), shown)) {
            t.cells.remove(name);
            t.gone.push(Gone::Cell(name.as_str().to_owned()));
        }
    }
    t.gone.sort_by_cached_key(Gone::token);
    t.gone.dedup();
    steps
}

/// Whether `shown` is what a shape reads for the style cell `name` with no cell of its own: the cell of the style that its own link of the cell's family names (`links`), where it has one, or else its
/// master shape's cell, or else the cell of the style that the master shape names (the root style where it names none), or else the cell's default (a line end's size is 2, medium; every other is 0).
/// A value the theme gives (`Themed`) is what the engine shows from the theme.
fn shows_the_inherited(res: &Resolver<'_>, doc: &Document, (master, links): (&Shape, Links), name: &str, shown: &Value) -> bool {
    let link_of = |links: Links| if name.starts_with("Fill") { links.fill } else { links.line };
    let of_style = |style: u32| {
        let found = res.resolve(&SheetRef::Style(style), &CellAddr::direct(name));
        found.and_then(|found| found.value.cell).and_then(|cell| cell.value.as_ref())
    };
    // (The root and the style that the master shape names are no links of the shape's own in a file: `diacraft_doc::leave_reader_links`.)
    let theirs = link_of(master.sheet.links);
    let own = link_of(links).filter(|style| *style != 0 && Some(*style) != theirs);
    let held = match (own.and_then(of_style), master.sheet.cells.get(name)) {
        (Some(value), _) => Some(value),
        (None, Some(cell)) => match &cell.value {
            Some(value) => return shows_the_value(doc, value, shown),
            None => return false,
        },
        (None, None) => of_style(theirs.unwrap_or(0)),
    };
    if held.is_some_and(Value::is_themed) {
        return true;
    }
    let Some(held) = held else {
        let default = if matches!(name, "BeginArrowSize" | "EndArrowSize") { 2.0 } else { 0.0 };
        return shown.number().is_some_and(|n| crate::write::markup::lengths::same(n, default));
    };
    shows_the_value(doc, held, shown)
}

/// Whether `shown` is the value `held` of a sheet above the shape. A colour held as an index of the palette is the colour of the index.
#[expect(clippy::cast_possible_truncation, reason = "a palette index is checked from 0 to 1e9 before the cast")]
fn shows_the_value(doc: &Document, held: &Value, shown: &Value) -> bool {
    match (held.number(), shown.number()) {
        (Some(a), Some(b)) => crate::write::markup::lengths::same(a, b),
        (Some(index), None) => {
            // As the readers of the drawing take an index: one that is no entry of the palette is entry 0.
            let index = if (0.0..1.0e9).contains(&index) { index.round() as i64 } else { 0 };
            let colour = doc.color(index).or_else(|| doc.color(0));
            colour.is_some_and(|c| shown.text().eq_ignore_ascii_case(&format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)))
        }
        _ => held.text().eq_ignore_ascii_case(shown.text()),
    }
}
