//! The name of a BPMN figure that stands under it: the top of its text block is on the lower edge of the figure at every size, and its lengths are on paper those of 1:1.

use diacraft_engine::Session;
use serde_json::json;

use crate::{blank_session, run};

/// The masters whose name hangs under the figure, as wide and as high as its words, with the margins of their block in points.
const WORD_SIZED: [(&str, f64); 5] =
    [("bpmn.start-event", 2.0), ("bpmn.intermediate-event", 2.0), ("bpmn.end-event", 2.0), ("bpmn.data-object", 2.0), ("bpmn.message", 4.0)];

/// The drawing lengths that stand for one of paper.
const SCALES: [f64; 2] = [1.0, 50.0];

/// How near two lengths on paper are to be one, in inches.
const NEAR: f64 = 1e-3;

/// A shape of `master` dropped on a page of 1:`scale`, and the shape that holds its name: its last member, or itself.
struct Dropped {
    s: Session,
    id: u64,
    name: u64,
    scale: f64,
}

impl Dropped {
    fn new(master: &str, scale: f64) -> Dropped {
        let mut s = blank_session();
        run(&mut s, "page.scale", json!({ "page": 1, "paper": 1, "paper_unit": "in", "drawing": scale, "drawing_unit": "in" }));
        let id = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0 * scale, "y": 4.0 * scale }))["id"].as_u64().unwrap();
        let shapes = &s.document().unwrap().page(1).unwrap().shapes;
        let shape = shapes.iter().find(|shape| u64::from(shape.id) == id).unwrap();
        let name = shape.children.iter().next_back().map_or(id, |member| u64::from(member.id));
        Dropped { s, id, name, scale }
    }

    fn number(&mut self, id: u64, cell: &str) -> f64 {
        run(&mut self.s, "sheet.cell", json!({ "page": 1, "id": id, "cell": cell }))["value"].as_f64().unwrap()
    }

    /// The cell `cell` of the shape that holds the name, on paper.
    fn paper(&mut self, cell: &str) -> f64 {
        self.number(self.name, cell) / self.scale
    }

    fn say(&mut self, text: &str) {
        run(&mut self.s, "shape.set_text", json!({ "page": 1, "id": self.name, "text": text }));
    }

    /// How far the top of the block stands above the lower edge of the figure, on paper.
    fn top(&mut self) -> f64 {
        self.paper("TxtPinY") - self.paper("TxtLocPinY") + self.paper("TxtHeight")
    }

    /// Makes the shape twice as wide and as high, round its middle.
    fn double(&mut self) {
        let [x, y, width, height] = ["PinX", "PinY", "Width", "Height"].map(|cell| self.number(self.id, cell));
        run(&mut self.s, "shape.resize", json!({ "page": 1, "id": self.id, "x": x, "y": y, "width": width * 2.0, "height": height * 2.0 }));
    }
}

#[test]
fn the_name_of_an_event_a_data_object_and_a_message_is_as_wide_as_its_words_and_hangs_from_the_lower_edge() {
    for (master, margin) in WORD_SIZED {
        for scale in SCALES {
            let what = format!("{master} at 1:{scale}");
            let mut shape = Dropped::new(master, scale);
            shape.say("Order");
            let (width, height) = (shape.paper("TxtWidth"), shape.paper("TxtHeight"));
            assert!(width < 1.0, "{what}: the words and no more: {width}");
            assert!((shape.number(shape.name, "LeftMargin") - margin).abs() < 1e-6, "{what}");
            assert!(shape.top().abs() < NEAR, "{what}: {}", shape.top());
            shape.say("Order from the web shop");
            assert!(shape.paper("TxtWidth") > width * 2.0, "{what}: a longer name is wider");
            assert!((shape.paper("TxtHeight") - height).abs() < NEAR, "{what}: and stays on one line");
            shape.double();
            assert!(shape.top().abs() < NEAR, "{what}, twice as large: {}", shape.top());
        }
    }
}

#[test]
fn the_name_of_a_gateway_has_a_block_of_one_size_under_the_diamond_with_the_words_at_its_top() {
    for scale in SCALES {
        let mut shape = Dropped::new("bpmn.gateway", scale);
        shape.say("Which way?");
        for doubled in [false, true] {
            if doubled {
                shape.double();
            }
            let what = format!("1:{scale}, doubled {doubled}");
            assert!((shape.paper("TxtWidth") - 0.8333).abs() < NEAR, "{what}: {}", shape.paper("TxtWidth"));
            assert!((shape.paper("TxtHeight") - 0.5625).abs() < NEAR, "{what}: {}", shape.paper("TxtHeight"));
            assert!(shape.top().abs() < NEAR, "{what}: {}", shape.top());
            assert_eq!(shape.number(shape.name, "VerticalAlign"), 0.0, "{what}");
            assert!((shape.number(shape.name, "TopMargin") - 2.0).abs() < 1e-6, "{what}");
        }
    }
}

#[test]
fn a_figure_with_no_name_has_a_block_wide_enough_to_type_in() {
    for master in ["bpmn.start-event", "bpmn.data-object", "bpmn.message"] {
        for scale in SCALES {
            let mut shape = Dropped::new(master, scale);
            assert!((shape.paper("TxtWidth") - 1.0).abs() < NEAR, "{master} at 1:{scale}: {}", shape.paper("TxtWidth"));
        }
    }
}

#[test]
fn a_dragged_handle_moves_the_name_of_an_event_by_as_much() {
    let mut event = Dropped::new("bpmn.intermediate-event", 1.0);
    event.say("Order");
    let height = event.number(event.id, "Height");
    run(&mut event.s, "sheet.set_cell", json!({ "page": 1, "id": event.id, "cell": "Controls.Row_1.Y", "formula": "Height*-1" }));
    let moved = (-1.0 - -0.302) * height;
    assert!((event.top() - moved).abs() < NEAR, "{}", event.top());
}
