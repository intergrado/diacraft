use super::*;
use crate::cmd::{command_specs, param_keys};

/// A buffer that holds the short form of the longest params text there is.
const ROOM: usize = 1 << 16;

/// The short form of `doc`, made by the function that the browser version's constants are made by.
fn short_of(doc: &str) -> String {
    assert!(short_len(doc) <= ROOM, "a text of {} bytes does not fit", doc.len());
    ParamsBytes::<ROOM>::of(doc).as_str().to_owned()
}

/// Whether each parameter may be left out, as the descriptions of `doc` say.
fn left_out_of(doc: &str) -> Vec<bool> {
    doc.split(';').map(|entry| may_be_left_out(entry.split_once(':').map_or("", |(_, description)| description))).collect()
}

#[test]
fn a_text_that_takes_nothing_stays_none() {
    assert_eq!(short_params!("none"), "none");
}

#[test]
fn a_parameter_keeps_its_name_and_a_mark_for_whether_it_may_be_left_out() {
    assert_eq!(short_params!("id: whole number, the shape"), "id:x");
    assert_eq!(short_params!("page: whole number, optional, the id of the page"), "page:?");
    assert_eq!(short_params!("on: true or false, and Without It the box is toggled"), "on:?");
}

#[test]
fn many_parameters_keep_their_order_and_lose_white_space_around_the_names() {
    let short = short_params!("  ids : array of whole numbers;\n\t address: text, the link ;\r\n description\n: text, optional");
    assert_eq!(short, "ids:x;address:x;description:?");
}

#[test]
fn a_colon_inside_a_description_is_part_of_the_description() {
    assert_eq!(short_params!("time: text such as 12:30; id: whole number"), "time:x;id:x");
}

#[test]
fn a_text_made_of_parts_while_compiling_is_shortened_as_one_text() {
    assert_eq!(short_params!(concat!("id: whole ", "number; name: text")), "id:x;name:x");
}

#[test]
fn the_mark_of_the_short_form_says_that_a_parameter_may_be_left_out() {
    assert!(may_be_left_out("?"));
    assert!(may_be_left_out(" ? "));
    assert!(!may_be_left_out("x"));
    assert!(!may_be_left_out("which one? the first"));
}

#[test]
fn the_short_form_of_a_text_that_no_reader_takes_is_one_that_no_reader_takes() {
    for doc in ["", "id", "id: ", "id: a; ", "id: a;;page: b", "Id: a", "id: a; id: b", "nonsense; id: a"] {
        assert!(param_keys(doc).is_err(), "{doc:?} is refused");
        assert!(param_keys(&short_of(doc)).is_err(), "the short form of {doc:?}, {:?}, is refused", short_of(doc));
    }
}

#[test]
fn the_short_form_of_every_engine_command_names_the_same_parameters() {
    for spec in command_specs() {
        let short = short_of(spec.params);
        let whole = param_keys(spec.params).unwrap_or_else(|e| panic!("{}: {e}", spec.id));
        let held = param_keys(&short).unwrap_or_else(|e| panic!("{}: {short:?}: {e}", spec.id));
        assert_eq!(held, whole, "{}", spec.id);
        assert_eq!(left_out_of(&short), left_out_of(spec.params), "{}: what may be left out", spec.id);
        assert!(short.len() <= spec.params.len(), "{}: the short form is longer", spec.id);
        if short != "none" {
            assert!(short.split(';').all(|entry| matches!(entry.split_once(':'), Some((_, "x" | "?")))), "{}: {short:?}", spec.id);
        }
    }
}

#[test]
fn texts_added_one_after_another_keep_each_its_short_form() {
    let mut held = ParamsBytes::<64>::EMPTY;
    held.push_doc("id: whole number; page: whole number, optional");
    held.push_doc("none");
    held.push_doc("name: text");
    assert_eq!(held.as_str(), "id:x;page:?nonename:x");
}

#[test]
fn a_buffer_too_small_for_its_text_holds_nothing() {
    assert_eq!(ParamsBytes::<3>::of("id: whole number").as_str(), "");
    assert_eq!(short_len("id: whole number"), 4);
}
