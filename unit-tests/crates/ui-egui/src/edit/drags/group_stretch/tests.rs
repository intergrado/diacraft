//! What the preview of a group's handles draws is what `shape.resize` leaves, to a millionth of an inch, for every `ResizeMode`.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::*;

const WORDS: [&str; 3] = ["group", "reposition", "scale"];

struct Drawing {
    session: Session,
    page: u32,
}

impl Drawing {
    fn new() -> Drawing {
        let mut session = Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let page = session.document().unwrap().pages.get(0).unwrap().id;
        // Auto Size off: a flipped group grows leftwards, and a page that grows on the left moves its origin and every shape with it, under the places
        // compared here. On screen nothing moves, as the window's view follows that shift.
        session.execute("page.auto_size", &json!({"on": false, "page": page})).unwrap();
        Drawing { session, page }
    }

    fn run(&mut self, id: &str, params: Value) -> Value {
        self.session.execute(id, &params).unwrap_or_else(|e| panic!("`{id}` failed: {e}"))
    }

    fn id_of(answer: &Value) -> u32 {
        u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
    }

    /// A rectangle drawn with the tool, lower left (`x`, `y`), `w` by `h` inches.
    fn drawn(&mut self, x: f64, y: f64, w: f64, h: f64) -> u32 {
        let answer = self.run("shape.draw", json!({"page": self.page, "tool": "rectangle", "points": [[x, y], [x + w, y + h]]}));
        Drawing::id_of(&answer)
    }

    fn group(&mut self, ids: &[u32]) -> u32 {
        let answer = self.run("shape.group", json!({"ids": ids, "page": self.page}));
        Drawing::id_of(&answer)
    }

    fn mode(&mut self, id: u32, word: &str) {
        self.run("shape.set_behavior", json!({"ids": [id], "in_group": word, "page": self.page}));
    }

    fn scene(&self) -> Scene {
        Scene::build_all(self.session.document().unwrap(), self.page, self.session.revision()).unwrap()
    }

    /// The group dragged by its handles to `(kx, ky)` times its size from the corner at (0, 0) of its frame: what the preview draws is what the release leaves, path by path.
    fn assert_preview_is_release(&mut self, group: u32, (kx, ky): (f64, f64), what: &str) {
        let scene = self.scene();
        let basis = scene.get(group).unwrap().basis().unwrap();
        let (lo, hi) = ((0.0, 0.0), (basis.w * kx, basis.h * ky));
        let shown = resized_paths(&scene, group, basis, (lo, hi));
        let corner = basis.to_page(lo);
        let params = json!({"page": self.page, "id": group, "x": corner.0, "y": corner.1, "width": hi.0 - lo.0, "height": hi.1 - lo.1});
        self.run("shape.resize", params);
        let after = self.scene();
        let now: Vec<Vec<P>> = preview_items(&after, &[group]).into_iter().flat_map(preview_paths).collect();
        assert_eq!(shown.len(), now.len(), "{what}: paths");
        for (k, (preview, released)) in shown.iter().zip(&now).enumerate() {
            assert_eq!(preview.len(), released.len(), "{what}: path {k}");
            for (p, q) in preview.iter().zip(released) {
                assert!((p.0 - q.0).abs() < 1.0e-6 && (p.1 - q.1).abs() < 1.0e-6, "{what}: path {k}: the preview at {p:?}, the shape at {q:?}");
            }
        }
    }
}

#[test]
fn a_member_in_each_mode_is_drawn_as_the_release_leaves_it() {
    for word in WORDS {
        for factors in [(2.0, 1.5), (0.5, 0.75)] {
            let mut d = Drawing::new();
            let plain = d.drawn(1.0, 1.0, 2.0, 1.0);
            let turned = d.drawn(5.0, 1.0, 1.0, 1.0);
            d.run("shape.rotate", json!({"ids": [turned], "angle": 30.0, "page": d.page}));
            d.run("shape.flip", json!({"ids": [turned], "axis": "horizontal", "page": d.page}));
            let g = d.group(&[plain, turned]);
            d.mode(plain, word);
            d.mode(turned, word);
            d.assert_preview_is_release(g, factors, &format!("{word} {factors:?}"));
        }
    }
}

#[test]
fn the_members_of_a_turned_or_flipped_group_are_drawn_as_the_release_leaves_them() {
    for (turn, flip) in [(30.0, false), (0.0, true), (-45.0, true)] {
        let mut d = Drawing::new();
        let a = d.drawn(1.0, 1.0, 2.0, 1.0);
        let b = d.drawn(4.0, 2.0, 1.0, 1.0);
        let g = d.group(&[a, b]);
        d.mode(a, "reposition");
        if turn != 0.0 {
            d.run("shape.rotate", json!({"ids": [g], "angle": turn, "page": d.page}));
        }
        if flip {
            d.run("shape.flip", json!({"ids": [g], "axis": "horizontal", "page": d.page}));
        }
        d.assert_preview_is_release(g, (2.0, 1.5), &format!("turned {turn}, flipped {flip}"));
    }
}

#[test]
fn a_group_in_a_group_is_drawn_as_the_release_leaves_it() {
    for (inner_word, m_word) in [("reposition", "group"), ("group", "reposition"), ("scale", "group"), ("group", "group")] {
        let mut d = Drawing::new();
        let m = d.drawn(1.0, 1.0, 1.0, 1.0);
        let o = d.drawn(2.5, 1.5, 0.5, 0.5);
        let inner = d.group(&[m, o]);
        let n = d.drawn(5.0, 1.0, 1.0, 1.0);
        let outer = d.group(&[inner, n]);
        // The outer group's own mode says nothing of its members.
        d.mode(outer, "reposition");
        d.mode(inner, inner_word);
        d.mode(m, m_word);
        d.mode(o, "scale");
        d.assert_preview_is_release(outer, (2.0, 2.5), &format!("inner {inner_word}, member {m_word}"));
    }
}

/// A line is carried by its ends whatever its mode, a size tied to the group by a formula follows it whatever the mode, and a text box keeps its size as a rectangle does.
#[test]
fn a_line_a_tied_size_and_a_text_box_are_drawn_as_the_release_leaves_them() {
    let mut d = Drawing::new();
    let line = Drawing::id_of(&d.run("shape.draw", json!({"page": d.page, "tool": "line", "points": [[1.0, 1.0], [3.0, 2.0]]})));
    let tied = d.drawn(4.0, 1.0, 1.0, 1.0);
    let text = Drawing::id_of(&d.run("text.box", json!({"page": d.page, "x": 6.0, "y": 1.5, "width": 1.0, "height": 0.5, "text": "kept"})));
    let g = d.group(&[line, tied, text]);
    d.run("sheet.set_cell", json!({"id": tied, "page": d.page, "cell": "Width", "formula": format!("Sheet.{g}!Width*0.2")}));
    // Its mode as a file holds it: the Behavior tab's choice would write numbers over a tie of this form.
    d.run("sheet.set_cell", json!({"id": tied, "page": d.page, "cell": "ResizeMode", "formula": "1"}));
    d.mode(text, "reposition");
    d.run("sheet.set_cell", json!({"id": line, "page": d.page, "cell": "ResizeMode", "formula": "1"}));
    d.assert_preview_is_release(g, (1.5, 2.0), "a line, a tie and a text box");
}

/// The members a group made of dropped shapes holds are tied to it, so they follow its size in the preview as they do at the release.
#[test]
fn dropped_shapes_that_follow_their_group_by_ties_are_drawn_as_the_release_leaves_them() {
    for word in WORDS {
        let mut d = Drawing::new();
        let a = Drawing::id_of(&d.run("shape.drop", json!({"master": "rectangle", "page": d.page, "x": 2.0, "y": 2.0})));
        let b = Drawing::id_of(&d.run("shape.drop", json!({"master": "rectangle", "page": d.page, "x": 5.0, "y": 2.0})));
        let g = d.group(&[a, b]);
        d.mode(a, word);
        d.assert_preview_is_release(g, (2.0, 1.5), word);
    }
}
