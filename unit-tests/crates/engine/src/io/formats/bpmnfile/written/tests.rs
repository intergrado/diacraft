//! The classes of the summary of a write of a BPMN file.

use super::{CLASSES, Class, Told, words};
use crate::drawiofile::Written;

/// The classes and their words in the order of the table of R87, with the two tables that stand in its rows.
const ORDER: [(Class, &str); 33] = [
    (Class::PagesLeftOut, "bpmn_write_pages_left_out"),
    (Class::ShapesLeftOut, "bpmn_write_shapes_left_out"),
    (Class::HiddenLeftOut, "bpmn_write_hidden_left_out"),
    (Class::FlowsLeftOut, "bpmn_write_flows_left_out"),
    (Class::MacrosLeftOut, "bpmn_write_macros_left_out"),
    (Class::BackgroundLeftOut, "bpmn_write_background_left_out"),
    (Class::SimulationDropped, "bpmn_write_simulation_dropped"),
    (Class::SimulationTooLarge, "bpmn_write_simulation_too_large"),
    (Class::SimulationLeftOut, "bpmn_write_simulation_left_out"),
    (Class::SimulationShapesLeftOut, "bpmn_write_simulation_shapes_left_out"),
    (Class::SimulationTwice, "bpmn_write_simulation_twice"),
    (Class::SettingsWritten, "bpmn_write_settings_written"),
    (Class::SettingsLeftOut, "bpmn_write_settings_left_out"),
    (Class::SettingsMissing, "bpmn_write_settings_missing"),
    (Class::SettingsNames, "bpmn_write_settings_names"),
    (Class::DetailsWritten, "bpmn_write_details_written"),
    (Class::DetailsLeftOut, "bpmn_write_details_left_out"),
    (Class::PageNotChosen, "bpmn_write_page_not_chosen"),
    (Class::PageTieLost, "bpmn_write_page_tie_lost"),
    (Class::PoolInSubprocess, "bpmn_write_pool_in_subprocess"),
    (Class::LaneLeftOut, "bpmn_write_lane_left_out"),
    (Class::PhasesLeftOut, "bpmn_write_phases_left_out"),
    (Class::KindChanged, "bpmn_write_kind_changed"),
    (Class::MultipleFilled, "bpmn_write_multiple_filled"),
    (Class::LinesAsFlows, "bpmn_write_lines_as_flows"),
    (Class::FlowsForbidden, "bpmn_write_flows_forbidden"),
    (Class::DefaultDropped, "bpmn_write_default_dropped"),
    (Class::Turned, "bpmn_write_turned"),
    (Class::CurvesStraightened, "bpmn_write_curves_straightened"),
    (Class::IdReplaced, "bpmn_write_id_replaced"),
    (Class::TextCut, "bpmn_write_text_cut"),
    (Class::RowsLeftOut, "bpmn_write_rows_left_out"),
    (Class::CharactersDropped, "bpmn_write_characters_dropped"),
];

/// The classes that are information and not something the file lacks.
const INFORMATION: [Class; 2] = [Class::SettingsWritten, Class::DetailsWritten];

/// The classes marked drawn; the pages left out are judged by what they hold.
const DRAWN: [Class; 3] = [Class::ShapesLeftOut, Class::HiddenLeftOut, Class::FlowsLeftOut];

/// The sentences of a summary of `classes`, each counted `count` times with the cases "Pay" and "Ship".
fn said(classes: &[Class], count: u32) -> Vec<String> {
    let mut told = Told::default();
    for class in classes {
        for at in 0..count {
            told.add(*class, if at == 0 { "Pay" } else { "Ship" });
        }
    }
    words(&told.written("plan.bpmn".to_owned(), 1, true))
}

#[test]
fn the_table_holds_every_class_in_order() {
    let table: Vec<(Class, &str)> = CLASSES.iter().map(|row| (row.class, row.word)).collect();
    assert_eq!(table, ORDER);
    let information: Vec<Class> = CLASSES.iter().filter(|row| !row.loss).map(|row| row.class).collect();
    assert_eq!(information, INFORMATION);
    let drawn: Vec<Class> = CLASSES.iter().filter(|row| row.drawn).map(|row| row.class).collect();
    assert_eq!(drawn, DRAWN);
}

#[test]
fn every_class_has_a_sentence_for_one_and_for_more_with_its_marks_filled() {
    for row in CLASSES {
        let one = said(&[row.class], 1);
        let more = said(&[row.class], 2);
        assert_eq!((one.len(), more.len()), (2, 2), "{}", row.word);
        for sentence in [&one[1], &more[1]] {
            assert!(!sentence.contains('{') && !sentence.contains('}'), "{}: {sentence}", row.word);
        }
        assert_eq!(row.one.contains("{cases}"), one[1].contains("Pay"), "{}: {}", row.word, one[1]);
        assert_eq!(row.many.contains("{cases}"), more[1].contains("Pay, Ship"), "{}: {}", row.word, more[1]);
        assert_eq!(row.many.contains("{n}"), more[1].contains('2'), "{}: {}", row.word, more[1]);
        assert!(!one[1].is_empty() && !one[1].contains("{n}"), "{}", row.word);
    }
}

#[test]
fn the_sentences_stand_in_the_order_of_the_table_whatever_order_the_classes_were_counted_in() {
    let mut told = Told::default();
    told.add(Class::CharactersDropped, "");
    told.add(Class::ShapesLeftOut, "note");
    told.add(Class::PagesLeftOut, "Blank");
    let written = told.written("plan.bpmn".to_owned(), 2, true);
    let classes: Vec<String> = written.to_json()["notes"].as_array().unwrap().iter().map(|note| note["class"].as_str().unwrap().to_owned()).collect();
    assert_eq!(classes, ["bpmn_write_pages_left_out", "bpmn_write_shapes_left_out", "bpmn_write_characters_dropped"]);
    let said = words(&written);
    assert_eq!(said[1], "1 page holds no BPMN shape and was not saved: Blank.");
    assert_eq!(said[2], "1 shape is not a BPMN shape and was not saved: note.");
    assert_eq!(said[3], "1 character that the file cannot hold was dropped.");
}

#[test]
fn the_first_sentence_stands_always_and_leaves_out_the_shape_data_when_details_are_off() {
    let with = words(&Told::default().written("plan.bpmn".to_owned(), 1, true));
    assert_eq!(
        with,
        ["The file holds the BPMN shapes and flows of the drawing with their places, names, colors and shape data. Fonts, line styles, \
          effects, themes, layers, comments and links are not in it."]
    );
    let without = words(&Told::default().written("plan.bpmn".to_owned(), 1, false));
    assert_eq!(
        without,
        ["The file holds the BPMN shapes and flows of the drawing with their places, names, colors. Fonts, line styles, effects, themes, \
          layers, comments and links are not in it."]
    );
}

#[test]
fn a_summary_read_back_from_an_answer_is_said_in_the_same_words() {
    let mut told = Told::default();
    told.add(Class::HiddenLeftOut, "Pay");
    let written = told.written("plan.bpmn".to_owned(), 1, false);
    let read = Written::from_json(&written.to_json()).unwrap();
    assert_eq!(crate::drawiofile::written::words(&read), words(&written));
    assert_eq!(read.bpmn_details, Some(false));
}

#[test]
fn the_cases_are_held_to_five_and_a_length_and_a_mark_says_there_are_more() {
    let mut told = Told::default();
    let long = "x".repeat(400);
    for case in ["a", "b", "c", "d", long.as_str(), "f", "g"] {
        told.add(Class::ShapesLeftOut, case);
    }
    assert_eq!(told.count(Class::ShapesLeftOut), 7);
    let written = told.written("plan.bpmn".to_owned(), 1, true);
    let cases = written.to_json()["notes"][0]["cases"].clone();
    assert_eq!(cases.as_array().unwrap().len(), 5);
    assert!(cases[4].as_str().unwrap().chars().count() <= 121, "120 characters and a mark");
    assert!(words(&written)[1].ends_with(", \u{2026}."), "{}", words(&written)[1]);
}

#[test]
fn only_a_class_marked_drawn_says_the_file_lacks_something_drawn() {
    for row in CLASSES {
        let mut told = Told::default();
        told.add(row.class, "Pay");
        assert_eq!(told.drawn(), row.drawn, "{}", row.word);
    }
    let mut told = Told::default();
    told.add_counted(Class::CharactersDropped, 3);
    told.add_counted(Class::ShapesLeftOut, 0);
    assert_eq!((told.count(Class::CharactersDropped), told.count(Class::ShapesLeftOut), told.drawn()), (3, 0, false));
}
