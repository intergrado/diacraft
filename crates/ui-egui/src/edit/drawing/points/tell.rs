//! What a screen reader and `ui.inspect` are told of the Pencil's marks.

use diacraft_i18n::{filled, tl};
use egui::{Rect, Role, Sense, Ui, WidgetInfo, vec2};
use serde_json::{Value, json};

use super::marks::{Mark, VERTEX_HALF, ellipse_of, is_cut, marks, row_of};
use crate::app::DiacraftApp;
use crate::edit::geom::P;
use crate::edit::{Cx, inch};
use crate::panes::measure::length_text;

/// The most marks a screen reader is told of: a path of more is read from the ShapeSheet.
const MOST_NODES: usize = 256;

/// One mark as a screen reader is told of it.
struct Node {
    /// What tells it from every other mark: the section, the row and the control point (0 for the row's vertex).
    key: (u32, u32, u32),
    at: P,
    selected: bool,
    editable: bool,
}

impl DiacraftApp {
    /// Names each vertex to a screen reader "vertex n of m" and each control point "control point n of m" with its place in the page's measurement unit, and says which is selected.
    /// The nodes only read: they take no pointer and no keyboard focus, so the keys of the drawing stay the drawing's.
    pub(crate) fn points_accessibility(&self, ui: &Ui, cx: &Cx) {
        let (vertices, controls) = self.points_nodes(cx);
        let id = self.ui.edit.points.link.map(|l| l.id).or_else(|| self.points_listing().map(|l| l.id)).unwrap_or_default();
        let unit = cx.settings.ruler_unit;
        // i18n: What a screen reader says of a vertex of a path. {n}: its place; {total}: how many there are; {x} and {y}: where it is.
        let vertex = tl!("vertex {n} of {total}, at {x}, {y}");
        // i18n: What a screen reader says of a control point of a curve, of an ellipse or of a connector. {n}: its place; {total}: how many there are; {x} and {y}: where it is.
        let control = tl!("control point {n} of {total}, at {x}, {y}");
        for (form, nodes) in [(vertex, vertices), (control, controls)] {
            let total = nodes.len();
            for (i, node) in nodes.iter().enumerate() {
                let at = cx.screen_at(node.at);
                if !(at.x.is_finite() && at.y.is_finite()) {
                    continue;
                }
                let (x, y) = (length_text(node.at.0, unit), length_text(node.at.1, unit));
                let name = filled(form, &[("n", &(i + 1).to_string()), ("total", &total.to_string()), ("x", &x), ("y", &y)]);
                let rect = Rect::from_center_size(at, vec2(2.0 * VERTEX_HALF, 2.0 * VERTEX_HALF));
                ui.interact(rect, egui::Id::unique(("edit-point", id, node.key)), Sense::hover())
                    .widget_info(|| WidgetInfo::selected(Role::ListItem, node.editable, node.selected, name.clone()));
            }
        }
    }

    /// The vertices and the control points of the marks, at most [`MOST_NODES`] of each.
    fn points_nodes(&self, cx: &Cx) -> (Vec<Node>, Vec<Node>) {
        let (mut vertices, mut controls) = (Vec::new(), Vec::new());
        let chosen =
            |section: u32, row: u32, point: Option<u32>| self.ui.edit.points.vertex == Some((section, row)) && self.ui.edit.points.point == point;
        for m in self.points_listing().into_iter().flat_map(marks) {
            if !m.closing && !m.whole {
                let key = (m.section, m.row.row, 0);
                vertices.push(Node { key, at: m.row.at, selected: chosen(m.section, m.row.row, None), editable: m.row.editable });
            }
            for (number, at) in (1_u32..).zip(m.points) {
                let key = (m.section, m.row.row, number);
                controls.push(Node { key, at: *at, selected: chosen(m.section, m.row.row, Some(number)), editable: m.row.editable });
            }
        }
        if let Some(link) = self.ui.edit.points.link {
            vertices.extend([link.begin, link.end].into_iter().zip(1_u32..).map(|(at, n)| Node {
                key: (0, n, 0),
                at,
                selected: false,
                editable: true,
            }));
            controls.extend(self.link_middle(cx).map(|h| Node { key: (0, 0, 1), at: h.at, selected: false, editable: true }));
        }
        vertices.truncate(MOST_NODES);
        controls.truncate(MOST_NODES);
        (vertices, controls)
    }

    /// What `ui.inspect` tells of the marks: the shape, the vertex selected (with `point` the control point of its row instead), the arc whose handles show and each mark (`section`,
    /// `row`, `kind`, `at` in inches, `editable`, and `point` for a control point). A connector's marks are its two `end`s and its `leg`. The handles say whether the vertex lock lets
    /// them be dragged. `cut` says that the shape has more marks than are shown. `null` when the Pencil shows none.
    pub(crate) fn points_state(&self) -> Value {
        if let Some(link) = self.ui.edit.points.link {
            return self.link_state(link.id, link.begin, link.end);
        }
        let Some(listing) = self.points_listing() else { return Value::Null };
        let list: Vec<Value> = marks(listing).flat_map(|m| mark_states(&m)).collect();
        let handles = self.ui.edit.points.ecc.and_then(|(s, r)| {
            let e = ellipse_of(listing, s, r)?;
            let editable = row_of(listing, s, r).is_some_and(|r| r.editable);
            Some(json!({
                "centre": [inch(e.centre.0), inch(e.centre.1)],
                "major": [inch(e.major.0), inch(e.major.1)],
                "minor": [inch(e.minor.0), inch(e.minor.1)],
                "editable": editable
            }))
        });
        let points = &self.ui.edit.points;
        let cut = is_cut(listing);
        json!({"shape": listing.id, "vertex": points.vertex, "point": points.point, "ecc": points.ecc, "handles": handles, "marks": list, "cut": cut})
    }

    fn link_state(&self, id: u32, begin: P, end: P) -> Value {
        let mut list = vec![
            json!({"kind": "end", "end": "begin", "at": [inch(begin.0), inch(begin.1)], "editable": true}),
            json!({"kind": "end", "end": "end", "at": [inch(end.0), inch(end.1)], "editable": true}),
        ];
        if let Some(handle) = self.ui.page.and_then(|page| self.cx_of(page)).and_then(|cx| self.link_middle(&cx)) {
            list.push(json!({"kind": "leg", "leg": handle.leg, "at": [inch(handle.at.0), inch(handle.at.1)], "editable": true}));
        }
        json!({"shape": id, "vertex": null, "point": null, "ecc": null, "handles": null, "marks": list, "cut": false})
    }
}

/// The entries of `ui.inspect` for one row: its vertex, its control points and its middle mark.
fn mark_states(m: &Mark<'_>) -> Vec<Value> {
    let entry =
        |kind: &str, at: P| json!({"section": m.section, "row": m.row.row, "kind": kind, "at": [inch(at.0), inch(at.1)], "editable": m.row.editable});
    let mut out = Vec::new();
    if !m.closing && !m.whole {
        out.push(entry("vertex", m.row.at));
    }
    for (number, at) in (1_u32..).zip(m.points) {
        let mut point = entry("point", *at);
        if let Some(map) = point.as_object_mut() {
            map.insert("point".to_owned(), json!(number));
        }
        out.push(point);
    }
    if let Some(c) = m.control {
        out.push(entry("control", c));
    }
    out
}
