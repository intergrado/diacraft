//! What the boxes of Protect Document hold: Styles, Shapes, Backgrounds and Master shapes in the drawing's settings, Preview in the document sheet's `LockPreview`.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Value};

use super::settings;

/// The cell of the document sheet that keeps the picture of the file as it is.
const LOCK_PREVIEW: &str = "LockPreview";

/// The settings' elements of the four boxes that the settings hold.
const STYLES: &str = "ProtectStyles";
const SHAPES: &str = "ProtectShapes";
const BACKGROUNDS: &str = "ProtectBkgnds";
const MASTERS: &str = "ProtectMasters";

/// The boxes of Protect Document, each on or off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DocumentProtection {
    pub styles: bool,
    pub shapes: bool,
    pub preview: bool,
    pub backgrounds: bool,
    pub masters: bool,
}

impl DocumentProtection {
    /// The boxes as the drawing holds them.
    pub fn of(doc: &Document) -> DocumentProtection {
        DocumentProtection {
            styles: settings::box_is_on(doc, STYLES),
            shapes: settings::box_is_on(doc, SHAPES),
            preview: preview_is_locked(doc),
            backgrounds: settings::box_is_on(doc, BACKGROUNDS),
            masters: settings::box_is_on(doc, MASTERS),
        }
    }

    /// Writes the boxes that differ from what the drawing holds, so that a box that is left as it was writes nothing.
    pub fn put(self, doc: &mut Document) {
        let now = DocumentProtection::of(doc);
        for (word, was, on) in [
            (STYLES, now.styles, self.styles),
            (SHAPES, now.shapes, self.shapes),
            (BACKGROUNDS, now.backgrounds, self.backgrounds),
            (MASTERS, now.masters, self.masters),
        ] {
            if was != on {
                settings::set_box(doc, word, on);
            }
        }
        if now.preview != self.preview {
            let value = Value::from_text(if self.preview { "1" } else { "0" });
            // The cell is a constant of the sheet, and a sheet that holds it takes its value.
            let _ = Arc::make_mut(&mut doc.sheet).set_cell(&CellAddr::direct(LOCK_PREVIEW), Cell::constant(value));
        }
    }

    /// Whether a box that the commands are judged for is on.
    pub(crate) fn guards(self) -> bool {
        self.styles || self.masters
    }

    /// The boxes that are on in both: a command that takes a box away, or puts one on, is not judged for it.
    pub(crate) fn both(self, other: DocumentProtection) -> DocumentProtection {
        DocumentProtection {
            styles: self.styles && other.styles,
            shapes: self.shapes && other.shapes,
            preview: self.preview && other.preview,
            backgrounds: self.backgrounds && other.backgrounds,
            masters: self.masters && other.masters,
        }
    }
}

/// Whether the drawing keeps the picture of its file: its document sheet's `LockPreview` holds a number that is not 0.
pub(crate) fn preview_is_locked(doc: &Document) -> bool {
    doc.sheet.cell(LOCK_PREVIEW).and_then(|cell| cell.value.as_ref()).and_then(Value::number).is_some_and(|n| n != 0.0 && n.is_finite())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/protect/document_protection/tests.rs"]
mod tests;
