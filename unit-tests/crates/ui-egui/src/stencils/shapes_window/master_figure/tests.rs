//! A tile and a ghost draw the figure that a drop on the page on view makes, whatever units the system has: a US page and a metric one give their own, and both are kept.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_testkit::fixtures::landscape_session;
use serde_json::json;

use crate::app::DiacraftApp;
use crate::stencils::tests::figure_in_units;
use crate::stencils::{Figure, MasterInfo};

/// Masters whose US and metric figures differ.
const TWO_FORMS: [(&str, &str); 3] =
    [("basic", "rectangle"), ("cabinets-classic", "cabinets-classic.base-1"), ("title-blocks", "title-blocks.title")];
/// A master of the annunciators, whose box has the same proportions in both systems.
const ANNUNCIATOR: (&str, &str) = ("initiation-annunciation", "initiation-annunciation.keyboard");

/// Sets the first page of `session` to a scale of one to one in the units of `units`.
fn scale(session: &mut Session, units: &str) {
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let unit = if units == "us" { "in" } else { "mm" };
    session.execute("page.scale", &json!({"page": page, "paper": 1, "paper_unit": unit, "drawing": 1, "drawing_unit": unit})).unwrap();
}

/// A window on a page of `units` with the stencil `stencil` open.
fn app(stencil: &str, units: &str) -> DiacraftApp {
    let mut session = landscape_session();
    scale(&mut session, units);
    if stencil != "basic" {
        session.execute("stencil.open", &json!({"id": stencil})).unwrap();
    }
    DiacraftApp::new(session, None)
}

/// The master `id` as the Shapes window lists it.
fn listed(app: &mut DiacraftApp, id: &str) -> MasterInfo {
    app.stencil_list().iter().flat_map(|stencil| &stencil.masters).find(|m| m.id == id).unwrap_or_else(|| panic!("{id} is not listed")).clone()
}

/// The figure of `master` as a drop on a drawing of `units` makes it.
fn of_a_drop(master: &MasterInfo, units: &str) -> Figure {
    let mut session = Session::new();
    let stencil = master.stencil.as_deref();
    if let Some(id) = stencil {
        session.execute("file.new", &json!({"units": units})).unwrap();
        session.execute("stencil.open", &json!({"id": id})).unwrap();
    }
    figure_in_units(&mut session, stencil, master, units).unwrap_or_else(|| panic!("{} has no figure in {units} units", master.id))
}

fn outline(app: &mut DiacraftApp, master: &MasterInfo) -> Arc<Figure> {
    app.outline_of(master).unwrap_or_else(|| panic!("{} has no outline", master.id))
}

#[test]
fn the_outline_is_the_figure_of_a_drop_on_the_page_on_view() {
    let mut wrong = Vec::new();
    for (stencil, id) in TWO_FORMS.into_iter().chain([ANNUNCIATOR]) {
        for units in ["us", "metric"] {
            let mut app = app(stencil, units);
            let master = listed(&mut app, id);
            if *outline(&mut app, &master) != of_a_drop(&master, units) {
                wrong.push(format!("{id} on a {units} page"));
            }
        }
    }
    assert!(wrong.is_empty(), "drawn for another page: {wrong:?}");
}

#[test]
fn the_two_forms_that_are_looked_at_differ() {
    for (stencil, id) in TWO_FORMS {
        let mut app = app(stencil, "us");
        let master = listed(&mut app, id);
        assert_ne!(of_a_drop(&master, "us"), of_a_drop(&master, "metric"), "{id}");
    }
}

#[test]
fn a_title_block_is_drawn_as_high_as_its_drop_is() {
    // The US block is 1.5 by 0.375 in; the metric one 40 by 7.5 mm.
    for (units, high) in [("us", 0.375 / 1.5), ("metric", 7.5 / 40.0)] {
        let mut app = app("title-blocks", units);
        let master = listed(&mut app, "title-blocks.title");
        let (across, up) = outline(&mut app, &master).aspect;
        assert!((up / across - high).abs() < 0.02, "on a {units} page: {across} by {up}");
    }
}

#[test]
fn a_master_with_one_size_looks_the_same_on_both_pages() {
    for units in ["us", "metric"] {
        let mut app = app("orgchart", units);
        let master = listed(&mut app, "orgchart.executive");
        assert_eq!(*outline(&mut app, &master), of_a_drop(&master, "us"), "on a {units} page");
    }
}

#[test]
fn each_system_has_its_figure_kept_and_a_change_of_the_page_draws_neither_again() {
    let mut app = app("title-blocks", "us");
    let master = listed(&mut app, "title-blocks.title");
    let us = outline(&mut app, &master);
    scale(&mut app.session, "metric");
    let metric = outline(&mut app, &master);
    assert_ne!(us, metric);
    scale(&mut app.session, "us");
    assert!(Arc::ptr_eq(&us, &outline(&mut app, &master)), "the US figure is the one that was kept");
    scale(&mut app.session, "metric");
    assert!(Arc::ptr_eq(&metric, &outline(&mut app, &master)), "and the metric one");
    assert_eq!(app.ui.stencils.figures.len(), 2);
}

/// A bundled stencil is drawn in a session of its own, whose drawing has the units of the figure.
#[test]
fn a_bundled_stencil_has_a_drawing_to_draw_in_for_each_system() {
    let mut app = app("residential-electrical-clipart", "us");
    let master = app.stencil_list().iter().find(|stencil| stencil.id == "residential-electrical-clipart").unwrap().masters[0].clone();
    outline(&mut app, &master);
    scale(&mut app.session, "metric");
    outline(&mut app, &master);
    scale(&mut app.session, "us");
    outline(&mut app, &master);
    assert_eq!(app.ui.stencils.scratch_opens, 2);
}
