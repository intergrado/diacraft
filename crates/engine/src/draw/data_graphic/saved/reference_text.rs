//! The text of a `visDGColorItem` row in the reference's form.

use crate::draw::data_graphic::colour_text;
use crate::draw::data_graphic::definition::{ColoringMethod, Item};
use crate::draw::data_graphic::host::FieldKind;

/// The text of the `visDGColorItem` row of a Color by Value item: the reference's form for either method on a text field or a number field, the character it kept where the
/// item stays on its field and method. **The character is the field's kind** (`A` for a text field, `0` for a number field), in both methods; where no shape holds the field the method
/// says (`A` for unique values, `0` for ranges). `None` for any other item (the range method on a field of another type, and one the text cannot hold), which DiaCraft's own rows hold.
pub(super) fn reference_text(item: &Item, kept: Option<char>, kind: FieldKind) -> Option<String> {
    let character = match (kept, item.coloring, kind) {
        (Some(character), ..) => character,
        (None, ColoringMethod::Range, FieldKind::Other) => return None,
        (None, _, FieldKind::Number) => colour_text::NUMBER_FIELD,
        (None, ColoringMethod::Unique, _) => colour_text::TEXT_FIELD,
        (None, ColoringMethod::Range, _) => colour_text::NUMBER_FIELD,
    };
    colour_text::write(item, character)
}
