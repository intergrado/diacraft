//! Where the words beside a figure and the words of a flow stand is the same in a drawing, in its BPMN file, in the drawing opened from it and in the second file.

use serde_json::json;

use super::journey::Journey;
use crate::io::formats::bpmnfile::write::elements::Drawing;
use crate::run;

/// How far two places in inches may be apart that a file of 96 units to the inch, each with three decimals, has as one.
const ONE_PLACE: f64 = 0.001 / 96.0;

/// Where the flow `id` of page 1 of `d` begins and ends, how far along it its words stand, and how high over it.
fn places(d: &mut Drawing, id: u32) -> [f64; 6] {
    let mut number = |cell: &str| run(&mut d.s, "sheet.cell", json!({"page": 1, "id": id, "cell": cell}))["value"].as_f64().unwrap();
    let over_the_line = number("TxtPinY") - number("LocPinY");
    [number("BeginX"), number("BeginY"), number("EndX"), number("EndY"), number("TxtPinX"), over_the_line]
}

/// Two tasks, the middle of the second `apart` inches right of that of the first, and a flow with the words `words` between them. → the drawing and the flow.
fn joined(apart: f64, words: &str) -> (Drawing, u32) {
    let mut d = Drawing::new();
    let [from, to] = [2.0, 2.0 + apart].map(|x| d.drop_at(1, "task", "", [x, 5.0]));
    let flow = d.flow(1, "sequence-flow", words, [from, to]);
    (d, flow)
}

/// The one flow of the first page of `d`.
fn flow_of(d: &Drawing) -> u32 {
    let page = d.doc().pages.iter().next().unwrap();
    page.shapes.walk().find(|(shape, _)| shape.sheet.cell("BeginX").is_some()).unwrap().0.id
}

/// The text block of a level flow has a height when the flow is new, and none when a file gave the flow no words: a box with none is no box to a reader. Both keep the place of their words.
#[test]
fn the_words_of_a_flow_stay_where_a_person_put_them() {
    for is_of_a_file in [false, true] {
        let (mut d, mut flow) = joined(4.0, "");
        if is_of_a_file {
            d = d.export().opened();
            flow = flow_of(&d);
        }
        d.write(1, flow, "Order received");
        for (cell, formula) in [("TxtPinX", "0.75 in"), ("TxtPinY", "0.4 in")] {
            run(&mut d.s, "sheet.set_cell", json!({"id": flow, "cell": cell, "formula": formula}));
        }
        let mut opened = d.export().opened();
        let again = flow_of(&opened);
        // The cell of the height counts from the foot of the flow's box, which has a height too when the flow is new: the words are as high over the line in both.
        let (first, second) = (places(&mut d, flow), places(&mut opened, again));
        assert!(first.iter().zip(second).all(|(first, second)| (first - second).abs() <= ONE_PLACE), "{is_of_a_file}: {first:?}, then {second:?}");
        assert_eq!(Journey::of(&mut d).faults(), [""; 0], "of a file: {is_of_a_file}");
        assert_eq!(Journey::of(&mut opened).faults(), [""; 0], "of a file: {is_of_a_file}");
    }
}

/// A flow that is shorter than its words, level or upright, and one that is as long as a drawing's numbers have it.
#[test]
fn the_words_of_a_flow_have_one_box_in_both_files() {
    for apart in [1.2, 1.36, 2.111_37, 3.000_004_9] {
        assert_eq!(Journey::of(&mut joined(apart, "Order received").0).faults(), [""; 0], "{apart} inches");
    }
    let mut d = Drawing::new();
    let [from, to] = [7.0, 5.654_321].map(|y| d.drop_at(1, "task", "", [2.0, y]));
    d.flow(1, "sequence-flow", "Order received", [from, to]);
    assert_eq!(Journey::of(&mut d).faults(), [""; 0], "an upright flow");
}

/// A flow ends just under or just over a half of a thousandth, so that its middle is a quarter of one beside the middle of the flow in the file. Words that an opened flow has at its middle, and
/// not where the file says, are then a thousandth off in the second file for one of these flows, however wide they are.
#[test]
fn the_words_of_a_flow_stand_where_the_file_says_and_not_at_its_middle() {
    let mut d = Drawing::new();
    for column in [0.0, 1.0, 2.0, 3.0] {
        for (row, over) in [(1.0, 0.000_499), (2.0, 0.000_501), (3.0, 0.001_499), (4.0, 0.001_501)] {
            let from = 2.0 + 6.0 * column;
            let [from, to] = [from, from + 2.0 + (7.0 * column + over) / 96.0].map(|x| d.drop_at(1, "task", "", [x, 2.0 * row]));
            d.flow(1, "sequence-flow", "Order received", [from, to]);
        }
    }
    assert_eq!(Journey::of(&mut d).faults(), [""; 0]);
}

/// The words stand under one figure, in the middle of another and beside a third: each is as far from the figure when the file has the place of the figure in thousandths.
#[test]
fn the_words_beside_a_figure_have_one_box_in_both_files() {
    for part in 1..12 {
        let mut d = Drawing::new();
        let at = |ix: f64| [1.5 + ix * 1.6 + 0.000_013 * f64::from(part), 6.0 - ix * 0.7 - 0.000_029 * f64::from(part)];
        let kinds = ["start-event", "gateway", "data-object", "text-annotation"];
        for (ix, master) in [0.0, 1.0, 2.0, 3.0].into_iter().zip(kinds) {
            d.drop_at(1, master, "Order received", at(ix));
        }
        assert_eq!(Journey::of(&mut d).other_file(), None, "place {part}");
    }
}

/// The sides of a figure that a person drags are no whole thousandths, and the block of its words is a share of them: the box of the words is that of the figure as the file has it. Every second
/// figure has sides that end in five thousandths, whose shares end in a half of one.
#[test]
fn the_words_beside_a_figure_of_any_size_have_one_box_in_both_files() {
    for part in 1..12 {
        let mut d = Drawing::new();
        let step = f64::from(part);
        let sides = if part % 2 == 1 { [20.0 + 3.4567 * step, 24.0 + 2.7319 * step] } else { [30.005 + step, 36.015 + step] };
        for (ix, master) in [0.0, 1.0, 2.0].into_iter().zip(["start-event", "gateway", "data-object"]) {
            let id = d.drop_at(1, master, "Order received", [1.5 + ix * 1.6 + 0.000_013 * step, 6.0 - ix * 0.7 - 0.000_029 * step]);
            for (cell, side) in ["Width", "Height"].into_iter().zip(sides) {
                run(&mut d.s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": format!("{} in", side / 96.0)}));
            }
        }
        assert_eq!(Journey::of(&mut d).other_file(), None, "sides of {sides:?}");
    }
}

/// A person moves the words of a task over it.
#[test]
fn the_words_of_a_task_stay_where_a_person_put_them() {
    let mut d = Drawing::new();
    let task = d.drop_at(1, "task", "Pay", [2.0, 5.0]);
    for (cell, formula) in [("TxtPinY", "Height*1.654321"), ("TxtHeight", "Height*0.4")] {
        run(&mut d.s, "sheet.set_cell", json!({"id": task, "cell": cell, "formula": formula}));
    }
    assert_eq!(Journey::of(&mut d).other_file(), None);
}
