//! Places made to take more than they may, or to be no places at all.

use std::fmt::Write;

use diacraft_bpmn::ErrorKind;
use diacraft_bpmn::notes::{class, xpdl_class};

use super::{along, at, before_processes};
use crate::fuzz::law::check_drawing;
use crate::support::{noted, one_process, open, package, task, try_open};

/// `count` small steps, a hundred to a row, 20 from one to the next.
fn in_rows(count: usize) -> String {
    let place = |step: usize| format!("{},{},10,10", step % 100 * 20, step / 100 * 20);
    (0..count).map(|step| at(&task(&format!("t{step}")), &[&place(step)])).collect()
}

/// The package of the process `p` of these steps, with these pools and sets.
fn with_parts(pools: &str, sets: &str, steps: &str) -> String {
    let file = before_processes(&one_process(steps, ""), &format!("<Pools>{pools}</Pools>"));
    file.replacen("<Activities>", &format!("<ActivitySets>{sets}</ActivitySets><Activities>"), 1)
}

fn set(id: &str, step: &str) -> String {
    format!(r#"<ActivitySet Id="{id}"><Activities>{step}</Activities></ActivitySet>"#)
}

#[test]
fn a_page_of_more_steps_than_it_may_hold_is_refused() {
    let error = try_open(&one_process(&in_rows(20_000), "")).unwrap_err();
    assert_eq!((error.kind, error.words.as_str()), (ErrorKind::TooLarge, "the drawing would hold more than 5000 shapes"));
    assert_eq!(open(&one_process(&in_rows(5_000), "")).pages[0].nodes.len(), 5_000);
}

#[test]
fn as_many_processes_as_a_file_may_have_in_one_place_are_as_many_pages_as_it_may_have() {
    let mut processes = String::new();
    for number in 0..1_024 {
        let step = at(&task(&format!("t{number}")), &["100,100,100,80"]);
        write!(processes, r#"<WorkflowProcess Id="p{number}"><Activities>{step}</Activities></WorkflowProcess>"#).unwrap();
    }
    let drawing = open(&package(&format!("<WorkflowProcesses>{processes}</WorkflowProcesses>")));
    assert_eq!(drawing.pages.len(), 128);
    assert_eq!(noted(&drawing, class::DIAGRAMS_DROPPED).0, 1_024 - 128);
}

#[test]
fn associations_without_ends_over_as_many_shapes_as_a_page_may_hold_are_drawn() {
    let mut associations = String::new();
    for number in 0..4_000 {
        let (x, y) = (number % 100 * 20, number % 2_000 / 100 * 20);
        associations.push_str(&along(&format!(r#"<Association Id="a{number}"/>"#), &format!("{x},{y} {},{y}", x + 9_000)));
    }
    let drawing = open(&before_processes(&one_process(&in_rows(2_000), ""), &format!("<Associations>{associations}</Associations>")));
    assert_eq!(drawing.pages[0].links.len(), 4_000);
    assert_eq!(noted(&drawing, xpdl_class::END_BY_PATH).0, 4_000);
    check_drawing(&drawing);
}

#[test]
fn places_at_the_furthest_coordinates_are_finite() {
    let far = ["1000000", "-1000000", "999999.5"];
    let sizes = ["1000000", "1000001", "1e308", "NaN", "-1", "0", "1e-300"];
    for (number, size) in sizes.iter().enumerate() {
        let (x, y) = (far[number % 3], far[(number + 1) % 3]);
        let place = format!("{x},{y},{size},{size} LaneId=\"L\"");
        let block = r#"<Activity Id="b"><BlockActivity ActivitySetId="S" View="EXPANDED"/></Activity>"#;
        let sets = set("S", &at(&task("x"), &[&place]));
        let steps = [at(&task("t"), &[&place]), at(block, &[&place]), at(&task("u"), &["0,0,10,10"]), task("w")].concat();
        for lane in [Vec::new(), vec![place.as_str()]] {
            let pool = at(&format!(r#"<Pool Id="P" Process="p"><Lanes>{}</Lanes></Pool>"#, at(r#"<Lane Id="L"/>"#, &lane)), &lane);
            check_drawing(&open(&with_parts(&pool, &sets, &steps)));
        }
    }
}

#[test]
fn a_coordinate_past_the_furthest_is_no_place() {
    for number in ["1000001", "-1000001", "1e308", "-1e308", "NaN", "inf", "", "ten"] {
        let steps = [at(&task("t"), &["100,100,100,80"]), at(&task("u"), &[&format!("{number},100,100,80")])].concat();
        let drawing = open(&one_process(&steps, ""));
        assert_eq!(noted(&drawing, xpdl_class::PLACE_MADE), (1, vec!["u"]), "{number}");
        check_drawing(&drawing);
    }
}

#[test]
fn lanes_in_a_circle_and_blocks_that_open_each_other_have_an_end() {
    let lane = |id: &str, parent: &str| at(&format!(r#"<Lane Id="{id}" ParentLane="{parent}"/>"#), &["60,30,570,125"]);
    let pool = at(&format!(r#"<Pool Id="P" Process="p"><Lanes>{}{}</Lanes></Pool>"#, lane("L", "M"), lane("M", "L")), &["30,30,600,250"]);
    let block = |id: &str, set: &str| {
        let block = format!(r#"<Activity Id="{id}"><BlockActivity ActivitySetId="{set}" View="EXPANDED"/></Activity>"#);
        at(&block, &["100,60,200,100 LaneId=\"L\""])
    };
    let sets = set("S", &block("s", "T")) + &set("T", &block("t", "S"));
    let drawing = open(&with_parts(&pool, &sets, &block("b", "S")));
    check_drawing(&drawing);
    let ids: Vec<&str> = drawing.pages[0].nodes.iter().map(|node| node.label.id.as_ref()).collect();
    assert_eq!(ids, ["b", "s", "t"]);
}
