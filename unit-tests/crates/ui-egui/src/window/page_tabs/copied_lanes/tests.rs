use super::{Copied, NewPage, new_page_steps, structure_to_copy};
use serde_json::json;

#[test]
fn the_tab_page_copies_the_structure_holding_the_selection_else_the_first_and_none_for_a_page_with_none() {
    let none = json!({ "structures": [], "selected": [] });
    assert_eq!(structure_to_copy(&none), None, "a page with no structure has none to copy");
    let structures = json!([
        { "lane_list": 2, "orientation": "horizontal", "length": 6.0, "style": "no-fill-1", "margin": 0.25,
          "lanes": [{ "id": 3, "text": "A", "thickness": 1.25 }, { "id": 4, "text": "B", "thickness": 2.0 }],
          "phases": [{ "id": 9, "width": 3.0 }] },
        { "lane_list": 5, "orientation": "vertical", "length": 4.0, "style": null, "margin": 0.5,
          "lanes": [{ "id": 6, "text": "", "thickness": 1.0 }, { "id": 7, "text": "Y", "thickness": 1.0 }, { "id": 8, "text": "Z", "thickness": 1.5 }],
          "phases": [{ "id": 10, "width": 2.0 }, { "id": 11, "width": 2.0 }] }
    ]);
    let selected = json!({ "structures": structures.clone(), "selected": [{ "id": 7, "role": "lane", "lane_list": 5 }] });
    let want = Copied {
        orientation: "vertical".to_owned(),
        right_to_left: false,
        lanes: vec![(String::new(), 1.0), ("Y".to_owned(), 1.0), ("Z".to_owned(), 1.5)],
        length: 4.0,
        style: None,
        margin: 0.5,
    };
    assert_eq!(structure_to_copy(&selected), Some(want), "the structure that holds the selection");
    let unselected = json!({ "structures": structures, "selected": [] });
    let first = structure_to_copy(&unselected).expect("the page's first structure");
    assert_eq!((first.lanes.len(), first.margin, first.style.as_deref()), (2, 0.25, Some("no-fill-1")), "else the page's first structure");
}

#[test]
fn the_tab_page_sends_the_titles_the_sizes_the_style_and_the_margin_and_one_step_for_a_page_with_no_structure() {
    let copy = Copied {
        orientation: "vertical".to_owned(),
        right_to_left: false,
        lanes: vec![("A".to_owned(), 1.25), ("B".to_owned(), 2.0)],
        length: 6.0,
        style: Some("fill-2".to_owned()),
        margin: 0.5,
    };
    let on_view = NewPage { paper: (11.0, 8.5), frame_cap: 10.0 };
    assert_eq!(
        new_page_steps(1, Some(2), Some(copy.clone()), Some(on_view)),
        vec![
            json!({ "command": "page.add", "params": { "like": 1 } }),
            json!({ "command": "page.size", "params": { "page": 2, "width": 11.0, "height": 8.5 } }),
            json!({ "command": "swimlane.create", "params": {
                "page": 2, "lanes": 2, "phases": 1, "orientation": "vertical", "labels": ["A", "B"], "thicknesses": [1.25, 2.0], "length": 6.0, "style": "fill-2", "margin": 0.5
            } }),
        ]
    );
    assert_eq!(
        new_page_steps(1, Some(2), None, Some(on_view)),
        vec![
            json!({ "command": "page.add", "params": { "like": 1 } }),
            json!({ "command": "page.size", "params": { "page": 2, "width": 11.0, "height": 8.5 } }),
        ],
        "a page on view with no structure gets an empty page, of the printer paper's size"
    );
    // The lanes shrink to the narrower of the page on view's width and the paper's, less twice the copied structure's margin (the A4 trial).
    let long = Copied { length: 12.0, ..copy.clone() };
    let narrow = NewPage { paper: (11.693, 8.268), frame_cap: 7.768 };
    let capped = new_page_steps(1, Some(2), Some(long), Some(narrow));
    assert_eq!(capped[2]["params"]["length"], json!(7.768), "the frame's width is capped: {capped:?}");
}

#[test]
fn a_structure_that_runs_from_right_to_left_is_turned_after_it_is_made() {
    let lane = json!({ "id": 3, "text": "A", "thickness": 1.0 });
    let answer = json!({ "selected": [], "structures": [
        { "lane_list": 2, "orientation": "horizontal", "direction": "right_to_left", "length": 6.0, "style": null, "margin": 0.25, "lanes": [lane] }
    ] });
    let copy = structure_to_copy(&answer).expect("the page's structure");
    let steps = new_page_steps(1, Some(2), Some(copy), None);
    let turn = json!({ "command": "swimlane.direction", "params": { "page": 2, "direction": "right_to_left" } });
    assert_eq!(steps.get(2), Some(&turn), "after page.add and swimlane.create: {steps:?}");
}
