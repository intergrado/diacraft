//! The shape search when nothing matches as typed: a word with one small typo.

use diacraft_testkit::package::{MasterSpec, shape};
use serde_json::{Value, json};

use super::{file_names, groups, master, stencil_with, under};
use crate::stencil::store::stencil_open::{Dir, box_cells, ids};
use crate::{blank_session, run};

fn search(s: &mut diacraft_engine::Session, text: &str) -> Value {
    run(s, "stencil.search", json!({ "text": text }))
}

/// The built-in shapes are found by a word with one small typo, a subject word of their stencil among them, and the answer says `near` and has the order of an exact one.
#[test]
fn v7_a_word_with_one_small_typo_finds_built_in_shapes() {
    let mut s = blank_session();
    let v = search(&mut s, "dimond");
    assert_eq!(v["near"], true, "{v}");
    assert!(under(&v, "basic").contains(&"Diamond".to_owned()), "{v}");
    let v = search(&mut s, "rectangel");
    assert!(under(&v, "basic").contains(&"Rectangle".to_owned()), "{v}");
    let typo = search(&mut s, "plumbng");
    let exact = search(&mut s, "plumbing");
    assert_eq!(groups(&typo), groups(&exact));
    assert_eq!(typo["matches"], exact["matches"]);
    assert_eq!((typo["near"].as_bool(), exact.get("near")), (Some(true), None));
}

/// A word of four letters, two letters short of a word or not shipped at all finds nothing, and no answer of nothing says `near`.
#[test]
fn a_word_that_is_too_short_or_two_letters_off_finds_nothing() {
    let mut s = blank_session();
    for text in ["plumbi", "rectang", "bild", "zzzz"] {
        let v = search(&mut s, text);
        assert_eq!(v["matches"], 0, "{text}: {v}");
        assert!(v.get("near").is_none(), "{text}: {v}");
    }
}

/// `plumb` is two letters or more short of `plumbing`, so no shape of Plumbing is found by it; one letter left out makes it the Plum of Fruit.
#[test]
fn a_word_short_of_one_word_is_near_another_that_is_one_edit_away() {
    let mut s = blank_session();
    let v = search(&mut s, "plumb");
    assert_eq!((&v["near"], &v["matches"]), (&json!(true), &json!(1)), "{v}");
    assert_eq!(under(&v, "crops-fruit"), ["Plum"], "{v}");
}

/// A shape that matches as typed hides every near one, and the name of a stencil is still not read.
#[test]
fn an_exact_match_hides_the_near_ones_and_a_stencils_name_is_not_read() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "v.vssx", vec![master(1, "Value Box", None, false), master(2, "Ball Valve", None, false)]);
    let v = search(&mut s, "valve");
    assert_eq!(file_names(&v), ["Ball Valve"], "no shape for the word `value`");
    assert!(v.get("near").is_none(), "{v}");
    stencil_with(&mut s, &dir, "Pumbling.vssx", vec![master(1, "Alpha", None, false), master(2, "Beta", None, false)]);
    let v = search(&mut s, "pumblng");
    assert_eq!(v["matches"], 0, "{v}");
}

/// All of the words and Any of the words work with a near word as they do without.
#[test]
fn all_and_any_of_the_words_count_a_near_word_as_found() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "p.vssx", vec![master(1, "Pump House", None, false), master(2, "Pump Hoist", None, false)]);
    let all = search(&mut s, "pump huose");
    assert_eq!(file_names(&all), ["Pump House"], "{all}");
    assert_eq!(all["near"], true);
    let any = run(&mut s, "stencil.search", json!({"text": "pump huose", "mode": "any"}));
    assert_eq!(file_names(&any), ["Pump Hoist", "Pump House"], "{any}");
    assert!(any.get("near").is_none(), "`pump` matches as it is: {any}");
}

#[test]
fn a_hidden_master_stays_hidden_from_a_near_word() {
    let dir = Dir::new();
    let mut s = blank_session();
    let hidden = MasterSpec::new(2, "Secret Diamond").attrs(&format!(r#"{} Hidden="1""#, ids(2, 3))).shapes(&shape(5, &box_cells(1.0, 1.0)));
    stencil_with(&mut s, &dir, "h.vssx", vec![master(1, "Open Diamond", None, false), hidden]);
    assert_eq!(file_names(&search(&mut s, "dimond")), ["Open Diamond"]);
}

/// The 500 places of a near answer go as those of an exact one: to the shapes found by their own words first, and then to those found by a stencil's subject words.
#[test]
fn the_places_of_a_full_near_answer_go_as_those_of_an_exact_one() {
    let dir = Dir::new();
    let mut s = blank_session();
    let last = stencil_with(&mut s, &dir, "zzz.vssx", vec![master(1, "Rain cloud", None, false), master(2, "Pet", Some("cloud"), false)]);
    let near = search(&mut s, "clouf");
    let exact = search(&mut s, "cloud");
    assert_eq!(near["near"], true, "{}", near["matches"]);
    assert_eq!(under(&near, &last), ["Pet", "Rain cloud"], "{}", near["matches"]);
    assert_eq!((near["matches"].as_u64(), near["listed"].as_u64()), (exact["matches"].as_u64(), Some(500)));
    assert_eq!(groups(&near), groups(&exact));
}

#[test]
fn a_shape_of_a_closed_bundled_stencil_is_found_with_a_typo() {
    let mut s = blank_session();
    let v = search(&mut s, "borrage");
    assert_eq!(v["near"], true, "{v}");
    assert!(under(&v, "crops-flowers").contains(&"Borage".to_owned()), "{v}");
}
