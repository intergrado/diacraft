//! The rows of the page itself, which the Shape Data window lists with nothing selected: the same editors, prompts and refusals as a shape's,
//! asked for and written without an `id`. A row's shape is therefore one that may be left out.

use diacraft_engine::Result;
use egui::Ui;
use serde_json::{Map, Value};

use crate::app::DiacraftApp;
use crate::window::theme::Tokens;

impl DiacraftApp {
    /// The body with nothing selected: the rows of the page on view.
    pub(super) fn page_rows_body(&mut self, ui: &mut Ui, t: &Tokens) {
        match self.current_page() {
            Some(page) => self.data_fields(ui, t, page, &[], false),
            None => self.data_menu_area(ui, false),
        }
    }

    /// Writes one row of shape data of the shapes `ids`, or with none of the page: one `shapedata.set`, one undo step.
    pub(crate) fn set_data_row(&mut self, page: u32, ids: &[u32], row: &str, value: &str) -> Result<Value> {
        let mut params = sheet_params(page, ids);
        params.insert("row".to_owned(), row.into());
        params.insert("value".to_owned(), value.into());
        self.execute("shapedata.set", &Value::Object(params))
    }
}

/// The parameters that name whose rows: a shape's, those of several shapes, or with none the page's own.
pub(super) fn sheet_params(page: u32, ids: &[u32]) -> Map<String, Value> {
    let mut params = Map::new();
    params.insert("page".to_owned(), page.into());
    match ids {
        [] => {}
        [only] => {
            params.insert("id".to_owned(), (*only).into());
        }
        several => {
            params.insert("ids".to_owned(), several.into());
        }
    }
    params
}
