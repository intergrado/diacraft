//! A command run inside a group (`shape.in_group`; `docs/commands/shapes.md`, "A command inside a group"): what it makes is a member, in one step that
//! has its own name, and what it looks for on the page it looks for among the members. Every refusal is in words and changes nothing.

use super::*;
use crate::draw::pictures::pictures::real_png;

/// A drawing with a group of two 2 by 1 rectangles at (2, 3) and (5, 3), and a rectangle beside it at (9, 6): the group, its members and the one beside.
fn plan() -> (Session, u32, [u32; 2], u32) {
    let mut s = blank_session();
    let (a, b) = (box_at(&mut s, 2.0, 3.0), box_at(&mut s, 5.0, 3.0));
    let beside = box_at(&mut s, 9.0, 6.0);
    let g = group(&mut s, &[a, b]);
    (s, g, [a, b], beside)
}

/// Runs `command` inside the group `group` of page 1.
fn inside(s: &mut Session, group: u32, command: &str, params: Json) -> Json {
    run(s, "shape.in_group", json!({"group": group, "page": 1, "command": command, "params": params}))
}

fn refused_inside(s: &mut Session, group: u32, command: &str, params: Json) -> String {
    refused(s, "shape.in_group", json!({"group": group, "page": 1, "command": command, "params": params}))
}

fn undo_steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// Checks that `command` inside the group made members and nothing else: no new shape on the page, one step with the name it has on the page, the other shapes where they were, and Undo gives
/// the drawing back. → the shapes it made.
fn makes_members(s: &mut Session, g: u32, had: &[u32], command: &str, params: Json) -> Vec<u32> {
    let before = snapshot(s);
    run(s, command, params.clone());
    let label = s.history().unwrap().next_undo_label().unwrap().to_owned();
    run(s, "edit.undo", json!({}));
    let (on_page, stood): (_, Vec<_>) = (top(doc(s)), had.iter().map(|id| corners(doc(s), *id)).collect());
    let steps = undo_steps(s);
    inside(s, g, command, params);
    assert_eq!(top(doc(s)), on_page, "{command}: nothing beside the group is new");
    let made: Vec<u32> = members(doc(s), g).into_iter().filter(|id| !had.contains(id)).collect();
    assert!(!made.is_empty(), "{command}: a member is made");
    assert_eq!(undo_steps(s), steps + 1, "{command}: one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some(label.as_str()), "{command}: the step has the name it has on the page");
    for (id, want) in had.iter().zip(stood) {
        assert_corners(command, doc(s), *id, want);
    }
    assert_eq!(check_session(s), Ok(()), "{command}");
    run(s, "edit.undo", json!({}));
    assert_eq!(snapshot(s).document, before.document, "{command}: one Undo gives the drawing back");
    run(s, "edit.redo", json!({}));
    made
}

#[test]
fn every_command_that_makes_a_shape_makes_a_member_in_one_step_with_its_own_name() {
    let folder = Dir::new();
    let picture = folder.path("dot.png");
    std::fs::write(&picture, real_png(8, 8)).unwrap();
    let making = [
        ("shape.drop", json!({"master": "ellipse", "page": 1, "x": 3.5, "y": 6.0})),
        ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.5, 4.0], [4.5, 5.0]]})),
        ("text.box", json!({"page": 1, "x": 3.5, "y": 5.0, "text": "Pump"})),
        ("shape.duplicate", json!({"ids": [1], "page": 1})),
        ("callout.insert", json!({"x": 3.5, "y": 6.0, "style": "speech_box", "page": 1})),
        ("insert.picture", json!({"path": picture, "page": 1, "x": 3.0, "y": 5.0})),
        ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}, "page": 1})),
        ("connector.autoconnect", json!({"from": 1, "direction": "up", "master": "hexagon", "page": 1})),
        (
            "shape.array",
            json!({"ids": [1], "rows": 2, "row_spacing": 2, "columns": 1, "column_spacing": 1, "between": "edges", "match_rotation": false, "page": 1}),
        ),
        ("shape.offset", json!({"ids": [1], "distance": 0.25, "page": 1})),
        ("edit.paste", json!({"page": 1, "x": 3.5, "y": 6.0})),
    ];
    for (command, params) in making {
        let (mut s, g, had, beside) = plan();
        assert_eq!(had, [1, 2]);
        run(&mut s, "edit.copy", json!({"ids": [beside], "page": 1}));
        makes_members(&mut s, g, &had, command, params);
    }
}

/// A copy of a shape of another page to the page of the group becomes a member, where it stands on its own page.
#[test]
fn a_copy_from_another_page_becomes_a_member() {
    let (mut s, g, had, _) = plan();
    run(&mut s, "page.add", json!({}));
    let there = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 2, "x": 3.5, "y": 6.0})));
    makes_members(&mut s, g, &had, "shape.transfer_page", json!({"ids": [there], "page": 2, "to": 1, "copy": true}));
    assert_eq!(doc(&s).page(2).unwrap().shapes.len(), 1, "the shape itself stays on its page");
}

/// A command that names no page works on the page of the group, also when the group is not on the first one, alone and in a batch.
#[test]
fn a_command_that_names_no_page_works_on_the_page_of_the_group() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({}));
    let mut drop = |x: f64| id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 2, "x": x, "y": 3.0})));
    let ids = [drop(2.0), drop(5.0)];
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": ids, "page": 2})));
    let folder = Dir::new();
    let picture = folder.path("dot.png");
    std::fs::write(&picture, real_png(8, 8)).unwrap();
    run(&mut s, "shape.in_group", json!({"group": g, "page": 2, "command": "insert.picture", "params": {"path": picture}}));
    let batch = json!({"commands": [{"command": "insert.picture", "params": {"path": picture}}]});
    run(&mut s, "shape.in_group", json!({"group": g, "page": 2, "command": "command.batch", "params": batch}));
    let d = doc(&s);
    let at = d.find_shape(Owner::Page(2), g).unwrap();
    assert_eq!((d.shape(&at).unwrap().children.len(), d.page(1).unwrap().shapes.len(), d.page(2).unwrap().shapes.len()), (4, 0, 1));
}

/// What a command takes out of the group stays out: a member that Remove from Group takes, and the members of the group itself when it is taken apart, with the shape that keeps its words.
#[test]
fn what_a_command_takes_out_of_the_group_stays_on_the_page() {
    let (mut s, g, had, beside) = plan();
    inside(&mut s, g, "shape.remove_from_group", json!({"ids": [had[0]], "page": 1}));
    assert_eq!((members(doc(&s), g), top(doc(&s)).len()), (vec![had[1]], 3));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.set_text", json!({"id": g, "page": 1, "text": "PUMPS"}));
    inside(&mut s, g, "shape.ungroup", json!({"ids": [g], "page": 1}));
    let on_page = top(doc(&s));
    assert_eq!(on_page, [had[0], had[1], g, beside], "the shape that was the group stays in front of its members, for it has words");
    let left = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), g).unwrap()).unwrap();
    assert!(left.children.is_empty() && left.text.is_some());
}

#[test]
fn a_batch_of_making_commands_is_one_step_with_the_name_of_the_batch() {
    let (mut s, g, had, _) = plan();
    let commands = json!([
        {"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}},
        {"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 5.0, "y": 6.0}},
    ]);
    let steps = undo_steps(&s);
    inside(&mut s, g, "command.batch", json!({"commands": commands, "label": "Two Pumps"}));
    assert_eq!((members(doc(&s), g).len(), top(doc(&s)).len(), undo_steps(&s)), (had.len() + 2, 2, steps + 1));
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Two Pumps"));
}

/// A shape drawn beside the members is drawn where it was put, in a turned group too, and the group fits it.
#[test]
fn a_shape_made_inside_a_turned_group_draws_where_it_was_put() {
    let (mut s, g, had, _) = plan();
    run(&mut s, "shape.rotate", json!({"ids": [g], "by": 30}));
    let made = makes_members(&mut s, g, &had, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[6.0, 6.0], [7.0, 6.5]]}));
    let box_of = bounds(&[corners(doc(&s), made[0])]);
    assert!(near(box_of.0, 6.0) && near(box_of.1, 6.0) && near(box_of.2, 7.0) && near(box_of.3, 6.5), "{box_of:?}");
}

#[test]
fn a_shape_made_inside_a_group_of_a_group_is_a_member_of_the_inner_one() {
    let (mut s, inner, had, beside) = plan();
    let outer = group(&mut s, &[inner, beside]);
    let stood = corners(doc(&s), beside);
    makes_members(&mut s, inner, &had, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 7.0}));
    assert_eq!(members(doc(&s), outer).len(), 2, "the outer group has no new member of its own");
    assert_corners("the member of the outer group", doc(&s), beside, stood);
}

/// A selection by type or by region, and the counts of the Select by Type dialog, are of the members alone.
#[test]
fn a_selection_inside_a_group_takes_members_alone() {
    let (mut s, g, had, beside) = plan();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}));
    let by_type = json!({"types": ["shape", "group", "guide"], "page": 1});
    assert_eq!(inside(&mut s, g, "select.by_type", by_type.clone())["ids"], json!(had));
    let region = json!({"rect": [0.0, 0.0, 11.0, 8.5], "page": 1});
    assert_eq!(inside(&mut s, g, "select.by_region", region.clone())["ids"], json!(had));
    let on_the_page = run(&mut s, "select.by_region", region);
    assert!(on_the_page["ids"].as_array().unwrap().contains(&json!(beside)), "the page's own list is as it was: {on_the_page}");
    let steps = undo_steps(&s);
    let choices = inside(&mut s, g, "select.choices", json!({"page": 1}));
    let count = |word: &str| choices["types"].as_array().unwrap().iter().find(|t| t["word"] == word).map(|t| t["count"].clone());
    assert_eq!((count("shape"), count("guide")), (Some(json!(2)), Some(json!(0))));
    assert_eq!(undo_steps(&s), steps, "a query is no step");
}

/// The snap lines a shape up with the members, and with neither a guide nor a shape of the page.
#[test]
fn the_snap_inside_a_group_meets_neither_a_guide_nor_a_shape_of_the_page() {
    let (mut s, g, _, _) = plan();
    run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 7.13}));
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false}));
    let at_guide = json!({"page": 1, "x": 7.14, "y": 5.1});
    assert!(near(run(&mut s, "snap.at", at_guide.clone())["x"].as_f64().unwrap(), 7.13), "on the page the guide takes it");
    assert!(near(inside(&mut s, g, "snap.at", at_guide)["x"].as_f64().unwrap(), 7.14), "in the group nothing does");
}

/// A shape dropped, pasted, duplicated or made by AutoConnect inside a group joins no container of the page, which the same command on the page does.
#[test]
fn what_is_made_inside_a_group_joins_no_container_of_the_page() {
    // A container that the shape an arrow starts at is not in stands in the way of the new one, so on the page the arrow starts at the shape beside the group, in the container.
    let arrow = |from: u32, way: &str| json!({"from": from, "direction": way, "master": "hexagon", "page": 1});
    for (command, on_page, params) in [
        ("shape.drop", None, json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 6.0})),
        ("shape.draw", None, json!({"page": 1, "tool": "rectangle", "points": [[3.5, 5.5], [4.5, 6.5]]})),
        ("edit.paste", None, json!({"page": 1, "x": 4.0, "y": 6.0})),
        ("shape.duplicate", None, json!({"ids": [1], "page": 1, "dx": 2.0, "dy": 3.0})),
        ("connector.autoconnect", Some(arrow(3, "left")), arrow(1, "up")),
    ] {
        let (mut s, g, had, beside) = plan();
        assert_eq!(beside, 3);
        run(&mut s, "edit.copy", json!({"ids": [beside], "page": 1}));
        let container = run(&mut s, "container.add", json!({"x": 5.6, "y": 6.3, "width": 10.2, "height": 5.4, "page": 1}));
        let container = u32::try_from(container["id"].as_u64().unwrap()).unwrap();
        let holds = |s: &mut Session| run(s, "container.select_contents", json!({"ids": [container], "page": 1}))["ids"].as_array().unwrap().len();
        let held = holds(&mut s);
        run(&mut s, command, on_page.unwrap_or_else(|| params.clone()));
        assert!(holds(&mut s) > held, "{command}: on the page the container takes it");
        run(&mut s, "edit.undo", json!({}));
        let stood = corners(doc(&s), container);
        let made = makes_members(&mut s, g, &had, command, params);
        assert_corners("the container", doc(&s), container, stood);
        assert_eq!(holds(&mut s), held, "{command}: inside the group it does not");
        // From its lowest corner to its highest one.
        let height = |id: u32| corners(doc(&s), id).iter().fold((f64::MAX, f64::MIN), |(low, high), at| (low.min(at.1), high.max(at.1)));
        let around = height(container);
        assert!(made.iter().any(|id| height(*id).0 > around.0 && height(*id).1 < around.1), "{command}: though it stands in it");
    }
}

/// A shape dropped inside a group on a connector of the page does not cut it.
#[test]
fn a_drop_inside_a_group_cuts_no_connector_of_the_page() {
    // A page that DiaCraft makes has the switch for it on.
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    let had = [box_at(&mut s, 2.0, 1.5), box_at(&mut s, 5.0, 1.5)];
    let g = group(&mut s, &had);
    let (left, right) = (box_at(&mut s, 2.0, 5.0), box_at(&mut s, 8.0, 5.0));
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": left}, "to": {"id": right}, "page": 1})));
    let drop = json!({"master": "rectangle", "page": 1, "x": 5.0, "y": 5.0});
    assert!(run(&mut s, "shape.drop", drop.clone())["split"].is_object(), "on the page it is cut");
    run(&mut s, "edit.undo", json!({}));
    let count = top(doc(&s)).len();
    makes_members(&mut s, g, &had, "shape.drop", drop);
    assert_eq!(top(doc(&s)).len(), count, "no second connector");
    assert!(top(doc(&s)).contains(&connector));
}

#[test]
fn a_command_that_works_on_more_than_the_shapes_of_one_page_is_refused_in_words() {
    let (mut s, g, had, _) = plan();
    for (command, params) in [
        ("page.add", json!({})),
        ("theme.apply", json!({"theme": "tidepool"})),
        ("shape.transfer_page", json!({"ids": [had[0]], "to": 1})),
        ("shape.in_group", json!({"group": g, "command": "shape.drop"})),
        ("command.batch", json!({"commands": [{"command": "page.add", "params": {}}]})),
        // It makes no shape, and with none named the link is the page's own.
        ("edit.paste_hyperlink", json!({"address": "https://example.com/a", "ids": had})),
    ] {
        let words = refused_inside(&mut s, g, command, params);
        assert!(words.contains(&format!("`{command}` does not run inside a group")), "{words}");
    }
    assert!(refused_inside(&mut s, g, "no.such", json!({})).contains("no.such"));
    let words = refused_inside(&mut s, g, "shape.drop", json!({"master": "rectangle", "page": 2, "x": 1, "y": 1}));
    assert!(words.contains("names another page"), "{words}");
    let elsewhere = json!({"commands": [{"command": "shape.drop", "params": {"master": "rectangle", "page": 2, "x": 1, "y": 1}}]});
    let words = refused_inside(&mut s, g, "command.batch", elsewhere);
    assert!(words.contains("names another page"), "{words}");
    let words = refused(&mut s, "shape.in_group", json!({"group": had[0], "command": "shape.drop"}));
    assert!(words.contains("is not a group"), "{words}");
}

/// A group that cannot take a shape refuses the whole command, and nothing is left on the page; what the lock leaves free is done.
#[test]
fn a_group_that_can_take_no_shape_refuses_the_whole_command() {
    let (mut s, g, had, _) = plan();
    lock(&mut s, g, "LockGroup", "1");
    let drop = json!({"master": "rectangle", "page": 1, "x": 3.5, "y": 6.0});
    let words = refused_inside(&mut s, g, "shape.drop", drop.clone());
    assert!(words.contains("lock"), "{words}");
    inside(&mut s, g, "shape.format", json!({"ids": [had[0]], "fill": "#336699", "page": 1}));
    inside(&mut s, g, "shape.move", json!({"ids": [had[0]], "dx": 0.0, "dy": 0.5, "page": 1}));
    assert!(near(corners(doc(&s), had[0])[0].1, 3.0), "a member has a new place: {:?}", corners(doc(&s), had[0]));

    // A flipped group takes a line drawn inside it as any other shape.
    let (mut s, g, had, _) = plan();
    run(&mut s, "shape.flip", json!({"ids": [g], "axis": "horizontal"}));
    makes_members(&mut s, g, &had, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 5.0], [4.0, 5.0]]}));
    inside(&mut s, g, "shape.drop", drop);
}

#[test]
fn a_group_on_a_locked_layer_takes_no_shape() {
    let (mut s, g, _, _) = plan();
    run(&mut s, "layer.add", json!({"page": 1, "name": "Pumps"}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": [0], "page": 1}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": 0, "lock": true}));
    let words = refused_inside(&mut s, g, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.5, "y": 6.0}));
    assert!(words.contains("locked"), "{words}");
}

/// An item of a shape's own menu that calls `OPENGROUPWIN()` asks for the window of the group and writes nothing. On a shape that is no group it cannot be chosen, and the words say why.
#[test]
fn an_item_that_opens_the_window_of_a_group_can_be_chosen_on_a_group_alone() {
    let (mut s, g, _, beside) = plan();
    for id in [g, beside] {
        run(&mut s, "sheet.add_section", json!({"id": id, "page": 1, "section": "Actions"}));
        run(&mut s, "sheet.add_row", json!({"id": id, "page": 1, "section": "Actions", "name": "Look"}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Actions.Look.Menu", "formula": "\"Look Inside\""}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Actions.Look.Action", "formula": "OPENGROUPWIN()"}));
    }
    let steps = undo_steps(&s);
    let answer = run(&mut s, "shape.run_action", json!({"id": g, "page": 1, "row": "Look"}));
    assert_eq!((answer["effect"].clone(), answer["opens"].clone()), (json!("group_window"), json!("group_window")));
    assert_eq!(undo_steps(&s), steps, "nothing is written");
    let words = refused(&mut s, "shape.run_action", json!({"id": beside, "page": 1, "row": "Look"}));
    assert!(words.contains("the shape is not a group"), "{words}");
}

// ---- the picture of the members alone -------------------------------------------------------------------------------------------------------

/// The picture of page 1 with the members of `group` alone, or of the whole page.
fn picture_of(s: &Session, group: Option<u32>) -> Rendered {
    let d = s.document().unwrap();
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_group(group);
    renderer.render(d, 1, &View::fit_page(d, 1, PX_PER_INCH).unwrap())
}

/// The members of a flipped group inside a group are drawn as they are on the page: the picture is that of a page which holds these members and nothing else. Neither the group's own words nor
/// the other member of the outer group nor the shape beside is in it.
#[test]
fn the_members_of_a_group_are_drawn_alone_where_they_stand() {
    let (mut s, inner, had, beside) = plan();
    run(&mut s, "shape.format", json!({"ids": [had[0]], "fill": "#336699"}));
    run(&mut s, "shape.flip", json!({"ids": [inner], "axis": "horizontal"}));
    let other = box_at(&mut s, 2.0, 7.0);
    let outer = group(&mut s, &[inner, other]);
    run(&mut s, "shape.set_text", json!({"id": inner, "text": "PUMPS"}));
    run(&mut s, "shape.set_text", json!({"id": outer, "text": "HOUSE"}));
    let (page, alone) = (picture_of(&s, None), picture_of(&s, Some(inner)));
    assert!(alone.skipped.is_empty() && alone.rgba_premul != page.rgba_premul);
    // A page that has these two members alone.
    run(&mut s, "shape.set_text", json!({"id": inner, "text": ""}));
    run(&mut s, "shape.set_text", json!({"id": outer, "text": ""}));
    run(&mut s, "shape.delete", json!({"ids": [beside, other]}));
    let only = picture_of(&s, None);
    let off = only.rgba_premul.iter().zip(&alone.rgba_premul).filter(|(a, b)| a != b).count();
    assert_eq!(off, 0, "{off} bytes of the picture differ");
    // A group that is not there draws nothing, and the page is drawn again with none named.
    let paper = picture_of(&s, Some(4000));
    assert!(paper.rgba_premul != alone.rgba_premul && paper.skipped.is_empty());
}
