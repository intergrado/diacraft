//! The Document Stencil in the Shapes window: the drawing's own masters as a stencil, on and off by one switch. The drawing keeps the switch
//! (`document_stencil.set`).

use std::sync::Arc;

use diacraft_engine::snap::{DropMaster, drop_copy};
use diacraft_engine::stencil::Units;
use diacraft_engine::stencil::store::document_stencil::stencil_of;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::stencils::{Figure, MasterInfo, figure_of_shape};

/// The id of the Document Stencil, in `stencil.list` and in every command that takes a stencil.
pub(crate) const DOCUMENT_STENCIL: &str = "document";

/// Where a master is dropped on the copy of the drawing its figure is read from, in inches on paper: the middle does not matter to the figure.
const FIGURE_AT: (f64, f64) = (4.0, 4.0);

impl DiacraftApp {
    /// Whether the check box of the ribbon for `command`, the Shapes window or the Document Stencil, is ticked.
    pub(crate) fn shapes_switch(&self, command: &str) -> bool {
        if command == "window.documentStencil" { self.document_stencil_shown() } else { !self.ui.shapes_collapsed }
    }

    /// Whether the Shapes window lists the drawing's masters: the drawing says.
    pub(crate) fn document_stencil_shown(&self) -> bool {
        self.session.drawing_document().is_some_and(diacraft_engine::view::document_stencil_on)
    }

    /// Shows or hides the Document Stencil in the Shapes window.
    pub(crate) fn show_document_stencil(&mut self, shown: bool) -> diacraft_engine::Result<()> {
        if self.document_stencil_shown() == shown {
            return Ok(());
        }
        self.execute("document_stencil.set", &json!({"on": shown}))?;
        self.ui.stencils.forget_list();
        // Showing it opens it: its masters are on view.
        if shown {
            self.ui.stencils.current = Some(DOCUMENT_STENCIL.to_owned());
        } else if self.ui.stencils.current.as_deref() == Some(DOCUMENT_STENCIL) {
            self.ui.stencils.current = None;
        }
        Ok(())
    }

    /// What the list of stencils is read for beside the stencils open: while the drawing's masters are in it, the drawing and its last change.
    pub(super) fn document_stencil_key(&self) -> Option<String> {
        self.document_stencil_shown().then(|| [DOCUMENT_STENCIL, &self.ui.generation.to_string(), &self.session.revision().to_string()].join(" "))
    }

    /// The params of `stencil.list` for a list read now: those of the page, with the drawing's masters when they are shown, whose pictures are then read again.
    pub(super) fn listing_params(&mut self, of_page: &Value) -> Value {
        let mut params = of_page.clone();
        if self.document_stencil_shown()
            && let Some(map) = params.as_object_mut()
        {
            map.insert("document".to_owned(), json!(true));
            let own = format!("{DOCUMENT_STENCIL}\u{1}");
            self.ui.stencils.figures.retain(|key| !key.starts_with(&own));
            self.ui.stencils.icons.retain(|key| !key.starts_with(&own));
        }
        params
    }

    /// The units the window lists its masters for: those of the drawing's page on view, and while a master's window is in front those of the drawing's first page where it has no such page.
    pub(super) fn units_listed(&self, page: Option<u32>) -> Units {
        self.session.drawing_document().map_or(Units::Us, |doc| {
            let page = page.filter(|page| doc.page(*page).is_some()).or_else(|| doc.pages.iter().next().map(|page| page.id));
            page.map_or_else(|| Units::of_drawing(Some(doc)), |page| Units::of_page(doc, page))
        })
    }

    /// The figure of a master of the drawing: its shape, dropped on a copy of the drawing.
    pub(super) fn document_figure(&mut self, master: &MasterInfo) -> Option<Arc<Figure>> {
        let current = self.current_page()?;
        let doc = self.session.drawing_document()?;
        let page = if doc.page(current).is_some() { current } else { doc.pages.iter().next()?.id };
        let stencil = stencil_of(doc);
        let (copy, id) = drop_copy(doc, page, DropMaster::File { stencil: &stencil, key: &master.id }, FIGURE_AT, None)?;
        figure_of_shape(&copy, page, id).map(Arc::new)
    }
}
