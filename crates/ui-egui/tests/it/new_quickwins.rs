//! File > New: the Templates and Sample Diagrams headings and the tiles of the engine's templates.
//!
//! The window is driven by the pointer as a person would, and what is checked is the drawing a tile makes and where the tiles lie.

use egui::Rect;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::editing::edit_window;
use crate::stencil_files::rows;
use crate::support::{Rest, Window, click, press, run_command};

const WIDE: [f32; 2] = [1280.0, 900.0];
/// The templates the engine lists: the four of the first batches, and the ones of the second stencil batch as their stencils ship (STENCIL2).
fn templates() -> Vec<&'static str> {
    diacraft_engine::template::templates().iter().map(|t| t.id).collect()
}

/// A press on a template's tile, which opens its detail, and a press on Create there ("picking a tile opens a dialog ... and a large Create button").
fn create_from(w: &mut Window, id: &str) {
    press(w, &format!("backstage.tile.template.{id}"));
    w.rest();
    press(w, "backstage.detail.create");
}

fn new_page(size: [f32; 2]) -> Window {
    let mut w = edit_window(size);
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    w
}

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

#[test]
fn a_template_query_filters_the_gallery_and_down_focuses_the_first_result() {
    use crate::editing::{key, type_text};
    use egui::{Key, Modifiers};

    let mut w = new_page(WIDE);
    w.rest();
    press(&mut w, "backstage.template.search");
    type_text(&mut w, "GaN SchE");
    w.rest();
    assert!(w.state().element("backstage.tile.template.gantt_chart").is_some());
    assert!(w.state().element("backstage.tile.blank").is_none());
    key(&mut w, Key::ArrowDown, Modifiers::NONE);
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("backstage.detail.create").is_some(), "Enter opens the result's detail");

    key(&mut w, Key::Escape, Modifiers::NONE);
    press(&mut w, "backstage.template.search");
    type_text(&mut w, " unicorn");
    w.rest();
    assert!(w.state().element("backstage.template.no_matches").is_some());
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(w.state().element("backstage.template.search").is_some());
    assert!(w.state().element("backstage.tile.blank").is_some());

    press(&mut w, "backstage.template.search");
    type_text(&mut w, "gantt");
    press(&mut w, "backstage.heading.Sample Diagrams");
    w.rest();
    assert!(w.state().element("backstage.template.search").is_none());
    assert!(w.state().element("backstage.tile.template.gantt_chart").is_none());
}

#[test]
fn wizard_host_chooser_keeps_the_current_drawing_until_finish() {
    let mut w = new_page(WIDE);
    let original = w.state().session().document().unwrap().clone();
    run_command(&mut w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
    press(&mut w, "backstage.detail.create");
    w.rest();
    assert!(w.state().element("wizard.back").is_some(), "Create should open Organization Chart setup");
    assert_eq!(w.state().session().document(), Some(&original));
    press(&mut w, "wizard.back");
    w.rest();
    assert!(w.state().element("backstage.detail.create").is_some());
    press(&mut w, "backstage.detail.create");
    w.rest();
    press(&mut w, "wizard.cancel");
    w.rest();
    assert_eq!(w.state().session().document(), Some(&original));
    run_command(&mut w, "window.templateDetail", json!({"template":"organization_chart"}));
    press(&mut w, "backstage.detail.create");
    w.rest();
    assert!(!w.state().is_modal_open());
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 1);
}

#[test]
fn wizard_host_rejects_bad_input_before_installing_a_template() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.rename", &json!({"id":1,"name":"Keep me"})).unwrap();
    let original = session.document().unwrap().clone();
    let refused = session.execute("file.new", &json!({"template":"organization_chart_wizard","wizard":false})).unwrap_err().to_string();
    assert!(refused.contains("wizard must contain either empty: true or one input object"), "{refused}");
    assert_eq!(session.document(), Some(&original));
    assert!(session.is_dirty());
    let made = session.execute("file.new", &json!({"template":"Organization Chart Wizard","units":"us","wizard":{"empty":true}})).unwrap();
    assert_eq!(made["template"]["units"], "us");
    assert_eq!(made["wizard"]["empty"], true);
    assert_eq!(session.stencils().open_builtins(), ["orgchart"]);
}

#[test]
fn wizard_host_cancel_on_the_untouched_desktop_start_leaves_the_selected_template() {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let mut w = crate::support::fast_window(diacraft_ui_egui::DiacraftApp::new(session, None), WIDE);
    run_command(&mut w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
    press(&mut w, "backstage.detail.create");
    w.rest();
    press(&mut w, "wizard.cancel");
    w.rest();
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
    assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 0);
}

/// The start's window: the drawing the desktop and the browser start on, made by `file.new` with no parameters.
fn start_window() -> Window {
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    crate::support::fast_window(diacraft_ui_egui::DiacraftApp::new(session, None), WIDE)
}

/// File > New > Organization Chart Wizard > Create, and Cancel at its first step.
fn cancel_the_org_chart_wizard(w: &mut Window) {
    run_command(w, "window.templateDetail", json!({"template":"organization_chart_wizard"}));
    press(w, "backstage.detail.create");
    w.rest();
    press(w, "wizard.cancel");
    w.rest();
}

/// A person who opened a stencil in the start's drawing, or closed Basic Shapes there, has begun to work in it: Cancel keeps it.
#[test]
fn wizard_host_cancel_keeps_a_start_whose_stencils_the_person_changed() {
    for (command, id, open) in [("stencil.open", "flowchart", vec!["basic", "flowchart"]), ("stencil.close", "basic", Vec::new())] {
        let mut w = start_window();
        run_command(&mut w, command, json!({ "id": id }));
        let before = w.state().session().document().unwrap().clone();
        cancel_the_org_chart_wizard(&mut w);
        assert_eq!(w.state().session().document(), Some(&before), "{command} {id}");
        assert_eq!(w.state().session().stencils().open_builtins(), open, "{command} {id}");
    }
}

/// A blank drawing that the person made with New is theirs, and Cancel keeps it.
#[test]
fn wizard_host_cancel_keeps_a_second_blank_drawing() {
    let mut w = start_window();
    crate::editing::key(&mut w, egui::Key::N, crate::saving::ctrl());
    let before = w.state().session().document().unwrap().clone();
    cancel_the_org_chart_wizard(&mut w);
    assert_eq!(w.state().session().document(), Some(&before));
    assert_eq!(w.state().session().stencils().open_builtins(), ["basic"]);
}

#[test]
fn wizard_host_available_templates_finish_in_both_units_and_reopen() {
    use diacraft_engine::startup_wizard::StartupWizard;
    use diacraft_ui_egui::DiacraftApp;
    let mut routed = 0;
    let dir = crate::support::TempDir::new("wizard-created");
    for spec in diacraft_engine::template::registered() {
        let Some(kind) = StartupWizard::for_template(spec) else { continue };
        routed += 1;
        if diacraft_engine::template::find(spec.id).is_none() {
            let mut s = diacraft_engine::Session::new();
            let refused = s.execute("file.new", &json!({"template":spec.id,"wizard":{"empty":true}})).unwrap_err().to_string();
            assert!(refused.contains("wizard requires an available built-in wizard template"), "{refused}");
            assert!(s.document().is_none());
            continue;
        }
        for start in spec.variants() {
            let textures = crate::stencils::Textures::default();
            let mut w = crate::support::fast_window_with(DiacraftApp::new(diacraft_engine::Session::new(), None), WIDE, textures.clone());
            w.rest();
            run_command(&mut w, "window.templateDetail", json!({"template":spec.id}));
            press(&mut w, &format!("backstage.detail.units.{}", start.units.word()));
            w.rest();
            press(&mut w, "backstage.detail.create");
            w.rest();
            w.get_by_label(spec.name);
            if let Some(dir) = std::env::var_os("WIZARD_HOST_EVIDENCE") {
                crate::stencils::save_png(
                    &std::path::Path::new(&dir).join(format!("{}-{}.png", spec.id, start.units.word())),
                    crate::stencils::paint(&w, &textures),
                );
            }
            press(&mut w, "wizard.cancel");
            w.rest();
            assert_eq!(w.state().session().stencils().open_builtins(), start.stencils);
            assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 0);
            if kind == StartupWizard::SpacePlan {
                space_plan_start(&mut w, start.units);
            }
            if kind == StartupWizard::SiteMap {
                assert!(w.state().session().document().unwrap().page(1).unwrap().connects.is_empty());
                assert_eq!(w.state_mut().execute("layer.list", &json!({"page":1})).unwrap()["layers"], json!([]));
            }
            run_command(&mut w, "window.templateDetail", json!({"template":spec.id}));
            press(&mut w, &format!("backstage.detail.units.{}", start.units.word()));
            w.rest();
            press(&mut w, "backstage.detail.create");
            w.rest();
            if kind == StartupWizard::OrganizationChart {
                w.get_by_label("Start with an empty chart").click();
                w.rest();
            }
            press(&mut w, "wizard.finish");
            w.rest();
            let params = json!({"template":spec.id,"units":start.units.word(),"wizard":{"empty":true}});
            let mut headless = diacraft_engine::Session::new();
            let direct = headless.execute("file.new", &params).unwrap();
            assert_eq!(direct["template"]["id"], spec.id);
            assert_eq!(w.state().session().journal().last().unwrap().1, params);
            assert!(!w.state().is_modal_open() && !w.state().is_dirty());
            assert_eq!(w.state().session().history().unwrap().undo_len(), 0);
            if kind == StartupWizard::SpacePlan && start.units == diacraft_engine::stencil::Units::Metric {
                // The metric manual Finish leaves the scaled page empty until a later drop.
                space_plan_start(&mut w, start.units);
            }
            assert_eq!(w.state().session().document().unwrap().page(1).unwrap().sheet, headless.document().unwrap().page(1).unwrap().sheet);
            if kind == StartupWizard::OrganizationChart {
                w.state_mut().execute("shape.drop", &json!({"page":1,"master":"orgchart.executive","x":4,"y":4})).unwrap();
                assert!(w.state().is_dirty());
                w.state_mut().execute("edit.undo", &json!({})).unwrap();
                assert_eq!(w.state().session().document().unwrap().page(1).unwrap().shapes.len(), 0);
                w.state_mut().execute("edit.redo", &json!({})).unwrap();
            }
            let path = dir.file(&format!("{}-{}.diacraft", spec.id, start.units.word()));
            w.state_mut().execute("file.save_as", &json!({"path":path})).unwrap();
            let reopened = headless.execute("file.open", &json!({"path":path})).unwrap();
            assert_eq!(reopened["pages"][0]["name"], direct["pages"][0]["name"]);
            assert_eq!(headless.document().unwrap().page(1).unwrap().shapes.len(), usize::from(kind == StartupWizard::OrganizationChart));
        }
    }
    assert_eq!(routed, 4);
}

fn space_plan_start(w: &mut Window, units: diacraft_engine::stencil::Units) {
    let (scale, width, height) = match units {
        diacraft_engine::stencil::Units::Metric => (100.0, 297.0 / 25.4, 210.0 / 25.4),
        diacraft_engine::stencil::Units::Us => (96.0, 11.0, 8.5),
    };
    let setup = w.state_mut().execute("page.setup", &json!({})).unwrap();
    assert!((setup["drawing"]["units_per_inch"].as_f64().unwrap() - scale).abs() < 1e-6);
    assert!((setup["width"].as_f64().unwrap() - width).abs() < 1e-6);
    assert!((setup["height"].as_f64().unwrap() - height).abs() < 1e-6);
    assert_eq!(w.state_mut().execute("layer.list", &json!({"page":1})).unwrap()["layers"], json!([]));
    let doc = w.state().session().document().unwrap();
    assert_eq!(doc.pages.len(), 1);
    assert!(!doc.page(1).unwrap().background && doc.page(1).unwrap().shapes.is_empty());
    assert_eq!(w.state().session().stencils().open_builtins(), ["cubicles", "office-equipment", "office-furniture", "space-plan-resources"]);
}

#[test]
fn wizard_host_saves_the_previous_drawing_only_after_finish_is_confirmed() {
    let dir = crate::support::TempDir::new("wizard-save");
    let saved = dir.file("old.diacraft");
    let mut w = crate::saving::window_with_save(&saved, &Default::default());
    w.state_mut().execute("page.rename", &json!({"id":1,"name":"Original"})).unwrap();
    run_command(&mut w, "window.backstage", json!({"page":"New"}));
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    press(&mut w, "backstage.template.category");
    w.rest();
    w.get_by_label("Business").click();
    w.rest();
    create_from(&mut w, "organization_chart_wizard");
    w.rest();
    w.get_by_label("Start with an empty chart").click();
    w.rest();
    press(&mut w, "wizard.finish");
    w.rest();
    press(&mut w, "prompt.cancel");
    w.rest();
    assert!(w.state().is_dirty() && !saved.exists());
    press(&mut w, "wizard.finish");
    w.rest();
    press(&mut w, "prompt.save");
    w.rest();
    assert_eq!(w.state().session().stencils().open_builtins(), ["orgchart"]);
    let mut old = diacraft_engine::Session::new();
    assert_eq!(old.execute("file.open", &json!({"path":saved})).unwrap()["pages"][0]["name"], "Original");
}

/// A tile for each template of `template.list`, with the Blank drawing first, each named for the template; and the headings of the page.
#[test]
fn new_lists_a_tile_for_each_template_of_the_engine() {
    let mut w = new_page(WIDE);
    let listed = w.state_mut().execute("template.list", &json!({})).unwrap();
    let ids: Vec<&str> = listed["templates"].as_array().unwrap().iter().map(|t| t["id"].as_str().unwrap()).collect();
    assert_eq!(ids, templates(), "the engine's templates");
    let featured = listed["featured"].as_array().unwrap();
    for id in featured {
        let id = id.as_str().unwrap();
        let key = if id == "blank_drawing" { "backstage.tile.blank".to_owned() } else { format!("backstage.tile.template.{id}") };
        assert!(w.state().element(&key).unwrap().enabled, "{id}");
    }
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    for id in ids {
        let key = if id == "blank_drawing" { "backstage.tile.blank".to_owned() } else { format!("backstage.tile.template.{id}") };
        assert!(w.state().element(&key).is_some(), "{id}");
    }
    // The headings are the ones the window layout names, Templates being the one on view.
    for (heading, enabled) in [("Featured", true), ("Personal", false), ("Templates", true), ("Sample Diagrams", true)] {
        assert_eq!(w.state().element(&format!("backstage.heading.{heading}")).unwrap().enabled, enabled, "{heading}");
    }
}

/// A tile makes a new drawing from its template: the page, the theme and the stencils the template names, in a drawing named for the window's next, and the File
/// view closes.
#[test]
fn a_template_tile_makes_a_new_drawing_from_the_template() {
    let mut w = new_page(WIDE);

    create_from(&mut w, "basic_flowchart");
    w.rest();
    assert!(w.state().window_state()["backstage"].is_null(), "the File view closes behind the new drawing");
    assert_eq!(w.state().window_title(), "Drawing2 - DiaCraft");
    // Basic Flowchart: portrait, the theme Fernwood, the flowchart shapes first.
    let setup = w.state_mut().execute("page.setup", &json!({})).unwrap();
    assert_eq!(setup["orientation"], "landscape", "{setup}");
    let listed = w.state_mut().execute("theme.list", &json!({})).unwrap();
    assert_eq!(listed["page"]["theme"], "fernwood", "{listed}");
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"], "the template opens its stencils");
    assert_eq!(rows(&mut w), ["Basic Flowchart", "Cross-Functional Flowchart Shapes"], "and the Shapes window lists them");
    // Basic Diagram from a drawing with no changes: no question, landscape and no theme.
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    press(&mut w, "backstage.tile.blank");
    w.rest();
    press(&mut w, "backstage.detail.create");
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().window_title(), "Drawing3 - DiaCraft");
    let listed = w.state_mut().execute("theme.list", &json!({})).unwrap();
    assert_eq!(listed["page"]["theme"], "none");
    assert_eq!(w.state_mut().execute("page.setup", &json!({})).unwrap()["orientation"], "portrait");
    assert_eq!(rows(&mut w), ["Basic Shapes"], "the blank drawing opens Basic Shapes");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A drawing with changes that are not saved is asked about first, as Ctrl+N asks; Cancel leaves everything as it was and Don't Save goes on to the template.
#[test]
fn a_template_tile_asks_about_unsaved_changes_first() {
    let mut w = new_page(WIDE);
    w.state_mut().execute("page.add", &json!({})).unwrap();
    w.rest();
    press(&mut w, "backstage.tile.blank");
    w.rest();
    press(&mut w, "backstage.detail.create");
    assert!(w.state().prompt_open(), "the drawing has a change that is not saved");
    assert_eq!(w.state().window_state()["backstage"], "New", "and nothing has happened yet");
    w.get_by_label("Cancel").click();
    w.rest();
    assert!(!w.state().prompt_open());
    assert_eq!(w.state().window_title(), "*Drawing1 - DiaCraft", "still the same drawing, with its change");
    press(&mut w, "backstage.detail.create");
    w.get_by_label("Don't Save").click();
    w.rest();
    assert!(w.state().window_state()["backstage"].is_null());
    assert_eq!(w.state().window_title(), "Drawing2 - DiaCraft");
    assert_eq!(rows(&mut w), ["Basic Shapes"]);
}

/// Sample Diagrams is a heading that can be opened, and says there are none: the engine has no samples. Personal has nothing behind it and is quiet.
#[test]
fn sample_diagrams_says_there_are_none_and_personal_is_quiet() {
    let mut w = new_page(WIDE);
    assert!(w.state().element("backstage.tile.blank").is_some());
    let at = rect_of(&w, "backstage.heading.Sample Diagrams").center();
    click(&mut w, at);
    w.rest();
    w.get_by_label("No sample diagrams are built yet.");
    assert!(w.state().element("backstage.tile.blank").is_none(), "the Templates tiles are not on this heading");
    // Personal does nothing.
    let at = rect_of(&w, "backstage.heading.Personal").center();
    click(&mut w, at);
    w.rest();
    w.get_by_label("No sample diagrams are built yet.");
    // And Templates brings the tiles back.
    let at = rect_of(&w, "backstage.heading.Templates").center();
    click(&mut w, at);
    w.rest();
    assert!(w.state().element("backstage.tile.template.organization_chart").is_some());
}

/// The tiles and the headings wrap to the width: in a wide window the tiles are on one row, in a narrow one they stack, and nothing lies outside the window or over another tile.
#[test]
fn the_tiles_wrap_to_the_window_and_never_overlap() {
    for [width, height] in [[1280.0, 800.0], [700.0, 600.0], [480.0, 480.0], [320.0, 480.0]] {
        let w = new_page([width, height]);
        let names = ["backstage.tile.blank", "backstage.tile.template.organization_chart", "backstage.tile.template.basic_flowchart"];
        let tiles: Vec<Rect> = names.iter().map(|n| rect_of(&w, n)).collect();
        // The headings are inside the window too, wrapped to a second row where one row is too long.
        for heading in ["Personal", "Templates", "Sample Diagrams"] {
            let r = rect_of(&w, &format!("backstage.heading.{heading}"));
            assert!(r.right() <= width + 0.5, "the heading {heading} runs off a {width} wide window: {r:?}");
        }
        for (n, t) in names.iter().zip(&tiles) {
            assert!(t.right() <= width + 0.5, "{n} runs off a {width} wide window: {t:?}");
        }
        for (i, a) in tiles.iter().enumerate() {
            for b in tiles.iter().skip(i + 1) {
                assert!(!a.shrink(0.5).intersects(*b), "tiles overlap at {width}: {a:?} {b:?}");
            }
        }
        if width >= 1000.0 {
            assert!(tiles.iter().all(|t| (t.top() - tiles[0].top()).abs() < 0.5), "one row when the window is wide: {tiles:?}");
        }
        if width <= 480.0 {
            assert!(tiles[1].top() > tiles[0].top() || tiles[1].left() > tiles[0].right() - 1.0, "wraps when the window is narrow: {tiles:?}");
        }
    }
}

// ---- the detail of a template -------------------------------------------------------------------------------------------------

/// "choosing a template on the File, New view and pressing Create gives a new drawing
/// set up for that kind of diagram". A press on a template's tile opens its detail: the name, the category, the description, a picture of its page and a Create button, and the
/// gallery steps back, and Close or Escape returns to the gallery with the drawing intact.
#[test]
fn a_template_tile_opens_its_detail_and_create_makes_the_drawing() {
    let mut w = new_page(WIDE);
    let title = w.state().window_title();
    press(&mut w, "backstage.tile.template.basic_flowchart");
    w.rest();
    assert_eq!(w.state().window_title(), title, "a press on a tile makes nothing yet");
    assert_eq!(w.state().window_state()["backstage"], "New");
    for name in ["backstage.detail", "backstage.detail.create", "backstage.detail.close"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name} is drawn and works");
    }
    assert!(w.state().element("backstage.tile.template.organization_chart").is_none(), "the gallery steps back while the detail is open");
    // The template's name, its category and its description are on the page.
    w.get_by_label("Basic Flowchart");
    w.get_by_label("Flowchart");
    let described = diacraft_engine::template::find("basic_flowchart").unwrap().description.to_owned();
    assert!(!described.is_empty());
    w.get_by_label(described.as_str());
    // Close is back to the gallery, with nothing made.
    press(&mut w, "backstage.detail.close");
    w.rest();
    assert!(w.state().element("backstage.detail").is_none() && w.state().element("backstage.tile.template.organization_chart").is_some());
    assert_eq!(w.state().window_title(), title);
    // Escape does the same, and a second Escape leaves the File view.
    press(&mut w, "backstage.tile.template.organization_chart");
    w.rest();
    crate::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(w.state().element("backstage.detail").is_none() && w.state().window_state()["backstage"] == "New", "Escape closes the detail first");
    crate::editing::key(&mut w, egui::Key::Escape, egui::Modifiers::NONE);
    assert!(w.state().window_state()["backstage"].is_null(), "and then the File view");
    // The File view opened again shows the gallery, not the detail left behind.
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    press(&mut w, "backstage.tile.template.basic_flowchart");
    w.rest();
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    run_command(&mut w, "window.backstage", json!({"page": "New"}));
    assert!(w.state().element("backstage.detail").is_none(), "the detail does not wait for the next time");
    // Create makes the drawing.
    create_from(&mut w, "basic_flowchart");
    w.rest();
    assert!(w.state().window_state()["backstage"].is_null());
    assert_eq!(w.state_mut().execute("theme.list", &json!({})).unwrap()["page"]["theme"], "fernwood");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The detail fits a narrow window and a wide one: the picture, the words and the two buttons are inside the window and none lies over another.
#[test]
fn the_detail_of_a_template_fits_narrow_and_wide_windows() {
    for [width, height] in [[1280.0, 800.0], [700.0, 600.0], [480.0, 480.0], [320.0, 480.0]] {
        let mut w = new_page([width, height]);
        // The gallery's tile may be scrolled out of a short window, so the detail is opened by its command (`window.templateDetail`).
        run_command(&mut w, "window.templateDetail", json!({"template": "basic_flowchart"}));
        w.rest();
        let names = ["backstage.detail.picture", "backstage.detail.create", "backstage.detail.close"];
        let rects: Vec<Rect> = names.iter().map(|n| rect_of(&w, n)).collect();
        for (n, r) in names.iter().zip(&rects) {
            assert!(r.left() >= 0.0 && r.right() <= width + 0.5, "{n} runs off the side of a {width} wide window: {r:?}");
            // A window too short for the picture, the words and the buttons scrolls (the page has a scroll area); a tall enough one shows all of it.
            if height >= 600.0 {
                assert!(r.bottom() <= height + 0.5, "{n} is below a {width} by {height} window: {r:?}");
            }
        }
        for (i, a) in rects.iter().enumerate() {
            for b in rects.iter().skip(i + 1) {
                assert!(!a.shrink(0.5).intersects(*b), "{a:?} overlaps {b:?} at {width}");
            }
        }
    }
}

/// `window.templateDetail` opens the File view on the detail of a template an id of `template.list` names (in any case) and `close` goes back to the gallery; a template there
/// is none of is refused in words and the window is as it was.
#[test]
fn the_template_detail_command_opens_and_closes_the_detail_and_refuses_what_it_does_not_know() {
    let mut w = edit_window(WIDE);
    run_command(&mut w, "window.templateDetail", json!({"template": "ORGANIZATION_CHART"}));
    w.rest();
    assert_eq!(w.state().window_state()["backstage"], "New");
    assert!(w.state().element("backstage.detail.create").is_some());
    run_command(&mut w, "window.templateDetail", json!({"close": true}));
    w.rest();
    assert!(w.state().element("backstage.detail").is_none() && w.state().element("backstage.tile.template.organization_chart").is_some());
    let e = w.state_mut().execute("window.templateDetail", &json!({"template": "nope"})).unwrap_err().to_string();
    assert!(e.contains("no template `nope`") && e.contains("organization_chart"), "{e}");
    let e = w.state_mut().execute("window.templateDetail", &json!({})).unwrap_err().to_string();
    assert!(e.contains("give `template`"), "{e}");
    assert!(w.state_mut().execute("window.templateDetail", &json!({"templat": "basic_diagram"})).is_err());
}

#[test]
fn choosing_each_unit_and_creating_from_featured_makes_the_expected_page() {
    for (unit, width, height) in [("metric", 297.0 / 25.4, 210.0 / 25.4), ("us", 11.0, 8.5)] {
        let textures = crate::stencils::Textures::default();
        let mut session = diacraft_engine::Session::new();
        session.execute("file.new", &json!({})).unwrap();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None);
        let mut w = crate::support::fast_window_with(app, WIDE, textures.clone());
        w.rest();
        press(&mut w, "tab.File");
        w.rest();
        press(&mut w, "backstage.New");
        w.rest();
        let capture = |w: &Window, name: &str| {
            if let Some(dir) = std::env::var_os("TPL_CATALOG_EVIDENCE") {
                crate::stencils::save_png(&std::path::Path::new(&dir).join(format!("{name}.png")), crate::stencils::paint(w, &textures));
            }
        };
        capture(&w, "featured");
        press(&mut w, "backstage.tile.template.basic_flowchart");
        w.rest();
        press(&mut w, &format!("backstage.detail.units.{unit}"));
        w.rest();
        w.get_by_label(if unit == "metric" { "Page 297 × 210 mm" } else { "Page 11 × 8.5 in" });
        capture(&w, &format!("create-{unit}"));
        press(&mut w, "backstage.detail.create");
        w.rest();
        let setup = w.state_mut().execute("page.setup", &json!({})).unwrap();
        assert!((setup["width"].as_f64().unwrap() - width).abs() < 1e-8);
        assert!((setup["height"].as_f64().unwrap() - height).abs() < 1e-8);
        assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
        assert_eq!(rows(&mut w), ["Basic Flowchart", "Cross-Functional Flowchart Shapes"]);
    }
}

#[test]
fn choosing_a_category_filters_the_tiles_and_keeps_the_chosen_start() {
    let mut w = new_page(WIDE);
    press(&mut w, "backstage.heading.Templates");
    w.rest();
    press(&mut w, "backstage.template.category");
    w.rest();
    w.get_by_label("Flowchart").click();
    w.rest();
    assert!(w.state().element("backstage.tile.template.organization_chart").is_none());
    create_from(&mut w, "basic_flowchart");
    w.rest();
    assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
}

#[test]
fn save_discard_and_cancel_keep_the_template_and_effective_units_from_new() {
    use std::sync::{Arc, Mutex};
    for (choice, unit, width, height) in [("Save", "us", 11.0, 8.5), ("Don't Save", "metric", 297.0 / 25.4, 210.0 / 25.4)] {
        let dir = crate::support::TempDir::new("template-unit-confirmation");
        let saved = dir.file("original.diacraft");
        let requests = Arc::new(Mutex::new(Vec::new()));
        let mut w = crate::saving::window_with_save(&saved, &requests);
        w.state_mut().execute("page.rename", &json!({"id":1,"name":"Original page"})).unwrap();
        let original = w.state().session().document().unwrap().clone();
        press(&mut w, "tab.File");
        w.rest();
        press(&mut w, "backstage.New");
        w.rest();
        press(&mut w, "backstage.tile.template.basic_flowchart");
        w.rest();
        press(&mut w, &format!("backstage.detail.units.{unit}"));
        w.rest();
        press(&mut w, "backstage.detail.create");
        w.rest();
        press(&mut w, "prompt.cancel");
        w.rest();
        assert_eq!(w.state().session().document(), Some(&original));
        assert!(!saved.exists());
        w.get_by_label(if unit == "us" { "Page 11 × 8.5 in" } else { "Page 297 × 210 mm" });
        press(&mut w, "backstage.detail.create");
        w.rest();
        press(&mut w, if choice == "Save" { "prompt.save" } else { "prompt.dont_save" });
        w.rest();
        let setup = w.state_mut().execute("page.setup", &json!({})).unwrap();
        assert!((setup["width"].as_f64().unwrap() - width).abs() < 1e-8);
        assert!((setup["height"].as_f64().unwrap() - height).abs() < 1e-8);
        assert_eq!(w.state().session().stencils().open_builtins(), ["flowchart", "cross-functional"]);
        assert!(!w.state().is_dirty() && w.state().window_state()["backstage"].is_null());
        if choice == "Save" {
            let mut opened = diacraft_engine::Session::new();
            let info = opened.execute("file.open", &json!({"path":saved})).unwrap();
            assert_eq!(info["pages"][0]["name"], "Original page");
        } else {
            assert!(requests.lock().unwrap().is_empty() && !saved.exists());
        }
    }
}
