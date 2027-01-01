use diacraft_doc::{Cell, CellAddr, Sheet};

use super::*;
use crate::PageSource;
use crate::ext::fingerprint::{name_fp, text_fp};
use crate::ext::tier3::Natives;
use crate::test_support::entries::Facts;

/// A sheet whose line colour is the expression `source`.
fn coloured(source: &str) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.set_cell(&CellAddr::direct("LineColor"), Cell::with_formula(source, None)).unwrap();
    sheet
}

/// The entry of a page with four shapes, `ID`s 11 to 14 with the ordinals 1 to 4, whose facts that only a whole shape tells are told for `told`.
fn entry(told: &[u32]) -> PageShapes {
    let mut page = PageShapes::new(PageSource::Page(0));
    for ordinal in 1..=4 {
        page.note(ordinal, ordinal + 10);
    }
    for id in told.iter().copied() {
        page.note_tier2(id);
        page.note_shape_colour_formulas(id, &coloured("RGB(1,2,3)"), |_| Ok::<(), ()>(())).unwrap();
        page.run_colour_rows.insert(id, Arc::from([(None, Some(id))]));
        page.stale.insert(id, Vec::new());
        page.stale_links.push((id, (Some(id), None)));
        page.note_face_words(id, (text_fp("face"), None));
        page.note_top_words(id);
        // One shape has its name alone, the next one more.
        page.note_natives(id, Natives { name: Some(name_fp(Some("n"))), text: (id % 2 == 0).then(|| text_fp("words")), ..Natives::default() });
        page.marked_groups.insert(id - 10);
    }
    page
}

fn facts(page: &PageShapes) -> (Facts, std::collections::BTreeMap<u32, Facts>) {
    page.facts()
}

/// The entry of a read that skipped some shapes says, with the held entry, what the entry of the read that skipped none says.
#[test]
fn an_entry_with_skipped_shapes_is_completed_by_the_held_one() {
    let whole = entry(&[11, 12, 13, 14]);
    for skipped in [vec![], vec![11], vec![12, 13], vec![11, 12, 13, 14]] {
        let read: Vec<u32> = (11..=14).filter(|id| !skipped.contains(id)).collect();
        let completed = entry(&read).with_skipped_from(&whole, &skipped.iter().copied().collect());
        assert_eq!(facts(&completed), facts(&whole), "{skipped:?}");
        assert_eq!(completed.stale_links(), whole.stale_links(), "{skipped:?}: in document order");
    }
}

/// What the held entry says of a shape that the read built is not taken: the file may say another thing of it now.
#[test]
fn what_the_read_says_of_a_shape_itself_stands() {
    let (whole, read) = (entry(&[11, 12]), entry(&[]));
    let completed = read.with_skipped_from(&whole, &HashSet::from([12]));
    assert!(!completed.has_tier2(11) && completed.has_tier2(12));
    assert_eq!((completed.natives(11), completed.natives(12)), (None, whole.natives(12)));
    let mut told_otherwise = entry(&[]);
    told_otherwise.note_face_words(12, (text_fp("other"), None));
    let completed = told_otherwise.with_skipped_from(&whole, &HashSet::from([12]));
    assert_eq!(completed.face_words(12), Some((text_fp("other"), None)), "the read's own word");
}
