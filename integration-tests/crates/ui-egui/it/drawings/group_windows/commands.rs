//! What the commands do in the window of a group: what a person makes there is a member, a selection takes members, a command of the page goes on in the window of
//! the page, one that lays a page out is refused in words, and a program's command works on the page and the shapes it names.

use diacraft_engine::doc::{Cell, CellAddr, CellEdit, Owner, SheetRef, Value as Held, WriteOrigin};
use diacraft_testkit::package::cell;

use super::*;
use crate::edit::text::editing::{click_with, edit_window_on};
use crate::files::fixture::{boxed, group, page_with, placed, write};
use crate::support::{call, click, controlled, press, shipped_window};

const IN_THE_DRAWING: &str = "This window shows a group. Do this in the drawing's window.";

/// Writes a cell of a shape of page 1 straight into the document.
fn set_cell(w: &mut Window, id: u32, cell: &str, formula: &str) {
    run_command(w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

/// The call that opens a group's window in the `EventDblClick` of the group `id`, as a file may hold it.
fn asks_for_its_window(s: &mut Session, id: u32) {
    s.edit("event", |d| {
        let at = d.find_shape(Owner::Page(1), id).unwrap();
        let cell = Cell::with_formula("OPENGROUPWIN()", Some(Held::from_text("0")));
        d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("EventDblClick"), CellEdit::Cell(cell), WriteOrigin::Automation).unwrap();
        Ok(())
    })
    .unwrap();
}

fn label(w: &Window) -> String {
    w.state().session().history().unwrap().next_undo_label().unwrap().to_owned()
}

/// An operation run in the window of a group selects the last member it made, and leaves the page beside the group alone.
#[test]
fn an_operation_in_the_group_window_selects_the_last_member_it_made() {
    let mut p = Plan::opened();
    run_command(&mut p.w, "edit.select", json!({"ids": [p.squares[0]]}));
    let before = members(&p.w, p.group);
    run_command(&mut p.w, "operations.offset", json!({"distance": 0.25}));
    let now = members(&p.w, p.group);
    let made: Vec<u32> = now.iter().copied().filter(|id| !before.contains(id)).collect();
    assert_eq!(made.len(), 2, "two members are made inside the group: {now:?}");
    assert_eq!(p.w.state().selection(), &made[1..], "the last member made is selected alone");
    assert_eq!(front(&p.w)["document"], "group", "the window of the group stays in front");
    assert_eq!(on_page(&p.w).len(), 2, "nothing beside the group changed");
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// What a person does makes members, one step each and with the name it has on a page, and nothing beside the group.
#[test]
fn whatever_a_person_makes_in_the_window_is_a_member_in_one_step() {
    type Does = fn(&mut Plan);
    let ways: [(&str, Does); 6] = [
        ("a drop", |p| run_command(&mut p.w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 3.0, "y": 3.9}))),
        ("a paste", |p| {
            show(&mut p.w, 1);
            run_command(&mut p.w, "edit.select", json!({"ids": [p.circle]}));
            key(&mut p.w, Key::C, ctrl());
            p.open();
            key(&mut p.w, Key::V, ctrl());
        }),
        ("Ctrl+D", |p| {
            click_at(&mut p.w, 2.0, 3.0);
            key(&mut p.w, Key::D, ctrl());
        }),
        ("a connector drawn between two members", |p| {
            run_command(&mut p.w, "tool.connector", json!({}));
            drag_with(&mut p.w, (2.0, 3.0), (4.0, 3.0), Modifiers::NONE);
        }),
        ("a text box", |p| {
            run_command(&mut p.w, "text.box", json!({"page": 1, "x": 3.0, "y": 3.0, "text": "Pump"}));
        }),
        ("an ellipse drawn", |p| {
            run_command(&mut p.w, "tool.ellipse", json!({}));
            drag_with(&mut p.w, (2.7, 2.6), (3.3, 3.2), Modifiers::NONE);
        }),
    ];
    for (what, does) in ways {
        let mut p = Plan::opened();
        let (top, steps) = (on_page(&p.w), undo_steps(&p.w));
        does(&mut p);
        assert_eq!(on_page(&p.w), top, "{what}: nothing beside the group is new");
        assert_eq!((members(&p.w, p.group).len(), undo_steps(&p.w)), (3, steps + 1), "{what}: one member more in one step");
        assert_ne!(label(&p.w), "Run in a Group", "{what}: the step has the name of what was done");
        assert_eq!(front(&p.w)["document"], "group", "{what}: the window of the group stays in front");
        key(&mut p.w, Key::Z, ctrl());
        assert_eq!(members(&p.w, p.group), p.squares, "{what}: one Undo takes it away");
        assert_eq!(p.w.state().ui_panics(), 0);
    }
}

/// The step has the very name it has when the same is done on the page.
#[test]
fn the_step_has_the_name_it_has_on_the_page() {
    for (id, params) in [
        ("shape.drop", json!({"master": "ellipse", "page": 1, "x": 3.0, "y": 3.9})),
        ("shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 4.0], [4.0, 4.0]]})),
        ("text.box", json!({"page": 1, "x": 3.0, "y": 3.0, "text": "Pump"})),
    ] {
        let mut p = plan();
        run_command(&mut p.w, id, params.clone());
        let on_the_page = label(&p.w);
        let mut p = Plan::opened();
        run_command(&mut p.w, id, params);
        assert_eq!(label(&p.w), on_the_page, "{id}");
    }
}

/// Select All takes the members, and neither the circle beside the group nor the guide; so does a net round everything, and Tab goes from member to member.
#[test]
fn a_selection_takes_the_members_alone() {
    let mut p = plan();
    run_command(&mut p.w, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}));
    p.open();
    key(&mut p.w, Key::A, ctrl());
    assert_eq!(p.w.state().selection(), [p.squares[1], p.squares[0]], "front to back");
    run_command(&mut p.w, "edit.select", json!({"ids": []}));
    run_command(&mut p.w, "view.zoom", json!({"percent": 60}));
    drag_with(&mut p.w, (0.5, 0.5), (9.5, 7.5), Modifiers::NONE);
    assert_eq!(p.w.state().selection(), p.squares, "a net round them and the circle");
    run_command(&mut p.w, "edit.select", json!({"ids": []}));
    click_at(&mut p.w, 8.0, 6.0);
    assert!(p.w.state().selection().is_empty(), "there is no circle to click on");
    for square in [p.squares[0], p.squares[1], p.squares[0]] {
        key(&mut p.w, Key::Tab, Modifiers::NONE);
        assert_eq!(state(&p.w)["shape_focus"], square, "from member to member, and round again");
    }
    key(&mut p.w, Key::Enter, Modifiers::NONE);
    assert_eq!(p.w.state().selection(), [p.squares[0]]);
    click_with(&mut p.w, (4.0, 3.0), Modifiers::SHIFT);
    assert_eq!(p.w.state().selection(), p.squares);
    show(&mut p.w, 1);
    assert!(p.w.state().selection().is_empty(), "the window of the page has a selection of its own");
}

#[test]
fn select_all_in_the_group_window_lists_front_to_back_and_aligns_to_the_front_member() {
    let mut p = Plan::opened();
    let before = middle(&p.w, p.squares[1]);
    key(&mut p.w, Key::A, ctrl());
    assert_eq!(p.w.state().selection(), [p.squares[1], p.squares[0]], "front to back");
    run_command(&mut p.w, "arrange.align", json!({"how": "left"}));
    assert!(near(middle(&p.w, p.squares[1]), before, 1e-9), "the front member stays");
    assert!(near(middle(&p.w, p.squares[0]), before, 1e-9), "the back member goes to it");
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// A group inside the group whose member stands far beyond its frame is met at that member, as on the page (`edit/scene/reach.rs`).
#[test]
fn a_click_on_a_part_far_from_a_group_inside_takes_that_group() {
    // The group 1 stands with its lower left corner at (3, 2.5) on the page, and its box 3 half an inch square at (3.75, 5.5).
    let far = [boxed(2, 0.0, 0.0, 2.0, 1.0), boxed(3, 0.75, 3.0, 0.5, 0.5)].concat();
    let inner = group(1, &placed(1.0, 0.5, 2.0, 1.0), &cell("SelectMode", "0"), &far);
    let outer = group(10, &placed(2.0, 2.0, 4.0, 2.0), "", &inner);
    let folder = crate::support::TempDir::new("group-window-far");
    let path = write(folder.path(), "far.vsdx", &page_with(&[boxed(20, 8.0, 1.0, 1.0, 1.0), outer].concat()));
    let mut s = Session::new();
    s.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(s, SIZE);
    run_command(&mut w, "window.openGroup", json!({"id": 10, "page": 1}));
    run_command(&mut w, "view.zoom", json!({"percent": 60}));
    click_at(&mut w, 4.0, 5.75);
    assert_eq!((front(&w)["document"].clone(), w.state().selection()), (json!("group"), &[1][..]), "in the far box");
    click_at(&mut w, 4.0, 4.5);
    assert!(w.state().selection().is_empty(), "and nothing between it and the frame");
}

/// The command that inserts a page, and the one that goes to another, go on in the window of the page, and the window of the group stands as it stood.
#[test]
fn a_command_of_the_page_goes_on_in_the_window_of_the_page() {
    let mut p = Plan::opened();
    let of_the_group = active(&p.w);
    run_command(&mut p.w, "window.insertPage", json!({}));
    let front_now = front(&p.w);
    assert_eq!((front_now["document"].clone(), front_now["page"].clone()), (json!("drawing"), json!(2)), "the new page is on view");
    let list = state(&p.w)["views"]["list"].as_array().unwrap().clone();
    let group = list.iter().find(|view| view["view"] == of_the_group).unwrap();
    assert_eq!((group["document"].clone(), group["page"].clone()), (json!("group"), json!(1)));
    show(&mut p.w, of_the_group);
    run_command(&mut p.w, "page.select", json!({"id": 2}));
    assert_eq!((front(&p.w)["document"].clone(), front(&p.w)["page"].clone()), (json!("drawing"), json!(2)));
    // With no window of the page there, one is opened.
    show(&mut p.w, of_the_group);
    run_command(&mut p.w, "window.closeView", json!({"view": 1}));
    run_command(&mut p.w, "page.select", json!({"id": 2}));
    assert_eq!((windows(&p.w).len(), front(&p.w)["document"].clone(), front(&p.w)["page"].clone()), (2, json!("drawing"), json!(2)));
}

/// A command of the page from the window of a group shows the group's page in the window of the page and in its dialog.
#[test]
fn a_command_of_the_page_from_a_group_shows_the_page_of_the_group() {
    let mut p = plan();
    run_command(&mut p.w, "window.insertPage", json!({}));
    run_command(&mut p.w, "page.select", json!({"id": 1}));
    let of_the_group = p.open();
    show(&mut p.w, 1);
    run_command(&mut p.w, "page.select", json!({"id": 2}));
    assert_eq!((front(&p.w)["document"].clone(), front(&p.w)["page"].clone()), (json!("drawing"), json!(2)), "the window of the page shows page 2");
    show(&mut p.w, of_the_group);
    run_command(&mut p.w, "window.pageSetup", json!({"tab": "Page Size"}));
    let front_now = front(&p.w);
    assert_eq!(
        (front_now["document"].clone(), front_now["page"].clone()),
        (json!("drawing"), json!(1)),
        "the window of the page shows the page of the group"
    );
    assert_eq!(state(&p.w)["page"], json!(1));
    assert_eq!(state(&p.w)["pageSetupDraft"]["page"], json!(1), "the dialog is for the page of the group");
    assert_eq!(p.w.state().ui_panics(), 0);
}

/// A match of Find in a member stays in the window of the group, and one in a shape beside the group is shown in the window of the page. So is a shape beside it that a command selects.
#[test]
fn what_is_found_beside_the_group_is_shown_in_the_window_of_the_page() {
    let mut p = plan();
    run_command(&mut p.w, "shape.set_text", json!({"id": p.squares[1], "page": 1, "text": "zebra"}));
    run_command(&mut p.w, "shape.set_text", json!({"id": p.circle, "page": 1, "text": "camel"}));
    p.open();
    run_command(&mut p.w, "window.find", json!({"what": "zebra", "action": "next"}));
    assert_eq!((front(&p.w)["document"].clone(), p.w.state().selection()), (json!("group"), &p.squares[1..]));
    run_command(&mut p.w, "window.find", json!({"what": "camel", "action": "next"}));
    assert_eq!((front(&p.w)["document"].clone(), p.w.state().selection()), (json!("drawing"), &[p.circle][..]));
    p.open();
    run_command(&mut p.w, "edit.select", json!({"ids": [p.circle]}));
    assert_eq!((front(&p.w)["document"].clone(), p.w.state().selection()), (json!("drawing"), &[p.circle][..]));
}

/// A member taken out of the group goes to the page, and the window of the group stays in front with nothing selected.
#[test]
fn a_member_taken_out_of_the_group_leaves_its_window_in_front() {
    let mut p = Plan::opened();
    click_at(&mut p.w, 2.0, 3.0);
    run_command(&mut p.w, "arrange.remove_from_group", json!({}));
    assert_eq!((members(&p.w, p.group), on_page(&p.w).len()), (p.squares[1..].to_vec(), 3));
    assert_eq!((front(&p.w)["document"].clone(), p.w.state().selection().len()), (json!("group"), 0));
}

/// A group that holds its members where they are holds them in its window too: a drag moves nothing and says why, and an arrow key moves one.
#[test]
fn a_group_that_holds_its_members_holds_them_in_its_window() {
    let mut p = plan();
    set_cell(&mut p.w, p.group, "DontMoveChildren", "1");
    p.open();
    let was = middle(&p.w, p.squares[0]);
    drag_with(&mut p.w, (2.0, 3.0), (2.0, 3.6), Modifiers::NONE);
    assert_eq!(middle(&p.w, p.squares[0]), was);
    assert!(p.w.state().notice().is_some_and(|words| words.contains("held where they are")), "{:?}", p.w.state().notice());
    key(&mut p.w, Key::ArrowUp, Modifiers::NONE);
    assert_ne!(middle(&p.w, p.squares[0]), was);
}

/// A group that a click takes only whole (`SelectMode` 0) gives its members in its own window. A group inside it that is set so is still taken whole there, and a second click lets it go.
#[test]
fn the_window_gives_the_members_of_a_group_that_is_taken_only_whole() {
    let mut p = plan();
    set_cell(&mut p.w, p.group, "SelectMode", "0");
    p.open();
    click_at(&mut p.w, 2.0, 3.0);
    assert_eq!(p.w.state().selection(), &p.squares[..1]);
    show(&mut p.w, 1);
    let outer = id_of(&command(&mut p.w, "shape.group", json!({"ids": [p.group, p.circle], "page": 1})));
    run_command(&mut p.w, "window.openGroup", json!({"id": outer, "page": 1}));
    for selected in [vec![p.group], Vec::new()] {
        click_at(&mut p.w, 2.0, 3.0);
        assert_eq!(p.w.state().selection(), selected);
        // Longer than the time in which a press is counted with the one before it.
        for _ in 0..40 {
            p.w.step();
        }
    }
}

/// The commands that lay the page out are refused in words and make no step, and the same commands work in the window of the page.
#[test]
fn a_command_that_lays_the_page_out_is_refused_in_words() {
    let mut p = Plan::opened();
    for (id, params) in [
        ("page.relayout", json!({"page": 1})),
        ("window.relayout", json!({})),
        ("page.design_border", json!({"page": 1, "style": "classic"})),
        ("swimlane.insert", json!({"page": 1})),
        ("orgchart.relayout", json!({"page": 1})),
    ] {
        let words = refused(&mut p.w, id, params);
        assert!(words.contains(IN_THE_DRAWING), "{id}: {words}");
        assert!(p.w.state().command_enabled(id).is_err_and(|why| why == IN_THE_DRAWING), "{id} is greyed, and says why");
    }
    show(&mut p.w, 1);
    run_command(&mut p.w, "page.relayout", json!({"page": 1}));
}

/// The file has the same bytes with the window of the group open and in front, and without it.
#[test]
fn a_file_holds_nothing_of_the_window() {
    let folder = crate::support::TempDir::new("group-window-file");
    let saved = |open: bool, name: &str| {
        let mut p = plan_with(|s, _| {
            s.pin_clock(Some(1_901_620_800));
        });
        if open {
            p.open();
        }
        let path = folder.file(name);
        run_command(&mut p.w, "file.save_as", json!({"path": path}));
        std::fs::read(path).unwrap()
    };
    let (without, with) = (saved(false, "without.vsdx"), saved(true, "with.vsdx"));
    assert!(without == with, "{} and {} bytes", without.len(), with.len());
}

/// A group that is locked opens, its members take a fill and a new place, and a shape drawn there and Delete are refused in words, with nothing left on the page.
#[test]
fn a_locked_group_opens_and_refuses_only_what_the_lock_forbids() {
    let mut p = plan();
    set_cell(&mut p.w, p.group, "LockGroup", "1");
    p.open();
    run_command(&mut p.w, "shape.format", json!({"ids": [p.squares[0]], "page": 1, "fill": "#008000"}));
    drag_with(&mut p.w, (2.0, 3.0), (2.0, 3.6), Modifiers::NONE);
    assert!(near(middle(&p.w, p.squares[0]), (2.0, 3.6), 0.15), "a member has a new place");
    let (top, steps) = (on_page(&p.w), undo_steps(&p.w));
    refused(&mut p.w, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 3.0, "y": 3.9}));
    run_command(&mut p.w, "tool.rectangle", json!({}));
    drag_with(&mut p.w, (2.7, 2.6), (3.3, 3.2), Modifiers::NONE);
    assert!(p.w.state().notice().is_some(), "the status bar says why");
    refused(&mut p.w, "shape.delete", json!({"ids": [p.squares[1]], "page": 1}));
    assert_eq!((on_page(&p.w), undo_steps(&p.w), members(&p.w, p.group)), (top, steps, p.squares.to_vec()));
}

/// A program's command works on the page and the shapes it names, whichever window is in front.
#[test]
fn a_programs_command_works_on_the_page_it_names() {
    let (mut w, tx) = controlled();
    call(&mut w, &tx, "engine.execute", json!({"command": "file.new", "params": {}})).unwrap();
    let mut drop = |x: f64| {
        let made =
            call(&mut w, &tx, "engine.execute", json!({"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": x, "y": 3.0}}))
                .unwrap();
        id_of(&made)
    };
    let ids = [drop(2.0), drop(5.0)];
    let made = call(&mut w, &tx, "engine.execute", json!({"command": "shape.group", "params": {"ids": ids, "page": 1}})).unwrap();
    let group = id_of(&made);
    call(&mut w, &tx, "engine.execute", json!({"command": "window.openGroup", "params": {"id": group, "page": 1}})).unwrap();
    assert_eq!(front(&w)["document"], "group");
    call(&mut w, &tx, "engine.execute", json!({"command": "shape.drop", "params": {"master": "rectangle", "page": 1, "x": 8.0, "y": 6.0}})).unwrap();
    assert_eq!((members(&w, group).len(), on_page(&w).len()), (2, 2), "the shape is on the page");
    call(&mut w, &tx, "engine.execute", json!({"command": "page.add", "params": {}})).unwrap();
    assert_eq!(front(&w)["document"], "group", "a page it adds changes nothing on view");
}

// ---- the ways in ------------------------------------------------------------------------------------------------------------------

fn right_click(w: &mut Window, x: f64, y: f64) {
    let pos = at(w, x, y);
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// The Group submenu of a group's right-click menu has the row Open with the group's name after Ungroup, and it opens the window. On a shape that is no group the row is greyed, and the Home
/// tab's own Group menu has none.
#[test]
fn the_row_open_of_a_groups_menu_opens_its_window() {
    use egui_kittest::kittest::Queryable;
    let mut p = plan();
    run_command(&mut p.w, "shape.rename", json!({"id": p.group, "page": 1, "name": "Pumps"}));
    right_click(&mut p.w, 2.0, 3.0);
    let row = p.w.state().element("menu.CanvasGroupMenu").expect("the group's menu has Group").rect.center();
    click(&mut p.w, row);
    p.w.rest();
    let top = |name: &str| p.w.state().element(name).unwrap_or_else(|| panic!("no {name}")).rect.top();
    assert!(top("menu.ObjectsUngroup") < top("menu.ObjectsOpenGroup") && top("menu.ObjectsOpenGroup") < top("menu.ObjectsAddToGroup"));
    assert!(p.w.query_by_label("Open Pumps").is_some(), "the row says the group's name");
    press(&mut p.w, "menu.ObjectsOpenGroup");
    p.w.rest();
    assert_eq!(front(&p.w)["group"]["id"], p.group);

    let mut p = plan();
    right_click(&mut p.w, 8.0, 6.0);
    let row = p.w.state().element("menu.CanvasGroupMenu").unwrap().rect.center();
    click(&mut p.w, row);
    p.w.rest();
    assert!(!p.w.state().element("menu.ObjectsOpenGroup").unwrap().enabled, "a circle is no group");
}

/// A double click on a group whose cell calls the function opens the window of the group, and in that window a double click on a group inside it opens that one's.
#[test]
fn a_double_click_on_a_group_that_asks_for_its_window_opens_it() {
    let mut outer = 0;
    let mut p = plan_with(|s, group| {
        let circle = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).find(|id| *id != group).unwrap();
        outer = id_of(&s.execute("shape.group", &json!({"ids": [group, circle], "page": 1})).unwrap());
        asks_for_its_window(s, outer);
        asks_for_its_window(s, group);
    });
    let steps = undo_steps(&p.w);
    let double = |p: &mut Plan, x: f64, y: f64| {
        // Longer than the time in which a press is counted with the ones before it.
        for _ in 0..40 {
            p.w.step();
        }
        let pos = at(&p.w, x, y);
        click(&mut p.w, pos);
        click(&mut p.w, pos);
        p.w.rest();
    };
    double(&mut p, 8.0, 6.0);
    assert_eq!(front(&p.w)["group"]["id"], outer);
    double(&mut p, 2.0, 3.0);
    assert_eq!(front(&p.w)["group"]["id"], p.group, "the group inside it");
    assert_eq!((undo_steps(&p.w), p.w.state().edited_text_shape()), (steps, None));
}

/// An item of the shape's own menu that calls the function opens the window.
#[test]
fn an_item_of_the_shapes_own_menu_opens_the_window() {
    let mut p = plan();
    run_command(&mut p.w, "sheet.add_section", json!({"id": p.group, "page": 1, "section": "Actions"}));
    run_command(&mut p.w, "sheet.add_row", json!({"id": p.group, "page": 1, "section": "Actions", "name": "Look"}));
    set_cell(&mut p.w, p.group, "Actions.Look.Menu", "\"Look Inside\"");
    set_cell(&mut p.w, p.group, "Actions.Look.Action", "OPENGROUPWIN()");
    let steps = undo_steps(&p.w);
    right_click(&mut p.w, 2.0, 3.0);
    let (_, item, live) =
        elements_named(&p.w, "menu.ShapeAction.").into_iter().find(|(name, ..)| name.ends_with(".Look")).expect("the item is in the menu");
    assert!(live);
    click(&mut p.w, item.center());
    p.w.rest();
    assert_eq!((front(&p.w)["group"]["id"].clone(), undo_steps(&p.w)), (json!(p.group), steps));
}

/// The window a person starts, with its real clock, opens a group and rests: nothing in it asks for frames for ever.
#[test]
fn the_window_of_a_group_comes_to_rest_in_the_program_as_it_ships() {
    let app = DiacraftApp::new(landscape_session(), None).with_inline_pictures(bundled_drawer());
    let mut w = shipped_window(app, SIZE);
    w.rest();
    let ids: Vec<u32> =
        [2.0, 5.0].map(|x| id_of(&command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0})))).to_vec();
    let group = id_of(&command(&mut w, "shape.group", json!({"ids": ids, "page": 1})));
    run_command(&mut w, "window.openGroup", json!({"id": group, "page": 1}));
    assert_eq!(front(&w)["document"], "group");
    assert_eq!(w.state().ui_panics(), 0);
}
