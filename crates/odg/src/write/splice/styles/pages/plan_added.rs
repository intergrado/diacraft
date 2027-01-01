//! The master page each page the model added names: by the layout cells of the pages that stay, or a copy.

use std::collections::{HashMap, HashSet};

use diacraft_doc::Document;

use super::super::PlanAdded;
use super::{NO_MASTER, PagePlan, layout_key, refuse};
use crate::index::PageSource;
use crate::write::WriteError;
use crate::write::changes::compare::Diff;
use crate::write::changes::structure::Slot;
use crate::write::markup::scan::Scan;
use crate::write::styling::stylemap::page_ops;

/// The template of each page the save adds: the page of the file with a master page with no shapes before it and the first of them, and the first page the save takes away
/// that has one.
struct Templates {
    before: Vec<Option<usize>>,
    first: Option<usize>,
    taken: Option<(usize, usize)>,
}

/// The master page each page the model added names (`plan`): by the layout cells of the pages that stay, or a copy.
pub(super) fn plan_added(args: PlanAdded<'_>) -> Result<HashMap<usize, (usize, String)>, WriteError> {
    let PlanAdded { added, diff, doc, content, styles: styles_part, layouts: (by_name, layouts), namer, plans, made_page, staying, shapeless, work } =
        args;
    // What a new page of the cells of a page that stays names, and the pages of the file whose size is edited.
    let mut by_cells = staying.by_cells;
    let planned: HashSet<usize> = plans.iter().filter_map(|plan| plan.scan_page).collect();
    let Templates { before: template_before, first, taken } = template_pages(diff, doc, content, shapeless)?;
    let mut out: HashMap<usize, (usize, String)> = HashMap::new();
    for page in added {
        work.page_steps = work.page_steps.saturating_add(1);
        let made = made_page
            .get(&Slot::New(page.page_at))
            .copied()
            .ok_or(WriteError::Mismatch("a page that was added is not among the pages the save leaves"))?;
        let model = doc.pages.get(page.page_at).ok_or(WriteError::Mismatch("a page the plan names is not in the drawing"))?;
        let key = layout_key(&model.sheet).map_err(WriteError::Unsupported)?;
        if let Some(name) = by_cells.get(&key) {
            out.insert(page.page_at, (made, name.clone()));
            continue;
        }
        // A copy, of the master page of the nearest page before the new one, or else of the first, that has one with no shapes; else of one a page the save takes away
        // has (which stays in the file: the master pages are not taken out with the page).
        let (k, h) = match template_before.get(page.page_at).copied().flatten().or(first) {
            Some(template) => {
                let t = diff.pages.get(template).ok_or(WriteError::Mismatch("a page the plan names is not in the drawing"))?;
                let (PageSource::Page(k), Some(h)) = (t.source, t.held_at) else { return Err(refuse(NO_MASTER)) };
                (k, h)
            }
            None => taken.ok_or(refuse(NO_MASTER))?,
        };
        let scan = content.pages.get(k).ok_or(WriteError::Mismatch("the part holds fewer pages than the file was read with"))?;
        let master = scan.master.clone().ok_or(refuse(NO_MASTER))?;
        let at = *by_name.get(master.as_str()).ok_or(refuse("a page whose master page the file lacks"))?;
        let master_page = styles_part.pages.get(at).ok_or(refuse("a page whose master page the file lacks"))?;
        let layout = master_page.layout.clone().ok_or(refuse("a master page that names no page layout"))?;
        if !layouts.contains_key(layout.as_str()) {
            return Err(refuse("a master page whose page layout the file lacks"));
        }
        // What the layout of that master page has, the file's, against what the new page has.
        let base_sheet = diff.structure.base_sheets.get(h).ok_or(WriteError::Mismatch("the plan has no sheet for a page of the file"))?;
        let template_page = diacraft_doc::Page { sheet: std::sync::Arc::clone(base_sheet), ..diacraft_doc::Page::new(0, "") };
        let edit = crate::write::changes::compare::page_edit(model, &template_page, &mut work.cells_compared)?;
        let ops = match &edit {
            Some(e) => page_ops(&e.changes).map_err(WriteError::Unsupported)?,
            None => Vec::new(),
        };
        // The master page of the file is the template's own, as the file has it, when this save does not touch the page: a page that is resized has its master page's layout
        // edited where it is, or has a copy made, and a layout that a page on another master page edits in place is no longer the size the template's page had (the two
        // master pages name one layout). The template page that stays as it is still names its master page, so no master page is left unnamed by the join.
        // (A formula that comes to what the layout says asks for no other: DiaCraft's data holds the formula.)
        let as_held = edit.is_none() || layout_key(base_sheet).is_ok_and(|held| held == key);
        if as_held && !planned.contains(&k) {
            by_cells.insert(key, master.clone());
            out.insert(page.page_at, (made, master));
            continue;
        }
        let split = namer.copy(&master, master_page, work)?;
        by_cells.insert(key, split.master.clone());
        out.insert(page.page_at, (made, split.master.clone()));
        plans.push(PagePlan { scan_page: None, made_page: made, master, layout, split: Some(split), ops });
    }
    work.check_steps()?;
    Ok(out)
}

/// The page of the file that stays and has a master page with no shapes, before each page of the model (the template of a copy), and the first of them; and the first
/// page the save takes away that has a master page with no shapes: the template when no page stays that has one.
fn template_pages(diff: &Diff, doc: &Document, content: &Scan, shapeless: &dyn Fn(&str) -> bool) -> Result<Templates, WriteError> {
    // The page of the file that stays and has a master page with no shapes, before each page of the model (the template of a copy), and the first of them.
    let mut template_before: Vec<Option<usize>> = Vec::new();
    template_before
        .try_reserve_exact(doc.pages.len())
        .map_err(|_| WriteError::Limit { what: "memory for the pages of the drawing", max: doc.pages.len() as u64 })?;
    let mut last: Option<usize> = None;
    let mut first: Option<usize> = None;
    for (at, p) in diff.pages.iter().enumerate() {
        template_before.push(last);
        if p.held_at.is_some()
            && matches!(p.source, PageSource::Page(_))
            && let PageSource::Page(k) = p.source
            && content.pages.get(k).and_then(|s| s.master.as_deref()).is_some_and(shapeless)
        {
            last = Some(at);
            first.get_or_insert(at);
        }
    }
    // The first page the save takes away that has a master page with no shapes: the template when no page stays that has one.
    let taken: Option<(usize, usize)> = diff
        .structure
        .deleted
        .iter()
        .zip(&diff.structure.deleted_held)
        .find(|(k, _)| content.pages.get(**k).and_then(|s| s.master.as_deref()).is_some_and(shapeless))
        .map(|(k, h)| (*k, *h));
    Ok(Templates { before: template_before, first, taken })
}
