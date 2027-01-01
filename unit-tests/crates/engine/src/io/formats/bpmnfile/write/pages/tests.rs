//! The walk of the pages over plain values: each page has one place, whatever links the pages hold.

use diacraft_bpmn::MAX_SUB_PROCESS_DEPTH;

use super::{How, Place, Plan, Sheet, Tie};

/// A page with an element and with the ties `ties`, each the page it leads to and how, its first the element 0.
fn sheet(page: u32, ties: &[(u32, How)]) -> Sheet {
    let tie = |(element, (to, how)): (usize, &(u32, How))| Tie { element, to: *to, how: *how, level: 1 };
    let ties: Vec<Tie> = ties.iter().enumerate().map(tie).collect();
    Sheet { page, holds_element: true, tall: usize::from(ties.iter().any(|tie| tie.how != How::Reusable)), ties }
}

fn plan(sheets: &[Sheet]) -> Plan {
    Plan::of(sheets, |_| true)
}

fn inside(sheet: usize, element: usize, depth: usize) -> Place {
    Place::Inside { sheet, element, depth }
}

/// Overview's A and B lead to Pay, Pay's C to Check, and Check's D back to Pay.
#[test]
fn the_first_activity_that_leads_to_a_page_holds_it_and_no_page_stands_in_itself() {
    let decided = plan(&[sheet(1, &[(2, How::Embedded), (2, How::Embedded)]), sheet(2, &[(3, How::Embedded)]), sheet(3, &[(2, How::Embedded)])]);
    assert_eq!(decided.places, [Place::Own, inside(0, 0, 1), inside(1, 0, 2)]);
    assert_eq!(decided.lost, [(0, 1), (2, 0)]);
    assert_eq!(decided.deepest_first(), [2, 1, 0]);
    assert!(decided.not_chosen.is_empty());
}

#[test]
fn a_ring_of_three_pages_is_cut_where_it_closes() {
    let decided = plan(&[sheet(1, &[(2, How::Embedded)]), sheet(2, &[(3, How::Embedded)]), sheet(3, &[(1, How::Embedded)])]);
    assert_eq!(decided.places, [Place::Own, inside(0, 0, 1), inside(1, 0, 2)]);
    assert_eq!(decided.lost, [(2, 0)]);
}

#[test]
fn a_link_to_its_own_page_is_a_tie_that_the_file_cannot_say() {
    let decided = plan(&[sheet(7, &[(7, How::Embedded)])]);
    assert_eq!((decided.places.as_slice(), decided.lost.as_slice()), (&[Place::Own][..], &[(0, 0)][..]));
}

/// 40 pages, each leading to the next: the link that would make 33 sub-processes one in another is not followed, and the pages after it begin again. The sub-process that is on a page counts
/// too, so that a page 31 deep holds the last one.
#[test]
fn a_chain_of_pages_is_cut_at_the_most_sub_processes_that_a_file_holds() {
    let forward: Vec<Sheet> = (1..=40).map(|page| sheet(page, &[(page + 1, How::Embedded)])).collect();
    let mut sheets = forward.clone();
    sheets.last_mut().unwrap().ties.clear();
    let decided = plan(&sheets);
    let deepest = MAX_SUB_PROCESS_DEPTH - 1;
    assert_eq!(decided.places[deepest], inside(deepest - 1, 0, deepest));
    assert_eq!((decided.places[deepest + 1], decided.lost.as_slice()), (Place::Own, &[(deepest, 0)][..]));

    // The other way round the inner pages are tied first, and the outermost link is the one too many.
    let backward: Vec<Sheet> = (1..=40).map(|page| if page == 1 { sheet(1, &[]) } else { sheet(page, &[(page - 1, How::Embedded)]) }).collect();
    let decided = plan(&backward);
    let depths = decided.places.iter().filter_map(|place| if let Place::Inside { depth, .. } = place { Some(*depth) } else { None });
    assert_eq!(depths.max(), Some(MAX_SUB_PROCESS_DEPTH));
    assert_eq!(decided.lost.len(), 1);
}

/// A page that already holds 20 sub-processes one in another goes in no activity that is the 13th on its own page.
#[test]
fn the_sub_processes_on_the_pages_count_with_those_that_lead_to_a_page() {
    let mut outer = sheet(1, &[(2, How::Embedded)]);
    outer.ties[0].level = 12;
    outer.tall = 12;
    let mut inner = sheet(2, &[]);
    inner.tall = 20;
    assert_eq!(plan(&[outer.clone(), inner.clone()]).places[1], inside(0, 0, 1));
    outer.ties[0].level = 13;
    outer.tall = 13;
    assert_eq!(plan(&[outer, inner]).places[1], Place::Own);
}

#[test]
fn a_call_leads_to_a_page_of_its_own_and_not_to_one_that_a_sub_process_holds() {
    let decided = plan(&[sheet(1, &[(3, How::Reusable), (2, How::Reusable), (2, How::Embedded), (3, How::Expanded)]), sheet(2, &[]), sheet(3, &[])]);
    assert_eq!(decided.places, [Place::Own, inside(0, 2, 1), Place::Own]);
    assert_eq!((decided.led.get(&(0, 0)), decided.led.get(&(0, 2))), (Some(&2), Some(&1)));
    assert_eq!(decided.lost, [(0, 1), (0, 3)]);
}

#[test]
fn a_page_without_an_element_is_in_the_file_when_something_leads_to_it() {
    let blank = |page: u32| Sheet { page, ..Sheet::default() };
    let decided = plan(&[sheet(1, &[(2, How::Embedded), (3, How::Reusable), (4, How::Expanded)]), blank(2), blank(3), blank(4), blank(5)]);
    assert_eq!(decided.places, [Place::Own, inside(0, 0, 1), Place::Own, Place::Own, Place::LeftOut]);
}

/// Once a page, whatever leads to it. A background page can never be chosen.
#[test]
fn a_page_that_was_not_asked_for_is_told_once_and_a_background_page_is_a_tie_lost() {
    let sheets = [sheet(1, &[(8, How::Embedded), (8, How::Reusable), (9, How::Embedded), (8, How::Expanded)])];
    let decided = Plan::of(&sheets, |page| page != 9);
    assert_eq!(decided.not_chosen, [(8, 0, 0)]);
    assert_eq!(decided.lost, [(0, 2), (0, 3)]);
    assert!(decided.led.is_empty());
}

/// Every way in which each of four pages has at most two ties of any kind: each page has one place, no page is inside itself, and every tie is said once or lost.
#[test]
fn four_pages_with_any_links_have_one_place_each() {
    let kinds: Vec<Option<(u32, How)>> =
        std::iter::once(None).chain([How::Embedded, How::Reusable].into_iter().flat_map(|how| (1..=4).map(move |to| Some((to, how))))).collect();
    let count = kinds.len();
    for case in 0..count.pow(4) {
        let choice = |page: usize| kinds[case / count.pow(u32::try_from(page).unwrap()) % count];
        let sheets: Vec<Sheet> = (0..4).map(|page| sheet(u32::try_from(page + 1).unwrap(), choice(page).as_slice())).collect();
        let decided = plan(&sheets);
        assert_eq!(decided.places.len(), 4, "{sheets:?}");
        assert_eq!(decided.deepest_first().len(), 4, "{sheets:?}");
        let ties: usize = sheets.iter().map(|sheet| sheet.ties.len()).sum();
        assert_eq!(decided.led.len() + decided.lost.len(), ties, "{sheets:?}");
        for start in 0..4 {
            let mut at = start;
            let mut steps = 0;
            while let Place::Inside { sheet, .. } = decided.places[at] {
                (at, steps) = (sheet, steps + 1);
                assert!(steps < 4, "a page is inside itself: {sheets:?} {:?}", decided.places);
            }
        }
    }
}
