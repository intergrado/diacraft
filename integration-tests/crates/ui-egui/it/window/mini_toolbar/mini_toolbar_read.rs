//! What the two strips and their menus hold as they were read: the menus of Drawing Tools, Styles, Align Text and
//! Align, the colors the three color buttons start with, what stays open, and where the strip stands.

use diacraft_engine::draw::pen::Tool as PenTool;
use diacraft_engine::formatting::{Align, Rgb, VAlign};
use egui::accesskit::{Role, Toggled};
use egui::{Event, Key, Modifiers, MouseWheelSource, MouseWheelUnit, TouchPhase, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::json;

use crate::edit::text::editing::{click_at, drag_tile_to, edit_window, key, type_text};
use crate::support::{Rest, Window, button, elements_named, move_to, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::{closed, live, look, place_of, right_click, right_click_at, strip, two_rectangles, undo_len};

const WIDE: [f32; 2] = [1280.0, 900.0];

/// The nine places of Align Text, row by row: each sets how the words stand up and down and across.
const PLACES: [(&str, VAlign, Align); 9] = [
    ("MiniAlignTopLeft", VAlign::Top, Align::Left),
    ("MiniAlignTopCenter", VAlign::Top, Align::Center),
    ("MiniAlignTopRight", VAlign::Top, Align::Right),
    ("MiniAlignCenterLeft", VAlign::Middle, Align::Left),
    ("MiniAlignCenter", VAlign::Middle, Align::Center),
    ("MiniAlignCenterRight", VAlign::Middle, Align::Right),
    ("MiniAlignBottomLeft", VAlign::Bottom, Align::Left),
    ("MiniAlignBottomCenter", VAlign::Bottom, Align::Center),
    ("MiniAlignBottomRight", VAlign::Bottom, Align::Right),
];

/// The top edges of the menu rows `names`, in order; fails when one is missing.
fn tops(w: &Window, names: &[&str]) -> Vec<f32> {
    names.iter().map(|name| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.top()).collect()
}

fn ascending(values: &[f32]) -> bool {
    values.windows(2).all(|pair| pair[0] < pair[1])
}

fn open(w: &mut Window, control: &str) {
    press(w, &format!("ribbon.mini.{control}"));
    w.rest();
}

fn shape_menu_open(w: &Window) -> bool {
    w.state().element("menu.CanvasCut").is_some()
}

/// A window with two rectangles, the page themed, and the left one right clicked.
fn themed() -> (Window, u32) {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    right_click_at(&mut w, 3.0, 5.0);
    (w, a)
}

/// Drawing Tools lists the two text boxes first, then the six drawing tools; a text box chosen starts its tool and closes the strip, and the button's own part stays the drawing tool.
#[test]
fn drawing_tools_lists_the_two_text_box_tools_first() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "DrawingToolsMenu.menu");
    let rows = [
        "menu.TextBoxInsertHorizontal",
        "menu.TextBoxInsertVertical",
        "menu.RectangleTool",
        "menu.EllipseTool",
        "menu.LineTool",
        "menu.FreeformTool",
        "menu.ArcTool",
        "menu.PencilTool",
    ];
    assert!(ascending(&tops(&w, &rows)), "the rows stand in the order read: {:?}", tops(&w, &rows));
    assert!(w.get_all_by_role_and_label(Role::Button, "Draw Horizontal Text Box").count() >= 1);
    press(&mut w, "menu.TextBoxInsertVertical");
    w.rest();
    assert_eq!(w.state().window_state()["tool"], json!("vertical_text"));
    assert!(closed(&w), "a tool ends the strip's job");
    assert_eq!(w.state().drawing_tools_tool(), PenTool::Rectangle, "a text box is not the drawing tool used last");
    run_command(&mut w, "tool.pointer", json!({}));
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "DrawingToolsMenu.menu");
    press(&mut w, "menu.TextBoxInsertHorizontal");
    w.rest();
    assert_eq!(w.state().window_state()["tool"], json!("text"));
    assert_eq!(w.state().ui_panics(), 0);
}

/// Styles holds the Variant Styles first, then the Theme Styles, then Fill, Line, Font Color and Effects; Allow Themes and Remove Theme are on the ribbon.
#[test]
fn styles_holds_variant_styles_first_and_fill_line_font_color_and_effects_last() {
    let (mut w, _) = themed();
    open(&mut w, "MiniStyles");
    let rows = [
        "menu.quickstyle.variant.0",
        "menu.quickstyle.1.1",
        "menu.FillColorGallery",
        "menu.LineColorGallery",
        "menu.FontColorGallery",
        "menu.ShapeEffectsMenu",
    ];
    assert!(ascending(&tops(&w, &rows)), "in the order read: {:?}", tops(&w, &rows));
    assert!(elements_named(&w, "menu.AllowThemes").is_empty() && elements_named(&w, "menu.RemoveTheme").is_empty());
    for row in &rows[2..] {
        assert!(w.state().element(row).is_some_and(|e| e.enabled), "{row} is live");
    }
}

/// A row of Styles opens its list, and a colour picked there fills the shape.
#[test]
fn fill_in_styles_opens_the_fill_list_and_its_colour_fills_the_shape() {
    let (mut w, a) = themed();
    let before = look(&w, a);
    open(&mut w, "MiniStyles");
    press(&mut w, "menu.FillColorGallery");
    w.rest();
    let swatch = w
        .state()
        .elements()
        .iter()
        .find(|e| e.name.starts_with("palette.fill.standard."))
        .map(|e| e.name.clone())
        .expect("the list of colours is open");
    press(&mut w, &swatch);
    w.rest();
    assert_ne!(look(&w, a).fill, before.fill);
    assert_eq!(w.state().ui_panics(), 0);
}

/// Align Text has nine places, each one setting both how the words stand up and down and across, in one step; the place the shape has is marked.
#[test]
fn align_text_has_nine_places_each_in_one_step() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "MiniAlignText");
    let names: Vec<String> = PLACES.iter().map(|(id, _, _)| format!("menu.{id}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    assert!(ascending(&tops(&w, &names)), "row by row: {:?}", tops(&w, &names));
    assert!(elements_named(&w, "menu.AlignJustify").is_empty(), "Justify stays on the ribbon");
    key(&mut w, Key::Escape, Modifiers::NONE);
    for (id, valign, align) in PLACES {
        right_click_at(&mut w, 3.0, 5.0);
        let steps = undo_len(&w);
        let was = (look(&w, a).valign, look(&w, a).align);
        open(&mut w, "MiniAlignText");
        press(&mut w, &format!("menu.{id}"));
        w.rest();
        assert_eq!((look(&w, a).valign, look(&w, a).align), (valign, align), "{id}");
        assert_eq!(undo_len(&w), if was == (valign, align) { steps } else { steps + 1 }, "{id} is one step");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

#[test]
fn the_place_the_shape_has_is_marked_in_align_text() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "MiniAlignText");
    let toggled = |w: &Window, label: &str| w.get_by_role_and_label(Role::Button, label).accesskit_node().toggled();
    let marked: Vec<&str> = [
        "Align Top Left",
        "Align Top Center",
        "Align Top Right",
        "Align Center Left",
        "Align Center",
        "Align Center Right",
        "Align Bottom Left",
        "Align Bottom Center",
        "Align Bottom Right",
    ]
    .into_iter()
    .filter(|label| toggled(&w, label) == Some(Toggled::True))
    .collect();
    assert_eq!(marked, ["Align Center"], "a new rectangle holds its words in the middle");
}

/// Align starts with Auto Align, live with one shape, over the six alignments that wait for two.
#[test]
fn align_starts_with_auto_align() {
    let mut w = edit_window(WIDE);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "MiniAlign");
    let rows = [
        "menu.AutoAlign",
        "menu.AlignShapesLeft",
        "menu.AlignShapesCenter",
        "menu.AlignShapesRight",
        "menu.AlignShapesTop",
        "menu.AlignShapesMiddle",
        "menu.AlignShapesBottom",
    ];
    assert!(ascending(&tops(&w, &rows)), "Auto Align first: {:?}", tops(&w, &rows));
    assert!(w.state().element("menu.AutoAlign").is_some_and(|e| e.enabled), "Auto Align is live");
    assert!(!w.state().element("menu.AlignShapesLeft").unwrap().enabled, "the others wait for two shapes");
}

/// In a drawing where no colour was picked, the left part of Fill gives black.
#[test]
fn the_fill_button_of_the_text_strip_starts_black() {
    let mut w = edit_window(WIDE);
    let (a, _) = two_rectangles(&mut w);
    click_at(&mut w, 3.0, 5.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    let at = w.state().edited_text_caret_rect(2).expect("the box is drawn").center();
    right_click(&mut w, at);
    press(&mut w, "ribbon.mini.FillColorGallery.main");
    w.rest();
    assert_eq!(look(&w, a).fill, Rgb::parse("#000000"));
}

/// Format Painter closes the menu and leaves the strip, and so does a tile of Styles.
#[test]
fn format_painter_and_a_style_close_the_menu_and_leave_the_strip() {
    let (mut w, _) = themed();
    press(&mut w, "ribbon.mini.FormatPainter");
    w.rest();
    assert!(!shape_menu_open(&w), "the menu is gone");
    assert!(!closed(&w), "the strip stays with Format Painter");
    assert!(w.state().window_state()["formatPainter"] != json!(null), "the painter is on");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(closed(&w), "Escape closes the strip");
    if w.state().window_state()["formatPainter"] != json!(null) {
        run_command(&mut w, "format.painter", json!({}));
    }
    right_click_at(&mut w, 3.0, 5.0);
    open(&mut w, "MiniStyles");
    press(&mut w, "menu.quickstyle.1.1");
    w.rest();
    assert!(!shape_menu_open(&w), "the menu is gone");
    assert!(!closed(&w), "the strip stays after a style");
}

/// One turn of the wheel leaves the menu and the strip; after a press on the strip, a turn leaves the strip.
#[test]
fn a_turn_of_the_wheel_leaves_the_menu_and_the_strip() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    turn(&mut w);
    assert!(!closed(&w), "the strip stays");
    assert!(shape_menu_open(&w), "and the menu");
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    let before = w.state().screen_point_at((3.0, 5.0));
    turn(&mut w);
    assert_ne!(w.state().screen_point_at((3.0, 5.0)), before, "the page was scrolled");
    assert!(!closed(&w), "the strip alone stays too");
}

/// A turn of the wheel one notch down, at the middle of the drawing.
fn turn(w: &mut Window) {
    let at = w.state().element("canvas").expect("the drawing").rect.center() + vec2(200.0, 100.0);
    w.input_mut().events.push(Event::PointerMoved(at));
    w.step();
    w.input_mut().events.push(Event::MouseWheel {
        unit: MouseWheelUnit::Line,
        delta: vec2(0.0, -1.0),
        modifiers: Modifiers::NONE,
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over some frames.
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

/// The strip stands about 15 logical pixels over the menu, with the left edges in line.
#[test]
fn the_strip_stands_fifteen_pixels_over_the_menu() {
    let mut w = edit_window(WIDE);
    two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    let strip_rect = strip(&w).expect("the strip");
    let cut = w.state().element("menu.CanvasCut").expect("the menu").rect;
    // The rows stand inside the menu's frame, about six pixels under its top.
    let gap = cut.top() - strip_rect.bottom();
    assert!((20.0..24.0).contains(&gap), "15 pixels over the menu's frame: {gap}");
    assert!(live(&w, "Bold") && place_of(&w, "Bold").height() > 0.0);
}

/// Near the right side of the window the strip's right edge is in line with the menu's.
#[test]
fn near_the_right_side_the_strips_right_edge_is_the_menus() {
    let mut w = edit_window([1000.0, 700.0]);
    let at = w.state().element("canvas").expect("the drawing").rect.center();
    right_click(&mut w, at);
    let normal = strip(&w).expect("the strip");
    let margin = menu_rows(&w).left() - normal.left();
    assert!(margin > 0.0, "the left edges are in line: {margin}");
    key(&mut w, Key::Escape, Modifiers::NONE);
    // Left of the scroll bar, which has no menu of the page.
    right_click(&mut w, egui::pos2(970.0, 400.0));
    let near = strip(&w).expect("the strip near the edge");
    let rows = menu_rows(&w);
    assert!((near.right() - (rows.right() + margin)).abs() < 1.5, "the right edges are in line: {near:?} {rows:?} {margin}");
    assert!(near.left() < rows.left(), "the strip is the wider one: {near:?} {rows:?}");
}

/// The rectangle the rows of the open menu fill.
fn menu_rows(w: &Window) -> egui::Rect {
    let rows = w.state().elements().iter().filter(|e| e.name.starts_with("menu.")).map(|e| e.rect);
    rows.reduce(egui::Rect::union).expect("the menu is open")
}

/// A window of 640 by 480 in Japanese holds both strips inside it, and the strip of words covers none of them.
#[test]
fn a_small_window_in_japanese_holds_both_strips() {
    let mut w = edit_window([640.0, 480.0]);
    run_command(&mut w, "window.displayLanguage", json!({"code": "ja"}));
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 5.5, "y": 4.25})).unwrap();
    w.rest();
    right_click_at(&mut w, 5.5, 4.25);
    let shape_strip = strip(&w).expect("the shape strip opens");
    assert!(w.ctx.content_rect().contains_rect(shape_strip), "{shape_strip:?}");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_at(&mut w, 5.5, 4.25);
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "one two");
    drag_over_words(&mut w, 4, 7);
    for _ in 0..60 {
        w.step();
    }
    let words = w.state().edited_text_rows().iter().map(|(row, _)| *row).fold(egui::Rect::NOTHING, egui::Rect::union);
    let text_strip = strip(&w).expect("the strip of words comes");
    assert!(w.ctx.content_rect().contains_rect(text_strip), "{text_strip:?}");
    assert!(!text_strip.intersects(words), "{text_strip:?} {words:?}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Presses in front of character `from` of the open text, drags to character `to` and lets go.
fn drag_over_words(w: &mut Window, from: usize, to: usize) {
    // A press soon after a click is a second or third click: let that time pass.
    for _ in 0..40 {
        w.step();
    }
    let spot = |w: &Window, at: usize| w.state().edited_text_caret_rect(at).expect("the box is drawn").center();
    let (a, b) = (spot(w, from), spot(w, to));
    move_to(w, a);
    move_to(w, a);
    button(w, a, true);
    move_to(w, b);
    button(w, b, false);
}

/// Pictures of what was built, in the light and the dark theme: words selected by a drag, the General page, each menu of the strip, and the strip near the right side.
/// Set `MINI_TOOLBAR_DUMP` to the folder.
#[test]
#[ignore = "writes pictures for a person to look at"]
fn a_look_at_the_strips_as_read() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("MINI_TOOLBAR_DUMP").expect("MINI_TOOLBAR_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = egui_kittest::Harness::builder().with_size(WIDE).with_step_dt(1.0 / 60.0).renderer(textures.clone()).build_eframe(|_| {
            app.with_clock(diacraft_ui_egui::clock::Clock::manual()).with_snap_reader(diacraft_ui_egui::snap_reader::SnapReader::inline())
        });
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        w.rest();
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        run_command(&mut w, "window.theme", json!({ "theme": theme }));
        two_rectangles(&mut w);
        run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
        click_at(&mut w, 3.0, 5.0);
        key(&mut w, Key::F2, Modifiers::NONE);
        type_text(&mut w, "one two three");
        drag_over_words(&mut w, 4, 7);
        for _ in 0..60 {
            w.step();
        }
        shot(&w, "5-words-dragged-no-menu");
        key(&mut w, Key::Escape, Modifiers::NONE);
        key(&mut w, Key::Escape, Modifiers::NONE);
        for (name, control) in
            [("6-drawing-tools", "DrawingToolsMenu.menu"), ("7-styles", "MiniStyles"), ("8-align-text", "MiniAlignText"), ("9-align", "MiniAlign")]
        {
            right_click_at(&mut w, 3.0, 5.0);
            open(&mut w, control);
            shot(&w, name);
            for _ in 0..3 {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
        }
        // Left of the scroll bar, which has no menu of the page.
        let right = w.state().element("canvas").expect("the drawing").rect.right();
        right_click(&mut w, egui::pos2(right - 12.0, 500.0));
        shot(&w, "10-near-the-right-side");
        key(&mut w, Key::Escape, Modifiers::NONE);
        run_command(&mut w, "window.options", json!({"tab": "General"}));
        shot(&w, "11-options-general");
        press(&mut w, "options.cancel");
        w.rest();
        run_command(&mut w, "edit.select", json!({"ids": []}));
        right_click_at(&mut w, 5.0, 2.0);
        open(&mut w, "MiniStyles");
        shot(&w, "12-styles-on-a-blank-part");
        for (name, row) in [("13-container-menu", "menu.CanvasContainer"), ("14-data-menu", "menu.CanvasData")] {
            for _ in 0..3 {
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
            right_click_at(&mut w, 3.0, 5.0);
            press(&mut w, row);
            w.rest();
            shot(&w, name);
        }
    }
}

/// A format chosen in the strip is done again by F4, as one chosen on the ribbon is.
#[test]
fn a_format_chosen_in_the_strip_is_done_again_by_repeat() {
    let mut w = edit_window(WIDE);
    let (a, b) = two_rectangles(&mut w);
    right_click_at(&mut w, 3.0, 5.0);
    press(&mut w, "ribbon.mini.Bold");
    w.rest();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(look(&w, a).bold && !look(&w, b).bold);
    w.state_mut().select(&[b]);
    w.rest();
    key(&mut w, Key::F4, Modifiers::NONE);
    assert!(look(&w, b).bold, "the other rectangle is bold too");
    assert_eq!(w.state().ui_panics(), 0);
}
