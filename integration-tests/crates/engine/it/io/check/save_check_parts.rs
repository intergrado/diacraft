//! **The check after a save reads a very large `.odg` in parts, and says of it what it says of a file that it reads whole.**
//!
//! Each check here is made both ways by the hook a test uses (`check::seams::with_parts_of`), which fails the test when the two do not say the same.

use diacraft_doc::Document;
use diacraft_engine::Session;
use diacraft_engine::check::{self, Class, Outcome};
use serde_json::json;

use crate::io::check::{save_check, save_check_leads, save_check_misses, save_check_odg_splice, save_check_text_beside};
use crate::io::formats::odgfile::{odg_connectors_without_path, odg_false_alarms};
use crate::run;
use crate::support::native_common::{Dir, PINNED};
use crate::support::odg_build::{Drawing, glued, id_of, rect_on};

/// Runs each of the tests named with every `.odg` that a save writes checked in parts of one shape as well.
macro_rules! in_parts_of_one_shape {
    ($($module:ident: $($test:ident)*;)*) => {
        $($(
            #[test]
            fn $test() {
                check::seams::with_parts_of(1, $module::$test);
            }
        )*)*
    };
}

in_parts_of_one_shape! {
    save_check_odg_splice:
        every_save_that_splices_into_the_odg_file_is_checked_once_and_names_nothing
        a_save_into_the_file_names_each_class_planted_in_what_it_read_back
        a_shape_or_a_page_the_splice_drops_is_named_on_the_card
        a_save_as_that_splices_names_a_loss_too
        the_dry_run_of_a_splice_says_what_the_save_then_says
        a_macro_project_left_out_by_choice_is_no_loss
        a_flat_file_saved_in_place_is_checked
        a_colour_of_fixed_numbers_that_the_file_holds_is_no_loss_on_any_odg_route
        a_colour_formula_that_reads_something_or_whose_colour_is_not_held_is_still_named_lost
        a_save_into_an_opened_odg_with_a_stencil_shape_names_nothing
        a_save_of_a_master_made_from_a_shape_of_the_file_names_nothing
        a_ground_made_transparent_after_the_write_is_told;
    save_check:
        a_vsdx_drawing_saved_as_an_odg_loses_no_formula_of_the_places_of_a_groups_members
        the_line_ends_of_a_vsdx_drawing_are_lost_in_an_odg_and_the_save_says_so
        a_drawing_the_app_made_from_the_network_template_saved_as_an_odg_is_told_no_line_ends_and_no_style_content_differ
        a_trip_that_loses_nothing_names_nothing
        the_forms_an_odg_holds_are_named_once_as_values_and_never_counted
        a_save_that_is_not_checked_answers_null
        an_odg_save_names_each_class_planted_in_what_it_read_back;
    save_check_misses:
        a_line_end_s_width_with_no_marker_comes_back_from_the_plain_visit
        a_connector_glued_to_a_connector_comes_back_glued_from_the_plain_visit
        a_crossing_from_vsdx_keeps_the_drawing_s_creation_date
        a_picture_anchored_as_a_character_in_a_shape_s_text_comes_back_whole
        a_connector_glued_to_a_shapes_own_glue_point_visits_diacraft_and_comes_back_with_nothing_named;
    save_check_text_beside:
        what_a_text_holds_beside_its_characters_is_asked_for_in_the_file
        what_a_list_holds_beside_its_paragraphs_is_asked_for_in_the_file
        an_automatic_style_of_a_master_page_is_no_style_sheet_the_file_lost
        a_span_that_says_only_which_marks_it_holds_is_no_element_to_the_check
        words_typed_in_a_shape_take_the_place_of_its_empty_paragraphs
        a_style_is_not_missed_when_the_markup_that_named_it_goes_and_a_shape_has_it
        a_text_with_fewer_paragraphs_than_its_file_had_is_asked_for_as_many_as_it_has
        what_a_flipped_text_box_holds_is_found_on_the_custom_shape_the_file_writes_it_as
        what_a_text_box_in_a_flipped_group_holds_is_found_in_the_file
        a_section_of_a_text_box_written_as_a_custom_shape_is_found_on_that_shape
        words_typed_in_an_empty_text_box_keep_what_the_box_held
        what_a_text_box_lost_is_not_looked_for_on_the_shape_while_the_file_holds_a_text_box;
    save_check_leads:
        a_file_of_the_drawing_names_no_object;
    odg_false_alarms:
        a_shape_brought_to_the_front_is_saved_with_no_difference
        a_group_moved_or_turned_is_saved_with_no_difference_now_and_later
        a_shape_that_is_not_at_the_front_in_the_file_is_told
        a_number_that_a_formula_names_and_that_is_lost_is_told
        a_member_that_stands_elsewhere_in_the_file_is_told;
    odg_connectors_without_path:
        an_edit_beside_a_routed_connector_leaves_its_element
        a_save_beside_connectors_with_no_path_names_nothing
        a_routed_connector_follows_its_shape_and_is_saved
        a_visit_leaves_a_connector_without_a_path
        a_connector_that_loses_a_shape_keeps_its_route_in_the_file;
}

/// The most bytes of a part: one shape, some shapes, and a page.
const SIZES: [u64; 3] = [1, 16 * 1024, u64::MAX];

/// Two pages: forty rectangles in two styles, each fifth with words, a group of three among them, and a connector from the first shape of the page to the last; and three rectangles.
fn drawing() -> Vec<u8> {
    let place = |k: u32| (1.0 + f64::from(k % 8) * 2.0, 2.0 + f64::from(k / 8) * 2.0, 1.5, 1.0);
    let tagged = |k: u32| {
        let (style, words) = (if k.is_multiple_of(2) { "gr1" } else { "gr2" }, if k.is_multiple_of(5) { "some words" } else { "" });
        rect_on(style, &format!("r{k}"), place(k), words).replacen(
            "<draw:custom-shape ",
            &format!("<draw:custom-shape xml:id=\"r{k}\" draw:id=\"r{k}\" "),
            1,
        )
    };
    let shapes = |of: std::ops::Range<u32>| of.map(tagged).collect::<String>();
    let line = glued("K", "r0", "r39", (2.5, 2.5, 15.0, 10.5));
    let page = format!("{}{}<draw:g draw:name=\"G\">{}</draw:g>{}{line}", shapes(0..1), shapes(1..20), shapes(20..23), shapes(23..40));
    Drawing::new().page(&page).page(&shapes(50..53)).bytes()
}

/// A session on [`drawing`], and the drawing.
fn opened(dir: &Dir) -> Session {
    let path = dir.write("a.odg", &drawing());
    let mut s = Session::isolated();
    // A comment holds the time it was made: two sessions that make the same one agree only when their clocks do.
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// The file that a save of the drawing makes once `change` was made to it.
fn written(dir: &Dir, change: impl FnOnce(&mut Session)) -> Vec<u8> {
    let mut s = opened(dir);
    change(&mut s);
    run(&mut s, "file.save_as", json!({ "path": dir.path("changed.odg") }));
    dir.read("changed.odg")
}

/// The classes the check of `saved` names, and their counts, when its file holds `bytes`: the same whole and in parts of each size.
#[track_caller]
fn named(saved: &Document, bytes: &[u8]) -> Vec<(Class, u64)> {
    let mut all = SIZES.map(|most| match check::seams::with_parts_of(most, || check::seams::check_file(saved, bytes)) {
        Outcome::Checked(checked) => checked.classes.iter().map(|differs| (differs.class, differs.count)).collect::<Vec<_>>(),
        Outcome::Unchecked(why) => panic!("parts of {most} bytes: {why}"),
    });
    assert!(all.iter().all(|found| *found == all[0]), "one answer whatever the size of a part: {all:?}");
    std::mem::take(&mut all[0])
}

/// The names of the shapes `names` of the first page as the numbers a command takes.
fn ids(s: &Session, names: &[&str]) -> Vec<u32> {
    names.iter().map(|name| id_of(s.document().unwrap(), 0, name)).collect()
}

#[test]
fn a_file_that_holds_the_drawing_is_told_of_in_nothing() {
    let dir = Dir::new();
    let s = opened(&dir);
    assert_eq!(named(s.document().unwrap(), &drawing()), []);
    assert_eq!(named(s.document().unwrap(), &written(&dir, |_| ())), []);
}

/// **A file that something changed after the save wrote it is told of**, whichever part the change is in.
///
/// A file numbers its shapes by their places, so that those after a gap, or between two that changed places, have the numbers of others: the check, whole as in parts, names some of them too.
#[test]
fn what_changed_in_the_file_after_the_save_is_found_in_the_part_that_holds_it() {
    let dir = Dir::new();
    let s = opened(&dir);
    let saved = s.document().unwrap();
    let found = |change: &dyn Fn(&mut Session)| named(saved, &written(&dir, change));
    let of = |found: &[(Class, u64)], class| found.iter().find(|(named, _)| *named == class).map(|(_, count)| *count);

    let gone = found(&|s| drop(run(s, "shape.delete", json!({ "ids": ids(s, &["r17"]) }))));
    assert!(of(&gone, Class::Shapes).is_some(), "a shape gone from the middle: {gone:?}");

    let added = found(&|s| drop(run(s, "shape.duplicate", json!({ "ids": ids(s, &["r17"]) }))));
    assert_eq!(of(&added, Class::Shapes), Some(1), "one added: {added:?}");

    let ordered = found(&|s| {
        for name in ["r3", "r30"] {
            run(s, "shape.order", json!({ "ids": ids(s, &[name]), "to": "front" }));
        }
    });
    assert!(of(&ordered, Class::Shapes).is_some(), "two drawn before the others: {ordered:?}");

    let coloured = found(&|s| drop(run(s, "shape.format", json!({ "ids": ids(s, &["r1", "r17", "r39"]), "fill": "#336699" }))));
    assert!(coloured.iter().any(|(_, count)| *count == 3), "a colour of the first, of one in the middle and of the last: {coloured:?}");
    assert_eq!(of(&coloured, Class::Shapes), None, "{coloured:?}");

    let reglued = found(&|s| {
        let (line, other) = (ids(s, &["K"])[0], ids(s, &["r38"])[0]);
        run(s, "connector.reconnect", json!({ "id": line, "end": "end", "target": { "id": other } }));
    });
    assert!(of(&reglued, Class::Connections).is_some(), "an end glued to another shape: {reglued:?}");
    assert_eq!(of(&reglued, Class::Shapes), None, "{reglued:?}");
}

/// A comment is on the shape at its place among all of the page, which no part says.
#[test]
fn a_comment_that_moved_to_another_shape_is_found() {
    let dir = Dir::new();
    let comment = |name: &'static str| move |s: &mut Session| drop(run(s, "comment.add", json!({ "id": ids(s, &[name])[0], "text": "look" })));
    let mut s = opened(&dir);
    comment("r30")(&mut s);
    let saved = s.document().unwrap();
    assert_eq!(named(saved, &written(&dir, comment("r30"))), []);
    assert_eq!(named(saved, &written(&dir, comment("r31"))), [(Class::Comments, 1)]);
}
