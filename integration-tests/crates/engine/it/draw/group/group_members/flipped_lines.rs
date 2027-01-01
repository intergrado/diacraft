//! **A line and a connector go into and out of a flipped group** (`docs/commands/shapes.md`): what is drawn stays where it is, the ends, the path with its bends and
//! arcs, the line ends and the words, what is glued stays glued, and one Undo gives the drawing back.

use super::*;
use crate::draw::group::group::{end_on_page, route_on_page};
use diacraft_engine::schedule::seams::follows_another;
use diacraft_engine::stencil::stencils;

const AXES: [&str; 2] = ["horizontal", "vertical"];

/// Two rectangles in a group flipped along `axis`, and a rectangle beside the group at (9, 7): the drawing, the group and its two members.
fn flipped(axis: &str) -> (Session, u32, [u32; 2]) {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 4.0));
    box_at(&mut s, 9.0, 7.0);
    let g = group(&mut s, &[a, b]);
    run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
    (s, g, [a, b])
}

fn drawn(s: &mut Session, tool: &str, from: P, to: P) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})))
}

/// A line, an arc and a line with words and line ends, none glued, clear of the boxes.
fn lines(s: &mut Session) -> Vec<u32> {
    let plain = drawn(s, "line", (1.0, 5.0), (4.0, 6.0));
    let arc = drawn(s, "arc", (5.0, 6.0), (8.0, 5.5));
    let lettered = drawn(s, "line", (1.0, 0.6), (7.0, 1.0));
    run(s, "shape.set_text", json!({"id": lettered, "text": "upright"}));
    run(s, "shape.format", json!({"ids": [lettered], "begin_arrow": 2, "end_arrow": 4}));
    vec![plain, arc, lettered]
}

fn ends(d: &Document, id: u32) -> [P; 2] {
    [end_on_page(d, id, "Begin"), end_on_page(d, id, "End")]
}

fn assert_ends(d: &Document, ids: &[u32], want: &[[P; 2]], what: &str) {
    for (id, want) in ids.iter().zip(want) {
        let got = ends(d, *id);
        assert!(got.iter().zip(want).all(|(g, w)| near_p(*g, *w)), "{what}: line {id} ends at {got:?}, want {want:?}");
    }
}

fn assert_route(d: &Document, id: u32, want: &[P], what: &str) {
    let got = route_on_page(d, id);
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| near_p(*g, *w)), "{what}: the route {got:?}, want {want:?}");
}

/// The formulas of the ends of line `id`, which glue gives, and the `Connect` rows from it.
fn glue(d: &Document, id: u32) -> (Vec<Option<String>>, usize) {
    let formulas = ["BeginX", "BeginY", "EndX", "EndY"].iter().map(|name| local(d, id, name).and_then(|(formula, _)| formula)).collect();
    (formulas, d.page(1).unwrap().connects.iter().filter(|c| c.from_sheet == id).count())
}

#[test]
fn a_line_goes_into_a_flipped_group_and_out_of_it_and_is_drawn_where_it_was() {
    for axis in AXES {
        let (mut s, g, _) = flipped(axis);
        let made = lines(&mut s);
        let was: Vec<[P; 2]> = made.iter().map(|id| ends(doc(&s), *id)).collect();
        let (picture, before) = (render(&s), snapshot(&s));
        run(&mut s, "shape.add_to_group", json!({"group": g, "ids": made}));
        assert!(made.iter().all(|id| members(doc(&s), g).contains(id)), "{axis}: the lines are members");
        assert_ends(doc(&s), &made, &was, &format!("{axis}: in"));
        assert_same_picture(&s, &picture, &format!("{axis}: lines put in the group"));
        assert_eq!(check_session(&s), Ok(()), "{axis}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{axis}: one Undo gives the drawing back");
        run(&mut s, "edit.redo", json!({}));
        run(&mut s, "shape.remove_from_group", json!({"ids": made}));
        assert_ends(doc(&s), &made, &was, &format!("{axis}: out"));
        assert_same_picture(&s, &picture, &format!("{axis}: lines taken out of the group"));
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

#[test]
fn ungroup_of_a_flipped_group_carries_a_connector_and_keeps_its_glue() {
    for (axis, by) in [("horizontal", 0), ("vertical", 0), ("horizontal", 30), ("vertical", -90)] {
        let mut s = blank_session();
        let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 4.0));
        let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        let g = group(&mut s, &[a, b, c]);
        if by != 0 {
            run(&mut s, "shape.rotate", json!({"ids": [g], "by": by}));
        }
        run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        let what = format!("{axis}, turned {by}");
        let (was, route, glued) = (ends(doc(&s), c), route_on_page(doc(&s), c), glue(doc(&s), c));
        let (picture, before) = (render(&s), snapshot(&s));
        run(&mut s, "shape.ungroup", json!({"ids": [g]}));
        assert_ends(doc(&s), &[c], &[was], &what);
        assert_route(doc(&s), c, &route, &what);
        assert_eq!(glue(doc(&s), c), glued, "{what}: the glue");
        assert_same_picture(&s, &picture, &what);
        assert_eq!(check_session(&s), Ok(()), "{what}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(snapshot(&s).document, before.document, "{what}: one Undo gives the drawing back");
    }
}

#[test]
fn a_connector_glued_inside_the_group_and_outside_it_goes_in_and_comes_out() {
    for axis in AXES {
        let (mut s, g, [a, _]) = flipped(axis);
        let beside = *top(doc(&s)).iter().find(|id| **id != g).unwrap();
        let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": beside}})));
        let (was, route, glued) = (ends(doc(&s), c), route_on_page(doc(&s), c), glue(doc(&s), c));
        let picture = render(&s);
        run(&mut s, "shape.add_to_group", json!({"group": g, "ids": [c]}));
        assert_ends(doc(&s), &[c], &[was], &format!("{axis}: in"));
        assert_route(doc(&s), c, &route, &format!("{axis}: in"));
        assert_eq!(glue(doc(&s), c), glued, "{axis}: the glue in the group");
        assert_same_picture(&s, &picture, &format!("{axis}: a connector put in the group"));
        run(&mut s, "shape.remove_from_group", json!({"ids": [c]}));
        assert_ends(doc(&s), &[c], &[was], &format!("{axis}: out"));
        assert_eq!(glue(doc(&s), c), glued, "{axis}: the glue out of the group");
        assert_same_picture(&s, &picture, &format!("{axis}: a connector taken out"));
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

#[test]
fn two_flips_of_groups_inside_each_other_and_a_flip_beside_a_turn_leave_the_lines_where_they_are() {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 4.0));
    let made = lines(&mut s);
    let beside = box_at(&mut s, 9.0, 7.0);
    let inner = group(&mut s, &[&[a, b], made.as_slice()].concat());
    let outer = group(&mut s, &[inner, beside]);
    run(&mut s, "shape.flip", json!({"ids": [inner], "axis": "horizontal"}));
    run(&mut s, "shape.flip", json!({"ids": [outer], "axis": "vertical"}));
    run(&mut s, "shape.rotate", json!({"ids": [outer], "by": 20}));
    let was: Vec<[P; 2]> = made.iter().map(|id| ends(doc(&s), *id)).collect();
    let picture = render(&s);
    run(&mut s, "shape.ungroup", json!({"ids": [outer]}));
    assert_ends(doc(&s), &made, &was, "out of the outer group");
    assert_same_picture(&s, &picture, "the outer group taken apart");
    run(&mut s, "shape.ungroup", json!({"ids": [inner]}));
    assert_ends(doc(&s), &made, &was, "out of the inner group");
    assert_same_picture(&s, &picture, "the inner group taken apart");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_whose_way_a_person_bent_keeps_it_out_of_a_flipped_group() {
    for axis in AXES {
        let mut s = blank_session();
        let (a, b) = (box_at(&mut s, 2.0, 2.0), box_at(&mut s, 6.0, 5.0));
        let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        run(&mut s, "connector.edit_path", json!({"id": c, "leg": 1, "to": 3.0}));
        let g = group(&mut s, &[a, b, c]);
        run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        let (route, picture) = (route_on_page(doc(&s), c), render(&s));
        run(&mut s, "shape.ungroup", json!({"ids": [g]}));
        assert_route(doc(&s), c, &route, axis);
        assert_same_picture(&s, &picture, &format!("{axis}: a bent way"));
    }
}

#[test]
fn a_line_in_a_flipped_group_is_copied_and_pasted_where_it_is_seen() {
    for axis in AXES {
        let (mut s, g, _) = flipped(axis);
        let line = drawn(&mut s, "line", (1.0, 5.0), (4.0, 6.0));
        run(&mut s, "shape.add_to_group", json!({"group": g, "ids": [line]}));
        let was = ends(doc(&s), line);
        run(&mut s, "edit.copy", json!({"ids": [line]}));
        let copy = u32::try_from(run(&mut s, "edit.paste", json!({}))["ids"][0].as_u64().unwrap()).unwrap();
        let got = ends(doc(&s), copy);
        let step = (got[0].0 - was[0].0, got[0].1 - was[0].1);
        assert!(near_p(got[1], (was[1].0 + step.0, was[1].1 + step.1)), "{axis}: the line pasted runs as it was seen: {got:?} against {was:?}");
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

/// The corners of the box of every shape with two ends of page `page`.
fn line_boxes(d: &Document, page: u32) -> Vec<[P; 4]> {
    fn walk(list: &diacraft_doc::ShapeList, d: &Document, page: u32, out: &mut Vec<[P; 4]>) {
        for shape in list.iter() {
            if shape.sheet.cell("BeginX").is_some() {
                out.push(shape_corners(d, page, shape.id).unwrap());
            }
            walk(&shape.children, d, page, out);
        }
    }
    let mut out = Vec::new();
    walk(&d.page(page).unwrap().shapes, d, page, &mut out);
    out
}

#[test]
fn lines_put_into_a_flipped_group_come_back_from_each_format_where_they_were() {
    let (mut s, g, _) = flipped("horizontal");
    let made = lines(&mut s);
    let boxes = line_boxes(doc(&s), 1);
    run(&mut s, "shape.add_to_group", json!({"group": g, "ids": made}));
    let dir = Dir::new();
    for name in ["lines.vsdx", "lines.odg", "lines.diacraft"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let d = t.document().unwrap();
        let got = line_boxes(d, d.pages.get(0).unwrap().id);
        // Each box as it was is one of the boxes read, in whatever order the file gives the shapes.
        let near_box = |a: &[P; 4], b: &[P; 4]| a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-3 && (p.1 - q.1).abs() < 1.0e-3);
        let same = got.len() == boxes.len() && boxes.iter().all(|want| got.iter().any(|read| near_box(read, want)));
        assert!(same, "{name}: {got:?}, want {boxes:?}");
    }
}

/// A line that a paste could not carry out of a flipped group is neither cut nor copied out of it: refused in words, with nothing changed. Catches a Cut that takes the line off the page and
/// leaves it on a clipboard that no page takes it from.
#[test]
fn a_line_that_cannot_be_mirrored_is_not_cut_out_of_a_flipped_group() {
    for axis in AXES {
        let mut s = blank_session();
        let a = box_at(&mut s, 2.0, 2.0);
        let line = id_of(&run(&mut s, "shape.drop", json!({"master": "center_drag_circle", "page": 1, "x": 4.0, "y": 5.0})));
        let plain = drawn(&mut s, "line", (1.0, 5.0), (4.0, 6.0));
        let g = group(&mut s, &[a, line, plain]);
        run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        let before = snapshot(&s);
        for command in ["edit.cut", "edit.copy"] {
            let e = s.execute(command, &json!({"ids": [line], "page": 1})).unwrap_err().to_string();
            assert!(e.contains("cannot be mirrored"), "{command}, {axis}: {e}");
            assert_unchanged(&s, &before, command);
        }
        // A line that can be mirrored goes as before.
        run(&mut s, "edit.cut", json!({"ids": [plain], "page": 1}));
        run(&mut s, "edit.paste", json!({"page": 1, "x": 3.0, "y": 8.0}));
        assert_eq!(check_session(&s), Ok(()), "{axis}");
    }
}

/// Every master of a shape with two ends, of every stencil: it goes into a flipped group and out of it drawn as it was, or it is refused and nothing changes. None is drawn
/// otherwise. A line drawn from its other side may differ by the least step of a color.
#[test]
fn every_line_master_goes_into_a_flipped_group_as_it_is_drawn_or_is_refused() {
    let masters: Vec<(&str, &str)> = stencils()
        .iter()
        .flat_map(|stencil| stencil.masters().iter().filter(|m| m.is_connector() && !follows_another(m.id)).map(move |m| (stencil.id, m.id)))
        .collect();
    let like = |a: &Rendered, b: &Rendered| {
        a.rgba_premul.len() == b.rgba_premul.len() && a.rgba_premul.iter().zip(&b.rgba_premul).all(|(x, y)| x.abs_diff(*y) <= 2)
    };
    let (mut wrong, mut carried, mut refused_masters) = (Vec::new(), 0, 0);
    for (stencil, master) in &masters {
        for axis in AXES {
            let (mut s, g, _) = flipped(axis);
            let drop = json!({"master": master, "stencil": stencil, "page": 1, "x": 4.0, "y": 7.0});
            let Ok(made) = s.execute("shape.drop", &drop) else { continue };
            let line = id_of(&made);
            let (picture, before) = (render(&s), snapshot(&s));
            match s.execute("shape.add_to_group", &json!({"group": g, "ids": [line]})) {
                Err(e) => {
                    refused_masters += 1;
                    assert!(e.to_string().contains("cannot be mirrored"), "{master}, {axis}: {e}");
                    assert_unchanged(&s, &before, master);
                }
                Ok(_) => {
                    carried += 1;
                    if !like(&render(&s), &picture) {
                        wrong.push(format!("{master}, {axis}: in the group"));
                    }
                    run(&mut s, "shape.remove_from_group", json!({"ids": [line]}));
                    if !like(&render(&s), &picture) {
                        wrong.push(format!("{master}, {axis}: out of the group"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "drawn otherwise ({carried} carried, {refused_masters} refused):\n{}", wrong.join("\n"));
    assert!(carried > 20, "{carried} carried, {refused_masters} refused");
}
