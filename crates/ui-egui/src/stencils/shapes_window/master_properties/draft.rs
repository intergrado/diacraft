//! What the dialog New Master / Master Properties holds while it is open.

use serde_json::{Map, Value, json};

/// The choice a list shows where a file holds 0 or nothing: Normal of the icon sizes.
const NORMAL: u32 = 1;
/// The same of the places of the name: Center.
const CENTER: u32 = 2;

/// The dialog while it is open.
#[derive(Clone, Debug)]
pub(crate) struct MasterDialog {
    /// The stencil of the master, as the commands name it.
    pub stencil: String,
    /// The master it changes; `None` for New Master.
    pub master: Option<String>,
    /// What the dialog showed when it opened.
    was: Fields,
    /// What it shows now.
    pub now: Fields,
    /// What the engine said when OK was refused.
    pub error: Option<String>,
    /// Whether it has not been drawn yet: the Name box then takes the keyboard.
    pub fresh: bool,
}

/// The fields of the dialog, as the engine counts them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Fields {
    pub name: String,
    pub prompt: String,
    pub keywords: String,
    /// 1 to 4: normal, tall, wide and double.
    pub icon_size: u32,
    /// 1 to 3: left, centre and right.
    pub align: u32,
    pub match_by_name: bool,
}

impl MasterDialog {
    /// The dialog of a master `master` of `stencil` that holds `held`, or of New Master where there is none.
    pub(super) fn new(stencil: &str, master: Option<String>, mut held: Fields) -> MasterDialog {
        if held.icon_size == 0 {
            held.icon_size = NORMAL;
        }
        if held.align == 0 {
            held.align = CENTER;
        }
        MasterDialog { stencil: stencil.to_owned(), master, was: held.clone(), now: held, error: None, fresh: true }
    }

    /// The parameters of what differs from what the dialog showed when it opened. An empty name is no name.
    pub(super) fn changed(&self) -> Map<String, Value> {
        let (was, now) = (&self.was, &self.now);
        let name = now.name.trim();
        let mut out = Map::new();
        if !name.is_empty() && name != was.name {
            out.insert("name".to_owned(), json!(name));
        }
        if now.prompt != was.prompt {
            out.insert("prompt".to_owned(), json!(now.prompt));
        }
        if now.keywords != was.keywords {
            out.insert("keywords".to_owned(), json!(now.keywords));
        }
        if now.icon_size != was.icon_size {
            out.insert("icon_size".to_owned(), json!(now.icon_size));
        }
        if now.align != was.align {
            out.insert("align_name".to_owned(), json!(now.align));
        }
        if now.match_by_name != was.match_by_name {
            out.insert("match_by_name".to_owned(), json!(now.match_by_name));
        }
        out
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/stencils/shapes_window/master_properties/draft/tests.rs"]
mod tests;
