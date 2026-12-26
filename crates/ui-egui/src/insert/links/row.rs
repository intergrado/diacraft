//! One link of the draft: a row of the shape as it was (`name`), or one made in the dialog.

use std::path::Path;

use diacraft_i18n::{filled, n_, tl};

/// The extensions of the drawing files whose places a link can name (R24 (a)).
const DRAWINGS: [&str; 4] = ["vsdx", "vsd", "vdx", "diacraft"];

/// What the dialog says where Browse... beside the Sub-address opens no picker: the Address is no drawing file, or it is another drawing's.
const NOT_A_DRAWING: &str = n_!("Only places in a drawing can be browsed. Type the sub-address, or clear the address first.");
const ANOTHER_DRAWING: &str = n_!("Only places in this drawing can be browsed. Type the sub-address, or clear the address first.");

/// One link of the draft: a row of the shape as it was (`name`), or one made in the dialog.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Row {
    pub name: Option<String>,
    pub description: String,
    pub address: String,
    pub sub_address: String,
    /// The row's `ExtraInfo`: the zoom of a link of this drawing, or what a file put there.
    pub extra_info: String,
    /// The picker changed `extra_info`, so OK sends it. A row of the shape that it did not change keeps its own.
    pub extra_info_changed: bool,
    pub default: bool,
}

impl Row {
    pub(crate) fn made() -> Row {
        Row {
            name: None,
            description: String::new(),
            address: String::new(),
            sub_address: String::new(),
            extra_info: String::new(),
            extra_info_changed: false,
            default: false,
        }
    }

    /// What the list says of the row: its description, else where it goes, else its place in the list from 1 (`Hyperlink1`).
    pub(super) fn caption(&self, place: usize) -> String {
        let words = [&self.description, &self.address, &self.sub_address].into_iter().find(|t| !t.trim().is_empty());
        let numbered = |n: usize| filled(tl!("Hyperlink{n}"), &[("n", &n.to_string())]);
        let text = words.map_or_else(|| place.checked_add(1).map_or_else(|| tl!("Hyperlink").to_owned(), numbered), |t| t.trim().to_owned());
        if self.default { filled(tl!("{link}  (default)"), &[("link", &text)]) } else { text }
    }

    /// Whether the row says where it goes: a link with neither an address nor a sub-address is no link.
    pub(super) fn goes_somewhere(&self) -> bool {
        !self.address.trim().is_empty() || !self.sub_address.trim().is_empty()
    }

    /// The words that say why Browse... beside the Sub-address opens no picker, which knows this drawing's pages alone (R24 (a)). `None` where it opens: for an
    /// empty Address, one that is the row's zoom (it starts with `?`), and the file `drawing` of the drawing on view.
    pub(super) fn browse_refusal(&self, drawing: Option<&Path>) -> Option<&'static str> {
        let address = self.address.trim();
        if address.is_empty() || address.starts_with('?') {
            return None;
        }
        if !names_a_drawing(address) {
            return Some(NOT_A_DRAWING);
        }
        drawing.is_none_or(|drawing| !is_the_file(address, drawing)).then_some(ANOTHER_DRAWING)
    }
}

/// Whether an address is the path of a drawing file, and not a web, FTP or mail address.
fn names_a_drawing(address: &str) -> bool {
    if address.contains("://") || address.to_ascii_lowercase().starts_with("mailto:") {
        return false;
    }
    let extension = Path::new(address).extension().and_then(|e| e.to_str());
    extension.is_some_and(|e| DRAWINGS.iter().any(|drawing| e.eq_ignore_ascii_case(drawing)))
}

/// Whether the path `address`, read from the folder of `drawing` where it is relative, is `drawing`.
fn is_the_file(address: &str, drawing: &Path) -> bool {
    let named = Path::new(address);
    if named.is_absolute() { named == drawing } else { drawing.parent().is_some_and(|folder| folder.join(named) == drawing) }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/insert/links/row/tests.rs"]
mod tests;
