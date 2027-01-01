//! The figure a group draws itself, which a format reaches as it reaches a shape's (`docs/commands/format.md` "Groups"): the front of a cube, the box of a container of a file. A
//! member whose cell reads the same cell of such a group follows it (the lighter top of the cube is a tint of the group's fill), and is not written there.

use std::collections::{BTreeSet, HashSet};

use diacraft_calc::{Budget, Changes};
use diacraft_doc::{
    CellAddr, CellEdit, CellName, CellWrite, Document, FormulaSlot, MAX_SHAPE_DEPTH, Resolver, Shape, ShapeRef, SheetRef, WriteOrigin, WriteOutcome,
};
use diacraft_formula::Qualifier;

use super::is_member;
use crate::calc_index::commit_changed;
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_shape};
use crate::stencil::known_master;

/// The most `Geometry` sections of a group that are looked at, its own and its master's: a hostile file may hold thousands, and a group past it is formatted through its members alone.
const MAX_SECTIONS: usize = 256;

/// The groups that one walk reached whose own figure is formatted with their members.
#[derive(Default)]
pub(super) struct Figures {
    groups: HashSet<Vec<u32>>,
}

impl Figures {
    /// Whether the group at `at` draws a figure of its own ([`paints`]): it is then one of the groups that a member may follow.
    pub(super) fn reach(&mut self, worked: &Worked<'_>, at: &ShapeRef) -> bool {
        let paints = paints(worked, at);
        if paints {
            self.groups.insert(at.path.clone());
        }
        paints
    }

    /// The cells directly under the member at `at` that a format of its group leaves to their formula, its own or its master's: it reads the same cell of a group reached, or it is a `GUARD` of the
    /// same cell of another shape, whose shade is a part of the figure (the faces of a cube whose front is hidden). In name order.
    pub(super) fn follows(&self, res: &Resolver<'_>, at: &ShapeRef) -> Vec<CellName> {
        let sheet = SheetRef::Shape(at.clone());
        let master = res.master_step(at).ok().flatten().and_then(|step| res.sheet(&SheetRef::Shape(step.shape)));
        let held = res.sheet(&sheet).into_iter().chain(master).flat_map(|sheet| sheet.cells.iter());
        // Only a formula that names a sheet can read another's cell.
        let names: BTreeSet<&CellName> =
            held.filter(|(_, cell)| cell.formula.text().is_some_and(|text| text.contains('!'))).map(|(name, _)| name).collect();
        names.into_iter().filter(|name| self.reads_group(res, at, &sheet, name)).cloned().collect()
    }

    /// Whether the formula that the cell `name` of the member at `at` has reads the cell of that name of a group reached, or is a guard of the cell of that name of any shape.
    fn reads_group(&self, res: &Resolver<'_>, at: &ShapeRef, sheet: &SheetRef, name: &CellName) -> bool {
        let Some(found) = res.resolve(sheet, &CellAddr::direct(name.as_str())) else { return false };
        let Some(cell) = found.formula.cell else { return false };
        let FormulaSlot::Local(formula) = &cell.formula else { return false };
        let named = same_cell_of(&formula.source, name.as_str());
        if cell.is_guarded() && !named.is_empty() {
            return true;
        }
        named.into_iter().any(|id| match &found.rebind {
            // A formula of the master names a shape of the master: the shape of the page that stands for it.
            Some(rebind) => res.rebind(rebind, id).is_some_and(|named| self.is_above(at, &named.path)),
            None => (1..at.path.len()).filter_map(|depth| at.path.get(..depth)).any(|path| {
                self.is_above(at, path) && res.shape(&ShapeRef { owner: at.owner, path: path.to_vec() }).is_some_and(|group| group.id == id)
            }),
        })
    }

    /// Whether the shape at `path` is a group reached that holds the member at `at`, at any depth.
    fn is_above(&self, at: &ShapeRef, path: &[u32]) -> bool {
        path.len() < at.path.len() && at.path.starts_with(path) && self.groups.contains(path)
    }
}

/// The `ID`s of the shapes whose cell `name` the formula `source` reads, each named by `Sheet.<id>!`.
pub(crate) fn same_cell_of(source: &str, name: &str) -> Vec<u32> {
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return Vec::new() };
    let named = |span: &diacraft_formula::RefSpan| {
        let ([cell], [Qualifier::Path(path)]) = (span.reference.path.as_slice(), span.reference.qualifiers.as_slice()) else { return None };
        let [word, id] = path.as_slice() else { return None };
        if !(cell.name.eq_ignore_ascii_case(name) && word.name.eq_ignore_ascii_case("sheet")) {
            return None;
        }
        id.name.parse().ok()
    };
    spans.iter().filter_map(named).collect()
}

/// Whether the shape of a master is filled with the color of its line or of its group's, so that its filled areas are marks and lines and no body.
pub(crate) fn is_filled_as_a_line(shape: &Shape) -> bool {
    let formula = shape.sheet.cell("FillForegnd").and_then(|cell| cell.formula.text());
    formula.and_then(|text| text.rsplit('!').next()).is_some_and(|cell| cell.eq_ignore_ascii_case("LineColor"))
}

/// Whether the cell at `addr` of `sheet` is the shade that a built-in figure gives the fill of a member: a `GUARD` of the fill of another shape, as each face of a cube has. A format of the group
/// leaves it to its formula ([`Figures::follows`]), and one of the member itself writes over it.
fn is_built_in_shade(res: &Resolver<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let SheetRef::Shape(at) = sheet else { return false };
    if at.path.len() < 2 || addr.section.is_some() || addr.cell.as_str() != "FillForegnd" {
        return false;
    }
    let cell = res.resolve(sheet, addr).and_then(|found| found.formula.cell).filter(|cell| cell.is_guarded());
    let reads_a_fill = cell.and_then(|cell| cell.formula.text()).is_some_and(|source| !same_cell_of(source, "FillForegnd").is_empty());
    reads_a_fill && res.master_step(at).ok().flatten().and_then(|step| known_master(res.master(step.master)?)).is_some()
}

/// Writes the cells of a format, all or nothing: a cell that a `GUARD` protects is an error, but for the shade of a built-in figure ([`is_built_in_shade`]). → the cells written.
pub(super) fn write_format(doc: &mut Document, writes: Vec<(SheetRef, CellAddr, CellEdit)>) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let written: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    let batch = {
        let res = Resolver::new(doc);
        let one = |(sheet, addr, edit): (SheetRef, CellAddr, CellEdit)| {
            let origin = if is_built_in_shade(&res, &sheet, &addr) { WriteOrigin::AutomationForce } else { WriteOrigin::Drawing };
            (sheet, CellWrite { addr, edit, origin })
        };
        writes.into_iter().map(one).collect()
    };
    let outcomes = doc.write_batch(batch)?;
    match outcomes.iter().zip(&written).find(|(outcome, _)| **outcome == WriteOutcome::KeptGuarded) {
        Some((_, (_, addr))) => Err(refused_words(addr)),
        None => Ok(written),
    }
}

/// Why a format is refused for a guarded cell: the shape's own rule sets it.
fn refused_words(addr: &CellAddr) -> Problem {
    let name = addr.cell.as_str();
    match name {
        "FillForegnd" | "FillBkgnd" | "LineColor" | "ShdwForegnd" => {
            // i18n: A rule set is a named group of rules that a diagram is checked against.
            Problem::failed(format!("the shape's own rule sets this color, and a format cannot change it: `{name}` is protected by GUARD"))
        }
        // i18n: A rule set is a named group of rules that a diagram is checked against.
        _ => Problem::failed(format!("the shape's own rule sets `{name}`, and a format cannot change it: the cell is protected by GUARD")),
    }
}

/// Whether the shape at `at` hides its own drawing (`DisplayMode` 0).
pub(super) fn hides_own_content(worked: &Worked<'_>, sheet: &SheetRef) -> bool {
    worked.number_named(sheet, "DisplayMode").is_some_and(|mode| mode < 0.5)
}

/// Whether the group at `at` draws a figure of its own: its figure is not hidden (`DisplayMode` 0), and a `Geometry` section, its own or its master's, shows and paints a fill or a line.
pub(crate) fn paints(worked: &Worked<'_>, at: &ShapeRef) -> bool {
    !seen_sections(worked, at).is_empty()
}

/// The `Geometry` sections of the shape at `at` that show and paint a fill or a line, by their `IX`: none for a shape that hides its own figure (`DisplayMode` 0).
pub(crate) fn seen_sections(worked: &Worked<'_>, at: &ShapeRef) -> Vec<Option<u32>> {
    let (res, sheet) = (worked.resolver(), SheetRef::Shape(at.clone()));
    let Some(Ok(sections)) = res.effective_sections_within(&sheet, "Geometry", MAX_SECTIONS) else { return Vec::new() };
    if sections.is_empty() || hides_own_content(worked, &sheet) {
        return Vec::new();
    }
    let drawn = |pattern: &str| worked.number_named(&sheet, pattern).is_some_and(|n| n != 0.0);
    let (fill, line) = (drawn("FillPattern"), drawn("LinePattern"));
    if !(fill || line) {
        return Vec::new();
    }
    let seen = sections.iter().filter(|key| {
        let is_set = |flag: &str| worked.number_at(res, &sheet, &CellAddr::in_section("Geometry", key.ix, flag)).is_some_and(|n| n != 0.0);
        res.rows_held(&sheet, key).is_some_and(|rows| rows > 0) && !is_set("NoShow") && ((fill && !is_set("NoFill")) || (line && !is_set("NoLine")))
    });
    seen.map(|key| key.ix).collect()
}

/// Works out what reads the `cells` of groups that read otherwise than before though none of them was written (a style gives them now). The cells themselves are not worked out: a result kept on the
/// group would stand over what the style gives it next.
pub(crate) fn work_out_readers(doc: &mut Document, page: u32, cells: Vec<(SheetRef, CellAddr)>) -> Result<(), Problem> {
    if cells.is_empty() {
        return Ok(());
    }
    let changes = Changes { cells, only_if_read: true, ..Changes::default() };
    let report = commit_changed(doc, &Budget::default(), crate::measure::eval_options(), page, &changes);
    if report.budget_exhausted || report.memory_exhausted { Err(Problem::past_steps()) } else { Ok(()) }
}

/// The first member of the shape at `at`: not a deleted-member marker (it is no member) nor a member of a data graphic.
fn first_member(doc: &Document, at: &ShapeRef) -> Option<ShapeRef> {
    if at.path.len() >= MAX_SHAPE_DEPTH {
        return None;
    }
    let first = doc.shape(at)?.children.iter().position(|member| !member.del && !is_member(doc, member))?;
    Some(at.child(u32::try_from(first).ok()?))
}

/// The shape whose look `shape.formatting` answers for the shape at `at`: going down through the first member at each level, the first that draws a figure of its own, or that has
/// no members. It costs the depth of the group, whatever its size.
pub(super) fn figure_below(worked: &Worked<'_>, mut at: ShapeRef) -> ShapeRef {
    while let Some(first) = first_member(worked.document(), &at)
        && !paints(worked, &at)
    {
        at = first;
    }
    at
}

/// [`figure_below`] of the shape `id` of a page, and whether it is a group, which answers with the figure it draws itself.
pub(super) fn first_figure(doc: &Document, page: u32, id: u32) -> Result<(ShapeRef, bool), Problem> {
    let at = figure_below(&Worked::new(doc), require_shape(doc, page, id)?);
    let group = first_member(doc, &at).is_some();
    Ok((at, group))
}

/// The first shape with no members inside the shape at `at` (the shape itself when it has none), found by going down through the first member at each level: what answers for the words of a group
/// that shows none of its own, and for its sketch.
pub(super) fn leaf_below(doc: &Document, mut at: ShapeRef) -> ShapeRef {
    while let Some(first) = first_member(doc, &at) {
        at = first;
    }
    at
}
