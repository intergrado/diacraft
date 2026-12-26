//! What `TEXTWIDTH` and `TEXTHEIGHT` read of the sheet that holds the text, and its text does not name.

use diacraft_doc::{SectionKey, text_wrap};

use super::{KeyCell, any_of, direct_place, place_of};

/// The formats of the runs, the tab stops, the margins and the row that keeps the words whole (`functions/measure.rs`).
pub(super) fn text_reads() -> Vec<KeyCell> {
    let mut reads: Vec<KeyCell> = ["Character", "Paragraph", "Tabs"].into_iter().map(|s| any_of(&SectionKey::new(s, None))).collect();
    reads.extend(
        ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin", "VerticalAlign", "TextDirection", "DefaultTabStop"].into_iter().map(direct_place),
    );
    reads.push(place_of(text_wrap::cell()));
    reads
}
