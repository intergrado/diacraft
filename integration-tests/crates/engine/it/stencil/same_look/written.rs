//! The way a drawing is written: the rows and formulas of its shown sections, and of every cell those formulas read.

use std::collections::{BTreeSet, VecDeque};

use diacraft_calc::Locator;
use diacraft_doc::{CellAddr, FormulaSlot, Resolved, SheetRef};
use diacraft_formula::{CellRef, Qualifier, reference_spans};

use super::reader::{Reader, Shown};

/// The cells of the master's own shape that say its size, place and turn. A formula that reads one is written the same whatever it says, so it is not followed: size and turn are not
/// compared. `LocPinX` and `LocPinY` are followed: they say which point of the box the pin holds, so where a figure is hung from the run of its ends.
const OF_THE_BOX: [&str; 11] = ["Width", "Height", "PinX", "PinY", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// The most cells a drawing's formulas are followed to.
const MAX_FOLLOWED: usize = 4096;

/// The written lines of one drawing, and the cells still to be followed.
pub(super) struct Written<'r, 'd, 'c> {
    reader: &'r Reader<'d>,
    locator: Locator<'d, 'c>,
    lines: Vec<String>,
    queue: VecDeque<(usize, CellAddr)>,
    seen: BTreeSet<String>,
}

impl<'r, 'd, 'c> Written<'r, 'd, 'c> {
    pub(super) fn new(reader: &'r Reader<'d>, locator: Locator<'d, 'c>) -> Self {
        Written { reader, locator, lines: Vec::new(), queue: VecDeque::new(), seen: BTreeSet::new() }
    }

    /// The cells that place the member `index` in its group.
    pub(super) fn placement(&mut self, index: usize, sheet: &SheetRef) {
        let mut line = format!("S{index}");
        for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"] {
            let text = self.cell(sheet, &CellAddr::direct(name));
            line.push_str(&format!(" {name}={text}"));
        }
        self.lines.push(line);
    }

    /// A shown section of the shape `index`: its flags and, for each row, its type and cells.
    pub(super) fn section(&mut self, index: usize, sheet: &SheetRef, shown: &Shown) {
        self.lines.push(format!("S{index} fill={} line={}", shown.fill, shown.line));
        for name in ["NoFill", "NoLine", "NoShow"] {
            let text = self.cell(sheet, &CellAddr::in_section("Geometry", shown.key.ix, name));
            self.lines.push(format!("  {name}={text}"));
        }
        for row in self.reader.res.effective_rows(sheet, &shown.key).unwrap_or_default() {
            let mut line = format!("  {}", row.row_type.as_deref().unwrap_or("-"));
            for (name, found) in &row.cells {
                let text = self.text(sheet, found);
                line.push_str(&format!(" {}={text}", name.as_str()));
            }
            self.lines.push(line);
        }
    }

    /// The written form: the lines, what the line ends and patterns are, and every cell the formulas read.
    pub(super) fn finish(mut self, ends: &[String]) -> Vec<String> {
        self.lines.extend(ends.iter().cloned());
        let mut followed = 0;
        while let Some((index, addr)) = self.queue.pop_front() {
            followed += 1;
            assert!(followed <= MAX_FOLLOWED, "a drawing's formulas read more than {MAX_FOLLOWED} cells");
            let Some(shape) = self.reader.shapes.get(index) else { continue };
            let sheet = SheetRef::Shape(shape.at.clone());
            let text = self.cell(&sheet, &addr);
            self.lines.push(format!("reads S{index} {addr:?} = {text}"));
        }
        self.lines
    }

    fn cell(&mut self, sheet: &SheetRef, addr: &CellAddr) -> String {
        match self.reader.res.resolve(sheet, addr) {
            Some(found) => self.text(sheet, &found),
            None => "-".to_owned(),
        }
    }

    /// The formula of a cell, with every reference named by the place of its shape in the drawing; the value of a cell that has none.
    fn text(&mut self, sheet: &SheetRef, found: &Resolved<'d>) -> String {
        match found.formula.cell.map(|c| &c.formula) {
            Some(FormulaSlot::Local(formula)) => self.formula(sheet, found, &formula.source),
            _ => found.value.cell.and_then(|c| c.value.as_ref()).map_or_else(|| "-".to_owned(), |v| v.text().to_owned()),
        }
    }

    fn formula(&mut self, sheet: &SheetRef, found: &Resolved<'d>, source: &str) -> String {
        let Ok(spans) = reference_spans(source) else { return source.to_owned() };
        let mut out = String::new();
        let mut copied = 0;
        for span in spans {
            let Some(path_at) = span.segments.first().map(|s| s.name.start) else { continue };
            // A reference inside the arguments of one already rewritten is part of its text.
            if span.start < copied {
                continue;
            }
            let Some(target) = self.follow(sheet, found, &span.reference) else { continue };
            let (Some(before), Some(path)) = (source.get(copied..span.start), source.get(path_at..span.end)) else { continue };
            out.push_str(before);
            out.push_str(&format!("{target}!{path}"));
            copied = span.end;
        }
        out.push_str(source.get(copied..).unwrap_or_default());
        out
    }

    /// The place in the drawing of the shape a reference names (`S0` is the master's own), with the cell queued to be written; `None` for a reference to anything else.
    fn follow(&mut self, sheet: &SheetRef, found: &Resolved<'d>, reference: &CellRef) -> Option<String> {
        // A formula found on the master names the master's shapes, and is read for the shapes of the instance.
        let rebound = found.rebind.as_ref().zip(sheet_id(reference)).and_then(|(rebind, id)| self.reader.res.rebind(rebind, id));
        let (target, addr) = match rebound {
            Some(at) => {
                let unqualified = CellRef { qualifiers: Vec::new(), path: reference.path.clone() };
                self.locator.locate(&SheetRef::Shape(at), &unqualified)?
            }
            None => self.locator.locate(sheet, reference)?,
        };
        let SheetRef::Shape(at) = target else { return None };
        let index = self.reader.shapes.iter().position(|s| s.at == at)?;
        let of_the_box = index == 0 && addr.section.is_none() && OF_THE_BOX.contains(&addr.cell.as_str());
        if !of_the_box && self.seen.insert(format!("{index} {addr:?}")) {
            self.queue.push_back((index, addr));
        }
        Some(format!("S{index}"))
    }
}

/// `N` of a reference qualified by `Sheet.N!` alone.
fn sheet_id(reference: &CellRef) -> Option<u32> {
    let [Qualifier::Path(segments)] = reference.qualifiers.as_slice() else { return None };
    let [word, id] = segments.as_slice() else { return None };
    word.name.eq_ignore_ascii_case("Sheet").then(|| id.name.parse().ok()).flatten()
}
