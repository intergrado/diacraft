//! The captions of the engine's item types, places and operators that the dialogs of the data graphics show, and the names of the styles of an item, of their settings and of the choices
//! of those, written here so that the list of translated words has them. A test holds them equal to the engine's.

use diacraft_i18n::{context_text, n_, nc_, text};

const CAPTIONS: [&str; 29] = [
    n_!("Text"),
    n_!("Data Bar"),
    n_!("Icon Set"),
    n_!("Color by Value"),
    n_!("Far Left"),
    n_!("Left Edge"),
    n_!("Left"),
    n_!("Center"),
    n_!("Right"),
    n_!("Right Edge"),
    n_!("Far Right"),
    n_!("Below Shape"),
    n_!("Bottom Edge"),
    n_!("Bottom"),
    n_!("Middle"),
    n_!("Top"),
    n_!("Top Edge"),
    n_!("Above Shape"),
    n_!("[Not Used]"),
    n_!("equals"),
    n_!("does not equal"),
    n_!("greater than"),
    n_!("greater than or equal to"),
    n_!("less than"),
    n_!("less than or equal to"),
    n_!("between"),
    n_!("not between"),
    n_!("contains"),
    n_!("does not contain"),
];

/// The value of a label that shows the name of its field.
const FIELD_NAME: &str = nc_!("data.graphic", "[Default]");

/// The value of a field that a data bar of several values leaves out.
const NO_FIELD: &str = nc_!("data.graphic", "[Not used]");

/// The names of the styles, the settings and their choices. The names of DiaCraft's own designs, such as Sail Tag, stay as they are.
const ITEM_WORDS: [&str; 100] = [
    nc_!("data.graphic", "Bubble callout"),
    nc_!("data.graphic", "Circle callout"),
    nc_!("data.graphic", "Currency callout"),
    nc_!("data.graphic", "Date callout"),
    nc_!("data.graphic", "Dollar callout"),
    nc_!("data.graphic", "Email callout"),
    nc_!("data.graphic", "Euro callout"),
    nc_!("data.graphic", "Heading 1"),
    nc_!("data.graphic", "Heading 2"),
    nc_!("data.graphic", "Heading 3"),
    nc_!("data.graphic", "Icon callout 1"),
    nc_!("data.graphic", "Icon callout 2"),
    nc_!("data.graphic", "Icon callout 3"),
    nc_!("data.graphic", "Icon callout 4"),
    nc_!("data.graphic", "Location callout"),
    nc_!("data.graphic", "Mobile callout"),
    nc_!("data.graphic", "Oval callout"),
    nc_!("data.graphic", "Phone callout"),
    nc_!("data.graphic", "Text callout"),
    nc_!("data.graphic", "Text callout 2"),
    nc_!("data.graphic", "Text callout 3"),
    nc_!("data.graphic", "Time callout"),
    nc_!("data.graphic", "Triangle callout"),
    nc_!("data.graphic", "Value label"),
    nc_!("data.graphic", "Data bar 1"),
    nc_!("data.graphic", "Data bar 2"),
    nc_!("data.graphic", "Data bar 3"),
    nc_!("data.graphic", "Data bar 4"),
    nc_!("data.graphic", "Multi-bar graph"),
    nc_!("data.graphic", "People rating"),
    nc_!("data.graphic", "Star rating"),
    nc_!("data.graphic", "Progress bar"),
    nc_!("data.graphic", "Progress circle"),
    nc_!("data.graphic", "Speedometer"),
    nc_!("data.graphic", "Thermometer"),
    nc_!("data.graphic", "Stacked bar 1"),
    nc_!("data.graphic", "Stacked bar 2"),
    nc_!("data.graphic", "Boxes"),
    nc_!("data.graphic", "Colored shapes"),
    nc_!("data.graphic", "Directions"),
    nc_!("data.graphic", "Faces"),
    nc_!("data.graphic", "Filled circles"),
    nc_!("data.graphic", "Flags"),
    nc_!("data.graphic", "Icon set 1"),
    nc_!("data.graphic", "Icon set 2"),
    nc_!("data.graphic", "Icon set 3"),
    nc_!("data.graphic", "Icon set 4"),
    nc_!("data.graphic", "Lights"),
    nc_!("data.graphic", "Ratings"),
    nc_!("data.graphic", "Status icons"),
    nc_!("data.graphic", "Traffic signal 1"),
    nc_!("data.graphic", "Traffic signal 2"),
    nc_!("data.graphic", "Traffic signal 3"),
    nc_!("data.graphic", "Trend arrows 1"),
    nc_!("data.graphic", "Trend arrows 2"),
    nc_!("data.graphic", "Callout Offset"),
    nc_!("data.graphic", "Callout Width"),
    nc_!("data.graphic", "Callout Height"),
    nc_!("data.graphic", "Minimum Value"),
    nc_!("data.graphic", "Maximum Value"),
    nc_!("data.graphic", "Value Format"),
    nc_!("data.graphic", "Value Font Size"),
    nc_!("data.graphic", "Value Position"),
    nc_!("data.graphic", "Value Length"),
    nc_!("data.graphic", "Show Value"),
    nc_!("data.graphic", "Label"),
    nc_!("data.graphic", "Label 1"),
    nc_!("data.graphic", "Label 2"),
    nc_!("data.graphic", "Label 3"),
    nc_!("data.graphic", "Label 4"),
    nc_!("data.graphic", "Label 5"),
    nc_!("data.graphic", "Label Font Size"),
    nc_!("data.graphic", "Label Position"),
    nc_!("data.graphic", "Border Type"),
    nc_!("data.graphic", "Fill Type"),
    nc_!("data.graphic", "Horizontal Offset"),
    nc_!("data.graphic", "Vertical Offset"),
    nc_!("data.graphic", "Field 2"),
    nc_!("data.graphic", "Field 3"),
    nc_!("data.graphic", "Field 4"),
    nc_!("data.graphic", "Field 5"),
    nc_!("data.graphic", "Not Shown"),
    nc_!("data.graphic", "Left"),
    nc_!("data.graphic", "Right"),
    nc_!("data.graphic", "Top"),
    nc_!("data.graphic", "Bottom"),
    nc_!("data.graphic", "Interior"),
    nc_!("data.graphic", "Up"),
    nc_!("data.graphic", "Down"),
    nc_!("data.graphic", "Left of Value"),
    nc_!("data.graphic", "Right of Value"),
    nc_!("data.graphic", "Above Value"),
    nc_!("data.graphic", "Below Value"),
    nc_!("data.graphic", "None"),
    nc_!("data.graphic", "Outline"),
    nc_!("data.graphic", "Filled"),
    nc_!("data.graphic", "Yes"),
    nc_!("data.graphic", "No"),
    FIELD_NAME,
    NO_FIELD,
];

/// The engine's caption as the window shows it: the catalog's row for it, else the caption as it is.
pub(crate) fn shown_caption(caption: &str) -> &str {
    CAPTIONS.iter().find(|known| **known == caption).map_or(caption, |known| text(known))
}

/// The name of a style, of a setting of it or of a choice of a setting as the window shows it. The drawing and the commands keep the English word.
pub(crate) fn item_word(word: &str) -> &str {
    if ITEM_WORDS.contains(&word) { context_text("data.graphic", word) } else { word }
}

/// What the Details list shows for a value that a person types or a field: the words for a label that takes its field's name and for no field, and anything else as it is.
pub(crate) fn shown_value(value: &str) -> &str {
    if value == FIELD_NAME || value == NO_FIELD { item_word(value) } else { value }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/data/graphic_captions/tests.rs"]
mod tests;
