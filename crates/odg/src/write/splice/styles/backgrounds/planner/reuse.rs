//! The page layout a page of the plan takes: the one it was read with, one of the same size, or a new one that keeps what no cell says of the old.

use std::sync::Arc;

use diacraft_doc::{Page, RawAttrs, RawElement, stamp_cells};

use super::{Planner, same_layout};
use crate::read::LayoutSize;
use crate::write::WriteError;
use crate::write::changes::compare::page_unit;
use crate::write::markup::scan::Fam;
use crate::write::splice::styles::backgrounds::NewLayout;
use crate::write::styling::stylemap::{CellVal, PAGE_CELLS, page_ops};

impl Planner<'_, '_> {
    /// The page layout of `size` for `page`: the one it was read with while its cells are as read, else one a master page keeps or the plan makes,
    /// else a new one. **A page whose layout holds a property no cell reads takes no layout that lacks it**, so it gets a new one that holds them.
    pub(super) fn layout_for(&mut self, size: &LayoutSize, page: &Page) -> Result<String, WriteError> {
        self.work.charge_steps(self.layouts.len())?;
        if let Some(own) = self.own_layout(size, page) {
            if !self.layouts.iter().any(|(_, name)| *name == own) {
                self.layouts.push((size.clone(), own.clone()));
            }
            return Ok(own);
        }
        let props = page.ext.get().map(|d| d.odf.layout_props.clone()).unwrap_or_default();
        let free = |name: &str| !self.waiting.contains(name) && self.holds(name, &props);
        if let Some((_, name)) = self.layouts.iter().find(|(s, name)| same_layout(s, size) && free(name)) {
            return Ok(name.clone());
        }
        let mut changes = Vec::new();
        for name in PAGE_CELLS {
            let Some(cell) = page.sheet.cell(name) else { continue };
            let value = CellVal::of_page(cell).map_err(WriteError::Unsupported)?;
            if name == "PrintPageOrientation" && !matches!(value.number, Some(1.0) | Some(2.0)) {
                continue;
            }
            changes.push((name, Some(value)));
        }
        let ops = page_ops(&changes).map_err(WriteError::Unsupported)?;
        // The name that the page's layout had, where the file has no other of that name.
        let held = page.ext.get().map(|data| &data.odf);
        let own = held.and_then(|odf| odf.layout.as_deref()).filter(|own| self.namer.take(own));
        let name = own.map_or_else(|| self.namer.next(Fam::Layout), str::to_owned);
        let is_as_read = held.is_some_and(|odf| odf.stamp.as_ref() == Some(&stamp_cells(&page.sheet, &PAGE_CELLS)));
        let whole = held.and_then(|odf| odf.layout.as_deref()).filter(|_| is_as_read).and_then(|own| self.kept_layout(own));
        let bytes = props.iter().fold(0usize, |sum, (key, value)| sum.saturating_add(key.len()).saturating_add(value.len()));
        self.work.charge_copy(bytes, self.limits)?;
        let unit = page_unit(page);
        self.out.layouts.push(NewLayout { name: name.clone(), ops, unit, held: props, whole });
        self.layouts.push((size.clone(), name.clone()));
        Ok(name)
    }

    /// The layout `page` was read with, when the part holds it and the page's cells are the ones it was read from. A save that changes that layout's size
    /// for another page does not give it here.
    fn own_layout(&self, size: &LayoutSize, page: &Page) -> Option<String> {
        let held = &page.ext.get()?.odf;
        let own = held.layout.as_deref()?;
        if !self.i.part_layouts.contains_key(own)
            || self.i.edited_layouts.contains(own)
            || self.waiting.contains(own)
            || held.stamp.as_ref() != Some(&stamp_cells(&page.sheet, &PAGE_CELLS))
        {
            return None;
        }
        self.layouts.iter().all(|(s, name)| name != own || same_layout(s, size)).then(|| own.to_owned())
    }

    /// The page layout that the master page `m` names, when no other master page that stays names it.
    pub(super) fn layout_alone(&self, m: usize) -> Option<String> {
        let layout = self.i.masters.get(m)?.layout.as_ref()?;
        let shared = self.i.masters.iter().enumerate().any(|(o, i)| o != m && !self.gone.contains(&o) && i.layout.as_ref() == Some(layout));
        (!shared).then(|| layout.clone())
    }

    /// The page layout that the drawing keeps whole under the name `name`.
    fn kept_layout(&self, name: &str) -> Option<Arc<RawElement>> {
        let styles = &self.i.doc.ext.get()?.odf.styles;
        styles.iter().find(|style| &*style.family == "auto:page-layout" && &*style.name == name).map(|style| Arc::clone(&style.element))
    }

    /// Whether the layout `name` holds the properties `props`: one the plan made holds the ones it was made with, and one of the part is taken only
    /// for a page that holds none.
    fn holds(&self, name: &str, props: &RawAttrs) -> bool {
        match self.out.layouts.iter().find(|made| made.name == name) {
            Some(made) => made.held == *props,
            None => props.is_empty(),
        }
    }
}
