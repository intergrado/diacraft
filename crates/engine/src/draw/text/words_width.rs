//! The widths of the words that a file keeps on one line, and the heights of the words that it runs from top to bottom, worked out with this machine's fonts as the
//! file is opened (1). The reader has no fonts: it gives such a block the formula of its size, and the size of the shape as the value.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use diacraft_calc::Budget;
use diacraft_doc::{Document, FormulaSlot, Owner, Page, Section, Shape, ShapeRef, Sheet, SheetRef, TextPart, Value};

use super::label_line::measure;

/// What the words of a shape take on one line, margins and all, as a formula of the block has it.
const WORDS: &str = "TEXTWIDTH(TheText)";

/// How a formula ends that takes the greater or the smaller of an area's width and the words'.
const WORDS_LAST: &str = ",TEXTWIDTH(TheText))";

/// The most steps of the evaluator that one drawing takes: about six million characters. The blocks past it keep the width that the reader gave them until something works them out.
const MOST_STEPS: u64 = 5 * Budget::DEFAULT_STEPS;

/// The cells of a shape that the width of its words is read from, beside the rows of [`SECTIONS`].
const CELLS: [&str; 3] = ["LeftMargin", "RightMargin", "DefaultTabStop"];

/// The sections of a shape that the width of its words is read from.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The most texts of one hash that are looked at for one that is set alike.
const MOST_ALIKE: usize = 8;

/// What was measured so far, for the shapes whose words are the same and are set alike: the width of the words, or what else a caller asks of them.
#[derive(Default)]
pub(crate) struct Measured<'d, T = f64> {
    by_words: HashMap<u64, Vec<(&'d Shape, T)>>,
}

/// The values that one cell of some shapes of a page takes, each by the way down to its shape.
type Values = Vec<(Vec<u32>, f64)>;

impl<'d, T: Copy> Measured<'d, T> {
    /// What is measured of the words of `shape`: that of a shape before it with the same words, set alike, or what `measure` gives.
    pub(crate) fn of(&mut self, shape: &'d Shape, measure: impl FnOnce() -> Option<T>) -> Option<T> {
        let Some(key) = key_of(shape) else { return measure() };
        let known = self.by_words.entry(key).or_default();
        if let Some((_, found)) = known.iter().find(|(other, _)| are_set_alike(shape, other)) {
            return Some(*found);
        }
        let found = measure()?;
        if known.len() < MOST_ALIKE {
            known.push((shape, found));
        }
        Some(found)
    }
}

/// Works out the width of each block of words that is as wide as its words, the height of each whose words run down, and the pins that read them. **It is no edit**: only the values of
/// cells with a formula change.
pub(crate) fn work_out(doc: &mut Document) {
    let mut steps = MOST_STEPS;
    for at in 0..doc.pages.len() {
        let widths = doc.pages.get(at).map(|page| widths_on(doc, (at, page), &mut steps)).unwrap_or_default();
        put(doc, at, "TxtWidth", &widths);
        let pins = doc.pages.get(at).map(|page| pins_on(doc, page, ("TxtLocPinX", "TxtWidth"), &widths, &mut steps)).unwrap_or_default();
        put(doc, at, "TxtLocPinX", &pins);
        let heights = doc.pages.get(at).map(|page| heights_on(doc, (at, page), &mut steps)).unwrap_or_default();
        put(doc, at, "TxtHeight", &heights);
        let pins = doc.pages.get(at).map(|page| pins_on(doc, page, ("TxtLocPinY", "TxtHeight"), &heights, &mut steps)).unwrap_or_default();
        put(doc, at, "TxtLocPinY", &pins);
    }
}

/// The widths of the blocks on a page, the `at`th, that read the width of their words.
fn widths_on(doc: &Document, on: (usize, &Page), steps: &mut u64) -> Values {
    let mut measured = Measured::default();
    values_on(on, "TxtWidth", steps, |shape, sheet, formula, steps| {
        let words = measured.of(shape, || measure(doc, sheet, WORDS, steps))?;
        block_width(doc, (sheet, formula), words, steps)
    })
}

/// The heights of the blocks of words that run down on a page, whose formulas read the width of their words.
fn heights_on(doc: &Document, on: (usize, &Page), steps: &mut u64) -> Values {
    values_on(on, "TxtHeight", steps, |_, sheet, formula, steps| measure(doc, sheet, formula, steps))
}

/// What `of` gives for each shape of a page, the `at`th, whose own cell `name` has a formula that reads the width of its words.
fn values_on<'d>(
    (at, page): (usize, &'d Page),
    name: &str,
    steps: &mut u64,
    mut of: impl FnMut(&'d Shape, &SheetRef, &str, &mut u64) -> Option<f64>,
) -> Values {
    let mut values = Values::new();
    let mut lists = vec![(Vec::new(), &page.shapes)];
    while let Some((above, list)) = lists.pop() {
        for (place, shape) in (0u32..).zip(list.iter()) {
            let path = || above.iter().copied().chain([place]).collect::<Vec<u32>>();
            if !shape.children.is_empty() {
                lists.push((path(), &shape.children));
            }
            let Some(formula) = formula_of(&shape.sheet, name).filter(|formula| formula.contains(WORDS)) else { continue };
            // The page is looked for by its number each time.
            *steps = steps.saturating_sub(u64::try_from(at / 16).unwrap_or(u64::MAX));
            if *steps == 0 {
                return values;
            }
            let path = path();
            let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page.id), path: path.clone() });
            values.extend(of(shape, &sheet, formula, steps).map(|value| (path, value)));
        }
    }
    values
}

/// The width by `formula` of a block whose words take `words` on one line.
fn block_width(doc: &Document, (sheet, formula): (&SheetRef, &str), words: f64, steps: &mut u64) -> Option<f64> {
    if formula == WORDS {
        return Some(words);
    }
    let of_two = |name: &str| formula.strip_prefix(name)?.strip_suffix(WORDS_LAST);
    if let Some(area) = of_two("MAX(") {
        return Some(measure(doc, sheet, area, steps)?.max(words));
    }
    if let Some(area) = of_two("MIN(") {
        return Some(measure(doc, sheet, area, steps)?.min(words));
    }
    measure(doc, sheet, formula, steps)
}

/// The pins `name` inside the blocks at `sized` that read the size `of`, which the page holds by now.
fn pins_on(doc: &Document, page: &Page, (name, of): (&str, &str), sized: &Values, steps: &mut u64) -> Values {
    let at_start = format!("{of}*0");
    let pin = |(path, _): &(Vec<u32>, f64)| {
        let at = ShapeRef { owner: Owner::Page(page.id), path: path.clone() };
        let formula = formula_of(&doc.shape(&at)?.sheet, name).filter(|formula| formula.contains(of) && **formula != at_start)?;
        let value = measure(doc, &SheetRef::Shape(at), formula, steps)?;
        Some((path.clone(), value))
    };
    sized.iter().filter_map(pin).collect()
}

/// Puts the `values` into the cell `name` of their shapes on the `at`th page, whose formulas and units stay as they are.
fn put(doc: &mut Document, at: usize, name: &str, values: &Values) {
    if values.is_empty() {
        return;
    }
    let Some(page) = doc.pages.get_mut(at).map(Arc::make_mut) else { return };
    for (path, value) in values {
        let Some(shape) = shape_at(page, path) else { continue };
        let sheet = Arc::make_mut(&mut shape.sheet);
        if let Some(cell) = sheet.cells.get_mut(name) {
            cell.value = Some(Value::number9(*value));
        }
    }
}

/// The shape at `path` of a page, to change.
fn shape_at<'a>(page: &'a mut Page, path: &[u32]) -> Option<&'a mut Shape> {
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(*first).ok()?)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
    }
    Some(shape)
}

/// The formula of the shape's own cell `name`.
fn formula_of<'a>(sheet: &'a Sheet, name: &str) -> Option<&'a str> {
    match &sheet.cell(name)?.formula {
        FormulaSlot::Local(formula) => Some(&formula.source),
        _ => None,
    }
}

/// The hash of the words of a shape, or of none, whose width is read from the shape and its style sheets alone. `None` for one with a field, which may show another text on each shape, for one of a
/// master, and for one whose formats hold a formula.
fn key_of(shape: &Shape) -> Option<u64> {
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    let has_field = parts.iter().any(|part| matches!(part, TextPart::Fld { .. }));
    let is_plain = |sheet: &Sheet| {
        CELLS.iter().all(|name| formula_of(sheet, name).is_none())
            && sheet
                .sections
                .iter()
                .filter(|section| is_read(section))
                .all(|section| section.rows.iter().all(|row| row.cells.values().all(|cell| !matches!(cell.formula, FormulaSlot::Local(_)))))
    };
    if has_field || shape.master.is_some() || shape.master_shape.is_some() || !is_plain(&shape.sheet) {
        return None;
    }
    let mut hasher = DefaultHasher::new();
    for part in parts {
        if let TextPart::Chars(words) = part {
            words.hash(&mut hasher);
        }
    }
    Some(hasher.finish())
}

/// Whether the width of the words is read from the section.
fn is_read(section: &Section) -> bool {
    SECTIONS.contains(&section.name.as_str())
}

/// The sections of the shape that the width of its words is read from, in their order.
fn read_sections(shape: &Shape) -> impl Iterator<Item = &Arc<Section>> {
    shape.sheet.sections.iter().filter(|section| is_read(section))
}

/// Whether two shapes hold the same words, set alike: the same text, rows, margins and style sheets.
fn are_set_alike(one: &Shape, other: &Shape) -> bool {
    one.sheet.links == other.sheet.links
        && CELLS.iter().all(|name| one.sheet.cell(name) == other.sheet.cell(name))
        && one.text.as_ref().map(|text| &text.parts) == other.text.as_ref().map(|text| &text.parts)
        && read_sections(one).eq(read_sections(other))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/text/words_width/tests.rs"]
mod tests;
