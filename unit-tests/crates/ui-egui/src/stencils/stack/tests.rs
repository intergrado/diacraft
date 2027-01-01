use super::*;
use crate::stencils::{Home, MasterInfo};

fn stencil(id: &str, kind: Kind) -> StencilInfo {
    StencilInfo {
        id: id.into(),
        name: id.into(),
        builtin: true,
        category: None,
        folders: Vec::new(),
        also: Vec::new(),
        masters: Vec::new(),
        patterns: Vec::new(),
        kind,
        quick: 0,
        customized: false,
        editable: false,
        unsaved: false,
    }
}

fn master(id: &str, home: &str) -> MasterInfo {
    MasterInfo {
        id: id.into(),
        name: id.into(),
        width: 1.0,
        height: 1.0,
        one_d: false,
        autoconnect: true,
        part: false,
        report: false,
        stencil: None,
        member_of: None,
        icon: false,
        home: Some(Home { id: home.into(), name: home.into() }),
        ends: None,
        prompt: None,
        pattern: None,
    }
}

fn ids(list: &[StencilInfo]) -> Vec<&str> {
    list.iter().map(|s| s.id.as_str()).collect()
}

#[test]
fn the_order_the_person_made_holds_and_a_new_stencil_goes_after_it() {
    let mut quick = stencil("quick", Kind::Quick);
    quick.masters = vec![master("a1", "a"), master("b1", "b"), master("b2", "b"), master("c1", "c")];
    let mut list = vec![stencil("a", Kind::Normal), stencil("b", Kind::Normal), stencil("c", Kind::Normal), quick];
    assert_eq!(movable(&list), ["a", "b", "c"]);
    put_in_order(&mut list, &[]);
    assert_eq!(ids(&list), ["a", "b", "c", "quick"], "no order made is the engine's");
    put_in_order(&mut list, &["c".to_owned(), "a".to_owned(), "gone".to_owned()]);
    assert_eq!(ids(&list), ["c", "a", "b", "quick"], "b, not named, comes after");
    let gathered: Vec<&str> = list[3].masters.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(gathered, ["c1", "a1", "b1", "b2"], "the groups in the stencils' order, each in its own");
    let shown: Vec<&str> = rows(&list).map(|s| s.id.as_str()).collect();
    assert_eq!(shown, ["quick", "c", "a", "b"], "Quick Shapes first");
}

#[test]
fn the_search_results_have_no_title_row() {
    let list = vec![stencil("a", Kind::Normal), stencil("search", Kind::Search), stencil("quick", Kind::Quick), stencil("b", Kind::Normal)];
    let shown: Vec<&str> = rows(&list).map(|s| s.id.as_str()).collect();
    assert_eq!(shown, ["quick", "a", "b"], "the results are no row, wherever the list holds them");
}

#[test]
fn the_search_results_keep_the_engines_order_whatever_order_the_person_gave_the_stencils() {
    let mut found = stencil("search", Kind::Search);
    found.masters = vec![master("a1", "a"), master("b1", "b"), master("c1", "c")];
    let mut list = vec![stencil("a", Kind::Normal), stencil("b", Kind::Normal), stencil("c", Kind::Normal), found];
    put_in_order(&mut list, &["c".to_owned(), "a".to_owned(), "b".to_owned()]);
    assert_eq!(ids(&list), ["c", "a", "b", "search"]);
    let results: Vec<&str> = list[3].masters.iter().map(|m| m.id.as_str()).collect();
    assert_eq!(results, ["a1", "b1", "c1"], "by name, not by the title list");
}

#[test]
fn a_stencil_is_moved_to_a_place_and_no_further_than_the_end() {
    let order: Vec<String> = ["a", "b", "c"].iter().map(|s| (*s).to_owned()).collect();
    assert_eq!(moved(&order, "c", 0).unwrap(), ["c", "a", "b"]);
    assert_eq!(moved(&order, "a", 1).unwrap(), ["b", "a", "c"]);
    assert_eq!(moved(&order, "a", usize::MAX).unwrap(), ["b", "c", "a"]);
    assert_eq!(moved(&order, "z", 0), None);
}
