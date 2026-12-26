//! The Design tab's Hand-Drawn button: whether the drawing is drawn as if by hand, which the button shows as pressed and the two
//! rows of its menu mark, and what a press of the button sends. It is the root style's `SketchEnabled`, read once for each revision of the drawing and never from the
//! shapes.

use diacraft_engine::doc::Document;
use serde_json::{Value, json};

use crate::app::DiacraftApp;
use crate::ribbon::spec::{Ctl, Press};

/// The root style, which every chain of styles ends on.
const ROOT_STYLE: u32 = 0;

/// What the window remembers of the switch: the drawing's generation and revision it was read for, and whether it was on.
pub(crate) type SketchView = Option<((u64, u64), bool)>;

impl DiacraftApp {
    /// Reads the switch if the drawing has changed since it was read. Called before the ribbon is drawn.
    pub(crate) fn refresh_sketch_view(&mut self) {
        let key = (self.ui.generation, self.session.revision());
        if self.ui.sketch.is_some_and(|(known, _)| known == key) {
            return;
        }
        let on = self.session.document().is_some_and(drawn_by_hand);
        self.ui.sketch = Some((key, on));
    }

    /// Whether the drawing on view is drawn as if by hand, as the last frame read it.
    pub(crate) fn sketch_on(&self) -> bool {
        self.ui.sketch.is_some_and(|(_, on)| on)
    }

    /// Whether `item` is the row of the menu that holds now, Sketch All Pages or No Sketch: the row of `document.sketch` whose `on` the drawing is in. With no drawing
    /// open neither holds. The button itself is a toggle (`Press::Sketch`), not a row.
    pub(crate) fn sketch_row_is_current(&self, item: &Ctl) -> bool {
        if item.command != Some("document.sketch") || item.press != Press::None || self.session.document().is_none() {
            return false;
        }
        serde_json::from_str::<Value>(item.args).is_ok_and(|args| args["on"].as_bool() == Some(self.sketch_on()))
    }

    /// What a press of the button sends `document.sketch`: the state the drawing is not in.
    pub(crate) fn sketch_toggle_params(&mut self) -> Value {
        self.refresh_sketch_view();
        json!({"on": !self.sketch_on()})
    }
}

/// Whether the root style's `SketchEnabled` is on, as the renderer reads a yes or no cell (any number but 0).
fn drawn_by_hand(doc: &Document) -> bool {
    let cell = doc.style(ROOT_STYLE).and_then(|style| style.sheet.cell("SketchEnabled"));
    cell.and_then(|cell| cell.value.as_ref()).and_then(|value| value.number()).is_some_and(|n| n != 0.0)
}
