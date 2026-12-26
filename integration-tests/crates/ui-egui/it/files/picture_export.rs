//! Export's picture types: Export lists PNG, JPG, GIF, TIFF, BMP, SVG, EMF and WMF, and a
//! picture made of pixels asks its output options on a card of its own once its file is named. The pickers are stood in for by the test's own, and no file outside a scratch folder is touched.

mod press;

use std::path::{Path, PathBuf};
use std::sync::Arc;

use diacraft_engine::memfs;
use diacraft_ui_egui::{DiacraftApp, ExportPicker, FileHost, PreviewHold, PrintCancel, PrintJob, PrintService, PrinterInfo};
use egui::accesskit::Role;
use egui::{Event, Key, Modifiers};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window_with, key, shape_ids};
use crate::files::open::step_until;
use crate::files::saving::ctrl;
use crate::files::web_page_export::start_export;
use crate::host::automation_roots::pump;
use crate::host::file_host::{Memory, Page};
use crate::support::{Rest, TempDir, Window, call, controlled_with, fast_window, fast_window_at, fast_window_at_with, press, run_command};

/// The controls of the card that hold a number typed by the person, by the card's names.
const BOXES: [&str; 4] = ["picture.resolution.x", "picture.resolution.y", "picture.size.width", "picture.size.height"];

/// A printer whose driver says its density.
struct Printer(f64);

/// The choices to pick on a card: the list, and the choice in it.
type Picks = &'static [(&'static str, &'static str)];

impl PrintService for Printer {
    fn printers(&self) -> Vec<PrinterInfo> {
        Vec::new()
    }

    fn submit(&self, _pdf: &[u8], _job: &PrintJob, _cancel: &PrintCancel) -> Result<String, String> {
        Ok(String::new())
    }

    fn resolution(&self) -> Option<f64> {
        Some(self.0)
    }
}

/// OK on the output options card that a raster picture asks for, with its choices as they stand.
#[track_caller]
pub(crate) fn accept_options(w: &mut Window) {
    w.rest();
    assert!(w.state().picture_card_open(), "the output options are asked");
    press(w, "picture.ok");
    w.rest();
}

/// Rests, taking the output options card with OK where `asks` says that the file type asks one.
pub(crate) fn rest_taking_options(w: &mut Window, asks: bool) {
    if asks {
        accept_options(w);
    } else {
        w.rest();
    }
}

fn picker(path: PathBuf) -> ExportPicker {
    Arc::new(move |_suggestion| Some(path.clone()))
}

/// A window on a drawing with one rectangle, which stays selected, whose Export dialog answers `path`.
fn window_for(path: PathBuf) -> Window {
    let picker = picker(path);
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    w
}

fn card(w: &Window) -> Value {
    w.state().picture_card_state()
}

/// Replaces what the box `name` holds with `text`.
fn type_into(w: &mut Window, name: &str, text: &str) {
    press(w, name);
    key(w, Key::A, ctrl());
    w.input_mut().events.push(Event::Text(text.to_owned()));
    w.rest();
}

/// Picks `choice` from the list `list`.
fn pick(w: &mut Window, list: &str, choice: &str) {
    press(w, list);
    w.rest();
    press(w, &format!("{list}.{choice}"));
    w.rest();
}

fn words_on_screen(w: &Window, words: &str) -> bool {
    w.query_all_by_label_contains(words).next().is_some()
}

fn starts(path: &Path, magic: &[u8]) -> bool {
    std::fs::read(path).is_ok_and(|bytes| bytes.starts_with(magic))
}

// ---- the list and the cards ----------------------------------------------------------------------------------------------------------------

/// Every name of a picture made of pixels opens the card of its type, with its first states, and nothing is written before OK.
#[test]
fn each_raster_type_opens_its_own_card_with_the_first_state() {
    let names = [
        ("a.png", "png", "PNG Output Options"),
        ("a.PNG", "png", "PNG Output Options"),
        ("a.jpg", "jpg", "JPG Output Options"),
        ("a.jpeg", "jpg", "JPG Output Options"),
        ("a.jpe", "jpg", "JPG Output Options"),
        ("a.jfif", "jpg", "JPG Output Options"),
        ("a.gif", "gif", "GIF Output Options"),
        ("a.tif", "tiff", "TIFF Output Options"),
        ("a.TIFF", "tiff", "TIFF Output Options"),
        ("a.bmp", "bmp", "BMP Output Options"),
        ("a.dib", "bmp", "BMP Output Options"),
    ];
    let dir = TempDir::new("picture-first");
    for (name, format, title) in names {
        let target = dir.file(name);
        let mut w = window_for(target.clone());
        start_export(&mut w);
        assert!(w.state().picture_card_open(), "{name}: the card is asked");
        assert!(!target.exists(), "{name}: nothing is written before OK");
        assert!(w.state().is_modal_open(), "{name}: nothing under the card takes the keys");
        assert!(words_on_screen(&w, title), "{name}: {title}");
        assert_first_state(&w, format);
        press(&mut w, "picture.cancel");
        w.rest();
        assert!(!w.state().picture_card_open() && !target.exists(), "{name}: Cancel writes nothing");
    }
}

/// The first states of the dialog of `format`, and the controls it has and has not.
#[track_caller]
fn assert_first_state(w: &Window, format: &str) {
    let state = card(w);
    assert_eq!(state["format"], format, "{state}");
    for (key, value) in [("rotation", "none"), ("background", "#ffffff"), ("resolution", "screen"), ("resolution_x", "96"), ("size", "source")] {
        assert_eq!(state[key], value, "{format} {key}: {state}");
    }
    assert_eq!((state["flip_horizontal"].as_bool(), state["flip_vertical"].as_bool()), (Some(false), Some(false)), "{state}");
    let own: &[(&str, &str)] = match format {
        "png" => &[("interlace", "interlace"), ("color_format", "true24"), ("color_reduction", "none")],
        "jpg" => &[("operation", "baseline"), ("color_format", "rgb"), ("quality", "75")],
        "gif" => &[("interlace", "interlace"), ("color_reduction", "adaptive")],
        _ => &[("compression", "none"), ("color_format", "true24"), ("color_reduction", "none")],
    };
    for (key, value) in own {
        assert_eq!(state[*key], *value, "{format} {key}: {state}");
    }
    let has: &[&str] = match format {
        "png" => &["interlace", "color_format", "color_reduction", "background", "transparent", "transparent_color"],
        "jpg" => &["operation", "color_format", "background", "quality"],
        "gif" => &["interlace", "color_reduction", "background", "transparent", "transparent_color"],
        _ => &["compression", "color_format", "color_reduction", "background"],
    };
    let every =
        ["interlace", "operation", "compression", "color_format", "color_reduction", "background", "transparent", "transparent_color", "quality"];
    for name in every {
        assert_eq!(w.state().element(&format!("picture.{name}")).is_some(), has.contains(&name), "{format}: {name}");
    }
    for name in [
        "rotation",
        "flip_horizontal",
        "flip_vertical",
        "resolution",
        "size",
        "size.width",
        "size.height",
        "resolution.x",
        "resolution.y",
        "ok",
        "cancel",
    ] {
        assert!(w.state().element(&format!("picture.{name}")).is_some(), "{format}: {name}");
    }
    if format == "png" || format == "gif" {
        assert_eq!(state["transparent"].as_bool(), Some(false), "{state}");
    }
}

/// SVG, EMF and WMF ask nothing: they are written at once.
#[test]
fn svg_emf_and_wmf_open_no_card_and_are_written_at_once() {
    let dir = TempDir::new("picture-vector");
    for (name, magic) in [("a.svg", &b"<?xml"[..]), ("a.emf", &[1, 0, 0, 0]), ("a.wmf", &[0xd7, 0xcd, 0xc6, 0x9a])] {
        let target = dir.file(name);
        let mut w = window_for(target.clone());
        start_export(&mut w);
        assert!(!w.state().picture_card_open(), "{name}: no card");
        assert!(starts(&target, magic), "{name} is written as its type: {:?}", w.state().open_error());
        assert_eq!(w.state().notice(), Some(format!("Exported {name}.").as_str()));
    }
}

/// A window that holds each export at its hold, with a rectangle, whose Export dialog answers `path`.
fn held_window_for(path: PathBuf, selected: bool) -> (Window, Arc<PreviewHold>) {
    let hold = PreviewHold::closed();
    let (held, picker) = (Arc::clone(&hold), picker(path));
    let mut w = edit_window_with([1280.0, 900.0], move |app| app.with_export_hold(held).with_export_picker(picker));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    drag_tile_to(&mut w, "Rectangle", 7.0, 4.0);
    if !selected {
        run_command(&mut w, "edit.select", json!({"ids": []}));
    }
    (w, hold)
}

/// Asks for the export without waiting for the file, which the hold keeps back.
fn ask_for_held_export(w: &mut Window) {
    run_command(w, "window.backstage", json!({"page": "Home"}));
    press(w, "backstage.Export");
    wait_for_the_card_or_the_export(w);
}

/// Waits for the card, or for the export of a type that asks nothing, and lets a card come to its place. A card's first frame is egui's sizing pass, drawn
/// out of sight at a default size, and `step_until` ends right after it when the dialog answered late: a press at what that frame drew misses. No person
/// meets it, as the frame is never shown and what comes later moves nothing (`press.rs`).
fn wait_for_the_card_or_the_export(w: &mut Window) {
    step_until(w, 30, "the card or the export", |w| w.state().picture_card_open() || w.state().exporting_now());
    w.rest_holding();
}

/// The parameters `file.export` was given for `path`, after OK on the card where there is one.
fn sent(w: &mut Window) -> Value {
    if w.state().picture_card_open() {
        press(w, "picture.ok");
    }
    step_until(w, 30, "the export", |w| w.state().exporting_now());
    w.state().exporting_params().expect("an export is under way")
}

/// With shapes selected the picture holds only them; with none it holds the box round every shape, and an SVG the page. OK sends the shapes, the part and the options.
#[test]
fn ok_sends_the_scope_the_shapes_and_the_options() {
    let dir = TempDir::new("picture-scope");
    let cases = [
        ("a.png", true, "selection"),
        ("b.png", false, "content"),
        ("a.svg", true, "selection"),
        ("b.svg", false, "page"),
        ("a.emf", true, "selection"),
        ("b.emf", false, "content"),
        ("a.wmf", false, "content"),
        ("a.jpg", false, "content"),
        ("a.gif", true, "selection"),
        ("a.tif", false, "content"),
        ("a.bmp", true, "selection"),
    ];
    for (name, selected, scope) in cases {
        let (mut w, hold) = held_window_for(dir.file(name), selected);
        let ids = shape_ids(&w);
        let chosen = *ids.last().expect("two rectangles");
        ask_for_held_export(&mut w);
        let params = sent(&mut w);
        assert_eq!(params["scope"], scope, "{name}: {params}");
        assert_eq!(params["page"], 1, "{name}: {params}");
        assert_eq!(params.get("shapes"), selected.then_some(json!([chosen])).as_ref(), "{name}: {params}");
        let raster = !(name.ends_with("svg") || name.ends_with("emf") || name.ends_with("wmf"));
        assert_eq!(params.get("options").is_some(), raster, "{name}: {params}");
        assert_eq!(
            (params.get("screen_ppi"), params.get("printer_ppi")),
            (raster.then_some(&json!(96.0)), raster.then_some(&json!(600.0))),
            "{name}: {params}"
        );
        hold.open();
        w.rest();
        assert!(dir.file(name).exists(), "{name}: {:?}", w.state().open_error());
    }
}

/// The selection is the one there was when Export was pressed, whatever is selected while the dialog is up.
#[test]
fn the_selection_is_taken_when_export_is_pressed() {
    let dir = TempDir::new("picture-taken");
    let (answer, waiting) = std::sync::mpsc::channel::<PathBuf>();
    let waiting = std::sync::Mutex::new(waiting);
    let held: ExportPicker = Arc::new(move |_| waiting.lock().unwrap().recv().ok());
    let hold = PreviewHold::closed();
    let gate = Arc::clone(&hold);
    let mut w = edit_window_with([1280.0, 900.0], move |app| app.with_export_hold(gate).with_export_picker(held));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    drag_tile_to(&mut w, "Rectangle", 7.0, 4.0);
    let chosen = *shape_ids(&w).last().unwrap();
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest_holding();
    w.state_mut().execute("edit.select", &json!({"ids": []})).unwrap();
    answer.send(dir.file("a.svg")).unwrap();
    step_until(&mut w, 30, "the export", |w| w.state().exporting_now());
    let params = w.state().exporting_params().unwrap();
    assert_eq!((params["scope"].clone(), params["shapes"].clone()), (json!("selection"), json!([chosen])), "{params}");
    hold.open();
    w.rest();
}

// ---- the choices ---------------------------------------------------------------------------------------------------------------------------

/// Every choice of the card reaches the engine under the name it has there.
#[test]
fn what_the_person_chose_is_what_the_engine_is_given() {
    let dir = TempDir::new("picture-options");
    let (mut w, hold) = held_window_for(dir.file("a.png"), true);
    ask_for_held_export(&mut w);
    pick(&mut w, "picture.interlace", "noninterlace");
    pick(&mut w, "picture.color_format", "color256");
    pick(&mut w, "picture.color_reduction", "diffusion");
    press(&mut w, "picture.transparent");
    pick(&mut w, "picture.rotation", "left");
    press(&mut w, "picture.flip_horizontal");
    press(&mut w, "picture.flip_vertical");
    pick(&mut w, "picture.resolution", "custom");
    type_into(&mut w, "picture.resolution.x", "200");
    type_into(&mut w, "picture.resolution.y", "100");
    pick(&mut w, "picture.size", "custom");
    pick(&mut w, "picture.size.unit", "cm");
    type_into(&mut w, "picture.size.width", "8");
    type_into(&mut w, "picture.size.height", "4.5");
    let params = sent(&mut w);
    let options = json!({
        "interlace": false, "color_format": "color256", "color_reduction": "diffusion", "background": "#ffffff", "transparent_color": "#ffffff",
        "rotation": "left", "flip_horizontal": true, "flip_vertical": true,
        "resolution": {"x": 200.0, "y": 100.0}, "size": {"width": 8.0, "height": 4.5, "unit": "cm"},
    });
    assert_eq!(params["options"], options, "{params}");
    hold.open();
    w.rest();
    assert!(dir.file("a.png").exists(), "{:?}", w.state().open_error());
}

/// The choices of the other types reach the engine too: a JPG's operation, color format and quality, a TIFF's and a BMP's compression, a GIF's interlace.
#[test]
fn the_choices_of_every_type_reach_the_engine() {
    let dir = TempDir::new("picture-every");
    let cases: [(&str, Picks, Value); 4] = [
        (
            "a.jpg",
            &[("picture.operation", "progressive"), ("picture.color_format", "cmyk"), ("picture.resolution", "printer"), ("picture.size", "screen")],
            json!({"operation": "progressive", "color_format": "cmyk", "quality": 75, "resolution": "printer", "size": "screen"}),
        ),
        (
            "a.gif",
            &[("picture.interlace", "noninterlace"), ("picture.color_reduction", "halftone")],
            json!({"interlace": false, "color_reduction": "halftone"}),
        ),
        ("a.tif", &[("picture.compression", "lzw"), ("picture.color_format", "gray16")], json!({"compression": "lzw", "color_format": "gray16"})),
        ("a.bmp", &[("picture.color_format", "color16"), ("picture.compression", "rle")], json!({"compression": "rle", "color_format": "color16"})),
    ];
    for (name, picks, expected) in cases {
        let (mut w, hold) = held_window_for(dir.file(name), true);
        ask_for_held_export(&mut w);
        for (list, choice) in picks {
            pick(&mut w, list, choice);
        }
        let params = sent(&mut w);
        for (key, value) in expected.as_object().unwrap() {
            assert_eq!(&params["options"][key], value, "{name} {key}: {params}");
        }
        hold.open();
        w.rest();
        assert!(dir.file(name).exists(), "{name}: {:?}", w.state().open_error());
    }
}

/// One choice turns another.
#[test]
fn one_choice_turns_another() {
    let dir = TempDir::new("picture-turns");
    let mut w = window_for(dir.file("a.tif"));
    start_export(&mut w);
    pick(&mut w, "picture.compression", "group4");
    assert_eq!(card(&w)["color_format"], "bilevel", "Group 4 takes black and white only");
    pick(&mut w, "picture.color_format", "true24");
    assert_eq!(card(&w)["compression"], "none", "and a color format it cannot take puts it back");

    let mut w = window_for(dir.file("a.bmp"));
    start_export(&mut w);
    pick(&mut w, "picture.compression", "rle");
    let state = card(&w);
    assert_eq!(
        (state["color_format"].as_str(), state["color_reduction"].as_str()),
        (Some("color256"), Some("adaptive")),
        "RLE at 24-bit color: {state}"
    );
    pick(&mut w, "picture.color_format", "bilevel");
    assert_eq!(card(&w)["compression"], "none", "run lengths exist for 4 and 8 bits");

    let mut w = window_for(dir.file("a.png"));
    start_export(&mut w);
    pick(&mut w, "picture.color_format", "color16");
    assert_eq!(card(&w)["color_reduction"], "adaptive", "a reduced format takes the adaptive reduction");
}

/// A JPG quality is 0 to 100. Out of range it is refused in words under its box and the card stays.
#[test]
fn a_quality_out_of_range_is_said_under_its_box_and_the_card_stays() {
    let dir = TempDir::new("picture-quality");
    let target = dir.file("a.jpg");
    let mut w = window_for(target.clone());
    start_export(&mut w);
    for text in ["101", "-1", "x", ""] {
        type_into(&mut w, "picture.quality", text);
        press(&mut w, "picture.ok");
        w.rest();
        assert!(w.state().picture_card_open() && !target.exists(), "{text:?} is refused");
        assert!(words_on_screen(&w, "Type a quality from 0 to 100."), "{text:?} is said in words");
        assert!(w.state().element("picture.error.quality").is_some());
    }
    type_into(&mut w, "picture.quality", "100");
    press(&mut w, "picture.ok");
    w.rest();
    assert!(!w.state().picture_card_open() && starts(&target, &[0xff, 0xd8, 0xff]), "100 is taken: {:?}", w.state().open_error());
}

/// A custom resolution is 32 to 400 pixels to the inch each way.
#[test]
fn a_custom_resolution_of_31_or_401_is_refused_and_32_and_400_are_taken() {
    let dir = TempDir::new("picture-resolution");
    let target = dir.file("a.png");
    let mut w = window_for(target.clone());
    start_export(&mut w);
    pick(&mut w, "picture.resolution", "custom");
    for (x, y) in [("31", "96"), ("96", "401"), ("96", "")] {
        type_into(&mut w, "picture.resolution.x", x);
        type_into(&mut w, "picture.resolution.y", y);
        press(&mut w, "picture.ok");
        w.rest();
        assert!(w.state().picture_card_open() && !target.exists(), "{x} by {y} is refused");
        assert!(words_on_screen(&w, "Type a resolution from 32 to 400 pixels per inch."), "{x} by {y} is said in words");
        assert!(w.state().element("picture.error.resolution").is_some());
    }
    type_into(&mut w, "picture.resolution.x", "32");
    type_into(&mut w, "picture.resolution.y", "400");
    press(&mut w, "picture.ok");
    w.rest();
    assert!(!w.state().picture_card_open() && starts(&target, b"\x89PNG"), "{:?}", w.state().open_error());
}

/// A custom size is above 0, and the picture it makes is not past what a picture holds.
#[test]
fn a_custom_size_that_cannot_be_a_picture_is_said_under_its_boxes() {
    let dir = TempDir::new("picture-size");
    let target = dir.file("a.png");
    let mut w = window_for(target.clone());
    start_export(&mut w);
    pick(&mut w, "picture.size", "custom");
    pick(&mut w, "picture.size.unit", "px");
    for (width, words) in [("0", "Type a width and a height greater than 0."), ("100000", "That size is too large for a picture.")] {
        type_into(&mut w, "picture.size.width", width);
        type_into(&mut w, "picture.size.height", "10");
        press(&mut w, "picture.ok");
        w.rest();
        assert!(w.state().picture_card_open() && !target.exists(), "{width} is refused");
        assert!(words_on_screen(&w, words), "{width}: {words}");
        assert!(w.state().element("picture.error.size").is_some());
    }
    type_into(&mut w, "picture.size.width", "40");
    press(&mut w, "picture.ok");
    w.rest();
    assert!(starts(&target, b"\x89PNG"), "{:?}", w.state().open_error());
}

/// The part `file.export` writes of the shape `id`, in inches.
fn part_of(w: &mut Window, id: u32) -> (f64, f64) {
    let dir = TempDir::new("picture-part");
    let answer = w.state_mut().execute("file.export", &json!({"path": dir.file("p.png"), "scope": "selection", "shapes": [id]})).unwrap();
    (answer["part"]["width"].as_f64().unwrap(), answer["part"]["height"].as_f64().unwrap())
}

fn three(value: f64) -> String {
    format!("{value:.3}")
}

/// A window at `scale` device pixels to a point, with one rectangle selected, whose Export dialog answers `path`; `build` adds to the app.
fn scaled_window(path: PathBuf, scale: f32, build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_export_picker(picker(path));
    let mut w = fast_window_at(build(app), [1280.0, 900.0], scale);
    w.rest();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let ids = shape_ids(&w);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w
}

/// The greyed boxes show what the choice gives, for a screen of 125 % and a printer of 600 pixels to the inch.
#[test]
fn the_greyed_boxes_show_the_size_and_the_resolution_each_choice_gives() {
    let dir = TempDir::new("picture-greyed");
    let mut w = scaled_window(dir.file("a.png"), 1.25, |app| app);
    let id = *shape_ids(&w).last().unwrap();
    let (width, height) = part_of(&mut w, id);
    start_export(&mut w);
    let state = card(&w);
    assert_eq!((state["resolution_x"].as_str(), state["resolution_y"].as_str()), (Some("120"), Some("120")), "the screen's density: {state}");
    assert_eq!((state["width"].as_str(), state["height"].as_str()), (Some(three(width).as_str()), Some(three(height).as_str())), "{state}");
    assert_eq!(state["unit"], "in");
    for name in BOXES {
        let element = w.state().element(name).unwrap_or_else(|| panic!("{name}"));
        assert!(!element.enabled, "{name} is greyed: it says what the choice gives");
    }
    pick(&mut w, "picture.resolution", "printer");
    assert_eq!(card(&w)["resolution_x"], "600", "a printer that says nothing is 600");
    pick(&mut w, "picture.resolution", "screen");
    pick(&mut w, "picture.size", "printer");
    // The part's screen pixels at the printer's resolution.
    let on_paper = |inches: f64| three((inches * 120.0).round() / 600.0);
    let state = card(&w);
    assert_eq!((state["width"].as_str(), state["height"].as_str()), (Some(on_paper(width).as_str()), Some(on_paper(height).as_str())), "{state}");
    pick(&mut w, "picture.size", "custom");
    for name in ["picture.size.width", "picture.size.height"] {
        assert!(w.state().element(name).unwrap().enabled, "{name}: a custom size is typed");
    }
}

/// The printer's density is asked of the printing the app gave, and 600 is taken until it answers or where it says nothing.
#[test]
fn the_printers_density_is_the_one_its_driver_says() {
    let dir = TempDir::new("picture-printer");
    let mut w = scaled_window(dir.file("a.png"), 1.0, |app| app.with_print_service(Arc::new(Printer(300.0))));
    start_export(&mut w);
    pick(&mut w, "picture.resolution", "printer");
    assert_eq!(card(&w)["resolution_x"], "300");
    press(&mut w, "picture.ok");
    w.rest();
    assert!(starts(&dir.file("a.png"), b"\x89PNG"), "{:?}", w.state().open_error());
}

// ---- what is kept ---------------------------------------------------------------------------------------------------------------------------

/// Each type keeps its last choices until the program ends: the next card of the type opens with them, another type has its own, Cancel keeps none, and a new window has the first states.
#[test]
fn a_second_export_of_a_type_opens_with_the_last_choices_and_a_new_window_has_the_first() {
    let dir = TempDir::new("picture-kept");
    let answers =
        Arc::new(std::sync::Mutex::new(vec![dir.file("e.png"), dir.file("d.gif"), dir.file("c.png"), dir.file("b.png"), dir.file("a.png")]));
    let next: ExportPicker = Arc::new(move |_| answers.lock().unwrap().pop());
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_export_picker(next));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    start_export(&mut w);
    pick(&mut w, "picture.color_format", "color256");
    pick(&mut w, "picture.rotation", "right");
    pick(&mut w, "picture.resolution", "printer");
    press(&mut w, "picture.ok");
    w.rest();
    start_export(&mut w);
    let kept = card(&w);
    assert_eq!(
        (kept["color_format"].as_str(), kept["rotation"].as_str(), kept["resolution"].as_str()),
        (Some("color256"), Some("right"), Some("printer")),
        "{kept}"
    );
    pick(&mut w, "picture.rotation", "left");
    press(&mut w, "picture.cancel");
    w.rest();
    start_export(&mut w);
    assert_eq!(card(&w)["rotation"], "right", "Cancel keeps nothing");
    press(&mut w, "picture.cancel");
    w.rest();
    start_export(&mut w);
    assert_first_state(&w, "gif");
    press(&mut w, "picture.cancel");
    w.rest();
    start_export(&mut w);
    assert_eq!(card(&w)["color_format"], "color256", "PNG's are still PNG's");
    let mut other = window_for(dir.file("f.png"));
    start_export(&mut other);
    assert_first_state(&other, "png");
}

// ---- keys, names, the drawing ----------------------------------------------------------------------------------------------------------------

/// Cancel and Escape write nothing; Enter is OK while no box has the keyboard.
#[test]
fn cancel_and_escape_write_nothing_and_enter_is_ok() {
    let dir = TempDir::new("picture-keys");
    let target = dir.file("a.png");
    let mut w = window_for(target.clone());
    start_export(&mut w);
    press(&mut w, "picture.cancel");
    w.rest();
    assert!(!w.state().picture_card_open() && !target.exists());
    start_export(&mut w);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(!w.state().picture_card_open() && !target.exists());
    assert!(w.state().notice().is_none() && w.state().open_error().is_none());
    start_export(&mut w);
    key(&mut w, Key::Enter, Modifiers::NONE);
    w.rest();
    assert!(!w.state().picture_card_open() && target.exists(), "Enter is OK");
    start_export(&mut w);
    type_into(&mut w, "picture.resolution.x", "");
    assert!(w.state().picture_card_open());
}

/// Every control of the card has a name for assistive technology.
#[test]
fn every_control_of_the_card_has_a_name() {
    let dir = TempDir::new("picture-names");
    for name in ["a.png", "a.jpg", "a.gif", "a.tif", "a.bmp"] {
        let mut w = window_for(dir.file(name));
        start_export(&mut w);
        let labels: Vec<(egui::Rect, String)> = w
            .query_all(By::new().predicate(|node| matches!(node.role(), Role::ComboBox | Role::TextInput | Role::CheckBox | Role::Button)))
            .map(|node| (node.rect(), node.accesskit_node().label().unwrap_or_default()))
            .collect();
        for element in w.state().elements().iter().filter(|e| e.name.starts_with("picture.")) {
            let inside: Vec<&String> = labels.iter().filter(|(rect, _)| element.rect.contains(rect.center())).map(|(_, label)| label).collect();
            assert!(!inside.is_empty() && inside.iter().all(|label| !label.is_empty()), "{name}: {} has no name: {inside:?}", element.name);
        }
        for label in ["Rotation", "Flip horizontal", "Horizontal resolution", "Vertical resolution", "Width", "Height"] {
            assert!(w.query_all_by_label(label).next().is_some(), "{name}: {label}");
        }
    }
}

/// The drawing replaced under the open card closes it, and the color dialog over it, and nothing of the new drawing is written.
#[test]
fn a_drawing_replaced_under_the_card_closes_it() {
    let dir = TempDir::new("picture-replaced");
    let target = dir.file("a.png");
    let mut w = window_for(target.clone());
    start_export(&mut w);
    press(&mut w, "picture.background");
    w.rest();
    assert!(w.state().element("colors.ok").is_some(), "the color dialog is up");
    run_command(&mut w, "file.new", json!({}));
    w.rest();
    assert!(!w.state().picture_card_open() && w.state().element("colors.ok").is_none(), "both are gone");
    assert!(!target.exists());
}

// ---- colors ----------------------------------------------------------------------------------------------------------------------------------

/// The color boxes use the window's color dialog: OK puts the color in the card, and nothing is a change of the drawing. Escape closes that dialog alone.
#[test]
fn the_color_boxes_use_the_windows_color_dialog() {
    let dir = TempDir::new("picture-colors");
    let target = dir.file("a.png");
    let mut w = window_for(target.clone());
    let revision = w.state().session().revision();
    start_export(&mut w);
    assert!(!w.state().element("picture.transparent_color").unwrap().enabled, "no see-through color while the box is clear");
    press(&mut w, "picture.background");
    w.rest();
    press(&mut w, "colors.standard.#000000");
    press(&mut w, "colors.ok");
    w.rest();
    assert_eq!(card(&w)["background"], "#000000");
    assert!(w.state().picture_card_open() && !target.exists());
    press(&mut w, "picture.background");
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("colors.ok").is_none() && w.state().picture_card_open(), "Escape closed the color dialog alone");
    press(&mut w, "picture.transparent");
    w.rest();
    assert_eq!(card(&w)["transparent"].as_bool(), Some(true));
    assert!(w.state().element("picture.transparent_color").unwrap().enabled);
    press(&mut w, "picture.transparent_color");
    w.rest();
    press(&mut w, "colors.standard.#000000");
    press(&mut w, "colors.ok");
    w.rest();
    assert_eq!(card(&w)["transparent_color"], "#000000");
    assert_eq!(w.state().session().revision(), revision, "an export is no edit");
}

/// A black and white PNG shows black or white as its see-through color only. With another the card says so and the file has none.
#[test]
fn a_see_through_color_a_black_and_white_png_cannot_show_is_said_and_left_out() {
    let dir = TempDir::new("picture-bilevel");
    let (mut w, hold) = held_window_for(dir.file("a.png"), true);
    ask_for_held_export(&mut w);
    pick(&mut w, "picture.color_format", "bilevel");
    press(&mut w, "picture.transparent");
    w.rest();
    assert!(w.state().element("picture.note.see_through").is_none(), "white is shown");
    press(&mut w, "picture.transparent_color");
    w.rest();
    press(&mut w, "colors.standard.#d11a1a");
    press(&mut w, "colors.ok");
    w.rest();
    assert!(words_on_screen(&w, "A bi-level PNG shows black or white only as see-through"), "{}", card(&w));
    let params = sent(&mut w);
    assert!(params["options"].get("transparent_color").is_none(), "{params}");
    hold.open();
    w.rest();
    assert!(starts(&dir.file("a.png"), b"\x89PNG"), "{:?}", w.state().open_error());
}

// ---- help, programs, the browser -------------------------------------------------------------------------------------------------------------

/// F1 on the card and its help button name the dialog `picture_options` and open the topic's section on the options; the card stays.
#[test]
fn help_on_the_card_opens_its_section_of_the_topic() {
    let dir = TempDir::new("picture-help");
    let mut w = window_for(dir.file("a.png"));
    start_export(&mut w);
    key(&mut w, Key::F1, Modifiers::NONE);
    let help = w.state().window_state()["help"].clone();
    assert_eq!(
        (help["context"].as_str(), help["topic"].as_str(), help["anchor"].as_str()),
        (Some("dialog:picture_options"), Some("export-a-drawing"), Some("options")),
        "{help}"
    );
    assert!(w.state().picture_card_open(), "F1 leaves the card open");
    run_command(&mut w, "window.help", json!({"close": true}));
    press(&mut w, "dialog.help.picture_options");
    w.rest();
    assert_eq!(w.state().window_state()["help"]["context"], "dialog:picture_options");
    assert!(w.state().picture_card_open() && !dir.file("a.png").exists());
}

/// A program that presses the card's controls gets what a person gets.
#[test]
fn a_program_that_presses_ok_writes_the_picture() {
    let dir = TempDir::new("picture-program");
    let target = dir.file("a.png");
    let chooser = picker(target.clone());
    let (mut w, tx) = controlled_with(move |app| app.with_export_picker(chooser));
    run_command(&mut w, "file.new", json!({}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    start_export(&mut w);
    assert!(w.state().picture_card_open(), "the card is asked");
    call(&mut w, &tx, "ui.click", json!({"element": "picture.ok"})).unwrap();
    pump(&mut w);
    assert!(starts(&target, b"\x89PNG"), "{:?}", w.state().open_error());
}

/// In the browser the card asks the same: Cancel leaves no file in the memory files, and OK hands the picture over. The name card lists the eight types.
#[test]
fn in_the_browser_cancel_leaves_no_file_and_ok_hands_the_picture_over() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    let top = |w: &Window, kind: &str| w.state().element(&format!("name_card.kind.{kind}")).unwrap_or_else(|| panic!("{kind}")).rect.top();
    let order: Vec<f32> = ["png", "svg", "jpg", "gif", "tif", "bmp", "emf", "wmf", "pdf"].iter().map(|kind| top(&w, kind)).collect();
    assert!(order.is_sorted(), "the pictures are listed after PNG and SVG, before PDF: {order:?}");
    press(&mut w, "name_card.kind.jpg");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(w.state().picture_card_open(), "the options are asked in the browser too");
    press(&mut w, "picture.cancel");
    w.rest();
    assert_eq!(memfs::entries(), 0, "Cancel leaves no file");
    assert_eq!(page.released.lock().unwrap().len(), 1, "and lets go of the name picked");
    assert!(page.delivered().is_empty());
    w.state_mut().export_dialog(&ctx);
    w.rest();
    press(&mut w, "name_card.kind.jpg");
    press(&mut w, "name_card.save");
    accept_options(&mut w);
    let (name, bytes) = page.delivered().pop().expect("handed over");
    assert_eq!(name, "Drawing1.jpg");
    assert!(bytes.starts_with(&[0xff, 0xd8, 0xff]));
    assert_eq!(memfs::entries(), 0);
}

/// `.jpeg`, `.tiff` and `.dib` typed on the name card are the types they are, and are not given a second ending.
#[test]
fn the_other_names_of_a_type_are_taken_on_the_name_card() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    for typed in ["photo.jpeg", "scan.tiff", "old.dib"] {
        let ctx = w.ctx.clone();
        w.state_mut().export_dialog(&ctx);
        w.rest();
        type_into(&mut w, "name_card.name", typed);
        press(&mut w, "name_card.save");
        accept_options(&mut w);
        assert_eq!(page.delivered_names().pop().as_deref(), Some(typed), "{:?}", w.state().open_error());
    }
}

// ---- the compressed types --------------------------------------------------------------------------------------------------------------------

/// The compressed types ask nothing, as their plain types, and are written at once as one gzip stream; with shapes selected they hold only those.
#[test]
fn the_compressed_types_open_no_card_and_are_written_at_once() {
    let dir = TempDir::new("picture-compressed");
    for name in ["a.emz", "a.wmz", "a.svgz", "a.EMZ"] {
        let target = dir.file(name);
        let mut w = window_for(target.clone());
        start_export(&mut w);
        assert!(!w.state().picture_card_open(), "{name}: no card");
        assert!(starts(&target, &[0x1F, 0x8B]), "{name} is written compressed: {:?}", w.state().open_error());
        assert_eq!(w.state().notice(), Some(format!("Exported {name}.").as_str()));
    }
}

/// For the compressed types: the part is the plain type's.
#[test]
fn a_compressed_type_sends_the_scope_of_its_plain_type() {
    let dir = TempDir::new("picture-compressed-scope");
    let cases = [("a.emz", true, "selection"), ("b.wmz", false, "content"), ("a.svgz", true, "selection"), ("b.svgz", false, "page")];
    for (name, selected, scope) in cases {
        let (mut w, hold) = held_window_for(dir.file(name), selected);
        let chosen = *shape_ids(&w).last().expect("two rectangles");
        ask_for_held_export(&mut w);
        let params = sent(&mut w);
        assert_eq!(params["scope"], scope, "{name}: {params}");
        assert_eq!(params.get("shapes"), selected.then_some(json!([chosen])).as_ref(), "{name}: {params}");
        assert_eq!(params.get("options"), None, "{name}: {params}");
        assert_eq!(params.get("screen_ppi"), None, "{name}: {params}");
        hold.open();
        w.rest();
        assert!(dir.file(name).exists(), "{name}: {:?}", w.state().open_error());
    }
}

/// The name card lists each compressed type right after its plain type, and a name without an ending takes the type chosen.
#[test]
fn the_name_card_lists_the_compressed_types_and_a_name_takes_their_ending() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([1280.0, 900.0], |app| app.with_file_host(host));
    drag_tile_to(&mut w, "Rectangle", 4.0, 4.0);
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
    let top = |w: &Window, kind: &str| w.state().element(&format!("name_card.kind.{kind}")).unwrap_or_else(|| panic!("{kind}")).rect.top();
    let kinds = ["png", "svg", "svgz", "jpg", "gif", "tif", "bmp", "emf", "emz", "wmf", "wmz", "pdf"];
    let order: Vec<f32> = kinds.iter().map(|kind| top(&w, kind)).collect();
    assert!(order.is_sorted(), "{kinds:?}: {order:?}");
    for label in ["Compressed SVG image (.svgz)", "Compressed Enhanced Metafile (.emz)", "Compressed Windows Metafile (.wmz)"] {
        assert!(w.query_by_label(label).is_some(), "{label}");
    }
    // A tall window shows every type, so the list does not move under the wheel.
    let last = w.state().element("name_card.kind.mmd").expect("the last row").rect;
    let over = w.state().element("name_card.kind.pdf").expect("the PDF row").rect.center();
    w.input_mut().events.push(Event::PointerMoved(over));
    w.step();
    w.input_mut().events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    for _ in 0..30 {
        w.step();
    }
    let after = w.state().element("name_card.kind.mmd").expect("the last row").rect;
    assert_eq!(after, last, "every type is on show, so the list does not scroll");
    // The type chosen first, then a name with no ending.
    press(&mut w, "name_card.kind.emz");
    type_into(&mut w, "name_card.name", "plan");
    press(&mut w, "name_card.save");
    w.rest();
    assert!(!w.state().picture_card_open(), "no card of options");
    let (name, bytes) = page.delivered().pop().expect("handed over");
    assert_eq!(name, "plan.emz", "{:?}", w.state().open_error());
    assert!(bytes.starts_with(&[0x1F, 0x8B]));
    assert_eq!(memfs::entries(), 0);
}

// ---- layout ----------------------------------------------------------------------------------------------------------------------------------

/// Asks for the export as Export does, in a window too short to show the rail's own entry.
fn export_now(w: &mut Window) {
    let ctx = w.ctx.clone();
    w.state_mut().export_dialog(&ctx);
    w.rest();
}

/// The card's controls, `picture.` names only, as the last frame drew them.
fn controls(w: &Window) -> Vec<(String, egui::Rect)> {
    w.state().elements().iter().filter(|e| e.name.starts_with("picture.")).map(|e| (e.name.clone(), e.rect)).collect()
}

/// A window of `size` whose card of `format` is open, in German, the longest of the languages offered.
fn german_card(dir: &TempDir, name: &str, size: [f32; 2]) -> Window {
    let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_export_picker(picker(dir.file(name)))
        .with_language_override("de");
    let mut w = fast_window(app, size);
    w.rest();
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    export_now(&mut w);
    assert!(w.state().picture_card_open(), "{name}");
    w
}

/// No two controls of the card lie over each other: those below the room the card has (scrolled out) are not counted in a short window.
#[track_caller]
fn assert_no_overlap(drawn: &[(String, egui::Rect)], room_end: f32, what: &str) {
    let shown: Vec<_> = drawn.iter().filter(|(n, r)| n != "picture.ok" && n != "picture.cancel" && r.bottom() <= room_end).collect();
    for (n, (one, first)) in shown.iter().enumerate() {
        for (other, second) in shown.iter().skip(n + 1) {
            assert!(!first.shrink(0.5).intersects(second.shrink(0.5)), "{what}: {one} lies over {other}: {first:?} {second:?}");
        }
    }
}

/// Turns the wheel over the card, far enough to reach its end.
fn scroll_to_the_end(w: &mut Window) {
    let over = w.state().element("picture.background").expect("a control at the top of the card").rect.center();
    w.input_mut().events.push(Event::PointerMoved(over));
    w.step();
    w.input_mut().events.push(Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -2000.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    for _ in 0..40 {
        w.step();
    }
}

fn top_of(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name}")).rect.top()
}

/// Nothing of the card lies over another or is cut at the sides, at a small and a large window; in the small one the card scrolls to what does not fit.
#[test]
fn the_card_fits_the_window_and_scrolls_past_its_height() {
    let dir = TempDir::new("picture-layout");
    for name in ["a.png", "a.jpg", "a.gif", "a.tif", "a.bmp"] {
        for size in [[640.0, 480.0], [1920.0, 1080.0]] {
            let what = format!("{name} {size:?}");
            let mut w = german_card(&dir, name, size);
            let drawn = controls(&w);
            for (control, rect) in &drawn {
                assert!(rect.left() >= 0.0 && rect.right() <= size[0], "{what}: {control} is cut at a side: {rect:?}");
            }
            let ok = top_of(&w, "picture.ok");
            assert!(ok < size[1] && top_of(&w, "picture.cancel") < size[1], "{what}: OK and Cancel are on the screen");
            let tall = size[1] > 1000.0;
            assert_no_overlap(&drawn, if tall { size[1] } else { ok }, &what);
            if !tall {
                scroll_to_the_end(&mut w);
            }
            let last = w.state().element("picture.size.width").expect("the last row").rect;
            assert!(last.bottom() <= top_of(&w, "picture.ok"), "{what}: the card shows its end: {last:?}");
        }
    }
}

// ---- a look ----------------------------------------------------------------------------------------------------------------------------------

/// Pictures of the five cards over a drawing with the rectangle, in each theme and in a small window, and of the custom boxes and a refusal, written to the folder
/// `PICTURE_CARD_DUMP` names. Not a test of anything.
#[test]
#[ignore = "writes pictures of the output options cards to PICTURE_CARD_DUMP, for a person to look at"]
fn a_look_at_the_picture_cards() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = PathBuf::from(std::env::var_os("PICTURE_CARD_DUMP").expect("PICTURE_CARD_DUMP names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    let scratch = TempDir::new("picture-look");
    for (theme, size) in [("light", [1280.0, 900.0]), ("dark", [1280.0, 900.0]), ("light", [640.0, 480.0])] {
        for name in ["a.png", "a.jpg", "a.gif", "a.tif", "a.bmp"] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
                .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer())
                .with_export_picker(picker(scratch.file(name)));
            let mut w = fast_window_at_with(app, size, 1.0, textures.clone());
            w.rest();
            run_command(&mut w, "window.theme", json!({"theme": theme}));
            run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
            export_now(&mut w);
            save_png(&dir.join(format!("{theme}-{:.0}-{name}.png", size[0])), paint(&w, &textures));
            if name == "a.jpg" && theme == "light" && size[0] > 1000.0 {
                pick(&mut w, "picture.resolution", "custom");
                pick(&mut w, "picture.size", "custom");
                type_into(&mut w, "picture.quality", "101");
                type_into(&mut w, "picture.resolution.x", "31");
                press(&mut w, "picture.ok");
                w.rest();
                save_png(&dir.join("refused.png"), paint(&w, &textures));
            }
        }
    }
}
