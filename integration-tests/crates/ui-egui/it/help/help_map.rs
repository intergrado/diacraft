//! The help map covers the window. Every ribbon control that runs a command, every dialog
//! and tab, pane, page of the File view, window area and command no control reaches has a row (a topic, or `none` with a note), a control its own or its group's;
//! a row for a place that is gone is refused.
//! Every dialog of the window is in `DIALOGS`, has its help button, and F1 in it names the page or tab on view.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use diacraft_engine::doc::data_sets::{Column, NewDataSet};
use diacraft_help::tables::{MapTarget, Place};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::ribbon::spec::EMPTY_CANVAS_MENU;
use diacraft_ui_egui::{DIALOGS, DiacraftApp, Need, help_link_label, help_places_there, help_places_to_cover};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, key, shape_ids};
use crate::files::stencil_close::ask_to_close;
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The dialogs `open` cannot open by a command: the questions of a save, of the File view and of a paste, the cards of drops, the browser's, and the Save as
/// Web Page card, which follows the Export dialog's answer (`integration-tests/crates/ui-egui/it/files/web_page_export.rs` presses its help button and F1). Each draws its button in a function
/// the source check above reads.
const NOT_OPENED_HERE: [&str; 31] = [
    // The Export Process Model card follows the Export dialog's answer, and the card that asks before a model is replaced follows a refusal; `files/export/bpmn.rs` and
    // `files/export/replace_model.rs` press their help buttons and F1 and see their buttons.
    "bpmn_export",
    "card_bin",
    "card_bin_copy",
    "card_bin_permanent",
    "card_changed",
    "card_clear_recent",
    // The question before a master in use is deleted needs a master that shapes use, chosen in the Shapes window; `stencils/master_menu.rs` sees its help button.
    "card_delete_master",
    // The two questions about kept versions need a version that a window kept; `integration-tests/crates/ui-egui/it/files/recovery_start/keep_last.rs` presses their help button and F1.
    "card_kept_discard",
    "card_kept_remove",
    "card_loading_stencils",
    "card_macros",
    "card_name",
    "card_opening",
    "card_paste_drawing",
    "card_replace",
    "card_replace_model",
    // It needs a save that is held; `integration-tests/crates/ui-egui/it/files/saving/under_way.rs` presses its help button.
    "card_saving",
    // The card of Add to New Stencil needs a master's menu of the Shapes window.
    "my_shapes_new",
    "org_arrange",
    "paste_special",
    // The output options card follows the Export dialog's answer; `files/picture_export.rs` presses its help button and F1.
    "picture_options",
    // The Publish as PDF card follows the Export dialog's answer, and its Options follow a press of the card; `files/publish_pdf.rs` asks both.
    "publish_options",
    "publish_pdf",
    // Recover drawings needs a copy that a window left in its store; `integration-tests/crates/ui-egui/it/files/recovery_start.rs` presses its help button and F1.
    "recovery",
    "repeat_plants",
    "routing_spacing",
    "schedule",
    "sheet_formula_card",
    "sheet_insert_section",
    "template_setup",
    "web_page",
];

fn mapped(place: &str) -> bool {
    Place::parse(place).is_some_and(|place| diacraft_help::embedded().map().get(&place).is_some())
}

/// The coverage test: every place that needs a row has one, without exception.
#[test]
fn every_place_of_the_window_has_a_row_of_the_help_map() {
    let missing: Vec<String> =
        help_places_to_cover().into_iter().filter(|need| !need.any_of.iter().any(|place| mapped(place))).map(|need| need.name().to_owned()).collect();
    assert!(
        missing.is_empty(),
        "these places have no row in help/map.tsv (give each a topic, or `none` with a note that says why):\n  {}",
        missing.join("\n  ")
    );
}

/// A row for a place that is gone is refused.
#[test]
fn no_row_of_the_help_map_names_a_place_that_is_gone() {
    let there = help_places_there();
    let rows = diacraft_help::embedded().map().rows().iter().map(|row| written(&row.place));
    let gone: Vec<String> = rows.filter(|place| !there.contains(place)).collect();
    assert!(gone.is_empty(), "these places are gone from the window:\n  {}", gone.join("\n  "));
}

/// The Grid submenu of the menu of a click on no shape is DiaCraft's own, and the submenu and each of its items has a row of the map: the tip of a row of that
/// menu and its F1 look for the row of the control.
#[test]
fn the_grid_submenu_of_the_menu_of_a_click_on_no_shape_and_each_item_of_it_has_a_row_of_the_help_map() {
    let mut missing = Vec::new();
    let mut seen = 0;
    for grid in EMPTY_CANVAS_MENU.iter().filter(|ctl| ctl.id == "CanvasGridMenu") {
        grid.walk(&mut |ctl| {
            seen += 1;
            if !mapped(&format!("ribbon:{}", ctl.id)) {
                missing.push(ctl.id);
            }
        });
    }
    assert_eq!(seen, 4, "the submenu and its three items");
    assert!(missing.is_empty(), "these controls have no row in help/map.tsv: {missing:?}");
}

/// The topic on simulation is long, so each command, control, card and pane of a simulation leads to the heading that is about it, and not to the top of a topic.
#[test]
fn every_command_and_control_of_a_simulation_leads_to_a_heading_of_its_topic() {
    let bundle = diacraft_help::embedded();
    let topic = bundle.topic("process-simulation").expect("the topic on simulation");
    let anchors = topic.anchors();
    let needs: Vec<_> = help_places_to_cover()
        .into_iter()
        .filter(|need| ["imulation", "scenario", "user_distribution"].iter().any(|word| need.name().contains(word)))
        .collect();
    let row_of = |need: &Need| need.any_of.iter().filter_map(|place| Place::parse(place)).find_map(|place| bundle.map().get(&place));
    let has_heading = |need: &&Need| {
        let target = row_of(need);
        matches!(target, Some(MapTarget::Topic { id, anchor: Some(anchor) }) if id == "process-simulation" && anchors.contains(&anchor.as_str()))
    };
    let lost: Vec<&str> = needs.iter().filter(|need| !has_heading(need)).map(Need::name).collect();
    let names: BTreeSet<&str> = needs.iter().map(Need::name).collect();
    for there in [
        "ribbon:SimulationView",
        "ribbon:SimulationRun",
        "ribbon:SimulationStop",
        "ribbon:SimulationResults",
        "ribbon:CanvasSimulationRows",
        "ribbon:ConnectorSimulationRows",
        "dialog:scenario_settings",
        "dialog:card_delete_scenario",
        "dialog:user_distribution",
        "pane:simulation",
        "cmd:simulation.scenario_add",
        "cmd:window.simulationPace",
        "cmd:window.scenarioSettings",
    ] {
        assert!(names.contains(there), "{there} is a place of the window: {names:?}");
    }
    assert!(lost.is_empty(), "these places lead to no heading of the topic process-simulation in help/map.tsv: {lost:#?}");
}

/// Every `ctl:` link of a topic is a link: it finds a control of the ribbon or a row of a right-click menu.
#[test]
fn every_link_to_a_control_in_a_topic_finds_a_control_or_a_row_of_a_menu() {
    let bundle = diacraft_help::embedded();
    let mut lost = BTreeSet::new();
    let mut links = 0;
    for id in bundle.ids() {
        let Some(topic) = bundle.topic(id) else { continue };
        for (_, target) in topic.links() {
            if let diacraft_help::Target::Control(control) = target {
                links += 1;
                if help_link_label(control).is_none() {
                    lost.insert(format!("{id}: ctl:{control}"));
                }
            }
        }
    }
    assert!(links > 100, "the topics link to controls: {links}");
    assert!(lost.is_empty(), "these links find nothing and read as plain words:\n  {}", lost.into_iter().collect::<Vec<_>>().join("\n  "));
}

/// The names of the `_MENU` tables of controls that `text` declares.
fn menu_tables(text: &str) -> Vec<&str> {
    text.lines()
        .filter_map(|line| line.split_once("const "))
        .filter_map(|(_, rest)| rest.split_once(':'))
        .filter(|(name, kind)| name.ends_with("_MENU") && kind.trim_start().starts_with("&[Ctl]"))
        .map(|(name, _)| name)
        .collect()
}

/// Whether `text` declares a table that is one of `listed` and holds every row of the table `name`, as `with_last` makes it: the rows of `name` are then in the list with it.
fn is_part_of_a_listed_table(text: &str, name: &str, listed: &BTreeSet<&str>) -> bool {
    let declares = |line: &&str| line.contains(&format!("with_last::<{{ {name}.len() + 1 }}>({name},"));
    text.lines().filter(declares).flat_map(menu_tables).any(|whole| listed.contains(whole))
}

/// A menu that a right click opens stands in the list of menus, which the help links, F1 and the help map read.
#[test]
fn every_table_of_a_right_click_menu_is_in_the_list_of_menus() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let listed = std::fs::read_to_string(src.join("ribbon/context_menus.rs")).unwrap();
    let words: BTreeSet<&str> = listed.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).collect();
    let mut files = Vec::new();
    sources(&src, &mut files);
    let (mut seen, mut lost) = (0, Vec::new());
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        for name in menu_tables(&text) {
            seen += 1;
            if !words.contains(name) && !is_part_of_a_listed_table(&text, name, &words) {
                lost.push(format!("{name} ({})", file.display()));
            }
        }
    }
    assert!(seen >= 7, "the menus are declared as `..._MENU: &[Ctl]`: {seen}");
    assert!(lost.is_empty(), "add these to CONTEXT_MENUS (ribbon/context_menus.rs): {lost:?}");
}

/// A row of a right-click menu is a place of the window, so that the help map may name it, and a row that runs a command needs a topic of its own or of its command.
#[test]
fn the_rows_of_the_right_click_menus_are_places_of_the_window() {
    let there = help_places_there();
    for place in [
        "ribbon:CanvasCopyDrawio",
        "ribbon:CanvasCopyMermaid",
        "ribbon:CanvasCopyPageMermaid",
        "ribbon:CanvasSwimlaneBefore",
        "ribbon:ConnectorReverseEnds",
        "ribbon:RibbonCustomize",
        "ribbon:CanvasShowShapeSheet",
        "ribbon:CanvasPasteSpecial",
        "ribbon:TextFont",
        "ribbon:MiniStyles",
        "group:MenuShape",
        "group:MenuEmptyPage",
        "group:MenuConnector",
        "group:MenuLane",
        "group:MenuPhase",
        "group:MenuText",
        "group:MenuRibbon",
        "group:MenuQuickAccess",
        "group:MiniToolbarShape",
        "group:MiniToolbarText",
    ] {
        assert!(there.contains(place), "{place} is not among the places of the window");
    }
    let needs = help_places_to_cover();
    for (row, command) in [
        ("ribbon:CanvasContainer", "cmd:window.containerDo"),
        ("ribbon:CanvasDefineShapeData", "cmd:window.defineShapeData"),
        ("ribbon:CanvasShowShapeSheet", "cmd:window.shapesheet"),
        ("ribbon:ConnectorRerouteFreely", "cmd:connector.reroute"),
        ("ribbon:ConnectorStraightConnector", "cmd:connector.style"),
    ] {
        let need = needs.iter().find(|need| need.name() == row).unwrap_or_else(|| panic!("{row} is not among the places to cover"));
        assert!(need.any_of.iter().any(|place| place == command), "{row} is covered by {command} too: {:?}", need.any_of);
    }
}

/// A place as the map writes it.
fn written(place: &Place) -> String {
    match place {
        Place::Ribbon(name) => format!("ribbon:{name}"),
        Place::Group(name) => format!("group:{name}"),
        Place::Tab(name) => format!("tab:{name}"),
        Place::Dialog { id, tab: Some(tab) } => format!("dialog:{id}/{tab}"),
        Place::Dialog { id, tab: None } => format!("dialog:{id}"),
        Place::Pane(name) => format!("pane:{name}"),
        Place::Backstage(name) => format!("backstage:{name}"),
        Place::Window(name) => format!("window:{name}"),
        Place::Command(name) => format!("cmd:{name}"),
    }
}

/// Every `.rs` file under `dir`.
pub(crate) fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let path = entry.path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// The string literals that follow `opener` in `text`.
fn literals_after<'a>(text: &'a str, opener: &str) -> Vec<&'a str> {
    text.match_indices(opener)
        .filter_map(|(at, _)| {
            let rest = text.get(at + opener.len()..)?.trim_start().strip_prefix('"')?;
            rest.get(..rest.find('"')?)
        })
        .collect()
}

/// Every modal the window makes is in `DIALOGS`, and every dialog of `DIALOGS` draws a help button: a new dialog with neither fails here.
#[test]
fn every_modal_of_the_window_is_a_dialog_with_a_help_button() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let listed: BTreeSet<&str> = DIALOGS.iter().map(|d| d.id).collect();
    let mut modals = BTreeSet::new();
    let mut buttons = BTreeSet::new();
    for file in files {
        let text = std::fs::read_to_string(&file).unwrap();
        // The tests of a module make modals of their own.
        let text = text.split("#[cfg(test)]").next().unwrap_or_default();
        let openers = ["crate::modal(ctx, Id::unique(", "crate::modal(ctx, egui::Id::unique(", "crate::modal(&ctx, egui::Id::unique("];
        for id in openers.into_iter().flat_map(|opener| literals_after(text, opener)) {
            modals.insert(id.strip_suffix("_dialog").unwrap_or(id).to_owned());
        }
        // The cards drawn by one function are named where they are made.
        for id in literals_after(text, "id: ").into_iter().filter(|id| id.starts_with("card_")) {
            modals.insert(id.to_owned());
            buttons.insert(id.to_owned());
        }
        for call in ["dialog_help(ui, ", "dialog_help_in(ui, "] {
            buttons.extend(literals_after(text, call).into_iter().map(str::to_owned));
        }
        buttons.extend(literals_after(text, "DrawnDialog { dialog: ").into_iter().map(str::to_owned));
        // The two dialogs of one row builder name themselves where they call it.
        for pair in ["(\"offset\", ", "(\"fit\", "] {
            buttons.extend(literals_after(text, pair).into_iter().map(str::to_owned));
        }
    }
    // The splash is a modal too, and its About panel is a dialog.
    modals.insert("splash".to_owned());
    let unlisted: Vec<&String> = modals.iter().filter(|id| !listed.contains(id.as_str())).collect();
    assert!(unlisted.is_empty(), "add these to DIALOGS (help/context.rs): {unlisted:?}");
    let without: Vec<&&str> = listed.iter().filter(|id| !buttons.contains(**id)).collect();
    assert!(without.is_empty(), "these dialogs draw no help button (widgets::dialog_help): {without:?}");
}

// ------------------------------------------------------------------------------------------------ the dialogs, opened

/// A window with one rectangle on the first page, selected.
/// The question of Union about a picture among the shapes selected.
fn remove_pictures_card() -> Window {
    let dir = TempDir::new("help-map-picture");
    let file = dir.path().join("photo.png");
    std::fs::write(&file, crate::host::clipboard_external::png(4, 2)).unwrap();
    let mut w = with_a_shape();
    run_command(&mut w, "insert.picture", json!({"path": file.to_str().unwrap(), "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    run_command(&mut w, "operations.union", json!({}));
    w
}

fn with_a_shape() -> Window {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({ "ids": ids }));
    w
}

fn opened_by(command: &str, params: Value) -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, command, params);
    w
}

/// The card of the settings of a scenario, over a drawing with one.
fn scenario_settings_card() -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, "simulation.scenario_add", json!({}));
    run_command(&mut w, "window.scenarioSettings", json!({}));
    w
}

/// The question before a scenario that holds a value is deleted, asked from the Simulation pane.
fn delete_scenario_card() -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, "bpmn.resource_add", json!({"name": "Clerk"}));
    run_command(&mut w, "simulation.set", json!({"resource": 1, "quantity": 2}));
    run_command(&mut w, "window.simulation", json!({"on": true}));
    // The pane shows what belongs to no shape.
    run_command(&mut w, "edit.select", json!({"ids": []}));
    press(&mut w, "simulation.scenario.menu");
    press(&mut w, "simulation.scenario.delete");
    w
}

/// The card of the resources of a task, over a drawing with one.
fn activity_resources_card() -> Window {
    let mut w = edit_window(SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 4.0}));
    let task = shape_ids(&w)[0];
    run_command(&mut w, "window.resources", json!({"ids": [task]}));
    w
}

/// The card of a user distribution, over the time of one task in the Simulation pane.
pub(crate) fn user_distribution_card() -> Window {
    let mut w = edit_window([1400.0, 1400.0]);
    run_command(&mut w, "shape.drop", json!({"master": "bpmn.task", "page": 1, "x": 3.0, "y": 8.0}));
    let task = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "simulation.scenario_add", json!({}));
    run_command(&mut w, "simulation.scenario_set", json!({"scenario": "S1", "level": 2}));
    run_command(&mut w, "window.simulation", json!({"on": true}));
    run_command(&mut w, "edit.select", json!({"ids": [task]}));
    w.rest();
    press(&mut w, "simulation.value.time.kind");
    press(&mut w, "simulation.value.time.kind.user");
    w.rest();
    w
}

/// The Off-Page Reference dialog, open after its tile is dragged onto the page.
fn off_page_dialog() -> Window {
    let mut w = edit_window(SIZE);
    w.state_mut().execute("stencil.open", &json!({"id": "flowchart"})).unwrap();
    assert!(w.state_mut().show_stencil("flowchart"));
    w.rest();
    drag_tile_to(&mut w, "Off-Page Reference", 5.5, 4.5);
    w
}

/// A drawing with one data set, and the window on it.
fn a_data_set_window() -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session
        .edit("Import Data", |d| {
            let columns = vec![Column::new("Part", "_VisDM_Part")];
            let new = NewDataSet { name: "Parts".to_owned(), columns, ..NewDataSet::default() };
            Ok(std::sync::Arc::make_mut(&mut d.data_sets).add(new).unwrap())
        })
        .unwrap();
    let mut w = fast_window(DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()), SIZE);
    w.rest();
    w
}

/// Column Settings, open on a drawing with one data set.
fn with_a_data_set() -> Window {
    let mut w = a_data_set_window();
    run_command(&mut w, "window.columnSettings", json!({}));
    w
}

/// The question about a pattern that a shape has.
fn delete_pattern_card() -> Window {
    let mut w = with_a_shape();
    let id = shape_ids(&w)[0];
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    let pattern = w.state().session().document().unwrap().masters.iter().find(|m| m.name.as_deref() == Some("Dots")).unwrap().id;
    run_command(&mut w, "shape.format", json!({"ids": [id], "page": 1, "pattern_stencil": "document", "fill_pattern_master": pattern}));
    run_command(&mut w, "window.deletePattern", json!({ "pattern": pattern }));
    w
}

fn press(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// A right-click on the control `name`, as a person makes one.
fn right_press(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        crate::support::move_to(w, at);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Secondary,
            pressed,
            modifiers: Modifiers::NONE,
        });
        w.step();
    }
    w.rest();
}

/// How the dialog `id` is opened, on its tab `tab` when it has tabs. `None` for a card no command opens by itself (a question of a save, of the File view or of a
/// paste), which the source check above holds to its button.
pub(crate) fn open(id: &str, tab: Option<&str>) -> Option<Window> {
    Some(match id {
        "add_shape_data_set"
        | "card_data_set_name"
        | "card_break_master"
        | "card_delete_data_set"
        | "card_shape_data_protected"
        | "ask_shape_data" => shape_data_dialogs(id)?,
        "card_delete_scenario" => delete_scenario_card(),
        "card_remove_pictures" => remove_pictures_card(),
        "rename_data_graphic" | "card_delete_data_graphic" | "card_apply_new_graphic" => data_graphics_dialogs(id)?,
        "assign_layer" | "layer_properties" | "new_layer" => layers_dialogs(id)?,
        "callout_fields" => callout_fields_dialog(),
        "card_close_wait" => crate::files::closing::during_export::question_open(),
        "card_replace_link" | "hyperlink_target" | "hyperlinks" | "link_data" => link_dialogs(id)?,
        "card_change_source" | "card_refresh_error" | "card_refresh_trust" | "configure_refresh" | "refresh_data" | "select_matching_row" => {
            refresh_dialogs(id)?
        }
        "custom_properties" => opened_by("window.customProperties", json!({})),
        "card_unsaved" => unsaved_dialog(),
        "card_save_leaves_out" | "card_update_master" => over_a_masters_window(id),
        "colors" => colors_dialog(tab),
        "column_settings" => with_a_data_set(),
        "compare" => opened_by("window.compareDrawings", json!({})),
        "data_selector" => opened_by("window.dataSelector", json!({})),
        "define_shape_data" => opened_by("window.defineShapeData", json!({})),
        "field" => opened_by("window.field", json!({})),
        "find" => opened_by("window.find", json!({})),
        "fit_curve" => opened_by("operations.fitCurveDialog", json!({})),
        "licenses_window" => opened_by("app.licenses", json!({})),
        "off_page_reference" => off_page_dialog(),
        "offset" => opened_by("operations.offsetDialog", json!({})),
        "options" => options_dialog(tab),
        "custom_dictionaries" => opened_by("window.customDictionaries", json!({})),
        "auto_correct" => {
            let tabs = [("autocorrect", "autocorrect"), ("autoformat-as-you-type", "autoformat")];
            opened_by("window.autoCorrectOptions", json!({"tab": tab_label(tab, &tabs, "autocorrect")}))
        }
        "auto_correct_exceptions" => auto_correct_exceptions(tab),
        "spelling" => opened_by("window.spelling", json!({})),
        "page" => presentation_dialog(),
        "page_setup" => page_setup_dialog(tab),
        "documentation" => opened_by("window.documentation", json!({})),
        "process_document" => opened_by("window.processDocument", json!({})),
        "process_properties" => opened_by("window.processProperties", json!({})),
        "resources" => opened_by("window.resources", json!({})),
        "activity_resources" => activity_resources_card(),
        "user_distribution" => user_distribution_card(),
        "protection" => opened_by("window.protection", json!({})),
        "protect_document" => opened_by("window.protectDocument", json!({})),
        "define_styles" | "rename_style" | "style_shape" => style_dialogs(id),
        "pattern" => opened_by("window.patternProperties", json!({})),
        "card_delete_pattern" => delete_pattern_card(),
        "new_master" => opened_by("window.masterProperties", json!({"stencil": "document"})),
        "master_properties" => opened_by("window.masterProperties", json!({"stencil": "document", "master": "Rectangle"})),
        "behavior" => opened_by("window.behavior", json!({})),
        "quick_import" => opened_by("window.quickImport", json!({})),
        "relayout" => opened_by("window.relayoutOptions", json!({})),
        "reorder_pages" => reorder_pages_dialog(),
        "reports" => report_dialog(tab),
        "ruler_grid" => opened_by("window.rulerGrid", json!({})),
        "scenario_settings" => scenario_settings_card(),
        "screen_tip" => opened_by("window.screenTip", json!({})),
        "select_by_type" => opened_by("window.selectByType", json!({})),
        "snap_glue" => opened_by("window.snapGlue", json!({"tab": tab_label(tab, &[("general", "General"), ("advanced", "Advanced")], "General")})),
        "spacing" => opened_by("window.spacingOptions", json!({})),
        "align_shapes" | "array_shapes" | "move_shapes" | "distribute" => arrange_dialogs(id)?,
        "splash" => opened_by("app.about", json!({})),
        "symbol" => {
            opened_by("window.symbols", json!({"tab": tab_label(tab, &[("symbols", "symbols"), ("special-characters", "special")], "symbols")}))
        }
        "text" => text_dialog(tab),
        "data_graphic_edit" | "data_graphic_field" | "data_graphic_item" | "theme_colours" => data_graphic_item_dialogs(id)?,
        "types_and_units" | "source_properties" => external_data_dialogs(id)?,
        "zoom" => opened_by("window.zoomDialog", json!({})),
        "language" => opened_by("window.language", json!({})),
        "icon_editor" => opened_by("window.iconEditor", json!({"master": 1})),
        "print_header_footer" => opened_by("window.headerFooter", json!({})),
        _ => return None,
    })
}

/// The Exceptions window over AutoCorrect Options, on its tab.
fn auto_correct_exceptions(tab: Option<&str>) -> Window {
    let mut w = opened_by("window.autoCorrectOptions", json!({}));
    press(&mut w, "autocorrect.exceptions");
    press(&mut w, &format!("autocorrect.exceptions.tab.{}", tab.unwrap_or("first-letter")));
    w
}

fn tab_label(tab: Option<&str>, tabs: &[(&str, &str)], first: &str) -> String {
    tab.and_then(|t| tabs.iter().find(|(slug, _)| *slug == t).map(|(_, label)| (*label).to_owned())).unwrap_or_else(|| first.to_owned())
}

fn shape_data_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        "add_shape_data_set" => opened_by("window.addShapeDataSet", json!({})),
        // OK with the name left blank.
        "card_data_set_name" => {
            let mut w = opened_by("window.addShapeDataSet", json!({}));
            press(&mut w, "setadd.ok");
            w
        }
        "card_break_master" => {
            let mut w = with_a_shape();
            run_command(&mut w, "arrange.convert_to_group", json!({}));
            w
        }
        "card_delete_data_set" => {
            let mut w = with_a_shape();
            run_command(&mut w, "shapedata.set_add", json!({"name": "Asset"}));
            run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
            w
        }
        "card_shape_data_protected" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "name": "Owner", "type": "string"}]}));
            run_command(&mut w, "shapedata.set_add", json!({"name": "Asset", "source": "shape", "shape": id}));
            run_command(&mut w, "shapedata.set_apply", json!({"sets": ["Asset"], "ids": [id]}));
            run_command(&mut w, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockCustProp", "formula": "1"}));
            run_command(&mut w, "window.deleteShapeDataSet", json!({"name": "Asset"}));
            w
        }
        "ask_shape_data" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"label": "Owner", "value": "Ada", "ask": true}]}));
            run_command(&mut w, "window.askShapeData", json!({"id": id}));
            w
        }
        _ => return None,
    })
}

fn data_graphics_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        "rename_data_graphic" => {
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Plan", "items": []}));
            run_command(&mut w, "window.renameDataGraphic", json!({"name": "Plan"}));
            w
        }
        "card_delete_data_graphic" => {
            let mut w = with_a_shape();
            let id = shape_ids(&w)[0];
            run_command(
                &mut w,
                "shapedata.define",
                json!({"id": id, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "40"}]}),
            );
            run_command(&mut w, "data_graphic.define", json!({"name": "Plan", "items": [{"type": "data_bar", "field": "{Progress}"}]}));
            run_command(&mut w, "data_graphic.apply", json!({"graphic": "Plan", "ids": [id]}));
            run_command(&mut w, "window.deleteDataGraphic", json!({"name": "Plan"}));
            w
        }
        // New Data Graphic's question, asked by OK with a shape selected.
        "card_apply_new_graphic" => {
            let mut w = with_a_shape();
            let shape = shape_ids(&w)[0];
            run_command(&mut w, "shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "value": "Ada"}]}));
            run_command(&mut w, "window.newDataGraphic", json!({}));
            press(&mut w, "dgedit.new_item");
            press(&mut w, "dgitem.ok");
            press(&mut w, "dgedit.ok");
            w
        }
        _ => return None,
    })
}

fn layers_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        // On a page with a layer: on a page with none, New Layer opens over the Layer dialog at once and F1 is New Layer's.
        "assign_layer" => {
            let mut w = with_a_shape();
            run_command(&mut w, "layer.add", json!({"name": "Walls"}));
            run_command(&mut w, "window.assignLayer", json!({}));
            w
        }
        "layer_properties" => opened_by("window.layerProperties", json!({})),
        // New... of Layer Properties.
        "new_layer" => {
            let mut w = opened_by("window.layerProperties", json!({}));
            press(&mut w, "layers.new");
            w
        }
        _ => return None,
    })
}

fn callout_fields_dialog() -> Window {
    let mut w = with_a_shape();
    let shape = shape_ids(&w)[0];
    run_command(&mut w, "shapedata.define", json!({"id": shape, "fields": [{"label": "Owner", "value": "Ada"}]}));
    run_command(&mut w, "shape.drop", json!({"master": "callouts.custom-callout-1", "page": 1, "x": 6.0, "y": 6.0}));
    let callout = *shape_ids(&w).iter().find(|id| **id != shape).unwrap();
    run_command(&mut w, "callout.attach", json!({"id": callout, "target": shape}));
    run_command(&mut w, "window.calloutFields", json!({"id": callout}));
    w
}

fn refresh_dialogs(id: &str) -> Option<Window> {
    // The cards of refreshing and the boxes of Refresh All (`refresh_ui.rs`).
    Some(match id {
        "card_change_source" => crate::features::data::refresh_ui::change_source_open(),
        "card_refresh_error" => crate::features::data::refresh_ui::error_open(),
        "card_refresh_trust" => crate::features::data::refresh_ui::trust_open(),
        "configure_refresh" => crate::features::data::refresh_ui::configure_open(),
        "refresh_data" => crate::features::data::refresh_ui::refresh_data_open(),
        "select_matching_row" => crate::features::data::refresh_ui::matching_open(),
        _ => return None,
    })
}

fn unsaved_dialog() -> Window {
    let mut w = with_a_shape();
    // New and Open ask nothing: closing the window does.
    ask_to_close(&mut w);
    w
}

/// A changed master in a window of its own in front, whose save says what it leaves out and whose close asks whether to update the master.
fn over_a_masters_window(id: &str) -> Window {
    let mut w = edit_window(SIZE);
    let master = crate::drawings::master_window::a_box(&mut w);
    crate::drawings::master_window::edit(&mut w, master);
    crate::files::stencil_close::draw_a_box(&mut w);
    key(&mut w, if id == "card_update_master" { Key::F4 } else { Key::S }, crate::files::saving::ctrl());
    w
}

fn colors_dialog(tab: Option<&str>) -> Window {
    let mut w = opened_by("window.colorsDialog", json!({"target": "fill"}));
    if let Some(t) = tab {
        press(&mut w, &format!("colors.tab.{t}"));
    }
    w
}

fn link_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        "card_replace_link" => crate::features::data::link_data::question_open(),
        // Sub-address Browse... of the Hyperlinks dialog.
        "hyperlink_target" => {
            let mut w = opened_by("window.hyperlinks", json!({}));
            press(&mut w, "links.sub_address.browse");
            w
        }
        "hyperlinks" => opened_by("window.hyperlinks", json!({})),
        // The Automatic Link wizard and the question before a link takes another's place need a drawing with a data set (`link_data.rs`).
        "link_data" => crate::features::data::link_data::wizard_open(),
        _ => return None,
    })
}

fn options_dialog(tab: Option<&str>) -> Window {
    opened_by(
        "window.options",
        json!({"tab": tab_label(tab, &[("general", "General"), ("proofing", "Proofing"), ("save", "Save"), ("language", "Language"), ("advanced", "Advanced"), ("customize-ribbon", "Customize Ribbon"), ("quick-access-toolbar", "Quick Access Toolbar")], "Advanced")}),
    )
}

fn presentation_dialog() -> Window {
    // Presentation Mode, with the system's full screen as it answers, then Go To and Page... of its menu.
    let mut w = with_a_shape();
    key(&mut w, Key::F5, Modifiers::NONE);
    if let Some(viewport) = w.input_mut().viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.fullscreen = Some(true);
    }
    w.set_size(egui::vec2(1920.0, 1080.0));
    w.rest();
    right_press(&mut w, "presentation");
    press(&mut w, "presentation.menu.goto");
    press(&mut w, "presentation.menu.goto.dialog");
    w
}

fn page_setup_dialog(tab: Option<&str>) -> Window {
    let tabs = [
        ("print-setup", "Print Setup"),
        ("page-size", "Page Size"),
        ("drawing-scale", "Drawing Scale"),
        ("page-properties", "Page Properties"),
        ("layout-and-routing", "Layout and Routing"),
        ("alt-text", "Alt Text"),
    ];
    opened_by("window.pageSetup", json!({"tab": tab_label(tab, &tabs, "Print Setup")}))
}

/// Define Styles on a style of a person's own, and the Rename Style or Style Shape dialog over it.
fn style_dialogs(id: &str) -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, "style.add", json!({"name": "Mine"}));
    let styles = w.state_mut().execute("style.list", &json!({})).unwrap();
    let mine = styles["styles"].as_array().unwrap().iter().find(|s| s["name"] == "Mine").unwrap()["id"].clone();
    run_command(&mut w, "window.defineStyles", json!({"style": mine}));
    match id {
        "rename_style" => press(&mut w, "definestyles.rename"),
        "style_shape" => press(&mut w, "definestyles.shapebutton"),
        _ => {}
    }
    w.rest();
    w
}

fn reorder_pages_dialog() -> Window {
    let mut w = with_a_shape();
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "window.reorderPages", json!({}));
    w
}

fn report_dialog(tab: Option<&str>) -> Window {
    // The tab `run` is the Run Report step.
    opened_by("window.shapeReports", if tab == Some("run") { json!({"run": true}) } else { json!({}) })
}

fn arrange_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        // Array Shapes and Move Shapes need a shape selected.
        "array_shapes" | "move_shapes" => {
            let mut w = edit_window(SIZE);
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
            let ids = shape_ids(&w);
            run_command(&mut w, "edit.select", json!({ "ids": ids }));
            let command = if id == "array_shapes" { "arrange.array_shapes" } else { "arrange.move_shapes" };
            run_command(&mut w, command, json!({}));
            w
        }
        // Align Shapes needs two shapes selected.
        "align_shapes" => {
            let mut w = edit_window(SIZE);
            for x in [2.0, 5.0] {
                run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0}));
            }
            let ids = shape_ids(&w);
            run_command(&mut w, "edit.select", json!({ "ids": ids }));
            run_command(&mut w, "window.alignShapes", json!({}));
            w
        }
        // Distribute needs three shapes selected.
        "distribute" => {
            let mut w = edit_window(SIZE);
            for x in [2.0, 5.0, 8.0] {
                run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0}));
            }
            let ids = shape_ids(&w);
            run_command(&mut w, "edit.select", json!({ "ids": ids }));
            run_command(&mut w, "window.distributeShapes", json!({}));
            w
        }
        _ => return None,
    })
}

fn text_dialog(tab: Option<&str>) -> Window {
    let tabs = [
        ("font", "Font"),
        ("character", "Character"),
        ("paragraph", "Paragraph"),
        ("text-block", "Text Block"),
        ("tabs", "Tabs"),
        ("bullets", "Bullets"),
    ];
    opened_by("window.textDialog", json!({"tab": tab_label(tab, &tabs, "Font")}))
}

fn data_graphic_item_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        // New Data Graphic, which Edit Data Graphic is the same dialog as.
        "data_graphic_edit" => opened_by("window.newDataGraphic", json!({})),
        "data_graphic_field" => {
            // More Fields... of the Data field list of a new item.
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
            run_command(&mut w, "window.dataGraphicItem", json!({"name": "Graphic"}));
            press(&mut w, "dgitem.field");
            press(&mut w, "dgitem.field.more");
            w
        }
        "data_graphic_item" => {
            // The dialog opens on a data graphic of the drawing.
            let mut w = with_a_shape();
            run_command(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
            run_command(&mut w, "window.dataGraphicItem", json!({"name": "Graphic"}));
            w
        }
        "theme_colours" => {
            // The dialog opens for a page that has a theme.
            let mut w = with_a_shape();
            run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
            run_command(&mut w, "window.themeColors", json!({}));
            w
        }
        _ => return None,
    })
}

fn external_data_dialogs(id: &str) -> Option<Window> {
    Some(match id {
        // Data Type... of Column Settings.
        "types_and_units" => {
            let mut w = with_a_data_set();
            press(&mut w, "columns.type");
            w
        }
        // Properties... of Data Source in the External Data window.
        "source_properties" => {
            let mut w = a_data_set_window();
            run_command(&mut w, "window.sourceProperties", json!({}));
            w
        }
        _ => return None,
    })
}
/// Every dialog that a command opens has its help button, and F1 names the tab on view; F1 never closes it.
#[test]
fn every_dialog_opened_by_a_command_has_a_help_button_and_f1_names_its_tab() {
    for dialog in DIALOGS {
        let tabs: Vec<Option<&str>> = if dialog.tabs.is_empty() { vec![None] } else { dialog.tabs.iter().map(|t| Some(*t)).collect() };
        for tab in tabs {
            let Some(mut w) = open(dialog.id, tab) else {
                assert!(NOT_OPENED_HERE.contains(&dialog.id), "no way to open `{}` and it is not listed", dialog.id);
                continue;
            };
            let button = format!("dialog.help.{}", dialog.id);
            assert!(w.state().element(&button).is_some(), "{} has no help button; elements: {:?}", dialog.id, elements_named(&w, "dialog."));
            key(&mut w, Key::F1, Modifiers::NONE);
            let expected = match tab {
                Some(tab) => format!("dialog:{}/{tab}", dialog.id),
                None => format!("dialog:{}", dialog.id),
            };
            let context = w.state().window_state()["help"]["context"].as_str().map(str::to_owned);
            // A tab with no row of its own takes the dialog's, which is what it then says.
            assert!(
                context.as_deref() == Some(expected.as_str()) || (tab.is_some() && context.as_deref() == Some(&format!("dialog:{}", dialog.id))),
                "{}: F1 resolved {context:?}, not {expected}",
                dialog.id
            );
            assert!(w.state().element(&button).is_some(), "{}: F1 closed the dialog", dialog.id);
        }
    }
}

/// The Page dialog of Presentation Mode and the About panel have working help buttons.
#[test]
fn the_help_buttons_open_the_pane() {
    for id in ["splash", "page", "find", "zoom"] {
        let mut w = open(id, None).unwrap();
        press(&mut w, &format!("dialog.help.{id}"));
        let help = w.state().window_state()["help"].clone();
        assert_eq!(help["open"], true, "{id}: {help}");
        assert_eq!(help["context"], format!("dialog:{id}"), "{id}: {help}");
        assert!(w.state().element(&format!("dialog.help.{id}")).is_some(), "{id}: the dialog stays");
    }
}

/// Every ribbon control with a command has a place the map covers: what F1 on it would try.
#[test]
fn the_places_to_cover_hold_the_window_and_the_ribbon() {
    let names: BTreeSet<String> = help_places_to_cover().iter().map(|n| n.name().to_owned()).collect();
    for expected in [
        "ribbon:FormatPainter",
        "dialog:snap_glue",
        "dialog:snap_glue/advanced",
        "pane:size_position",
        "backstage:Print",
        "window:shapes",
        "window:search",
        "cmd:window.contextHelp",
    ] {
        assert!(names.contains(expected), "{expected} is not among the places to cover");
    }
}
