//! The yellow handles of the shape that stays of a group taken apart: a row of its `Controls` stays only where something that a person sees or uses of the drawing
//! depends on it. A cell of the shape that shows something keeps the row it reads, itself or through other cells, and so do a cell of another sheet that reads it and an end glued to the handle.
//! A cell in `User`, `Scratch`, `Controls` or `Connections` shows nothing by itself: it keeps a row only where a cell that does so reads it. A Text Annotation's yellow handle goes too: its leader is
//! a part of its own after the Ungroup, and a drag of the handle would not move it.
//!
//! What read a row that goes takes the formula that the row's cell held, in the place of the reference, and its number only where that formula cannot stand there. So nothing moves, no cell
//! shows an error, and a connection point goes on following the size of the figure.
//!
//! The work is one pass over the formulas of the drawing to find who reads whom, and one over the cells of each shape that loses a row. A circle of formulas ends.

mod writer;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::row_refs::mentions;
use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator, SetatrefTarget, setatref_target};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Owner, Resolver, RowKey, SectionKey, ShapeRef, Sheet, SheetRef};
use diacraft_formula::{Expr, parse, reference_spans};

use crate::draw::remap::{cells, with_cells};
use crate::draw::sheet_follow::{Fate, Remap, each_formula, each_shape, follow};
use crate::draw::{Problem, shape_mut};
use writer::Writer;

/// The section of the handles.
const HANDLES: &str = "Control";

/// The sections whose cells show nothing by themselves.
const UNSEEN: [&str; 4] = ["User", "Scratch", HANDLES, "Connection"];

/// The words a reference to one of those sections is spelled with.
const SPELLED: [&str; 4] = ["Controls", "User", "Scratch", "Connections"];

/// A shape that stays with handles, and who reads the rows of its sections that show nothing.
struct Figure {
    at: ShapeRef,
    sheet: SheetRef,
    id: u32,
    /// The rows of its `Controls`.
    rows: Vec<RowKey>,
    /// The rows that a cell that shows something reads.
    seen: Vec<Node>,
    /// The rows that the cells of each row read.
    reads: HashMap<Node, Vec<Node>>,
}

/// A row of one of the sections that show nothing: the section's name and the row's, or its number.
type Node = (String, String);

impl Figure {
    /// The shape at `at`, when it has a `Controls` row.
    fn of(doc: &Document, at: &ShapeRef) -> Option<Figure> {
        let shape = doc.shape(at)?;
        let section = shape.sheet.section(&SectionKey::new(HANDLES, None))?;
        let rows: Vec<RowKey> = section.rows.iter().filter(|row| !row.del).filter_map(|row| row.key(HANDLES)).collect();
        (!rows.is_empty()).then(|| Figure {
            at: at.clone(),
            sheet: SheetRef::Shape(at.clone()),
            id: shape.id,
            rows,
            seen: Vec::new(),
            reads: HashMap::new(),
        })
    }

    /// The rows of `Controls` that nothing that shows depends on.
    fn dead(&self, doc: &Document) -> Vec<RowKey> {
        let mut shown: HashSet<&Node> = HashSet::new();
        let mut todo: Vec<&Node> = self.seen.iter().collect();
        while let Some(at) = todo.pop() {
            if shown.insert(at) {
                todo.extend(self.reads.get(at).into_iter().flatten());
            }
        }
        // A drag of a handle whose cell redirects writes another cell: what shows that cell keeps the row.
        let redirects_to_shown = |row: &RowKey| {
            ["X", "Y"].iter().any(|name| match setatref_target(doc, &self.sheet, &CellAddr::in_row(HANDLES, None, row.clone(), name)) {
                SetatrefTarget::Cell(on, to) => on != self.sheet || node_of(&to).is_none_or(|node| shown.contains(&node)),
                SetatrefTarget::Not | SetatrefTarget::Nowhere => false,
            })
        };
        self.rows.iter().filter(|row| !shown.contains(&(HANDLES.to_owned(), row_word(row))) && !redirects_to_shown(row)).cloned().collect()
    }
}

/// The row of a key, as a [`Node`] names it: a name in one letter case, as formulas read it.
fn row_word(row: &RowKey) -> String {
    match row {
        RowKey::Name(name) => name.to_ascii_lowercase(),
        RowKey::Ix(ix) => format!("#{ix}"),
    }
}

/// The row of `addr`, when it is one of a section that shows nothing.
fn node_of(addr: &CellAddr) -> Option<Node> {
    let section = addr.section.as_ref()?.name.as_str();
    let row = addr.row.as_ref()?;
    UNSEEN.contains(&section).then(|| (section.to_owned(), row_word(row)))
}

/// Keeps, for each figure, who reads the rows of its sections that show nothing, from the formulas of `sheet`, named `at`. `near`: the sheet is on the figures' page; another reads them only
/// by naming the page.
fn look(locator: &mut Locator<'_, '_>, figures: &mut [Figure], of: &HashMap<SheetRef, usize>, at: &SheetRef, sheet: &Sheet, near: bool) {
    let own = of.get(at).copied();
    each_formula(sheet, |section, row, _, cell| {
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        let source: &str = &formula.source;
        if !(near || mentions(source, "Pages[")) || !SPELLED.iter().any(|word| mentions(source, word)) {
            return;
        }
        let Ok(spans) = reference_spans(source) else { return };
        let reader = section
            .map(|section| section.name.as_str())
            .filter(|name| UNSEEN.contains(name))
            .zip(row.as_ref())
            .map(|(name, row)| (name.to_owned(), row_word(row)));
        for span in &spans {
            let Some((on, addr)) = locator.locate(at, &span.reference) else { continue };
            let Some((k, target)) = of.get(&on).copied().zip(node_of(&addr)) else { continue };
            let Some(figure) = figures.get_mut(k) else { continue };
            match &reader {
                Some(from) if own == Some(k) => figure.reads.entry(from.clone()).or_default().push(target),
                _ => figure.seen.push(target),
            }
        }
    });
}

/// Reads who reads whom: the formulas of the drawing and the ends glued at a handle. `false` when the budget of the reading ran out.
fn read_uses(doc: &Document, page: u32, figures: &mut [Figure]) -> bool {
    let of: HashMap<SheetRef, usize> = figures.iter().enumerate().map(|(k, figure)| (figure.sheet.clone(), k)).collect();
    let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
    let mut locator = Locator::new(doc, &mut ctx);
    for p in doc.pages.iter() {
        let near = p.id == page;
        look(&mut locator, figures, &of, &SheetRef::Page(p.id), &p.sheet, near);
        each_shape(&p.shapes, |path, shape| {
            let at = SheetRef::Shape(ShapeRef { owner: Owner::Page(p.id), path: path.to_vec() });
            look(&mut locator, figures, &of, &at, &shape.sheet, near);
        });
    }
    look(&mut locator, figures, &of, &SheetRef::Document, &doc.sheet, false);
    // A `Connect` row at a handle keeps it: the handle is glued, or an end is glued to it.
    for connect in doc.page(page).iter().flat_map(|p| p.connects.iter()) {
        for (id, cell) in [(connect.from_sheet, &connect.from_cell), (connect.to_sheet, &connect.to_cell)] {
            let Some(figure) = figures.iter_mut().find(|figure| figure.id == id) else { continue };
            let Some(Ok(Expr::Ref(named))) = cell.as_deref().map(|text| parse(text).ast) else { continue };
            let Some((_, addr)) = locator.locate(&figure.sheet, &named) else { continue };
            figure.seen.extend(node_of(&addr));
        }
    }
    !locator.exhausted()
}

/// Takes the rows `gone` of the `Controls` of `figure` away, with what read them written again first.
fn drop_rows(doc: &mut Document, page: u32, figure: &Figure, gone: &[RowKey]) -> Result<(), Problem> {
    let Some(sheet) = doc.shape(&figure.at).map(|shape| Arc::clone(&shape.sheet)) else { return Ok(()) };
    // In a block of its own: the writer reads the drawing, which is written afterwards.
    let changed = {
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        let mut writer = Writer {
            sheet: &sheet,
            at: figure.sheet.clone(),
            gone: gone.iter().map(|row| (HANDLES.to_owned(), row_word(row))).collect(),
            locator: Locator::new(doc, &mut ctx),
            known: HashMap::new(),
            spent: 0,
        };
        let mut changed: Vec<(CellAddr, Cell)> = Vec::new();
        for (addr, cell) in cells(&sheet) {
            // The cells of a row that goes go with it.
            if node_of(&addr).is_some_and(|node| writer.gone.contains(&node)) {
                continue;
            }
            changed.extend(writer.cell(cell).map(|next| (addr, next)));
        }
        changed
    };
    shape_mut(doc, page, &figure.at.path).ok_or_else(|| Problem::failed("the shape went away"))?.sheet = with_cells(&sheet, changed);
    // The rows after one that goes take another place, and a formula that names one by its number follows it.
    let key = SectionKey::new(HANDLES, None);
    let effective = Resolver::new(doc).effective_row_keys(&figure.sheet, &key).unwrap_or_default();
    let mut remap = Remap::new(figure.sheet.clone(), HANDLES);
    let (mut place, mut moved) = (0_u32, false);
    for (old, row) in (0_u32..).zip(&effective) {
        let goes = gone.contains(&row.key);
        if let RowKey::Name(name) = &row.key
            && (goes || place != old)
        {
            let fate = if goes { Fate::Goes } else { Fate::To(place) };
            moved |= !goes;
            remap.named_rows.insert(Arc::clone(name), fate);
            remap.named_places.insert(old, fate);
        }
        if !goes {
            place = place.saturating_add(1);
        }
    }
    if moved {
        follow(doc, &remap)?;
    }
    let mut counted = doc.counted_mut(&figure.sheet).ok_or_else(|| Problem::failed("the shape went away"))?;
    let section = counted.section_mut(&key).map_err(|error| Problem::failed(error.to_string()))?;
    let at: Vec<usize> =
        section.rows.iter().enumerate().filter(|(_, row)| row.key(HANDLES).is_some_and(|key| gone.contains(&key))).map(|(at, _)| at).collect();
    section.remove_rows(&at);
    Ok(())
}

/// Takes away each row of `Controls` of the shapes that stay, at `staying`, that nothing that shows depends on. Where the drawing is too large to read through, every
/// row stays.
pub(super) fn take_away(doc: &mut Document, page: u32, staying: &[Option<ShapeRef>]) -> Result<(), Problem> {
    let mut figures: Vec<Figure> = staying.iter().flatten().filter_map(|at| Figure::of(doc, at)).collect();
    if figures.is_empty() || !read_uses(doc, page, &mut figures) {
        return Ok(());
    }
    for figure in &figures {
        let gone = figure.dead(doc);
        if !gone.is_empty() {
            drop_rows(doc, page, figure, &gone)?;
        }
    }
    Ok(())
}
