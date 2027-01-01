//! The largest page of the drawing of a VSDX file: whether such a file takes it, for as long as it does the guard asks nothing else of the drawing.

use super::judgements::Judgements;
use super::{Judged, Room, Work};
use diacraft_sheetxml::model::SaveFigures;

/// What the guard knows of the largest page of the drawing of a VSDX file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LargestPage {
    /// A file has it: at the most these XML items and bytes. Nothing else is asked of the drawing.
    Within(u64, u64),
    /// No file has it, so the drawing is judged as the one of a `.diacraft` file. The XML items and bytes are what its figures as that file said of it when it was last judged.
    TooLarge(u64, u64),
}

/// The figures of the drawing an edit of the drawing of a VSDX file made, and what is known of its largest page. The page moves by what the edit added, which is never under what it is. The
/// drawing is measured whole for its first edit and before a page is said to be too large. **The figures say no less of a page than a save writes of it**: they count every sheet and section in
/// every shape that holds it, where [`save_figures`](diacraft_sheetxml::model::save_figures) count a shared one once, and allow for all that the writer may give
/// ([`diacraft_vsdx::allowance`]). That is more than most pages have, so
/// past them the pages are made as the writer makes them, and what they have is kept for the edits after. Those of a drawing whose page was too large before are not made again
/// unless its own figures say less than they did when it was last judged. **A shape too large for one tree is no shape of a file, whatever the page has**: the figures are asked for the largest one
/// too, which has no more items than its page, and the writer, which makes the pages, refuses it.
pub(super) fn largest_page(room: Room, memory: &Judgements, edit: &Judged<'_>, work: &mut Work) -> (SaveFigures, LargestPage) {
    let within = |shape: u64, items: u64, bytes: u64| {
        let fits = shape.min(items) <= room.vsdx_shape && items <= room.vsdx_page.0 && bytes <= room.vsdx_page.1;
        fits.then_some(LargestPage::Within(items, bytes))
    };
    let was = memory.page(edit.before);
    if let (Some(base), Some(LargestPage::Within(items, bytes))) = (memory.figures(edit.before), was) {
        let growth = edit.growth_in_a_file();
        let after = base.after(&growth);
        if let Some(page) = within(after.child_items, items.saturating_add(growth.items), bytes.saturating_add(growth.bytes)) {
            return (after, page);
        }
    }
    // A page that was too large stays so for a drawing whose own figures say no less, which are the ones it is judged by then: no other walk is made.
    if let Some(LargestPage::TooLarge(items_were, bytes_were)) = was {
        let own = edit.figures(work);
        if own.part_items >= items_were && own.part_bytes >= bytes_were {
            return (own, LargestPage::TooLarge(own.part_items, own.part_bytes));
        }
    }
    let figures = edit.figures_in_a_file(work);
    if let Some(page) = within(figures.child_items, figures.part_items, figures.part_bytes) {
        return (figures, page);
    }
    work.made = work.made.saturating_add(1);
    // (Such a drawing is saved into its file, which adds the cells for other programs to the edited shapes alone.)
    if let Some(page) = diacraft_vsdx::largest_part(edit.next, None).and_then(|(items, bytes)| within(0, items, bytes)) {
        return (figures, page);
    }
    let own = edit.figures(work);
    (own, LargestPage::TooLarge(own.part_items, own.part_bytes))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/session/saveable/vsdx_page/tests.rs"]
mod tests;
