//! Reading the geometry of one shape for an edit of its points: the sections and rows in the shape's own frame, where each row ends, what each cell holds that an edit would
//! overwrite (a `GUARD`, or a formula of another cell), and why the shape, a section or a row may not be edited at all. A member of a group is read
//! at any depth: its points are taken to and from the page through the groups it is in.

mod sec;
mod vr;

pub(crate) use sec::Sec;
pub(crate) use vr::Vr;

use diacraft_doc::{CellAddr, Document, EffectiveRow, FormulaSlot, Resolved, RowKey, ShapeRef, SheetRef};
use diacraft_formula::Expr;
use diacraft_geom::GeomRow;
use kurbo::{Affine, Point, Size};

use crate::draw::data_graphic::is_member;
use crate::draw::nested::is_tie_to;
use crate::draw::pen::calls::Calls;
use crate::draw::pen::edit::MAX_CONTINUED_ROWS;
use crate::draw::protect::{CLEAR_LOCK, Passed, Why, locked_group_above, name_of, passed_words};
use crate::draw::shapeops::{CRow, MAX_SECTIONS_PER_SHAPE, carry, why_not};
use crate::draw::{Pose, Problem, Reader, require_shape, units_per_inch};

/// The most rows of one shape an edit reads or lists: the cap.
pub(crate) const MAX_ROWS: usize = MAX_CONTINUED_ROWS;

/// The cells of a row that an edit may write: the coordinates, and `E`, the constructor of a `NURBSTo` row.
pub(crate) const WRITTEN: [&str; 7] = ["X", "Y", "A", "B", "C", "D", "E"];

/// What a cell holds that an edit would overwrite and must not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Binding {
    /// A `GUARD` protects the cell from a drag in the drawing window.
    Guarded,
    /// The cell holds a formula of another cell (a control handle's, `Controls.X1`): writing it would cut the binding.
    Bound,
}

/// What an edit reads of one shape.
#[derive(Clone, Debug)]
pub(crate) struct Model {
    pub id: u32,
    pub page: u32,
    pub at: ShapeRef,
    pub pose: Pose,
    /// The poses of the groups the shape is in, the outermost first: none for a shape of the page.
    pub groups: Vec<Pose>,
    /// `Width` and `Height`.
    pub size: (f64, f64),
    /// `LockCalcWH`: the frame is kept.
    pub keep_frame: bool,
    /// Drawing units to a paper inch on the page.
    pub k: f64,
    pub sections: Vec<Sec>,
    /// The shape has more rows than are read or listed.
    pub cut: bool,
    /// Why the shape is not edited at all, in words: a kind of shape, a lock, a layer, no geometry.
    pub reason: Option<String>,
    /// The `reason` is `LockVtxEdit`: the one refusal the window treats as no words.
    pub vertex_lock: bool,
}

/// What reading one row gave.
enum Read {
    Row(Box<Vr>),
    /// An `InfiniteLine`: read, and carried to no row.
    Infinite,
    /// A row the renderer leaves out, or one keyed by name.
    Unreadable,
}

impl Model {
    pub(crate) fn size(&self) -> Size {
        Size::new(self.size.0, self.size.1)
    }

    /// A point of the shape's own frame on the page, carried up through the groups it is in.
    pub(crate) fn up(&self, p: Point) -> (f64, f64) {
        self.groups.iter().rev().fold(self.in_parent(p), |p, group| group.up(p))
    }

    /// A point of the shape's own frame in its parent's: the page for a shape of the page, the group's frame for a member (where its pin and the ends of a line are).
    pub(crate) fn in_parent(&self, p: Point) -> (f64, f64) {
        self.pose.up((p.x, p.y))
    }

    /// A point of the page in the shape's own frame.
    pub(crate) fn down(&self, p: (f64, f64)) -> Point {
        let q = self.pose.down(self.groups.iter().fold(p, |p, group| group.down(p)));
        Point::new(q.0, q.1)
    }

    /// Refuses a shape that takes no edit at all, in words: a kind of shape, a lock, no geometry, or more rows than are read.
    pub(crate) fn require_shape(&self) -> Result<(), Problem> {
        match (&self.reason, self.cut) {
            (Some(why), _) => Err(Problem::failed(why.clone())),
            (None, true) => {
                Err(Problem::failed(format!("shape {} has more than {MAX_ROWS} rows, and a shape of more than {MAX_ROWS} is not edited", self.id)))
            }
            (None, false) => Ok(()),
        }
    }

    /// The row at place `at` of the section at place `si`.
    pub(crate) fn row(&self, si: usize, at: usize) -> Result<&Vr, Problem> {
        self.sections.get(si).and_then(|s| s.rows.get(at)).ok_or_else(|| Problem::failed("the row went away"))
    }

    /// A direction in the shape's own frame (radians) as it lies on the page: the turns and flips of the shape and of its groups applied.
    pub(crate) fn turn_of(&self, local: f64) -> f64 {
        let v = self.groups.iter().rev().fold(self.pose.up_vector((local.cos(), local.sin())), |v, group| group.up_vector(v));
        v.1.atan2(v.0)
    }

    /// A direction on the page (radians) in the shape's own frame: [`Model::turn_of`] the other way.
    pub(crate) fn frame_angle(&self, page: f64) -> f64 {
        let v = self.pose.down_vector(self.groups.iter().fold((page.cos(), page.sin()), |v, group| group.down_vector(v)));
        v.1.atan2(v.0)
    }

    /// The index of the section whose `IX` is `section`.
    pub(crate) fn section_at(&self, section: u32) -> Result<usize, Problem> {
        self.sections.iter().position(|s| s.ix == section).ok_or_else(|| Problem::bad(format!("shape {} has no section {section}", self.id)))
    }

    /// The section `section` and the place of its row `row`, in words when either is not there.
    pub(crate) fn locate(&self, section: u32, row: u32) -> Result<(usize, usize), Problem> {
        let si = self.section_at(section)?;
        let at = self.sections.get(si).and_then(|s| s.position(row));
        at.map(|at| (si, at)).ok_or_else(|| Problem::bad(format!("section {section} of shape {} has no row {row}", self.id)))
    }

    /// Why the shape, or its section `si`, takes no edit, in words: the whole shape first, then a hidden section, then rows this edit cannot keep, then the cap.
    pub(crate) fn refusal(&self, si: usize) -> Option<String> {
        if let Some(why) = &self.reason {
            return Some(why.clone());
        }
        if self.cut {
            return Some(format!("shape {} has more than {MAX_ROWS} rows, and a shape of more than {MAX_ROWS} is not edited", self.id));
        }
        let sec = self.sections.get(si)?;
        if sec.no_show {
            return Some(format!("section {} of shape {} is hidden (`NoShow`), so it takes no edit", sec.ix, self.id));
        }
        sec.unkept.clone()
    }

    /// The refusal for the section `si`, as a `Problem`.
    pub(crate) fn require(&self, si: usize) -> Result<(), Problem> {
        match self.refusal(si) {
            Some(why) => Err(Problem::failed(why)),
            None => Ok(()),
        }
    }

    /// Refuses an edit that would overwrite a cell of `row` of the section `si` that holds a `GUARD` or a formula of another cell, in words that name it.
    pub(crate) fn require_free(&self, si: usize, row: &Vr, cells: &[&str]) -> Result<(), Problem> {
        let Some((cell, how)) = row.held_in(cells) else { return Ok(()) };
        let section = self.sections.get(si).map_or(0, |s| s.ix);
        Err(held_refusal(&cell_name(section, row.ix, cell), how))
    }
}

/// The name of a cell of a row, as a formula writes it: `Geometry1.X3` for the `X` of the row `IX` 3 of the section `IX` 0.
fn cell_name(section: u32, row: u32, cell: &str) -> String {
    format!("Geometry{}.{cell}{row}", section.saturating_add(1))
}

/// The refusal of an edit that would overwrite the cell `name`, which holds what `how` says.
pub(crate) fn held_refusal(name: &str, how: Binding) -> Problem {
    Problem::failed(match how {
        Binding::Guarded => format!("{name} holds GUARD, so the drawing window does not change it: the edit is refused"),
        Binding::Bound => {
            format!("{name} holds a formula of another cell (a control handle's, say), so writing it would cut the binding: move that cell instead")
        }
    })
}

/// What a formula holds that an edit may not overwrite: `GUARD` anywhere, else any name but `Width` and `Height`, else nothing.
fn binding_of(expr: &Expr) -> Option<Binding> {
    let mut found = None;
    let mut stack = vec![expr];
    let mut steps = 0_usize;
    while let Some(next) = stack.pop() {
        steps += 1;
        if steps > 100_000 {
            return Some(Binding::Bound);
        }
        match next {
            Expr::Ref(cell) => {
                let own = cell.qualifiers.is_empty()
                    && matches!(cell.path.as_slice(), [only] if only.index.is_none() && (only.name.eq_ignore_ascii_case("Width") || only.name.eq_ignore_ascii_case("Height")));
                if !own {
                    found = Some(Binding::Bound);
                }
            }
            Expr::Call(call) => {
                if call.is("GUARD") {
                    return Some(Binding::Guarded);
                }
                found = Some(Binding::Bound);
                stack.extend(call.args.iter().flatten());
            }
            Expr::Unary(_, inner) | Expr::Percent(inner) => stack.push(inner),
            Expr::Binary(_, a, b) => {
                stack.push(a);
                stack.push(b);
            }
            Expr::Number(_) | Expr::Bool(_) | Expr::Str(_) | Expr::Color { .. } | Expr::Currency { .. } | Expr::Guid(_) => {}
        }
    }
    found
}

/// The formula a resolved cell holds, if it holds one of its own (an inherited or missing formula is none).
fn formula_in<'a>(found: &'a Resolved<'_>) -> Option<&'a diacraft_formula::Formula> {
    match &found.formula.cell?.formula {
        FormulaSlot::Local(formula) => Some(formula),
        _ => None,
    }
}

/// Whether the expression is a literal number: its sign, its unit and a percent are part of it.
fn is_number(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary(_, inner) | Expr::Percent(inner) => is_number(inner),
        _ => false,
    }
}

/// Whether the expression is a share of the shape's own `Width` or `Height`: the reference, times or over numbers.
fn is_share(expr: &Expr) -> bool {
    match expr {
        Expr::Ref(cell) => {
            cell.qualifiers.is_empty()
                && matches!(cell.path.as_slice(), [only] if only.index.is_none() && (only.name.eq_ignore_ascii_case("Width") || only.name.eq_ignore_ascii_case("Height")))
        }
        Expr::Binary(diacraft_formula::BinaryOp::Mul, a, b) => (is_share(a) && is_number(b)) || (is_number(a) && is_share(b)),
        Expr::Binary(diacraft_formula::BinaryOp::Div, a, b) => is_share(a) && is_number(b),
        Expr::Unary(_, inner) => is_share(inner),
        _ => false,
    }
}

/// Whether the expression is `name`, the shape's own `Width` or `Height`, times or over numbers.
fn is_side_share(expr: &Expr, name: &str) -> bool {
    match expr {
        Expr::Ref(cell) => {
            cell.qualifiers.is_empty() && matches!(cell.path.as_slice(), [only] if only.index.is_none() && only.name.eq_ignore_ascii_case(name))
        }
        Expr::Binary(diacraft_formula::BinaryOp::Mul, a, b) => (is_side_share(a, name) && is_number(b)) || (is_number(a) && is_side_share(b, name)),
        Expr::Binary(diacraft_formula::BinaryOp::Div, a, b) => is_side_share(a, name) && is_number(b),
        _ => false,
    }
}

/// Whether the expression is a share of `Width/Height`: what the `D` of an arc holds when a stretch of the box takes the arc with it.
fn is_aspect(expr: &Expr) -> bool {
    match expr {
        Expr::Binary(diacraft_formula::BinaryOp::Div, a, b) => {
            (is_side_share(b, "Height") && is_side_share(a, "Width")) || (is_aspect(a) && is_number(b))
        }
        Expr::Binary(diacraft_formula::BinaryOp::Mul, a, b) => (is_aspect(a) && is_number(b)) || (is_number(a) && is_aspect(b)),
        _ => false,
    }
}

/// Whether the `D` cell of the row is a share of `Width/Height`.
fn has_aspect(row: &EffectiveRow<'_>) -> bool {
    row.cells.iter().find(|(n, _)| n.as_str() == "D").is_some_and(|(_, found)| formula_in(found).is_some_and(|f| f.ast.as_ref().is_ok_and(is_aspect)))
}

/// Whether the expression is the call that a drawn arc holds: `_ELLIPSE_THETA` of four numbers and the shape's own `Width` and `Height`, or with `own_c`, the `C` of the row
/// itself (`Geometry1.C2`), `_ELLIPSE_ECC` of those six and that cell.
fn is_arc_call(expr: &Expr, own_c: Option<(u32, u32)>) -> bool {
    let Expr::Call(call) = expr else { return false };
    let (name, count) = if own_c.is_some() { ("_ELLIPSE_ECC", 7) } else { ("_ELLIPSE_THETA", 6) };
    let args: Vec<&Expr> = call.args.iter().flatten().collect();
    if !(call.qualifiers.is_empty() && call.is(name) && call.args.len() == count && args.len() == count) {
        return false;
    }
    let side = |at: usize, name: &str| args.get(at).is_some_and(|a| is_side_share(a, name));
    args.iter().take(4).all(|a| is_number(a))
        && side(4, "Width")
        && side(5, "Height")
        && own_c.is_none_or(|(section, ix)| args.get(6).is_some_and(|a| is_cell_of(a, section, &format!("C{ix}"))))
}

/// Whether the expression is the reference to the cell `cell` of the section `IX` `section` of the shape's own geometry.
fn is_cell_of(expr: &Expr, section: u32, cell: &str) -> bool {
    let Expr::Ref(to) = expr else { return false };
    let geometry = format!("Geometry{}", section.saturating_add(1));
    to.qualifiers.is_empty()
        && matches!(to.path.as_slice(), [a, b] if a.index.is_none() && b.index.is_none() && a.name.eq_ignore_ascii_case(&geometry) && b.name.eq_ignore_ascii_case(cell))
}

/// Which of the `C` and `D` of the row `ix` of the section `IX` `section` hold the call of a drawn arc.
fn calls_of(row: &EffectiveRow<'_>, section: u32, ix: u32) -> Calls {
    let holds = |cell: &str, own_c: Option<(u32, u32)>| {
        let found = row.cells.iter().find(|(n, _)| n.as_str() == cell);
        found.is_some_and(|(_, found)| formula_in(found).is_some_and(|f| f.ast.as_ref().is_ok_and(|e| is_arc_call(e, own_c))))
    };
    Calls { c: holds("C", None), d: holds("D", Some((section, ix))), circle: false }
}

/// Whether the expression is a number, a share of the box, or a path constructor made of numbers alone (`POLYLINE`, `NURBS`): what a fit of the frame writes again.
fn is_plain(expr: &Expr) -> bool {
    match expr {
        Expr::Call(call) => (call.is("POLYLINE") || call.is("NURBS")) && call.args.iter().flatten().all(is_number),
        other => is_number(other) || is_share(other),
    }
}

/// Whether a resolved cell holds a number: no formula of its own, or a formula that is a literal number (what moves with the frame's corner).
pub(crate) fn holds_number(found: &Resolved<'_>) -> bool {
    formula_in(found).is_none_or(|formula| formula.ast.as_ref().is_ok_and(is_number))
}

/// Whether a resolved cell holds a `GUARD`.
pub(crate) fn holds_guard(found: &Resolved<'_>) -> bool {
    matches!(binding_in(found), Some(Binding::Guarded))
}

/// What the formula a resolved cell holds is to an edit: `None` for a constant, a formula of `Width` and `Height` only, or a path constructor of numbers alone.
pub(crate) fn binding_in(found: &Resolved<'_>) -> Option<Binding> {
    match &formula_in(found)?.ast {
        Ok(expr) if is_plain(expr) => None,
        Ok(expr) => binding_of(expr),
        // A formula that does not parse cannot be told from one that reads another cell.
        Err(_) => Some(Binding::Bound),
    }
}

/// Whether the cell is a tie to the size of the group `group`: an edit of a member keeps such a tie with a new share, so it is no binding.
fn is_group_tie(found: &Resolved<'_>, group: Option<u32>) -> bool {
    group.is_some_and(|group| formula_in(found).is_some_and(|formula| is_tie_to(&formula.source, group)))
}

fn held_cells(row: &EffectiveRow<'_>, tied: &[&str], group: Option<u32>, calls: Calls) -> Vec<(&'static str, Binding)> {
    WRITTEN
        .iter()
        .filter(|name| !tied.contains(name) && !calls.holds(name))
        .filter_map(|name| {
            let (_, found) = row.cells.iter().find(|(n, _)| n.as_str() == *name)?;
            binding_in(found).filter(|_| !is_group_tie(found, group)).map(|how| (*name, how))
        })
        .collect()
}

/// The cells of the row that hold a formula of its own ([`Vr::own`]): the cells an edit writes, and the constructor of a `NURBSTo` row. A `D` that is a share of the box's sides and the calls
/// of a drawn arc (`calls`) are written again.
fn own_cells(row: &EffectiveRow<'_>, calls: Calls) -> Vec<&'static str> {
    let aspect = has_aspect(row);
    WRITTEN
        .iter()
        .filter(|name| !(aspect && **name == "D") && !calls.holds(name))
        .filter(|name| {
            row.cells
                .iter()
                .find(|(n, _)| n.as_str() == **name)
                .is_some_and(|(_, found)| formula_in(found).is_some_and(|formula| !formula.ast.as_ref().is_ok_and(is_plain)))
        })
        .copied()
        .collect()
}

/// The cells of a row, `X` and `Y`, that hold the reference to the cell of the same name in row `first` of the section `section` (`Geometry<section + 1>.X<first>`): what a closing
/// row holds ([`Vr::tied`]).
fn tied_cells(row: &EffectiveRow<'_>, section: u32, first: u32) -> Vec<&'static str> {
    ["X", "Y"]
        .into_iter()
        .filter(|name| {
            let wanted = format!("Geometry{}.{name}{first}", section.saturating_add(1));
            row.cells.iter().find(|(n, _)| n.as_str() == *name).is_some_and(|(_, found)| {
                formula_in(found).is_some_and(|f| f.source.trim().trim_start_matches('=').trim().eq_ignore_ascii_case(&wanted))
            })
        })
        .collect()
}

/// A row as the shape's own frame has it. `first` is the `IX` of the first row of its section, when the row is not that one; `group` the `ID` of the group the shape is directly in.
fn read_row(
    reader: &Reader<'_>,
    sheet: &SheetRef,
    key: &diacraft_doc::SectionKey,
    row: &EffectiveRow<'_>,
    size: (f64, f64),
    (first, group): (Option<u32>, Option<u32>),
) -> Read {
    let RowKey::Ix(ix) = row.key else { return Read::Unreadable };
    let (geom, left_out) = reader.worked().geom_rows(sheet, key, std::slice::from_ref(row));
    let ([one], 0) = (geom.as_slice(), left_out) else { return Read::Unreadable };
    let rel = matches!(one, GeomRow::RelMoveTo { .. } | GeomRow::RelLineTo { .. } | GeomRow::RelEllipticalArcTo { .. });
    let Some(crow) = carry(std::slice::from_ref(one), size, Affine::IDENTITY).into_iter().next() else { return Read::Infinite };
    let kind = row.row_type.as_deref().unwrap_or("").to_owned();
    let tied = match first {
        Some(first) if !rel && first != ix => tied_cells(row, key.ix.unwrap_or(0), first),
        _ => Vec::new(),
    };
    let arc = matches!(crow, CRow::EllipticalArc { .. });
    let aspect = arc && has_aspect(row);
    let calls = if arc { calls_of(row, key.ix.unwrap_or(0), ix) } else { Calls::default() };
    let (held, own) = (held_cells(row, &tied, group, calls), own_cells(row, calls));
    Read::Row(Box::new(Vr { ix, kind, rel, row: crow, held, own, tied, aspect, calls }))
}

fn flag(reader: &Reader<'_>, sheet: &SheetRef, ix: Option<u32>, name: &str) -> bool {
    let n = reader.addr_number(sheet, &CellAddr::in_section("Geometry", ix, name));
    n != 0.0 && !n.is_nan()
}

/// The `ID` of the group the shape at `at` is directly in, if it is in one.
fn group_of(doc: &Document, at: &ShapeRef) -> Option<u32> {
    let (_, up) = at.path.split_last().filter(|(_, up)| !up.is_empty())?;
    doc.shape(&ShapeRef { owner: at.owner, path: up.to_vec() }).map(|group| group.id)
}

/// Reads the sections of a section key list into the model.
fn read_sections(reader: &Reader<'_>, sheet: &SheetRef, keys: &[diacraft_doc::SectionKey], model: &mut Model) {
    let res = reader.resolver();
    let group = group_of(reader.doc(), &model.at);
    let mut total = 0_usize;
    for key in keys {
        let mut sec = Sec { ix: key.ix.unwrap_or(0), no_show: flag(reader, sheet, key.ix, "NoShow"), unkept: None, rows: Vec::new() };
        let held = res.rows_held(sheet, key).unwrap_or(0);
        total = total.saturating_add(held);
        if total > MAX_ROWS {
            model.cut = true;
            model.sections.push(sec);
            continue;
        }
        let Some(Ok(effective)) = res.effective_rows_within(sheet, key, held) else {
            model.cut = true;
            model.sections.push(sec);
            continue;
        };
        for row in &effective {
            match read_row(reader, sheet, key, row, model.size, (sec.rows.first().map(|first| first.ix), group)) {
                Read::Row(vr) => sec.rows.push(*vr),
                Read::Infinite => {
                    sec.unkept =
                        Some(format!("section {} of shape {} holds an infinite line, which an edit of its points cannot keep", sec.ix, model.id))
                }
                Read::Unreadable => {
                    let named = match row.key {
                        RowKey::Ix(n) => format!("row {n}"),
                        RowKey::Name(_) => "a row keyed by name".to_owned(),
                    };
                    sec.unkept = Some(format!("{named} of section {} of shape {} cannot be read, so the section is not edited", sec.ix, model.id));
                }
            }
        }
        model.sections.push(sec);
    }
}

/// The model of the shape at `at` with its frame read and no path yet.
fn framed(doc: &Document, reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef) -> Model {
    let sheet = SheetRef::Shape(at.clone());
    Model {
        id,
        page,
        pose: reader.pose(&sheet),
        groups: reader.groups_down(at),
        size: (reader.number(&sheet, "Width"), reader.number(&sheet, "Height")),
        keep_frame: {
            let n = reader.number(&sheet, "LockCalcWH");
            n != 0.0 && !n.is_nan()
        },
        k: units_per_inch(doc, page),
        at: at.clone(),
        sections: Vec::new(),
        cut: false,
        reason: None,
        vertex_lock: false,
    }
}

/// Reads the `Geometry` sections of `sheet` into the model. `false` for a shape that has none; a shape past the cap is cut.
fn paths_into(reader: &Reader<'_>, sheet: &SheetRef, model: &mut Model) -> bool {
    let keys = match reader.resolver().effective_sections_within(sheet, "Geometry", MAX_SECTIONS_PER_SHAPE) {
        Some(Ok(keys)) => keys,
        Some(Err(n)) => {
            model.cut = true;
            let id = model.id;
            model.reason.get_or_insert_with(|| format!("shape {id} has {n} paths, and a shape of more than {MAX_SECTIONS_PER_SHAPE} is not edited"));
            return true;
        }
        None => return false,
    };
    if keys.is_empty() {
        return false;
    }
    read_sections(reader, sheet, &keys, model);
    true
}

/// [`read`] without the refusals an edit of points makes: the frame and the paths of the shape at `at`, whatever it is and wherever it is. Update Alignment Box says its
/// own reasons, and fits the member of a group too.
pub(crate) fn read_paths(doc: &Document, page: u32, id: u32, at: &ShapeRef) -> Model {
    let reader = Reader::new(doc);
    let mut model = framed(doc, &reader, page, id, at);
    paths_into(&reader, &SheetRef::Shape(at.clone()), &mut model);
    model
}

/// Reads shape `id` of page `page` for an edit of its points. A shape that is not there is a bad call; a shape that cannot be edited is read with its reason, so a query can
/// say it.
pub(crate) fn read(doc: &Document, page: u32, id: u32) -> Result<Model, Problem> {
    read_for(doc, page, id, false)
}

/// [`read`] for a drawing tool that carries the shape's path on: the glue of a drawn line's ends is no bar ([`why_not`]).
pub(crate) fn read_drawn_on(doc: &Document, page: u32, id: u32) -> Result<Model, Problem> {
    read_for(doc, page, id, true)
}

/// Why the shape `id` at `at`, a member of a group, takes no edit of its points though a shape of the page would: it draws a part of a data graphic, or a group it is in keeps its
/// members (`LockGroup`). `None` for a shape of the page.
fn member_refusal(doc: &Document, reader: &Reader<'_>, id: u32, at: &ShapeRef) -> Option<String> {
    let part = (2..=at.path.len()).any(|len| {
        at.path.get(..len).is_some_and(|path| doc.shape(&ShapeRef { owner: at.owner, path: path.to_vec() }).is_some_and(|s| is_member(doc, s)))
    });
    if part {
        return Some(format!(
            crate::said!(
                "shape {id} is part of a data graphic and cannot be reshaped: take the data graphic off instead (No Data Graphic, data_graphic.remove)"
            ),
            id = id
        ));
    }
    let group = locked_group_above(doc, reader, at)?;
    let words = passed_words(&[Passed { id, name: name_of(doc, at, id), why: Why::InGroup { group } }], "changed").unwrap_or_default();
    Some(format!("{words}{CLEAR_LOCK}"))
}

/// Whether the path of a shape may be edited, and its rows: the one reading behind the edits of points and the drawing tools.
fn read_for(doc: &Document, page: u32, id: u32, drawn_on: bool) -> Result<Model, Problem> {
    let at = require_shape(doc, page, id)?;
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let mut model = framed(doc, &reader, page, id, &at);
    // A drawing tool carries a path on only on a shape of the page: its stroke is written in the page's frame.
    if drawn_on && at.path.len() != 1 {
        model.reason =
            Some(format!(crate::said!("shape {id} is a member of a group: a path is carried on only on a shape of the page itself"), id = id));
        return Ok(model);
    }
    let refused = match member_refusal(doc, &reader, id, &at) {
        Some(why) => Some(why),
        None => why_not(doc, page, id, &at, drawn_on)?,
    };
    if let Some(why) = refused {
        model.reason = Some(why);
        return Ok(model);
    }
    let locked = reader.number(&sheet, "LockVtxEdit");
    if locked != 0.0 && !locked.is_nan() {
        model.vertex_lock = true;
        model.reason =
            Some(format!("{} is locked against editing its vertices (`LockVtxEdit`), so it was not changed{CLEAR_LOCK}", name_of(doc, &at, id)));
    }
    if !paths_into(&reader, &sheet, &mut model) {
        model.reason.get_or_insert_with(|| format!(crate::said!("shape {id} has no geometry: it has no points to edit"), id = id));
    }
    Ok(model)
}
