use std::collections::HashMap;

use super::*;
use crate::PageSource;
use crate::ext::fingerprint::name_fp;
use crate::ext::tier3::{MarkupCell, Natives};
use crate::index::FileRoute;
use crate::members::given::GivenName;

/// The weight of `entry`.
fn of(entry: &PageShapes) -> u64 {
    let mut weight = Weight::default();
    entry.weigh(&mut weight);
    weight.bytes()
}

/// An entry of a page to which `change` was done.
fn entry(change: impl FnOnce(&mut PageShapes)) -> PageShapes {
    let mut page = PageShapes::new(PageSource::Page(0));
    change(&mut page);
    page
}

/// Each list and map of an entry weighs at least what stands in it.
#[test]
fn each_list_of_an_entry_is_weighed() {
    let ids = || 0..1_000u32;
    let cells = || ["LineColor", "FillForegnd"].map(|name| (name.to_owned(), MarkupCell::alone(name_fp(Some(name))))).into_iter().collect();
    let route = || FileRoute { corners: vec![(0.0, 1.0); 40], jumps: vec![(0.5, 0.5); 2] };
    let name = |id: u32| GivenName { drawn: Arc::from(format!("Group {id}")), given: Arc::from(format!("The group {id}")) };
    let empty = of(&entry(|_| {}));
    let entries: [(&str, u64, PageShapes); 10] = [
        ("the ordinals", 8, entry(|page| ids().for_each(|id| page.note(id, id)))),
        ("the groups", 4, entry(|page| ids().for_each(|id| page.note_group(id)))),
        ("the shapes with data", 4, entry(|page| ids().for_each(|id| page.note_tier2(id)))),
        ("the elements kept", 4, entry(|page| ids().for_each(|id| page.note_marker(id)))),
        ("the words at the top", 4, entry(|page| ids().for_each(|id| page.note_top_words(id)))),
        ("the faces", 8, entry(|page| ids().for_each(|id| page.note_face(id, 0)))),
        ("the names", 12, entry(|page| ids().for_each(|id| page.note_natives(id, Natives { name: Some(name_fp(None)), ..Natives::default() })))),
        ("the cells", 2 * 32 + 20, entry(|page| ids().for_each(|id| page.note_natives(id, Natives { cells: cells(), ..Natives::default() })))),
        ("the names given", 36 + 27, entry(|_| {}).with_given(ids().map(|id| (id, name(id))).collect())),
        ("the routes", 42 * 16, entry(|_| {}).with_kept_routes(ids().map(|id| (id, route())).collect::<HashMap<_, _>>())),
    ];
    for (what, each, entry) in &entries {
        let more = of(entry) - empty;
        assert!((1_000 * each..=1_000 * (4 * each + 600)).contains(&more), "{what}: {more} for {each} each");
    }
}

/// A shape that a group leaves to its master is given to be weighed as a shape, once the entry holds it.
#[test]
fn the_shapes_of_the_entry_alone_are_given() {
    let mut page = entry(|page| page.leave_to_master(1, 2));
    assert_eq!(page.shapes_beside().count(), 0);
    let shape = Arc::new(Shape { id: 2, ..Shape::default() });
    page.hold_left_to_master(&mut HashMap::from([(2, Some(Arc::clone(&shape)))]));
    assert!(page.shapes_beside().all(|held| Arc::ptr_eq(held, &shape)));
    assert_eq!(page.shapes_beside().count(), 1);
}
