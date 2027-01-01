//! A member that is an instance carries its master's geometry itself: when an instance becomes a member of a group
//! (`shape.group`), and when the members of a dropped group master are listed. The rule and the sample counts are in
//! `docs/commands/shapes.md`, "Members made from a master".
//!
//! The shape is given a local copy of every `Geometry` section it has once its master is put together with it, each cell held
//! as the files hold one on an instance. Only what is missing is
//! written, so the effective rows are unchanged. An instance that loses its master ([`unlink_master`]: Convert to Group of an instance breaks the
//! link) is given everything its master gave it, each formula of the master as its own. A command is charged for all of its copies
//! before any is written, and refused in words past [`MAX_LOCALISED_WORK`].

mod keep;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Cells, Counted, Document, ForeignData, FormulaSlot, Links, MAX_SHAPE_DEPTH, Rebind, Resolved, Resolver, Row, RowKey,
    Section, SectionKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Source, Text,
};

use crate::draw::remap::{rewrite_refs, sheet_refs};
use crate::draw::worked::Worked;
use crate::draw::{Problem, drop_markers, drop_scale, shape_mut};
pub(crate) use keep::keep_names;

/// The most sections, rows and cells one command may copy into shapes, counted over the master's `Geometry` and what the shapes hold already: one
/// million (about 40,000 shapes of 25 each).
pub(crate) const MAX_LOCALISED_WORK: usize = 1_000_000;

/// How much work is planned before it is written: what is held beside the document at one time.
const CHUNK: usize = 50_000;

/// The bytes of a formula that [`unlink_work`] counts as one cell more.
const FORMULA_BYTES_PER_UNIT: usize = 64;

const GEOMETRY: &str = "Geometry";

/// What is missing from one row.
struct RowPlan {
    key: RowKey,
    /// The row's `T`, when the row has none of its own.
    row_type: Option<Arc<str>>,
    cells: Vec<NewCell>,
}

/// What is missing from one section.
struct SectionPlan {
    name: Arc<str>,
    ix: Option<u32>,
    cells: Vec<NewCell>,
    rows: Vec<RowPlan>,
}

/// What is missing from one shape.
struct ShapePlan {
    path: Vec<u32>,
    /// Cells directly under the sheet.
    cells: Vec<NewCell>,
    sections: Vec<SectionPlan>,
}

/// What a shape takes from its master when the link to it goes.
struct Taken {
    plan: ShapePlan,
    links: Links,
    text: Option<Arc<Text>>,
    data: [Option<Arc<str>>; 3],
    picture: Option<Arc<ForeignData>>,
    /// The type of the master's shape, for a shape that says none.
    kind: Option<ShapeType>,
}

/// A cell to add to a row or a section.
type NewCell = (CellName, Cell);

fn charge(left: &mut usize, n: usize) -> Result<(), Problem> {
    *left = left.checked_sub(n).ok_or_else(|| {
        Problem::failed(format!(
            "copying the geometry of the masters into these shapes would write more than {MAX_LOCALISED_WORK} sections, rows and cells: use fewer shapes, or shapes with less geometry"
        ))
    })?;
    Ok(())
}

/// Charges the `Geometry` sections of a sheet: a section, each of its rows, and each cell. A section of another name costs one, so a sheet of
/// thousands of sections is not free to look through.
fn charge_sheet(sheet: &Sheet, left: &mut usize) -> Result<(), Problem> {
    for section in &sheet.sections {
        charge(left, 1)?;
        if section.name.as_str() != GEOMETRY {
            continue;
        }
        charge(left, section.cells.len())?;
        for row in &section.rows {
            charge(left, 1 + row.cells.len())?;
        }
    }
    Ok(())
}

/// The first `Geometry` section of each `IX` of a sheet, as every lookup finds it.
fn geometry_sections(sheet: &Sheet) -> HashMap<Option<u32>, &Arc<Section>> {
    let mut found = HashMap::new();
    for section in sheet.sections.iter().filter(|s| s.name.as_str() == GEOMETRY) {
        found.entry(section.ix).or_insert(section);
    }
    found
}

/// A cell as the shape is to hold it, from what it resolves to now: the master's formula stays inherited (`F="Inh"`) with the result it has here as its
/// `V`, a plain value is held as a constant, and `No Formula` is kept. `None` for a cell that is found nowhere or says nothing.
fn held(resolved: &Resolved<'_>) -> Option<Cell> {
    let formula = match resolved.formula.cell.map(|cell| &cell.formula) {
        Some(FormulaSlot::Local(_) | FormulaSlot::Inherit) => FormulaSlot::Inherit,
        Some(FormulaSlot::NoFormula) => FormulaSlot::NoFormula,
        Some(FormulaSlot::Absent) | None => FormulaSlot::Absent,
    };
    let value = resolved.value.cell.and_then(|cell| cell.value.clone());
    if matches!(formula, FormulaSlot::Absent) && value.is_none() {
        return None;
    }
    let unit = resolved.value.cell.and_then(|cell| cell.unit.clone()).or_else(|| resolved.formula.cell.and_then(|cell| cell.unit.clone()));
    Some(Cell { formula, value, unit, ..Cell::default() })
}

/// What the shape at `at` lacks of the `Geometry` it has by inheritance; `None` when it inherits none or lacks nothing. With the units of work it is.
fn plan_shape(res: &Resolver<'_>, at: &ShapeRef) -> Option<(ShapePlan, usize)> {
    let step = res.master_step(at).ok()??;
    let local = &res.shape(at)?.sheet;
    let master = &res.shape(&step.shape)?.sheet;
    let sheet = SheetRef::Shape(at.clone());
    let (local_at, master_at) = (geometry_sections(local), geometry_sections(master));
    let mut sections = Vec::new();
    let mut units = 0_usize;
    for key in res.effective_sections(&sheet, GEOMETRY)? {
        let held_here = local_at.get(&key.ix).copied();
        let mut cells: Vec<NewCell> = Vec::new();
        if let Some(of_master) = master_at.get(&key.ix) {
            for name in of_master.cells.keys() {
                if held_here.is_some_and(|section| section.cells.contains_key(name)) {
                    continue;
                }
                let addr = CellAddr::in_section(GEOMETRY, key.ix, name.as_str());
                if let Some(cell) = res.resolve(&sheet, &addr).and_then(|resolved| held(&resolved)) {
                    cells.push((name.clone(), cell));
                }
            }
        }
        let mut rows = Vec::new();
        for effective in res.effective_rows(&sheet, &key)? {
            let local_row = held_here.and_then(|section| section.row(&effective.key));
            let mut missing: Vec<NewCell> = Vec::new();
            for (name, resolved) in &effective.cells {
                if local_row.is_some_and(|row| row.cells.contains_key(name)) {
                    continue;
                }
                if let Some(cell) = held(resolved) {
                    missing.push((name.clone(), cell));
                }
            }
            let row_type = effective.row_type.clone().filter(|_| local_row.is_none_or(|row| row.row_type.is_none()));
            if local_row.is_some() && missing.is_empty() && row_type.is_none() {
                continue;
            }
            units = units.saturating_add(1 + missing.len());
            rows.push(RowPlan { key: effective.key, row_type, cells: missing });
        }
        if cells.is_empty() && rows.is_empty() {
            continue;
        }
        units = units.saturating_add(1 + cells.len());
        sections.push(SectionPlan { name: Arc::from(GEOMETRY), ix: key.ix, cells, rows });
    }
    if sections.is_empty() {
        return None;
    }
    Some((ShapePlan { path: at.path.clone(), cells: Vec::new(), sections }, units))
}

/// A row as a plan makes it: keyed by its `IX` (or its `N`, for a key no `Geometry` row has).
fn new_row(plan: RowPlan) -> Row {
    let mut row = Row { row_type: plan.row_type, cells: plan.cells.into_iter().collect(), ..Row::default() };
    match plan.key {
        RowKey::Ix(ix) => row.ix = Some(ix),
        RowKey::Name(name) => row.name = Some(name),
    }
    row
}

/// Makes the sections of `wanted` that the sheet lacks, empty, each `Geometry` one in the order of its number: a shape
/// may hold a later one already, a cell of which was worked out and written when the shape was dropped. → the names and `IX`es of those made.
fn make_missing(counted: &mut Counted<'_>, wanted: &[SectionPlan]) -> HashSet<(String, Option<u32>)> {
    let held = &counted.sheet.sections;
    let mut there: HashSet<(String, Option<u32>)> = held.iter().map(|s| (s.name.as_str().to_owned(), s.ix)).collect();
    let mut highest = held.iter().filter(|s| s.name.as_str() == GEOMETRY).filter_map(|s| s.ix).max();
    let mut made = HashSet::new();
    for section in wanted {
        let key = (section.name.to_string(), section.ix);
        if !there.insert(key.clone()) {
            continue;
        }
        made.insert(key);
        let empty = Arc::new(Section::new(&section.name, section.ix));
        match section.ix.filter(|_| &*section.name == GEOMETRY) {
            // Only a number below one the shape holds is put in its place: the others go after the rest, with no look through them.
            Some(ix) if highest.is_some_and(|highest| ix < highest) => {
                counted.insert_geometry_section(ix, empty);
            }
            ix => {
                highest = highest.max(ix);
                counted.push_section(empty);
            }
        }
    }
    made
}

/// Writes a plan into the shape's sheet. A section the shape has is added to and the rows it has are kept in their place; the cells written are the
/// ones the plan found missing.
fn apply(doc: &mut Document, page: u32, plan: ShapePlan) -> Result<(), Problem> {
    let shape = shape_mut(doc, page, &plan.path).ok_or_else(|| Problem::failed("a shape went away"))?;
    let mut counted = shape.counted_sheet();
    for (name, cell) in plan.cells {
        counted.set_cell(&CellAddr::direct(name.as_str()), cell)?;
    }
    let mut made = make_missing(&mut counted, &plan.sections);
    // The first section of each name and `IX`, as every lookup finds it.
    let mut at: HashMap<(String, Option<u32>), usize> = HashMap::new();
    for (place, section) in counted.sheet.sections.iter().enumerate() {
        at.entry((section.name.as_str().to_owned(), section.ix)).or_insert(place);
    }
    for wanted in plan.sections {
        let key = (wanted.name.to_string(), wanted.ix);
        let existed = !made.remove(&key);
        let place = *at.get(&key).ok_or_else(|| Problem::failed("a section went away"))?;
        let section = counted.sheet.sections.get_mut(place).map(Arc::make_mut).ok_or_else(|| Problem::failed("a section went away"))?;
        for (name, cell) in wanted.cells {
            section.put_cell(&name, cell)?;
        }
        // The rows the section holds, by key: one pass, so that a section of very many rows is not searched for each row.
        let mut rows_at: HashMap<RowKey, usize> = HashMap::new();
        if existed {
            for (place, row) in section.rows.iter().enumerate() {
                if let Some(key) = row.key(&wanted.name) {
                    rows_at.entry(key).or_insert(place);
                }
            }
        }
        let mut added = false;
        for row in wanted.rows {
            match rows_at.get(&row.key).copied() {
                Some(place) => {
                    let held = section.rows.get_mut(place).map(Arc::make_mut).ok_or_else(|| Problem::failed("a row went away"))?;
                    if held.row_type.is_none() {
                        held.row_type = row.row_type;
                    }
                    for (name, cell) in row.cells {
                        held.put_cell(&name, cell)?;
                    }
                }
                None => {
                    section.append_row(Arc::new(new_row(row)));
                    added = true;
                }
            }
        }
        // A section the shape had keeps its rows in `IX` order with the new ones among them, as a file lists them.
        if existed && added {
            section.sort_rows_by_key(|row| row.ix.unwrap_or(u32::MAX));
        }
    }
    counted.sheet.check_limits()?;
    Ok(())
}

/// Charges the work of copying into `shapes`, before any of it is done: `Err` in words when it is more than [`MAX_LOCALISED_WORK`]. A shape that
/// inherits no geometry costs nothing. Cheap whatever the geometry: it stops at the cap.
pub(crate) fn charge_all(doc: &Document, shapes: &[ShapeRef]) -> Result<(), Problem> {
    let res = Resolver::new(doc);
    let mut left = MAX_LOCALISED_WORK;
    for at in shapes {
        let Ok(Some(step)) = res.master_step(at) else { continue };
        if let Some(shape) = res.shape(&step.shape) {
            charge_sheet(&shape.sheet, &mut left)?;
        }
        if let Some(shape) = res.shape(at) {
            charge_sheet(&shape.sheet, &mut left)?;
        }
    }
    Ok(())
}

/// Gives each shape of `shapes` (on `page`) that is an instance, or stands for a shape of a master, a local copy of the `Geometry` it inherits.
/// A shape that inherits none is left alone. → how many shapes were written to. All or nothing as far as the caller goes: the
/// caller edits a copy of the document, and the work is charged before anything is written ([`charge_all`]).
pub(crate) fn localise_geometry(doc: &mut Document, page: u32, shapes: &[ShapeRef]) -> Result<usize, Problem> {
    charge_all(doc, shapes)?;
    let (mut written, mut next) = (0_usize, 0_usize);
    while next < shapes.len() {
        let mut plans: Vec<ShapePlan> = Vec::new();
        let mut units = 0_usize;
        {
            let res = Resolver::new(doc);
            while units < CHUNK
                && let Some(at) = shapes.get(next)
            {
                next = next.saturating_add(1);
                if let Some((plan, work)) = plan_shape(&res, at) {
                    units = units.saturating_add(work);
                    plans.push(plan);
                }
            }
        }
        for plan in plans {
            apply(doc, page, plan)?;
            written = written.saturating_add(1);
        }
    }
    Ok(written)
}

/// A cell the shape is to hold as its own once it has no master: the master's formula, naming the shapes of the page by `Sheet.<id>` as the instance reads it, with the value it
/// has on this shape. A formula that names a master shape nothing of the page stands for is left out, and the value stays. `None` for a cell the shape holds itself, or one a style or nothing gives.
fn owned(res: &Resolver<'_>, found: &Resolved<'_>) -> Option<Cell> {
    if !matches!(found.formula.source, Source::Master(_)) {
        return None;
    }
    let theirs = found.formula.cell?;
    let formula = match &theirs.formula {
        FormulaSlot::Local(formula) => match rebound(res, found.rebind.as_ref(), &formula.source) {
            Some(Some(text)) => Cell::with_formula(&text, None).formula,
            Some(None) => theirs.formula.clone(),
            None => FormulaSlot::Absent,
        },
        other => other.clone(),
    };
    let value = found.value.cell.and_then(|cell| cell.value.clone());
    let unit = found.value.cell.and_then(|cell| cell.unit.clone()).or_else(|| theirs.unit.clone());
    Some(Cell { formula, value, unit, ..Cell::default() })
}

/// The formula `source` of a master with each `Sheet.<id>` naming the shape of the page that stands for the master's: `Some(None)` when it is the same text, `None` when one has no such shape.
fn rebound(res: &Resolver<'_>, rebind: Option<&Rebind>, source: &str) -> Option<Option<String>> {
    let refs = sheet_refs(source);
    if refs.is_empty() {
        return Some(None);
    }
    let mut map: HashMap<u32, u32> = HashMap::new();
    for (_, _, id) in refs {
        let named = rebind.and_then(|rebind| res.rebind(rebind, id)).and_then(|at| res.shape(&at)).map(|shape| shape.id)?;
        map.insert(id, named);
    }
    Some(rewrite_refs(source, &map))
}

/// What [`unlink_master`] may write for the shape at `at`, in the units of [`MAX_LOCALISED_WORK`]: the cells, sections and rows of the master shape it
/// stands for, one more for each [`FORMULA_BYTES_PER_UNIT`] bytes of a formula, which may be written anew for the shape, and the parts of the text it is
/// given when it holds none. 0 for a shape that stands for none.
pub(crate) fn unlink_work(res: &Resolver<'_>, at: &ShapeRef) -> usize {
    let Ok(Some(step)) = res.master_step(at) else { return 0 };
    let Some(master) = res.shape(&step.shape) else { return 0 };
    let own_text = res.shape(at).is_some_and(|shape| shape.text.is_some());
    let text = master.text.as_ref().filter(|_| !own_text).map_or(0, |text| text.parts.len());
    size(&master.sheet, weight).saturating_add(text)
}

/// The sections and rows of a sheet, one each, and its cells as `of` counts those of one place.
fn size(sheet: &Sheet, of: fn(&Cells) -> usize) -> usize {
    sheet.sections.iter().fold(of(&sheet.cells), |total, section| {
        let rows = section.rows.iter().fold(0_usize, |total, row| total.saturating_add(1).saturating_add(of(&row.cells)));
        total.saturating_add(1).saturating_add(of(&section.cells)).saturating_add(rows)
    })
}

/// One for each cell, and one more for each [`FORMULA_BYTES_PER_UNIT`] bytes of its formula.
fn weight(cells: &Cells) -> usize {
    cells.into_iter().fold(0_usize, |total, (_, cell)| {
        let bytes = match &cell.formula {
            FormulaSlot::Local(formula) => formula.source.len(),
            _ => 0,
        };
        total.saturating_add(1).saturating_add(bytes / FORMULA_BYTES_PER_UNIT)
    })
}

/// What the instance at `at`, whose master's shape is `master`, takes from it: the cells, sections and rows it does not hold itself. The work is charged against `left` before it is done.
fn plan_unlink(res: &Resolver<'_>, at: &ShapeRef, master: &Sheet, left: &mut usize) -> Result<ShapePlan, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let local = res.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    charge(left, size(master, |cells| cells.len()))?;
    let mut cells: Vec<NewCell> = Vec::new();
    // No master gives a list of layers: the numbers of its list are those of its own page.
    for name in master.cells.keys().filter(|name| name.as_str() != "LayerMember") {
        if let Some(cell) = res.resolve(&sheet, &CellAddr::direct(name.as_str())).and_then(|found| owned(res, &found)) {
            cells.push((name.clone(), cell));
        }
    }
    let mut sections = Vec::new();
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::new();
    for section in master.sections.iter() {
        let name = section.name.as_str();
        if !seen.insert((name, section.ix)) {
            continue;
        }
        let key = SectionKey::new(name, section.ix);
        // A section the shape hides is not brought back.
        if !res.effective_sections(&sheet, name).is_some_and(|keys| keys.contains(&key)) {
            continue;
        }
        let held_here = local.sheet.sections.iter().find(|s| s.name.as_str() == name && s.ix == section.ix);
        let mut own_cells: Vec<NewCell> = Vec::new();
        for cell_name in section.cells.keys() {
            let addr = CellAddr::in_section(name, section.ix, cell_name.as_str());
            if let Some(cell) = res.resolve(&sheet, &addr).and_then(|found| owned(res, &found)) {
                own_cells.push((cell_name.clone(), cell));
            }
        }
        let mut rows = Vec::new();
        for effective in res.effective_rows(&sheet, &key).unwrap_or_default() {
            let local_row = held_here.and_then(|s| s.row(&effective.key));
            let taken: Vec<NewCell> =
                effective.cells.iter().filter_map(|(cell_name, found)| owned(res, found).map(|cell| (cell_name.clone(), cell))).collect();
            let row_type = effective.row_type.clone().filter(|_| local_row.is_none_or(|row| row.row_type.is_none()));
            if local_row.is_some() && taken.is_empty() && row_type.is_none() {
                continue;
            }
            rows.push(RowPlan { key: effective.key, row_type, cells: taken });
        }
        sections.push(SectionPlan { name: Arc::from(name), ix: section.ix, cells: own_cells, rows });
    }
    Ok(ShapePlan { path: at.path.clone(), cells, sections })
}

/// The cells a plan writes, by their addresses.
fn written(at: &ShapeRef, plan: &ShapePlan) -> Vec<(SheetRef, CellAddr)> {
    let sheet = SheetRef::Shape(at.clone());
    let mut out: Vec<(SheetRef, CellAddr)> = plan.cells.iter().map(|(name, _)| (sheet.clone(), CellAddr::direct(name.as_str()))).collect();
    for section in &plan.sections {
        out.extend(section.cells.iter().map(|(name, _)| (sheet.clone(), CellAddr::in_section(&section.name, section.ix, name.as_str()))));
        for row in &section.rows {
            out.extend(
                row.cells.iter().map(|(name, _)| (sheet.clone(), CellAddr::in_row(&section.name, section.ix, row.key.clone(), name.as_str()))),
            );
        }
    }
    out
}

/// The picture that `master` holds for the shape that shows it and holds none of its own, as a page holds one: with no relationship of the master's part. `None` for a master that shows no picture
/// it holds whole.
fn picture_of(master: &Shape) -> Option<Arc<ForeignData>> {
    let held = master.foreign.as_ref().filter(|data| data.picture.is_some() && !data.is_object())?;
    Some(Arc::new(ForeignData { rel_id: None, ..ForeignData::clone(held) }))
}

/// What the shape at `at`, an instance or a part of one, takes from its master's shape: `None` for a shape whose master is not there. The work is charged against `left`. Nothing is written.
fn taken_by(worked: &Worked<'_>, at: &ShapeRef, left: &mut usize) -> Result<Option<Taken>, Problem> {
    let res = worked.resolver();
    let shape = res.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let Some(master) = res.master_step(at).ok().flatten().and_then(|step| res.shape(&step.shape)) else { return Ok(None) };
    let plan = plan_unlink(res, at, &master.sheet, left)?;
    let (own, theirs) = (shape.sheet.links, master.sheet.links);
    Ok(Some(Taken {
        plan,
        links: Links { line: own.line.or(theirs.line), fill: own.fill.or(theirs.fill), text: own.text.or(theirs.text) },
        // The text it showed, each field with the value the picture drew.
        text: shape.text.clone().or_else(|| master.text.as_ref().map(|text| worked.inherited_text(at, text))),
        data: [
            shape.data1.clone().or_else(|| master.data1.clone()),
            shape.data2.clone().or_else(|| master.data2.clone()),
            shape.data3.clone().or_else(|| master.data3.clone()),
        ],
        picture: shape.foreign.is_none().then(|| picture_of(master)).flatten(),
        kind: (shape.kind == ShapeType::Unspecified).then(|| master.kind.clone()),
    }))
}

/// Makes the shape at `at` on `page` a shape of its own: `taken` is written on it and the link to the master goes. → the cells written, which are to be worked out again.
fn write_taken(doc: &mut Document, page: u32, at: &ShapeRef, taken: Option<Taken>) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut changed = Vec::new();
    if let Some(Taken { plan, links, text, data: [data1, data2, data3], picture, kind }) = taken {
        changed = written(at, &plan);
        apply(doc, page, plan)?;
        let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        Arc::make_mut(&mut shape.sheet).links = links;
        (shape.text, shape.data1, shape.data2, shape.data3) = (text, data1, data2, data3);
        if let Some(kind) = kind {
            shape.kind = kind;
        }
        if let Some(picture) = picture {
            (shape.kind, shape.foreign) = (ShapeType::Foreign, Some(picture));
        }
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    (shape.master, shape.master_shape) = (None, None);
    Ok(changed)
}

/// Makes the instance at `at` on `page` a shape of its own: what its master gave it is written on it (the cells, sections and rows, each formula as its own, the text it showed, the
/// picture it showed and the style links), and the link to the master goes. What a style gives it is left to the style. A master that is not there gave it nothing, and the link just goes. → the cells
/// written, which are to be worked out again.
pub(crate) fn unlink_master(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let taken = taken_by(&Worked::new(doc), at, &mut { MAX_LOCALISED_WORK })?;
    write_taken(doc, page, at, taken)
}

/// Each shape at `tops` on page `page`, and all inside it, that came from a master made a shape of its own ([`unlink_master`]), and the cells written worked out again; the deleted-member
/// markers inside them go. The paths in `tops` hold, as long as none of them is inside another. The work is charged against `left`, or each shape has its own cap when there is none.
pub(crate) fn unlink_trees(doc: &mut Document, page: u32, tops: &[ShapeRef], left: Option<&mut usize>) -> Result<(), Problem> {
    let mut linked: Vec<ShapeRef> = Vec::new();
    let mut markers: Vec<Vec<u32>> = Vec::new();
    for top in tops {
        for at in std::iter::once(top.clone()).chain(below(doc, top)) {
            let Some(shape) = doc.shape(&at) else { continue };
            if shape.del {
                markers.push(at.path);
            } else if shape.master.is_some() || shape.master_shape.is_some() {
                linked.push(at);
            }
        }
    }
    let written = unlink_listed(doc, page, &linked, left)?;
    drop_scale::recalculate(doc, page, written)?;
    // Last: the places of the other shapes hold until a marker leaves its list.
    drop_markers(doc, page, markers);
    Ok(())
}

/// Makes each of the shapes `linked` a shape of its own ([`unlink_master`]). What each takes is read before any is written: a formula that names a part finds it by the link that the part still
/// has. → the cells written, which are to be worked out again.
pub(crate) fn unlink_listed(
    doc: &mut Document,
    page: u32,
    linked: &[ShapeRef],
    mut left: Option<&mut usize>,
) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let mut taken: Vec<Option<Taken>> = Vec::with_capacity(linked.len());
    {
        let worked = Worked::new(doc);
        for at in linked {
            taken.push(match left.as_deref_mut() {
                Some(left) => {
                    // A shape costs one, so that very many shapes with nothing to take are bounded too.
                    charge(left, 1)?;
                    taken_by(&worked, at, left)?
                }
                None => taken_by(&worked, at, &mut { MAX_LOCALISED_WORK })?,
            });
        }
    }
    let mut written = Vec::new();
    for (at, taken) in linked.iter().zip(taken) {
        written.extend(write_taken(doc, page, at, taken)?);
    }
    Ok(written)
}

/// Every shape below the one at `at`, to any depth the model allows: their places, parents first. Iterative.
pub(crate) fn below(doc: &Document, at: &ShapeRef) -> Vec<ShapeRef> {
    let mut found = Vec::new();
    let mut stack = vec![at.clone()];
    while let Some(parent) = stack.pop() {
        let Some(shape) = doc.shape(&parent) else { continue };
        for k in 0..shape.children.len() {
            let Ok(k) = u32::try_from(k) else { break };
            let child = parent.child(k);
            found.push(child.clone());
            if child.path.len() < MAX_SHAPE_DEPTH {
                stack.push(child);
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/local/tests.rs"]
mod tests;
