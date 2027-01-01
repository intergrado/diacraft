use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::Document;
use egui::{Rect, pos2};
use serde_json::{Value, json};

use super::shown_group::is_group;
use super::*;
use crate::canvas::picture::PictureSource;
use crate::state::UiState;
use crate::window::drawing_views::ParkedView;

fn run(app: &mut DiacraftApp, id: &str, params: Value) -> u32 {
    let answer = app.execute(id, &params).unwrap_or_else(|error| panic!("{id} {params}: {error}"));
    answer["id"].as_u64().map_or(0, |id| u32::try_from(id).unwrap())
}

/// A program on a new drawing, whose page 1 has a group of two rectangles: the program and the group.
fn grouped() -> (DiacraftApp, u32) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let mut app = DiacraftApp::new(s, None);
    let a = run(&mut app, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 3.0}));
    let b = run(&mut app, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 3.0}));
    let group = run(&mut app, "shape.group", json!({"ids": [a, b], "page": 1}));
    (app, group)
}

fn document(app: &DiacraftApp) -> &Document {
    app.session().document().unwrap()
}

#[test]
fn a_group_is_named_by_its_own_name_else_by_group_and_its_number() {
    let (mut app, group) = grouped();
    let shown = ShownGroup::new(1, group, Default::default());
    assert_eq!(shown.title(Some(document(&app))), format!("Group.{group}"));
    assert_eq!(shown.title(None), format!("Group.{group}"));
    run(&mut app, "shape.rename", json!({"id": group, "page": 1, "name": "Pump house"}));
    assert_eq!(shown.title(Some(document(&app))), "Pump house");
    assert_eq!(suffix_of_group("Pump house"), ":Pump house <GROUP>");
}

#[test]
fn the_box_of_the_members_is_fitted_where_it_stands_as_a_page_of_its_size() {
    let shown = ShownGroup::new(1, 3, ((1.5, 2.5), (4.5, 3.5)));
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0));
    let (fit, page) = (shown.fit(area), View::fit_page(area, (3.0, 1.0)));
    assert_eq!(shown.size(), (3.0, 1.0));
    assert_eq!(fit.zoom, page.zoom, "the rule of a page");
    assert!((fit.center.0 - 3.0).abs() < 1.0e-9 && (fit.center.1 - 3.0).abs() < 1.0e-9, "{:?}", fit.center);
}

#[test]
fn a_shape_with_members_is_a_group_and_a_rectangle_is_none() {
    let (app, group) = grouped();
    let doc = document(&app);
    assert!(is_group(doc, 1, group));
    assert!(!is_group(doc, 1, 1) && !is_group(doc, 1, 4000) && !is_group(doc, 9, group));
}

#[test]
fn a_command_that_lays_a_page_out_is_refused_in_the_window_of_a_group_and_in_no_other() {
    let (mut app, group) = grouped();
    let words = "This window shows a group. Do this in the drawing's window.";
    let layouts = ["page.relayout", "window.relayout", "swimlane.insert", "orgchart.relayout", "data_graphic.legend"];
    for id in layouts {
        assert_eq!(app.refused_in_a_group(id), None, "{id}: a window of the page");
    }
    run(&mut app, "window.openGroup", json!({"id": group, "page": 1}));
    for id in layouts {
        assert_eq!(app.refused_in_a_group(id).as_deref(), Some(words), "{id}");
    }
    for id in ["shape.drop", "edit.undo", "file.save", "window.fit", "orgchart.info"] {
        assert_eq!(app.refused_in_a_group(id), None, "{id}");
    }
}

/// Three windows of the page and two of a group, closed in every order and the group's turned into windows of the page: those of the page are numbered from 1 with no gap, in the order in which
/// they became windows of the page, and one of a group has no number.
#[test]
fn windows_of_a_group_leave_no_gap_in_the_numbers_of_the_pages() {
    let ui = UiState::default();
    let source = Arc::new(PictureSource::system());
    let group = ShownGroup::new(1, 3, Default::default());
    // Each of six steps closes the window at a place, or, from 5 on, turns the group's window at that place into one of the page.
    for order in 0..5_usize.pow(3) * 8 {
        let mut views = DrawingViews::new();
        let mut ids = 1..;
        let mut next = || ids.next();
        next();
        for of_a_group in [true, false, true, false] {
            let id = views.add(ParkedView::opened_like(&ui, &source), &mut next).unwrap();
            if of_a_group {
                views.set_group(id, Some(group));
            }
        }
        // The page's windows in the order of their numbers.
        let mut pages: Vec<ViewId> = vec![1, 3, 5];
        let mut groups: Vec<ViewId> = vec![2, 4];
        let (closed, turned) = (order / 8, order % 8);
        for step in 0..3_u32 {
            let id = ViewId::try_from(closed / 5_usize.pow(step) % 5 + 1).unwrap();
            if turned >> step & 1 == 1 && groups.contains(&id) {
                views.set_group(id, None);
                groups.retain(|group| *group != id);
                pages.push(id);
            } else if views.remove(id).is_some() {
                pages.retain(|page| *page != id);
                groups.retain(|group| *group != id);
            }
            let numbers: Vec<Option<u32>> = pages.iter().map(|id| views.number(*id)).collect();
            assert_eq!(numbers, (1..).take(pages.len()).map(Some).collect::<Vec<_>>(), "order {order}, step {step}: {pages:?}");
            assert!(groups.iter().all(|id| views.number(*id) == Some(0)), "order {order}, step {step}: {groups:?}");
        }
    }
}
