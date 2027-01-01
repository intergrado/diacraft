//! The `USE()` formulas that name a master whose `UniqueID` a copy or a change made new, given the new one.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, FormulaSlot, MAX_SHAPE_DEPTH, Master, Row, Section, Shape, ShapeList, Sheet};

/// The longest braced name a `USE()` call reads.
const MAX_BRACED: usize = 64;

/// The `UniqueID` of the copy, with the old one of `source` recorded in `renamed` when it is made new.
pub(in crate::stencil::store::bring) fn unique_id(
    doc: &diacraft_doc::Document,
    source: Option<&str>,
    renamed: &mut HashMap<String, Arc<str>>,
) -> Option<Arc<str>> {
    let now = super::super::unique_id_for(doc, source);
    if let (Some(was), Some(next)) = (source, now.as_deref())
        && was != next
    {
        renamed.entry(crate::stencil::guid_key(was)).or_insert_with(|| Arc::from(next));
    }
    now
}

/// Rewrites the formulas of `master` and its shapes that name an old `UniqueID` of `renamed` to its new one.
pub(in crate::stencil::store::bring) fn rewrite(master: &mut Arc<Master>, renamed: &HashMap<String, Arc<str>>) {
    if renamed.is_empty() {
        return;
    }
    let sheet = rewrite_sheet(&master.sheet, renamed);
    let shapes = rewrite_shapes(&master.shapes, renamed, 1);
    if sheet.is_none() && shapes.is_none() {
        return;
    }
    let master = Arc::make_mut(master);
    if let Some(sheet) = sheet {
        master.sheet = Arc::new(sheet);
    }
    if let Some(shapes) = shapes {
        master.shapes = shapes;
    }
}

/// [`rewrite`] for the shapes of `list` and those inside them, as far down as shapes go: `None` when it changes none.
pub(in crate::stencil::store::bring) fn rewrite_shapes(list: &ShapeList, renamed: &HashMap<String, Arc<str>>, depth: usize) -> Option<ShapeList> {
    if depth > MAX_SHAPE_DEPTH {
        return None;
    }
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut changed = false;
    for shape in list.iter() {
        let sheet = rewrite_sheet(&shape.sheet, renamed);
        let children = if shape.children.is_empty() { None } else { rewrite_shapes(&shape.children, renamed, depth + 1) };
        if sheet.is_none() && children.is_none() {
            out.push(Arc::clone(shape));
            continue;
        }
        changed = true;
        let mut copy = Shape::clone(shape);
        if let Some(sheet) = sheet {
            copy.sheet = Arc::new(sheet);
        }
        if let Some(children) = children {
            copy.children = children;
        }
        out.push(Arc::new(copy));
    }
    changed.then(|| ShapeList::from_vec(out))
}

/// [`rewrite`] for one sheet: `None` when it changes nothing.
pub(in crate::stencil::store::bring) fn rewrite_sheet(sheet: &Arc<Sheet>, renamed: &HashMap<String, Arc<str>>) -> Option<Sheet> {
    let mut out: Option<Sheet> = None;
    for (name, cell) in &sheet.cells {
        if let Some(c) = rewrite_cell(cell, renamed) {
            out.get_or_insert_with(|| (**sheet).clone()).cells.insert(name.clone(), c);
        }
    }
    for (at, section) in sheet.sections.iter().enumerate() {
        if let Some(changed) = rewrite_section(section, renamed)
            && let Some(slot) = out.get_or_insert_with(|| (**sheet).clone()).sections.get_mut(at)
        {
            *slot = Arc::new(changed);
        }
    }
    out
}

fn rewrite_section(section: &Arc<Section>, renamed: &HashMap<String, Arc<str>>) -> Option<Section> {
    let mut out: Option<Section> = None;
    for (name, cell) in &section.cells {
        if let Some(c) = rewrite_cell(cell, renamed) {
            out.get_or_insert_with(|| (**section).clone()).cells.insert(name.clone(), c);
        }
    }
    for (at, row) in section.rows.iter().enumerate() {
        if let Some(changed) = rewrite_row(row, renamed)
            && let Some(slot) = out.get_or_insert_with(|| (**section).clone()).rows.get_mut(at)
        {
            *slot = Arc::new(changed);
        }
    }
    out
}

fn rewrite_row(row: &Arc<Row>, renamed: &HashMap<String, Arc<str>>) -> Option<Row> {
    let mut out: Option<Row> = None;
    for (name, cell) in &row.cells {
        if let Some(c) = rewrite_cell(cell, renamed) {
            out.get_or_insert_with(|| (**row).clone()).cells.insert(name.clone(), c);
        }
    }
    out
}

fn rewrite_cell(cell: &Cell, renamed: &HashMap<String, Arc<str>>) -> Option<Cell> {
    let FormulaSlot::Local(formula) = &cell.formula else { return None };
    let source = rewrite_source(&formula.source, renamed)?;
    let mut changed = cell.clone();
    changed.formula = FormulaSlot::Local(Arc::new(diacraft_formula::parse(&source)));
    Some(changed)
}

fn rewrite_source(source: &str, renamed: &HashMap<String, Arc<str>>) -> Option<String> {
    let bytes = source.as_bytes();
    let mut replacements: Vec<(usize, usize, Arc<str>)> = Vec::new();
    let mut at = 0_usize;
    while let Some(next) = bytes.get(at..).and_then(|rest| rest.windows(4).position(|w| w.eq_ignore_ascii_case(b"USE("))) {
        let start = at.saturating_add(next);
        at = start.saturating_add(4);
        if start.checked_sub(1).and_then(|before| bytes.get(before)).is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_') {
            continue;
        }
        let Some(rest) = source.get(at..).map(str::trim_start) else { continue };
        let begins = source.len().saturating_sub(rest.len());
        if let Some(quoted) = rest.strip_prefix('"') {
            let mut name = String::new();
            let mut read = quoted.len();
            let mut closed = false;
            let mut chars = quoted.char_indices().peekable();
            while let Some((i, c)) = chars.next() {
                if c == '"' && chars.next_if(|(_, after)| *after == '"').is_none() {
                    read = i.saturating_add(1);
                    closed = true;
                    break;
                }
                name.push(c);
            }
            if let Some(new) = renamed.get(crate::stencil::guid_key(&name).as_str()) {
                let content_start = begins.saturating_add(1);
                let content_end = if closed { content_start.saturating_add(read).saturating_sub(1) } else { source.len() };
                if content_start <= content_end && content_end <= source.len() {
                    replacements.push((content_start, content_end, Arc::clone(new)));
                }
            }
            at = begins.saturating_add(1).saturating_add(read);
        } else if rest.starts_with('{')
            && let Some(end) = rest.bytes().take(MAX_BRACED).position(|b| b == b'}')
            && let Some(guid) = rest.get(..=end)
        {
            if let Some(new) = renamed.get(crate::stencil::guid_key(guid).as_str()) {
                replacements.push((begins, begins.saturating_add(guid.len()), Arc::clone(new)));
            }
            at = begins.saturating_add(guid.len());
        }
    }
    if replacements.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(source.len());
    let mut last = 0_usize;
    for (start, end, new) in replacements {
        out.push_str(source.get(last..start)?);
        out.push_str(&new);
        last = end;
    }
    out.push_str(source.get(last..)?);
    Some(out)
}
