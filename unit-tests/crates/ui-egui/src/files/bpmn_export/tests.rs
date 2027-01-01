use super::*;

#[test]
fn a_process_model_is_a_name_that_ends_in_bpmn_in_any_case() {
    for yes in ["a.bpmn", "x/y.BPMN", "a.b.Bpmn"] {
        assert!(is_model(Path::new(yes)), "{yes}");
    }
    for no in ["a.png", "a.bpmn.png", "bpmn", "a.", "a.bpm", ""] {
        assert!(!is_model(Path::new(no)), "{no}");
    }
}

#[test]
fn the_parameters_name_the_pages_the_data_and_the_simulation_when_there_is_one() {
    let options = BpmnOptions::default();
    assert_eq!(params_for("a.bpmn", &options, false, &Which::All), json!({"path": "a.bpmn", "pages": "all", "details": true}));
    let without = BpmnOptions { details: false, simulation: false, ..BpmnOptions::default() };
    assert_eq!(params_for("a.bpmn", &without, true, &Which::One(4)), json!({"path": "a.bpmn", "page": 4, "details": false, "simulation": false}));
    assert_eq!(
        params_for("a.bpmn", &options, true, &Which::Ids(vec![2, 5])),
        json!({"path": "a.bpmn", "pages": [2, 5], "details": true, "simulation": true})
    );
}

#[test]
fn the_card_starts_with_every_page_and_both_ticks() {
    let options = BpmnOptions::default();
    assert_eq!((options.pages, options.details, options.simulation), (PagesToPublish::All, true, true));
}

#[test]
fn only_an_answer_that_lists_no_element_greys_the_page_on_view() {
    assert!(holds_no_element(&json!({"elements": []})));
    assert!(!holds_no_element(&json!({"elements": [{"shape": 1}]})));
    assert!(!holds_no_element(&json!({})));
}

#[test]
fn only_an_answer_that_lists_a_scenario_ungreys_the_tick_of_the_simulation() {
    assert!(holds_a_scenario(&json!({"scenarios": [{"scenario": "S1"}]})));
    assert!(!holds_a_scenario(&json!({"scenarios": []})));
    assert!(!holds_a_scenario(&json!({})));
}
