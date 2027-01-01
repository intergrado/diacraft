//! **The master page with no shapes that a page was read on**, for a page that the save writes as a whole: a page that an undo brings back, or a copy of a page. It names that
//! master page where the file has it at the page's size. A save takes a master page out when the last page leaves it, and it can have another size by then: the page is then given it again, as the
//! drawing keeps it, under its old name where that is free.

use std::sync::Arc;

use diacraft_doc::{Document, Kept, KeptStyle, Page, Passthrough, RawNode};

use super::{Planner, is_blank, layout_of, same_layout};
use crate::read::{LayoutSize, MasterInfo};
use crate::write::WriteError;
use crate::write::elements::layers::OwnSet;
use crate::write::model::MASTER_FAMILY;
use crate::write::splice::styles::backgrounds::NewMaster;

impl Planner<'_, '_> {
    /// The attributes and the children of the master page the model keeps for the background page at `at` (`.odg` data of a page read from one), its own layer set with the layers it has now.
    pub(super) fn kept_markup(&mut self, at: usize) -> Result<Kept, WriteError> {
        let page = Arc::clone(self.page(at)?);
        let Some(odf) = page.ext.get().map(|d| &d.odf) else { return Ok(Kept::default()) };
        let mut kept = Kept { raw: odf.master_page_attrs.clone(), kept: odf.kept.kept.clone() };
        if let Some(set) = OwnSet::of(&page, self.work)? {
            let place = kept.kept.nodes_mut().iter_mut().find(|placed| matches!(&placed.node, RawNode::Element(el) if OwnSet::is(el)));
            if let Some(placed) = place {
                placed.node = RawNode::Element(set.element);
            }
        }
        Ok(kept)
    }

    /// The master page of its own that the page at `at`, whose layout is `size`, names after the save: `None` for a page that was read on none, or on one that the drawing does not keep.
    pub(super) fn own_master(&mut self, size: &LayoutSize, at: usize) -> Result<Option<String>, WriteError> {
        let page = Arc::clone(self.page(at)?);
        let Some(own) = own_name(&page) else { return Ok(None) };
        let held = own_in_file(&page, self.i.masters, |name| self.by_name.get(name).copied()).filter(|m| !self.removed.contains(m));
        if held.is_some() {
            return Ok(Some(own.to_owned()));
        }
        self.work.charge_steps(self.again.len())?;
        if let Some((_, _, name)) = self.again.iter().find(|(of, has, _)| of == own && same_layout(has, size)) {
            return Ok(Some(name.clone()));
        }
        let doc = self.i.doc;
        self.work.charge_steps(doc.ext.get().map_or(0, |ext| ext.odf.styles.len()))?;
        let Some(kept) = kept_master(doc, own) else { return Ok(None) };
        let name = self.unique(own)?;
        self.again.push((own.to_owned(), size.clone(), name.clone()));
        let layout = self.layout_for(size, &page)?;
        let attrs = &kept.element.attrs;
        self.work.charge_steps(kept.element.children.len())?;
        let mut children = Passthrough::new();
        kept.element.children.iter().filter(|node| matches!(node, RawNode::Element(_))).for_each(|node| children.push(0, node.clone()));
        let display = attrs.get("style:display-name");
        // (A second one of a name is told apart as a copy of a master page is.)
        let display = match name.strip_prefix(own).and_then(|rest| rest.strip_prefix('_')) {
            Some(number) => Some(format!("{} {number}", display.unwrap_or(own))),
            None => display.map(str::to_owned),
        };
        self.out.masters.push(NewMaster {
            name: name.clone(),
            display,
            layout,
            style: attrs.get("draw:style-name").map(str::to_owned),
            own_style: true,
            page_at: None,
            contents: None,
            kept: Kept { raw: attrs.clone(), kept: children },
            before: None,
        });
        Ok(Some(name))
    }
}

/// The master page that the drawing keeps under the name `name`: only one with no shapes is kept whole.
pub(in crate::write) fn kept_master<'d>(doc: &'d Document, name: &str) -> Option<&'d KeptStyle> {
    let styles = &doc.ext.get()?.odf.styles;
    styles.iter().find(|style| &*style.family == MASTER_FAMILY && &*style.name == name)
}

/// The name of the master page that `page` was read on, or was copied from a page on.
pub(in crate::write) fn own_name(page: &Page) -> Option<&str> {
    page.ext.get()?.odf.master_page.as_deref()
}

/// The place of that master page among `masters`, those of the file, where `place` finds one by its name: one with no shapes, of the size of the page and with the look that the page was read with.
pub(in crate::write) fn own_in_file(page: &Page, masters: &[MasterInfo], place: impl Fn(&str) -> Option<usize>) -> Option<usize> {
    let at = place(own_name(page)?)?;
    let master = masters.get(at).filter(|master| is_blank(master))?;
    let attrs = &page.ext.get()?.odf.master_page_attrs;
    let has_its_look = attrs.is_empty() || attrs.get("draw:style-name") == master.style.as_deref();
    let size = layout_of(&page.sheet)?;
    (has_its_look && master.size.as_ref().is_some_and(|has| same_layout(has, &size))).then_some(at)
}
