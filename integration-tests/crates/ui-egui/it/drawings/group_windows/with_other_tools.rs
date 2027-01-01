//! The action tags, Repeat and Select by Type in the window of a group: each is about the members alone.

use egui_kittest::kittest::Queryable;

use super::*;
use crate::support::press;

/// A tag named First at the lower left corner of shape `id`, which shows always.
pub(super) fn tagged(s: &mut Session, id: u32) {
    let mut run = |command: &str, params: Value| {
        s.execute(command, &params).unwrap_or_else(|error| panic!("{command} {params}: {error}"));
    };
    run("sheet.add_section", json!({"id": id, "page": 1, "section": "SmartTags"}));
    run("sheet.add_row", json!({"id": id, "page": 1, "section": "SmartTags", "name": "First"}));
    for (cell, formula) in [("X", "0"), ("Y", "0"), ("DisplayMode", "2")] {
        run("sheet.set_cell", json!({"id": id, "page": 1, "cell": format!("SmartTags.First.{cell}"), "formula": formula}));
    }
}

/// The shapes whose tag is on view.
fn tags(w: &Window) -> Vec<String> {
    let mut names: Vec<String> = elements_named(w, "action_tag.").into_iter().map(|(name, ..)| name).collect();
    names.sort_unstable();
    names
}

/// The tags of the members show at the members' places, and a press on one opens its menu. Those of the group itself and of a shape beside it do not show.
#[test]
fn the_action_tags_of_the_members_alone_show_and_are_pressed() {
    let mut p = plan_with(|s, group| {
        let ids: Vec<u32> = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let member = id_of(&s.execute("shape.members", &json!({"id": group, "page": 1})).unwrap()["members"][1]);
        for id in ids.into_iter().chain([member]) {
            tagged(s, id);
        }
    });
    let of = |id: u32| format!("action_tag.{id}.First");
    let mut all = vec![of(p.circle), of(p.group), of(p.squares[1])];
    all.sort_unstable();
    assert_eq!(tags(&p.w), all, "on the page every one shows");
    p.open();
    run_command(&mut p.w, "view.zoom", json!({"percent": 60}));
    assert_eq!(tags(&p.w), [of(p.squares[1])], "in the window of the group those of its members");
    let button = p.w.state().element(&of(p.squares[1])).unwrap().rect;
    let corner = at(&p.w, 3.5, 2.5);
    assert!(button.distance_to_pos(corner) < 24.0, "{button:?} at {corner:?}");
    press(&mut p.w, &of(p.squares[1]));
    assert!(p.w.query_by_label("This tag has no actions.").is_some(), "its menu is open");
    show(&mut p.w, 1);
    assert_eq!(tags(&p.w), all, "the window of the page shows what it did");
}

/// Repeat makes one more member and never a shape beside the group, and repeats a change on the members selected there.
#[test]
fn repeat_works_among_the_members() {
    let mut p = Plan::opened();
    let top = on_page(&p.w);
    run_command(&mut p.w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[2.7, 2.6], [3.3, 3.2]]}));
    let steps = undo_steps(&p.w);
    run_command(&mut p.w, "edit.repeat", json!({}));
    assert_eq!((members(&p.w, p.group).len(), on_page(&p.w), undo_steps(&p.w)), (4, top.clone(), steps + 1), "one member more");
    let fill = |w: &mut Window, id: u32| command(w, "sheet.cell", json!({"id": id, "page": 1, "cell": "FillForegnd"}))["value"].clone();
    run_command(&mut p.w, "shape.format", json!({"ids": [p.squares[0]], "page": 1, "fill": "#008000"}));
    run_command(&mut p.w, "edit.select", json!({"ids": [p.squares[1]]}));
    run_command(&mut p.w, "edit.repeat", json!({}));
    assert_eq!(fill(&mut p.w, p.squares[1]), fill(&mut p.w, p.squares[0]), "the member selected took the fill");
    assert_eq!((members(&p.w, p.group).len(), on_page(&p.w)), (4, top));
}

/// A picture put on another page, repeated in the window of the group, is a member.
#[test]
fn a_picture_of_another_page_is_repeated_as_a_member() {
    let folder = crate::support::TempDir::new("group-window-picture");
    let path = folder.file("dot.svg");
    std::fs::write(&path, r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40" fill="#336699"/></svg>"##)
        .unwrap();
    let mut p = plan();
    run_command(&mut p.w, "window.insertPage", json!({}));
    run_command(&mut p.w, "insert.picture", json!({"path": path, "page": 2, "x": 3.0, "y": 3.0}));
    p.open();
    let top = on_page(&p.w);
    run_command(&mut p.w, "edit.repeat", json!({}));
    assert_eq!((members(&p.w, p.group).len(), on_page(&p.w)), (3, top));
}

/// The dialog counts the members on each layer and on none, and its OK selects members.
#[test]
fn select_by_type_counts_and_takes_the_members_alone() {
    let mut p = plan_with(|s, group| {
        let member = id_of(&s.execute("shape.members", &json!({"id": group, "page": 1})).unwrap()["members"][0]);
        s.execute("layer.add", &json!({"page": 1, "name": "Pumps"})).unwrap();
        s.execute("layer.assign", &json!({"ids": [member], "layers": ["Pumps"], "page": 1})).unwrap();
    });
    let choices = |w: &mut Window| {
        let told = command(w, "select.choices", json!({"page": 1}));
        (told["layers"][0]["count"].as_u64().unwrap(), told["no_layer"].as_u64().unwrap())
    };
    assert_eq!(choices(&mut p.w), (0, 2), "on the page the group and the circle, both on no layer");
    p.open();
    assert_eq!(choices(&mut p.w), (1, 1), "in the window of the group one square on the layer, and one on none");
    run_command(&mut p.w, "edit.selectByType", json!({"layers": ["Pumps"]}));
    assert_eq!(p.w.state().selection(), [p.squares[0]]);
    run_command(&mut p.w, "edit.selectByType", json!({"no_layer": true}));
    assert_eq!(p.w.state().selection(), [p.squares[1]]);
}
