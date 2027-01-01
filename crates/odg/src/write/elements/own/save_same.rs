//! **Whether two sheets of one thing are the same to a save, a value a recalculation moved included**. A save tells an edit by a cell's formula
//! and, where a cell holds none, by its value: what a calculation made of a formula is not what a person edited. But an element follows by itself only the size of its
//! shape (a resize of the frame stretches it) and, of a shape the file holds, its own equations and modifiers. A value that a formula works out from **anything else**
//! (another shape, a page, the document, the clock, the text, another cell of the sheet) is written again when it moves, or the file would draw what it drew before. **A look follows no size**: a size
//! of letters, a line weight or a margin that a formula works out from the shape's height is written again too. An outline the frame does not stretch as the shape draws it is
//! [`super::resized`]'s to find.

use diacraft_doc::{Cell, Cells, FormulaSlot, Section, Shape, Sheet, Value};
use diacraft_formula::{CellRef, Expr};

use super::{END_CELLS, PIN_PLACES, POSE_CELLS, ROUTE_SECTION, cell_same, cells_same, route_same, section_same};
use crate::read::styling::words::{BLOCK_CELLS, is_width_of_the_words};
use crate::write::elements::groups::TEXT_SECTIONS;
use crate::write::markup::lengths::same;
use crate::write::styling::stylemap::MARGINS;

/// The functions that read what no cell of the formula names: the clock, the document and its pages, the shape's text and name, its theme and its containers.
const WORLD_FUNCTIONS: [&str; 37] = [
    "BKGPAGENAME",
    "CALLOUTCOUNT",
    "CALLOUTS",
    "CATEGORY",
    "COMPANY",
    "CONTAINERCOUNT",
    "CONTAINERMEMBERCOUNT",
    "CONTAINERMEMBERS",
    "CREATOR",
    "DATA1",
    "DATA2",
    "DATA3",
    "DESCRIPTION",
    "DIRECTORY",
    "DOCCREATION",
    "DOCLASTEDIT",
    "DOCLASTPRINT",
    "DOCLASTSAVE",
    "EVALTEXT",
    "FILENAME",
    "HYPERLINKBASE",
    "ISTHEMED",
    "KEYWORDS",
    "LISTMEMBERCOUNT",
    "LISTORDER",
    "MANAGER",
    "MASTERNAME",
    "NAME",
    "NOW",
    "PAGECOUNT",
    "PAGENAME",
    "PAGENUMBER",
    "SHAPETEXT",
    "SUBJECT",
    "TEXTHEIGHT",
    "TEXTWIDTH",
    "THEMEVAL",
];

/// What the element drawing a sheet follows without the save writing it. The default is nothing, which is what a page's cells are.
#[derive(Clone, Copy, Default)]
pub(crate) struct Followed {
    /// The shape's own width and height, which a resize of its element stretches everything with.
    size: bool,
    /// The equations and modifiers of the element's own `draw:enhanced-geometry`, which it works out by itself.
    equations: bool,
    /// The width of the shape's words set on one line, and what a block of that width reads beside it: a program works it out with its own fonts, at every opening.
    words: bool,
}

impl Followed {
    /// What the element of the shape whose sheet is `sheet` follows: its size, and its equations while each of them reads no more than the size, the others and the
    /// handles.
    pub(crate) fn of_shape(sheet: &Sheet, steps: &mut u64) -> Followed {
        let all = Followed { size: true, equations: true, words: false };
        let user = sheet.sections.iter().find(|s| s.name.as_str() == crate::sections::USER);
        let equations = user.is_none_or(|user| {
            user.rows.iter().filter(|row| row.name.as_deref().is_some_and(is_equation)).all(|row| {
                *steps = steps.saturating_add(1);
                row.cells.get("Value").is_none_or(|cell| !reads_beyond(cell, false, |r| all.takes(r, true)))
            })
        });
        Followed { size: true, equations, words: false }
    }

    /// What the cell `name` of the sheet follows: a length of the look, no size.
    pub(super) fn by_cell(self, name: &str) -> Followed {
        if is_length_of_a_look(name) { self.but_size() } else { Followed { words: self.size && BLOCK_CELLS.contains(&name), ..self } }
    }

    /// The same, for what no resize of the element stretches.
    pub(super) fn but_size(self) -> Followed {
        Followed { size: false, ..self }
    }

    /// Whether a reference to the cell `r` is followed. `handles` says the formula is one of the element's own equations, which read the handles.
    fn takes(self, r: &CellRef, handles: bool) -> bool {
        match r.path.as_slice() {
            [only] => {
                let is_one_of = |names: &[&str]| names.iter().any(|name| only.name.eq_ignore_ascii_case(name));
                let size = self.size && is_one_of(&["Width", "Height"]);
                only.index.is_none() && (size || (self.words && is_one_of(&["TxtWidth", "BeginX", "EndX"])))
            }
            [first, second] if self.equations && &*first.name == crate::sections::USER => is_equation(&second.name),
            // (A formula spells the `Control` section `Controls.`.)
            [first, ..] => handles && &*first.name == "Controls",
            [] => false,
        }
    }
}

/// Whether the cell `name` is a length that the style of a shape says and no frame stretches: the weight of the line, or a margin of the text.
pub(super) fn is_length_of_a_look(name: &str) -> bool {
    name == "LineWeight" || MARGINS.iter().any(|(margin, _)| *margin == name)
}

/// Whether the element of the sheet has equations or modifiers of its own.
pub(super) fn has_equations(sheet: &Sheet) -> bool {
    let rows = sheet.sections.iter().filter(|s| s.name.as_str() == crate::sections::USER).flat_map(|user| user.rows.iter());
    rows.filter_map(|row| row.name.as_deref()).any(is_equation)
}

/// Whether the `User` row called `name` is one the element's own geometry works out: an equation, a modifier, or a side of the box of a path that stretches.
fn is_equation(name: &str) -> bool {
    name.starts_with("ODFEq") || name.starts_with("ODFMod") || name.starts_with(crate::read::elements::stretch::ROWS)
}

/// Whether the formula of `cell` reads anything `takes` does not: a cell it says no to, another sheet's, or the world, but for the width of the sheet's own words where `words` says so.
fn reads_beyond(cell: &Cell, words: bool, takes: impl Fn(&CellRef) -> bool) -> bool {
    let FormulaSlot::Local(formula) = &cell.formula else { return false };
    let Ok(ast) = &formula.ast else { return false };
    let mut stack: Vec<&Expr> = vec![ast];
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => {
                if !r.qualifiers.is_empty() || !takes(r) {
                    return true;
                }
            }
            Expr::Call(call) if words && is_width_of_the_words(call) => {}
            Expr::Call(call) => {
                if !call.qualifiers.is_empty() || WORLD_FUNCTIONS.iter().any(|name| call.is(name)) {
                    return true;
                }
                stack.extend(call.args.iter().flatten());
            }
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            _ => {}
        }
    }
    false
}

/// Which cells the formula of `cell` reads: none (`None`), or some, and whether one of them is on another sheet.
pub(crate) fn reads_cells(cell: &Cell) -> Option<bool> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let Ok(ast) = &formula.ast else { return Some(true) };
    let (mut stack, mut reads): (Vec<&Expr>, Option<bool>) = (vec![ast], None);
    while let Some(e) = stack.pop() {
        match e {
            Expr::Ref(r) => reads = Some(reads == Some(true) || !r.qualifiers.is_empty()),
            Expr::Call(call) => stack.extend(call.args.iter().flatten()),
            Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
            Expr::Binary(_, a, b) => stack.extend([&**a, &**b]),
            _ => {}
        }
    }
    reads
}

/// Whether the cell `b` shows another value than `a`, of the same formula, and the element does not follow what the formula reads.
pub(super) fn cell_moved(followed: Followed, handles: bool, a: &Cell, b: &Cell) -> bool {
    let value = match (&a.value, &b.value) {
        (Some(x), Some(y)) => x != y && x.number().zip(y.number()).is_none_or(|(p, q)| !same(p, q)),
        (x, y) => x.is_some() != y.is_some(),
    };
    (value || a.error != b.error) && reads_beyond(b, followed.words, |r| followed.takes(r, handles))
}

/// Whether a cell of `a` but for those named in `skip` moved in `b` ([`cell_moved`]). The cells are counted where they are compared, before this looks at them.
fn cells_moved(followed: Followed, handles: bool, a: &Cells, b: &Cells, skip: &[&str]) -> bool {
    a.iter()
        .filter(|(name, _)| !skip.contains(&name.as_str()))
        .any(|(name, cell)| b.get(name).is_some_and(|other| cell_moved(followed.by_cell(name.as_str()), handles, cell, other)))
}

/// Whether a cell of the section or of one of its rows moved, the rows met in their order.
pub(super) fn section_moved(followed: Followed, a: &Section, b: &Section) -> bool {
    let followed = if matches!(b.name.as_str(), "Character" | "Paragraph") { followed.but_size() } else { followed };
    cells_moved(followed, false, &a.cells, &b.cells, &[])
        || a.rows.iter().zip(b.rows.iter()).any(|(x, y)| {
            // The handles' cells read one another, as the element's own equations read the handles.
            let own = match b.name.as_str() {
                crate::sections::CONTROL => true,
                crate::sections::USER => y.name.as_deref().is_some_and(is_equation),
                _ => false,
            };
            cells_moved(followed, own, &x.cells, &y.cells, &[])
        })
}

/// Whether two sections are the same to a save: their structure and formulas ([`section_same`]), and no value of theirs moved.
pub(super) fn section_same_to_save(followed: Followed, a: &Section, b: &Section, steps: &mut u64) -> bool {
    section_same(a, b, steps) && !section_moved(followed, a, b)
}

/// Whether the formula, the error, the attributes and the content of the pose cells of two sheets are the same, for the cells `of` names: the frame writes the
/// pose cells' **values** (a move, a resize, a turn), and what the frame cannot say, a formula set on a cell whose value stays the same (`shape.pin` sets `LocPinX`
/// to a formula), is carried by DiaCraft's extension. A cell `b` alone has is the frame's, **but for a formula or an error**, which the frame cannot say; one
/// `a` alone has is the frame's.
pub(crate) fn pose_extras_same<'a>(a: &Sheet, b: &Sheet, of: impl IntoIterator<Item = &'a &'static str>) -> bool {
    of.into_iter().all(|name| match (a.cells.get(*name), b.cells.get(*name)) {
        (Some(x), Some(y)) => x.formula.text() == y.formula.text() && x.error == y.error && x.raw == y.raw && x.extra == y.extra,
        (None, Some(y)) => !matches!(y.formula, FormulaSlot::Local(_)) && y.error.is_none(),
        _ => true,
    })
}

/// Whether the place of the pin in the frame was edited as a constant: a cell of [`PIN_PLACES`] that has no formula in either sheet and holds another number. The frame
/// has nothing to say of it when the shape stands where it stood (the pin compensating), and the value of a pose cell is the frame's to write: it was no edit at all.
/// A place with a formula that changes its value is a calculation the frame follows (a resize), and one whose formula changed is carried
/// by [`pose_extras_same`].
pub(super) fn pin_place_edited(a: &Sheet, b: &Sheet, name: &str) -> bool {
    let number = |s: &Sheet| s.cells.get(name).filter(|c| matches!(c.formula, FormulaSlot::Absent)).and_then(|c| c.value.as_ref()?.number());
    matches!((number(a), number(b)), (Some(x), Some(y)) if !same(x, y))
}

/// Whether two sheets are the same to a save but for the values of the pose cells and, when `route` says so, a connector's route (`Geometry` section 0):
/// the links, the cells but [`POSE_CELLS`], the formula and the rest of each pose cell but its value (a connector's end cells are the glue's: the save knows them from
/// the connections), and every section, compared in order. `steps` counts what is compared.
pub(crate) fn sheets_same(a: &Sheet, b: &Sheet, route: bool, steps: &mut u64) -> bool {
    if *a == *b {
        return true;
    }
    let followed = Followed::of_shape(b, steps);
    let in_route = |s: &Section| route && s.name.as_str() == "Geometry" && s.ix == Some(ROUTE_SECTION);
    let (ka, kb): (Vec<_>, Vec<_>) = (a.sections.iter().filter(|s| !in_route(s)).collect(), b.sections.iter().filter(|s| !in_route(s)).collect());
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && ka.len() == kb.len()
        && cells_same(&a.cells, &b.cells, &POSE_CELLS, steps)
        && !cells_moved(followed, false, &a.cells, &b.cells, &POSE_CELLS)
        && pose_extras_same(a, b, POSE_CELLS.iter().filter(|name| !(route && END_CELLS.contains(name))))
        && !PIN_PLACES.iter().any(|name| pin_place_edited(a, b, name))
        && ka.iter().zip(&kb).all(|(x, y)| section_same_to_save(followed, x, y, steps))
}

/// Whether two sheets are the same to a save, every cell compared as [`cell_same`] compares a shape's: the formula, and where there is none the
/// value, so that what a recalculation made of a formula (its cached value) is no edit (the page's and the document's sheets
/// were compared with a strict `==` that a recalculation alone made unequal, and every save was then refused). `steps` counts what is compared. A save of a
/// package compares what the document file carries by [`sheet_delta`](diacraft_sheetxml::sheet_delta); a flat drawing has no such file, and its save
/// compares the document's and the pages' sheets by this, **and a value that moved is none of its edits**: the flat form holds no cell of theirs to write.
pub(crate) fn sheet_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    if *a == *b {
        return true;
    }
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.sections.len() == b.sections.len()
        && cells_same(&a.cells, &b.cells, &[], steps)
        && a.sections.iter().zip(&b.sections).all(|(x, y)| section_same(x, y, steps))
}

/// [`sheet_same`], but for the cells named in `skip`, which are compared by the caller.
pub(crate) fn sheet_same_but(a: &Sheet, b: &Sheet, skip: &[&str], steps: &mut u64) -> bool {
    a.links == b.links
        && a.raw == b.raw
        && a.passthrough == b.passthrough
        && a.sections.len() == b.sections.len()
        && cells_same(&a.cells, &b.cells, skip, steps)
        && a.sections.iter().zip(&b.sections).all(|(x, y)| section_same(x, y, steps))
}

/// Whether one cell is the same in two sheets to a save: absent from both, or present in both, [`cell_same`] and not moved.
pub(crate) fn one_cell_same(a: &Sheet, b: &Sheet, name: &str) -> bool {
    match (a.cells.get(name), b.cells.get(name)) {
        // A page that names no way for its paper, before and now: its layout may name the way of the size it had, which goes with that size.
        (None, None) => name != "PrintPageOrientation" || way_of_size(a) == way_of_size(b),
        // A page that holds no way for its paper, and a file whose way is the one of the size, which the reader gives where the layout names none: no layout changes. A page of
        // another size, held another way, is a change (a page with no size is one of any).
        (None, Some(way)) if name == "PrintPageOrientation" => {
            is_way_of_size(way, b) && (a.cells.get("PageWidth").is_none() || is_way_of_size(way, a))
        }
        (Some(x), Some(y)) => cell_same(x, y) && !cell_moved(Followed::default(), false, x, y),
        _ => false,
    }
}

/// Whether `way` is the way the paper of a page of the size of `sheet` is held.
fn is_way_of_size(way: &Cell, sheet: &Sheet) -> bool {
    way.value.as_ref().and_then(Value::number).zip(way_of_size(sheet)).is_some_and(|(way, of_size)| way == f64::from(of_size))
}

/// The way the paper of a page of the size of `sheet` is held: `None` for a page with no size.
fn way_of_size(sheet: &Sheet) -> Option<u32> {
    let side = |name: &str| sheet.cells.get(name)?.value.as_ref()?.number();
    Some(diacraft_doc::paper::way_of_size(side("PageWidth")?, side("PageHeight")?))
}

/// Whether the `Character` and `Paragraph` sections of two sheets are the same to a save: the same sections, row by row (the retext compares them by what the
/// text uses of them). **A cell that the shape has from elsewhere (`F="Inh"`) and that shows another value is another**, as one of the fill or the line is: the markup draws the value.
pub(super) fn text_rows_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    named_rows_same(a, b, &["Character", "Paragraph"], steps)
}

/// Whether every row that sets a text is the same to a save in two sheets: its characters, its paragraphs, its tabs and its fields.
pub(crate) fn text_set_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    named_rows_same(a, b, &TEXT_SECTIONS, steps)
}

/// Whether two sheets give a text the same tab stops and the same distance between the default ones, which a save writes in the styles of its paragraphs.
pub(super) fn tabs_same(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    let distance = |s: &Sheet| s.cells.get("DefaultTabStop").and_then(|cell| cell.value.as_ref()?.number()).map(f64::to_bits);
    let stops = |s: &Sheet| s.sections.iter().any(|section| section.name.as_str() == "Tabs");
    // The sections are compared where either sheet has one: the comparison looks at what the whole sheet follows.
    distance(a) == distance(b) && (!(stops(a) || stops(b)) || named_rows_same(a, b, &["Tabs"], steps))
}

/// Whether the sections of two sheets that are called one of `names` are the same to a save: the same sections, row by row.
fn named_rows_same(a: &Sheet, b: &Sheet, names: &[&str], steps: &mut u64) -> bool {
    let pick = |s: &Sheet| -> Vec<std::sync::Arc<Section>> { s.sections.iter().filter(|x| names.contains(&x.name.as_str())).cloned().collect() };
    let (x, y) = (pick(a), pick(b));
    let followed = Followed::of_shape(b, steps);
    x.len() == y.len()
        && x.iter().zip(&y).all(|(p, q)| std::sync::Arc::ptr_eq(p, q) || section_same_to_save(followed, p, q, steps) && !inherited_rows_moved(p, q))
}

/// Whether an inherited cell of a row of `a` shows another value in the row at its place in `b`, two sections that are the same but for the values of their formulas.
fn inherited_rows_moved(a: &Section, b: &Section) -> bool {
    a.rows.iter().zip(b.rows.iter()).any(|(x, y)| inherited_cells_moved(&x.cells, &y.cells))
}

/// Whether an inherited cell of `a` shows another value in `b`.
fn inherited_cells_moved(a: &Cells, b: &Cells) -> bool {
    a.iter().filter(|(_, cell)| cell.formula == FormulaSlot::Inherit).any(|(name, cell)| {
        b.get(name).is_some_and(|other| match (&cell.value, &other.value) {
            (Some(p), Some(q)) => p != q && p.number().zip(q.number()).is_none_or(|(p, q)| !same(p, q)),
            (p, q) => p.is_some() != q.is_some(),
        })
    })
}

/// Whether a cell that an outline of the sheet `a` has from its master shows another value in the outline of `b` with the same number: the element draws the value, and so does the item of DiaCraft's
/// data that says the outline is the master's. A step for each row and cell of an outline that is not the very one of the other sheet.
pub(crate) fn inherited_outline_moved(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    let of =
        |sheet: &'_ Sheet| -> Vec<std::sync::Arc<Section>> { sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect() };
    if std::ptr::eq(a, b) {
        return false;
    }
    let (was, now) = (of(a), of(b));
    was.iter().zip(&now).filter(|(was, now)| was.ix == now.ix && !std::sync::Arc::ptr_eq(was, now)).any(|(was, now)| {
        let cells = was.rows.iter().map(|row| row.cells.len()).fold(was.cells.len(), usize::saturating_add);
        *steps = steps.saturating_add(cells as u64).saturating_add(was.rows.len() as u64);
        inherited_cells_moved(&was.cells, &now.cells) || inherited_rows_moved(was, now)
    })
}

/// Whether the text of two shapes is the same to a save: the same characters and markers, set by the same `Character` and `Paragraph` rows.
pub(crate) fn words_same(a: &Shape, b: &Shape, steps: &mut u64) -> bool {
    text_rows_same(&a.sheet, &b.sheet, steps) && crate::ext::text_same(a.text.as_ref(), b.text.as_ref())
}

/// Whether the route sections (`Geometry` section 0) of two sheets are the same to a save ([`route_same`]), no value of theirs moved.
pub(crate) fn route_same_to_save(a: &Sheet, b: &Sheet, steps: &mut u64) -> bool {
    let route = |s: &Sheet| s.sections.iter().find(|x| x.name.as_str() == "Geometry" && x.ix == Some(ROUTE_SECTION)).cloned();
    route_same(a, b, steps)
        && match (route(a), route(b)) {
            (Some(x), Some(y)) => {
                let followed = Followed::of_shape(b, steps);
                !section_moved(followed, &x, &y)
            }
            _ => true,
        }
}
