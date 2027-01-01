//! A master page with no shapes whose name a background page's new master page takes over: the new one is that master page with the page's shapes on it, so it shows the fill the old one
//! named and holds the old one's children.

use diacraft_doc::{Kept, RawNode};

use super::Planner;
use crate::write::WriteError;
use crate::write::model::MASTER_FAMILY;

impl Planner<'_, '_> {
    /// The drawing-page style that the master page `name` of the background page at `at` names: that of the master page it takes over, else of the one the page was on, so that the page shows
    /// the fill it showed (a master page with no style gives none). A page that was on none takes the first of any master page. **The page it was is told by the data it holds**: a page turned
    /// into a background page stands for no `draw:page` of the file.
    ///
    /// **A page that was read from a master page names the style that this one named**, whose name is the drawing's and not the file's: the second of the pair says so.
    pub(super) fn fill_of(&self, at: usize, name: &str) -> (Option<String>, bool) {
        let own = self.i.doc.pages.get(at).and_then(|page| page.ext.get()).map(|data| &data.odf);
        let own = own.filter(|odf| odf.kept.raw.is_empty() && !odf.master_page_attrs.is_empty() && !self.taken_over.contains_key(name));
        if let Some(odf) = own {
            return (odf.master_page_attrs.get("draw:style-name").map(str::to_owned), true);
        }
        let was_on = || {
            let on = self.i.doc.pages.get(at)?.ext.get()?.odf.master_page.as_deref()?;
            self.by_name.get(on).copied()
        };
        let style = match self.taken_over.get(name).copied().or_else(was_on) {
            Some(m) => self.i.masters.get(m).and_then(|master| master.style.clone()),
            None => self.style_of(None),
        };
        (style, false)
    }

    /// Adds to `kept`, what the master page `name` is written with, the children of the master page with no shapes that it takes over, which the drawing keeps whole as a style. Its layer set
    /// is left out: it would give the page other layers than its own.
    pub(super) fn keep_taken_over(&mut self, name: &str, kept: &mut Kept) -> Result<(), WriteError> {
        if !self.taken_over.contains_key(name) {
            return Ok(());
        }
        let Some(held) = self.i.doc.ext.get().map(|ext| &ext.odf.styles) else { return Ok(()) };
        self.work.charge_steps(held.len())?;
        let Some(style) = held.iter().find(|style| &*style.family == MASTER_FAMILY && &*style.name == name) else { return Ok(()) };
        self.work.charge_steps(style.element.children.len())?;
        for node in &style.element.children {
            if matches!(node, RawNode::Element(element) if &*element.name != "draw:layer-set") {
                kept.kept.push(0, node.clone());
            }
        }
        Ok(())
    }
}
