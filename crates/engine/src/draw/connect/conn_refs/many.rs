//! Renumbering the formulas, markers and `Connect` rows of one page for several shapes of the page whose points move together with the same map.

use std::collections::{BTreeSet, HashSet};

use diacraft_calc::row_refs::{self, CONNECTIONS, RowTarget};
use diacraft_doc::{Cell, CellName, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, ShapeList, ShapeRef, Sheet};

use super::{
    At, Connected, Edit, EndMoved, Plan, Renumbered, RowMap, ScanWork, Spot, Text, last_point_words, move_side, refused, renumber_marker,
    renumber_text, which_of, write_edits,
};
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::{Problem, Which, page_mut, require_page, shape_mut};

/// The walk over the formulas of one page for the target shapes whose rows move with one map.
struct Many<'a> {
    map: &'a RowMap,
    targets: &'a HashSet<u32>,
    work: &'a mut ScanWork,
    end_cells: usize,
}

/// What the walk of one cell finds to rewrite.
struct Targets {
    named: BTreeSet<u32>,
    of: String,
}

impl Many<'_> {
    fn sheet(&mut self, sheet: &Sheet, owner: Option<u32>) -> Result<Vec<Edit>, Problem> {
        let mut edits = Vec::new();
        for (name, cell) in &sheet.cells {
            self.cell(&mut edits, &At { spot: Spot::Direct, section: None, row: None }, name, cell, owner)?;
        }
        for (si, section) in sheet.sections.iter().enumerate() {
            if section.del {
                continue;
            }
            for (name, cell) in &section.cells {
                self.cell(&mut edits, &At { spot: Spot::Section(si), section: Some(section.as_ref()), row: None }, name, cell, owner)?;
            }
            for (ri, row) in section.rows.iter().enumerate() {
                if row.del {
                    continue;
                }
                for (name, cell) in &row.cells {
                    self.cell(
                        &mut edits,
                        &At { spot: Spot::Row(si, ri), section: Some(section.as_ref()), row: Some(row.as_ref()) },
                        name,
                        cell,
                        owner,
                    )?;
                }
            }
        }
        Ok(edits)
    }

    fn cell(&mut self, edits: &mut Vec<Edit>, at: &At<'_>, name: &CellName, cell: &Cell, owner: Option<u32>) -> Result<(), Problem> {
        let FormulaSlot::Local(formula) = &cell.formula else { return Ok(()) };
        let own = owner.is_some_and(|id| self.targets.contains(&id));
        if own && at.is_marker(name) {
            return Ok(());
        }
        let text: &str = &formula.source;
        self.work.charge_cell(text.len())?;
        if !row_refs::mentions(text, CONNECTIONS) {
            return Ok(());
        }
        let found = self.targets_of(text, at, name, owner, own)?;
        if found.named.is_empty() {
            return Ok(());
        }
        let end = match (at.spot, owner, name.as_str()) {
            (Spot::Direct, Some(id), "BeginX" | "BeginY") => Some((id, Which::Begin)),
            (Spot::Direct, Some(id), "EndX" | "EndY") => Some((id, Which::End)),
            _ => None,
        };
        let mut current = text.to_owned();
        let mut changed = false;
        for id in found.named {
            let target = RowTarget { sheet: id, unqualified: owner == Some(id) };
            match renumber_text(self.map, self.work, &current, target, end) {
                Ok(Text::Same) => {}
                Ok(Text::New(new)) => {
                    current = new;
                    changed = true;
                }
                Ok(Text::Gone) => return Err(Problem::failed(last_point_words(id, &format!("the formula of {}", found.of)))),
                Err(error) => return Err(refused(error, id, &found.of)),
            }
        }
        if changed {
            self.end_cells = self.end_cells.saturating_add(usize::from(end.is_some()));
            edits.push(Edit { spot: at.spot, name: name.clone(), formula: current });
        }
        Ok(())
    }

    fn targets_of(&self, text: &str, at: &At<'_>, name: &CellName, owner: Option<u32>, own: bool) -> Result<Targets, Problem> {
        let reference = diacraft_calc::reference_name(&at.address(name)).unwrap_or_else(|| name.to_string());
        let reference = match (&at.section, reference.strip_suffix(".Value")) {
            (Some(section), Some(short)) if section.name.as_str() == "User" => short.to_owned(),
            _ => reference,
        };
        let of = match owner {
            Some(id) => format!("Sheet.{id}!{reference}"),
            None => format!("the page's {reference}"),
        };
        let mut budget = text.len().saturating_mul(4).saturating_add(64);
        let refs = match row_refs::find(text, CONNECTIONS, &mut budget) {
            Ok(refs) => refs,
            Err(error) => {
                let shape = owner.filter(|id| self.targets.contains(id)).or_else(|| self.targets.iter().next().copied()).unwrap_or(0);
                return Err(refused(error, shape, &of));
            }
        };
        let mut named = BTreeSet::new();
        for reference in refs {
            match reference.sheet {
                Some(id) if self.targets.contains(&id) => {
                    named.insert(id);
                }
                None if own => {
                    if let Some(id) = owner {
                        named.insert(id);
                    }
                }
                _ => {}
            }
        }
        Ok(Targets { named, of })
    }
}

/// Rewrites the formulas of page `page` that name a point of one of `targets`, and the marker of each, as `map` moves them. A map that moves nothing costs nothing.
pub(crate) fn renumber_shapes_on_page(
    doc: &mut Document,
    page: u32,
    targets: &HashSet<u32>,
    map: &RowMap,
    work: &mut ScanWork,
) -> Result<Renumbered, Problem> {
    require_page(doc, page)?;
    if map.is_identity() || targets.is_empty() {
        return Ok(Renumbered::default());
    }
    let Some(held) = doc.page(page) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let mut walk = Many { map, targets, work, end_cells: 0 };
    let mut plan = Plan::default();
    let mut markers: Vec<ShapeRef> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::new();
    let mut frames: Vec<(usize, &ShapeList)> = vec![(0, &held.shapes)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = frames.last_mut() {
        let (next, list) = (frame.0, frame.1);
        let Some(shape) = list.get(next) else {
            frames.pop();
            path.pop();
            continue;
        };
        frame.0 = next.saturating_add(1);
        let here = u32::try_from(next).map_err(|_| Problem::failed("a page holds more shapes than a path can number"))?;
        let edits = walk.sheet(&shape.sheet, Some(shape.id))?;
        if !edits.is_empty() {
            let mut at = path.clone();
            at.push(here);
            plan.formulas = plan.formulas.saturating_add(edits.len());
            plan.shapes.push((at, edits));
        }
        if targets.contains(&shape.id) && !shape.del && seen.insert(shape.id) {
            let mut at = path.clone();
            at.push(here);
            markers.push(ShapeRef { owner: Owner::Page(page), path: at });
        }
        if !shape.children.is_empty() && frames.len() <= MAX_SHAPE_DEPTH {
            path.push(here);
            frames.push((0, &shape.children));
        }
    }
    let edits = walk.sheet(&held.sheet, None)?;
    plan.formulas = plan.formulas.saturating_add(edits.len());
    plan.page = edits;
    plan.end_cells = walk.end_cells;
    let mut done = Renumbered { formulas: plan.formulas, end_cells: plan.end_cells, ..Renumbered::default() };
    for (path, edits) in plan.shapes {
        let changed = shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("a shape went away while the page was renumbered"))?;
        write_edits(std::sync::Arc::make_mut(&mut changed.sheet), edits);
    }
    if !plan.page.is_empty() {
        let changed = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away while it was renumbered"))?;
        write_edits(std::sync::Arc::make_mut(&mut changed.sheet), plan.page);
    }
    for at in markers {
        let mut one = Renumbered::default();
        renumber_marker(doc, &at, map, &mut one)?;
        done.terms_moved = done.terms_moved.saturating_add(one.terms_moved);
        done.terms_dropped = done.terms_dropped.saturating_add(one.terms_dropped);
    }
    Ok(done)
}

/// Renumbers the `Connect` rows of page `page` that name a point of one of `targets` with the same `map`.
pub(crate) fn renumber_connects_for(
    doc: &mut Document,
    page: u32,
    targets: &HashSet<u32>,
    map: &RowMap,
    work: &mut ScanWork,
) -> Result<Connected, Problem> {
    require_page(doc, page)?;
    let mut out = Connected::default();
    if map.is_identity() || targets.is_empty() {
        return Ok(out);
    }
    let Some(held) = doc.page(page) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let mut changes: Vec<(usize, Connect)> = Vec::new();
    for (at, connect) in held.connects.iter().enumerate() {
        let names_row = |part: Option<u32>| part.is_some_and(|part| part >= TO_PART_BASE);
        let to_side = targets.contains(&connect.to_sheet) && names_row(connect.to_part);
        let own_side = targets.contains(&connect.from_sheet) && names_row(connect.from_part);
        if !to_side && !own_side {
            continue;
        }
        let end = which_of(connect.from_cell.as_deref()).map(|which| (connect.from_sheet, which));
        let mut next: Option<Connect> = None;
        if to_side
            && let Some(part) = connect.to_part
            && let Some(side) = move_side(part, connect.to_cell.as_ref(), connect.to_sheet, map, end, work, connect.from_sheet)?
        {
            let row = next.get_or_insert_with(|| connect.clone());
            (row.to_part, row.to_cell) = (Some(side.part), side.cell);
            if side.from != side.to {
                out.ends.push(EndMoved {
                    connector: connect.from_sheet,
                    which: end.map(|(_, which)| which),
                    shape: connect.to_sheet,
                    from: side.from,
                    to: side.to,
                });
            }
        }
        if own_side
            && let Some(part) = connect.from_part
            && let Some(side) = move_side(part, connect.from_cell.as_ref(), connect.from_sheet, map, None, work, connect.from_sheet)?
        {
            let row = next.get_or_insert_with(|| connect.clone());
            (row.from_part, row.from_cell) = (Some(side.part), side.cell);
            out.own_side = out.own_side.saturating_add(1);
        }
        if let Some(row) = next {
            let shape = if to_side { connect.to_sheet } else { connect.from_sheet };
            work.charge_end(shape)?;
            changes.push((at, row));
        }
    }
    if !changes.is_empty() {
        let changed = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away while it was renumbered"))?;
        let mut list: Vec<Connect> = changed.connects.iter().cloned().collect();
        for (at, next) in changes {
            if let Some(slot) = list.get_mut(at) {
                *slot = next;
            }
        }
        changed.connects = Connects::from_vec(list);
    }
    Ok(out)
}
