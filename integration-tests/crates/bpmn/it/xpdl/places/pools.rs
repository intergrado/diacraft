//! The vectors on the places of pools and lanes.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{Point, Pool};
use diacraft_bpmn::notes::xpdl_class;

use super::{assert_at, assert_page, assert_placed, at, before_processes, frame, is_at, near};
use crate::support::{flow, one_process, only, open, task};

const STACKED: (&str, u64, &[&str]) = (xpdl_class::PLACES_READ, 1, &["lanes without a place"]);

/// A pool with these lanes, each with its places, for the process `process`, or for none when that is empty.
fn pool(id: &str, process: &str, places: &[&str], lanes: &[(&str, &[&str])]) -> String {
    let lanes: String = lanes.iter().map(|(id, places)| at(&format!(r#"<Lane Id="{id}" Name="{id}"/>"#), places)).collect();
    let process = if process.is_empty() { String::new() } else { format!(r#"Process="{process}""#) };
    at(&format!(r#"<Pool Id="{id}" {process} BoundaryVisible="true"><Lanes>{lanes}</Lanes></Pool>"#), places)
}

fn with_pools(pools: &str, steps: &str, flows: &str) -> Drawing {
    open(&before_processes(&one_process(steps, flows), &format!("<Pools>{pools}</Pools>")))
}

fn assert_pool(pool: &Pool, middle: Point, size: Point, lanes: &[f64]) {
    let found = frame(&pool.place);
    assert!(is_at(found.centre, middle.0, middle.1) && is_at(found.size, size.0, size.1), "the pool is {found:?}");
    let thick: Vec<f64> = pool.lanes.iter().map(|lane| lane.thickness).collect();
    assert!(thick.len() == lanes.len() && thick.iter().zip(lanes).all(|(found, lane)| near(*found, *lane)), "the lanes are {thick:?}");
}

/// By the places of its lanes and its steps.
fn counted_from(lanes: [&str; 2], steps: [&str; 2]) -> Drawing {
    let [a, b] = steps;
    let steps = [at(&task("a"), &[&format!(r#"{a} LaneId="L1""#)]), at(&task("b"), &[&format!(r#"{b} LaneId="L2""#)])].concat();
    with_pools(&pool("P", "p", &["30,30,600,250"], &[("L1", &[lanes[0]]), ("L2", &[lanes[1]])]), &steps, "")
}

#[test]
fn v21_lanes_and_steps_are_counted_from_what_puts_most_of_them_in_their_pool() {
    let of_page = ["150,52,100,80", "150,177,100,80"];
    let of_pool = ["30,0,570,125", "30,125,570,125"];
    let files: [(_, _, &[&str]); 3] = [
        (["60,30,570,125", "60,155,570,125"], of_page, &[]),
        (of_pool, of_page, &["lanes from their pool"]),
        (of_pool, ["90,22,100,80", "90,22,100,80"], &["lanes from their pool", "steps from their lane"]),
    ];
    for (lanes, steps, cases) in files {
        let drawing = counted_from(lanes, steps);
        assert_page(&drawing, 7.25, 3.604_166_7);
        let pool = &only(&drawing).pools[0];
        assert_pool(pool, (3.625, 1.802_083_3), (6.25, 2.604_166_7), &[1.302_083_3; 2]);
        assert!(near(pool.strip.unwrap(), 0.3125));
        assert_at(&drawing, "a", 2.270_833_3, 2.458_333_3);
        assert_at(&drawing, "b", 2.270_833_3, 1.156_25);
        let read = (xpdl_class::PLACES_READ, u64::try_from(cases.len()).unwrap(), cases);
        assert_placed(&drawing, if cases.is_empty() { &[] } else { std::slice::from_ref(&read) });
    }
}

/// By the places of its steps.
fn stacked(a: &str, b: &str) -> Drawing {
    let steps = [at(&task("a"), &[&format!(r#"{a} LaneId="L1""#)]), at(&task("b"), &[&format!(r#"{b} LaneId="L2""#)])].concat();
    with_pools(&pool("P", "p", &[], &[("L1", &[]), ("L2", &[])]), &steps, &flow("f", "a", "b"))
}

#[test]
fn v22_a_pool_without_a_place_is_made_round_the_steps_in_its_lanes() {
    let drawing = stacked("60,20,90,60", "200,20,90,60");
    assert_page(&drawing, 4.529_166_7, 3.5);
    assert_pool(&only(&drawing).pools[0], (2.264_583_3, 1.75), (3.529_166_7, 2.5), &[1.25; 2]);
    assert_at(&drawing, "a", 1.893_75, 2.479_166_7);
    assert_at(&drawing, "b", 3.352_083_3, 1.229_166_7);
    assert_placed(&drawing, &[STACKED]);
}

#[test]
fn a_step_on_the_heading_of_its_lane_moves_all_of_the_pool_along() {
    let drawing = stacked("10,20,90,60", "200,20,90,60");
    assert!(near(only(&drawing).size.unwrap().0, 4.808_333_3));
    assert_at(&drawing, "a", 1.652_083_3, 2.479_166_7);
    assert_at(&drawing, "b", 3.631_25, 1.229_166_7);
    assert_placed(&drawing, &[STACKED]);
}

#[test]
fn an_upright_pool_without_a_place_is_the_level_one_turned() {
    let steps = [at(&task("a"), &[r#"20,60,60,90 LaneId="L1""#]), at(&task("b"), &[r#"20,200,60,90 LaneId="L2""#])].concat();
    let upright = pool("P", "p", &[], &[("L1", &[]), ("L2", &[])]).replacen("<Pool ", r#"<Pool Orientation="VERTICAL" "#, 1);
    let drawing = with_pools(&upright, &steps, "");
    assert_page(&drawing, 3.5, 4.529_166_7);
    assert_pool(&only(&drawing).pools[0], (1.75, 2.264_583_3), (2.5, 3.529_166_7), &[1.25; 2]);
    assert_at(&drawing, "a", 1.020_833_3, 2.635_416_7);
    assert_at(&drawing, "b", 2.270_833_3, 1.177_083_3);
    assert_placed(&drawing, &[STACKED]);
}

#[test]
fn a_lane_of_a_pool_without_a_place_is_as_thick_as_the_file_says_and_its_steps_need() {
    let steps = [at(&task("a"), &[r#"60,2,90,60 LaneId="L1""#]), at(&task("b"), &[r#"60,20,90,200 LaneId="L2""#])].concat();
    let thick = r#"<Lane Id="L1" Name="L1"><NodeGraphicsInfos><NodeGraphicsInfo Height="150" Width="400"/></NodeGraphicsInfos></Lane>"#;
    let lanes = pool("P", "p", &[], &[("L1", &[]), ("L2", &[])]).replacen(r#"<Lane Id="L1" Name="L1"/>"#, thick, 1);
    let drawing = with_pools(&lanes, &steps, "");
    // The first is 150 by the file, and the second 20 and 200 and 8. Both are as long as the first says.
    assert_pool(&only(&drawing).pools[0], (0.5 + 214.4 / 96.0, 0.5 + 189.0 / 96.0), (428.8 / 96.0, 378.0 / 96.0), &[1.5625, 2.375]);
    // The first step moves down by 6, to be 8 from the edge of its lane.
    assert_at(&drawing, "a", 0.5 + 133.8 / 96.0, 0.5 + 340.0 / 96.0);
    assert_placed(&drawing, &[STACKED]);
}

/// A step where every pool of these tests has room for it.
fn placed_task() -> String {
    at(&task("t"), &["100,100,100,80"])
}

#[test]
fn v36_lanes_without_a_place_share_their_pool() {
    let drawing = with_pools(&pool("P", "p", &["30,30,600,250"], &[("L1", &[]), ("L2", &[])]), &placed_task(), "");
    assert_pool(&only(&drawing).pools[0], (3.625, 1.802_083_3), (6.25, 2.604_166_7), &[1.302_083_3; 2]);
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 2, &["L1", "L2"])]);
}

#[test]
fn a_pool_without_a_place_or_lanes_stands_round_its_steps() {
    let drawing = with_pools(&pool("P", "p", &[], &[]), &placed_task(), "");
    assert_page(&drawing, 2.758_333_3, 2.25);
    assert_pool(&only(&drawing).pools[0], (1.379_166_7, 1.125), (1.758_333_3, 1.25), &[1.25]);
    assert_at(&drawing, "t", 1.529_166_7, 1.125);
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 1, &["P"])]);
}

#[test]
fn a_pool_is_as_large_as_its_lanes_need() {
    let lanes: [(&str, &[&str]); 2] = [("L1", &["60,30,570,125"]), ("L2", &["60,155,570,125"])];
    let drawing = with_pools(&pool("P", "p", &["30,30,600,100"], &lanes), &placed_task(), "");
    assert_pool(&only(&drawing).pools[0], (3.625, 1.802_083_3), (6.25, 2.604_166_7), &[1.302_083_3; 2]);
    assert_placed(&drawing, &[]);
}

#[test]
fn a_lane_without_a_place_follows_those_that_have_one() {
    let lanes: [(&str, &[&str]); 2] = [("L1", &["60,30,570,125"]), ("L2", &[])];
    let drawing = with_pools(&pool("P", "p", &["30,30,600,125"], &lanes), &placed_task(), "");
    assert_pool(&only(&drawing).pools[0], (3.625, 0.5 + 245.0 / 192.0), (6.25, 245.0 / 96.0), &[1.302_083_3, 1.25]);
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 1, &["L2"])]);
}

#[test]
fn a_pool_that_nothing_places_stands_under_the_drawing() {
    let pools = [pool("P", "p", &["30,30,600,250"], &[]), pool("Q", "", &[], &[]), pool("R", "", &[], &[])].concat();
    let drawing = with_pools(&pools, &placed_task(), "");
    assert_page(&drawing, 7.25, 1.0 + 250.0 / 96.0 + 3.5);
    let pools = &only(&drawing).pools;
    assert_pool(&pools[1], (3.625, 2.875), (6.25, 1.25), &[1.25]);
    assert_pool(&pools[2], (3.625, 1.125), (6.25, 1.25), &[1.25]);
    assert_placed(&drawing, &[(xpdl_class::PLACE_MADE, 2, &["Q", "R"])]);
}

#[test]
fn a_hidden_pool_has_no_frame_and_what_is_in_it_stays() {
    let pool = pool("P", "p", &[r#"30,30,600,250 IsVisible="false""#], &[]);
    let drawing = with_pools(&pool, &placed_task(), "");
    assert!(only(&drawing).pools.is_empty());
    assert_at(&drawing, "t", 1.020_833_3, 0.916_666_7);
    assert_placed(&drawing, &[]);
}
