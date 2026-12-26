//! The pages of the menu of Link to Existing: the foreground pages but the one on view, each ticked where every shape selected has a link to it.

use std::collections::HashSet;
use std::sync::Arc;

use serde_json::json;

use crate::app::DiacraftApp;

/// A page of the menu.
#[derive(Clone, Debug)]
pub(crate) struct MenuPage {
    pub id: u32,
    pub name: Arc<str>,
    pub ticked: bool,
}

impl DiacraftApp {
    /// The pages the menu lists, in the order of the tabs.
    pub(crate) fn subprocess_menu_pages(&mut self) -> Vec<MenuPage> {
        let Some(on_view) = self.current_page() else { return Vec::new() };
        let ticked = self.pages_every_shape_links_to(on_view);
        let Some(doc) = self.session.document() else { return Vec::new() };
        doc.numbered_pages()
            .filter(|page| !page.background && page.id != on_view)
            .map(|page| MenuPage { id: page.id, name: page.name.clone(), ticked: ticked.contains(&page.id) })
            .collect()
    }

    /// The ids of the pages that every shape selected has a link to, read once for each drawing, revision, page and selection.
    fn pages_every_shape_links_to(&mut self, page: u32) -> Arc<[u32]> {
        let key = (self.ui.generation, self.session.revision(), page);
        if let Some((at, ids, ticked)) = &self.ui.subprocess.ticked
            && *at == key
            && ids.as_slice() == self.ui.edit.selection()
        {
            return Arc::clone(ticked);
        }
        let ids = self.ui.edit.selection().to_vec();
        let ticked: Arc<[u32]> = self.read_ticked_pages(page, &ids).into();
        self.ui.subprocess.ticked = Some((key, ids, Arc::clone(&ticked)));
        ticked
    }

    fn read_ticked_pages(&mut self, page: u32, ids: &[u32]) -> Vec<u32> {
        let mut common: Option<HashSet<u32>> = None;
        for id in self.subprocess_shapes(page, ids) {
            let linked = self.pages_linked_from(page, id);
            let so_far = common.map_or(linked.clone(), |common| common.intersection(&linked).copied().collect());
            // No page is left that every shape has a link to: the other shapes cannot bring one back.
            if so_far.is_empty() {
                return Vec::new();
            }
            common = Some(so_far);
        }
        common.map(|common| common.into_iter().collect()).unwrap_or_default()
    }

    /// The pages a visible row of the shape `id` is a link to.
    fn pages_linked_from(&mut self, page: u32, id: u32) -> HashSet<u32> {
        let Ok(answer) = self.session.execute("hyperlink.list", &json!({"id": id, "page": page})) else { return HashSet::new() };
        let Some(doc) = self.session.document() else { return HashSet::new() };
        let rows = answer["links"].as_array().into_iter().flatten();
        let named = rows.filter(|row| row["kind"] == "page" && row["invisible"] != true).filter_map(|row| row["sub_address"].as_str());
        named
            .filter_map(|name| {
                let lower = name.to_lowercase();
                let named = doc.pages.iter().find(|on| &*on.name == name).or_else(|| doc.pages.iter().find(|on| on.name.to_lowercase() == lower));
                named.map(|on| on.id)
            })
            .collect()
    }
}
