//! A dialog that opens over a dialog stands over it, however it was opened, the first time and every time after, and the keys, the pointer and the menus are its own.

use egui::{Event, Id, Key, LayerId, Modifiers, Order, PointerButton, Pos2, ViewportEvent, ViewportId};
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

use crate::edit::text::editing::{edit_window, key, shape_ids};
use crate::features::data::refresh_ui::{configure_open, refresh_data_with_its_file};
use crate::features::proof::proof_dialog;
use crate::files::web_page_export;
use crate::help::help_map::open;
use crate::support::{Rest, TempDir, Window, elements_named, move_to, press, run_command};

/// The window of a data graphic's Edit Item with a shape that has a field, long enough for its rows.
const ITEM_SIZE: [f32; 2] = [1400.0, 1000.0];

const PAIRS: &[Pair] = &[
    Pair {
        what: "Options, AutoCorrect Options",
        lower: || (open("options", Some("proofing")).unwrap(), None),
        reopen: reopen_options,
        first: &[],
        opener: "options.proofing.autocorrect",
        upper: "autocorrect.ok",
        close_upper: "autocorrect.cancel",
        close_lower: "options.cancel",
    },
    Pair {
        what: "Options, Custom Dictionaries",
        lower: || (open("options", Some("proofing")).unwrap(), None),
        reopen: reopen_options,
        first: &[],
        opener: "options.proofing.dictionaries",
        upper: "dictionaries.close",
        close_upper: "dictionaries.close",
        close_lower: "options.cancel",
    },
    Pair {
        what: "AutoCorrect Options, Exceptions",
        lower: || (open("auto_correct", None).unwrap(), None),
        reopen: |w| run_command(w, "window.autoCorrectOptions", json!({})),
        first: &[],
        opener: "autocorrect.exceptions",
        upper: "autocorrect.exceptions.ok",
        close_upper: "autocorrect.exceptions.cancel",
        close_lower: "autocorrect.cancel",
    },
    Pair {
        what: "New Data Graphic, New Item",
        lower: || (open("data_graphic_edit", None).unwrap(), None),
        reopen: |w| run_command(w, "window.newDataGraphic", json!({})),
        first: &[],
        opener: "dgedit.new_item",
        upper: "dgitem.ok",
        close_upper: "dgitem.cancel",
        close_lower: "dgedit.cancel",
    },
    Pair {
        what: "Edit Item, Colors",
        lower: || (coloured_item(), None),
        reopen: reopen_coloured_item,
        first: &["dgitem.assign.0.fill"],
        opener: "palette.dgitem.0.fill.more",
        upper: "colors.ok",
        close_upper: "colors.cancel",
        close_lower: "dgitem.cancel",
    },
    Pair {
        what: "Edit Item, More Fields",
        lower: || (open("data_graphic_item", None).unwrap(), None),
        reopen: |w| run_command(w, "window.dataGraphicItem", json!({"name": "Graphic"})),
        first: &["dgitem.field"],
        opener: "dgitem.field.more",
        upper: "field.ok",
        close_upper: "field.cancel",
        close_lower: "dgitem.cancel",
    },
    Pair {
        what: "Theme Colors, Colors",
        lower: || (open("theme_colours", None).unwrap(), None),
        reopen: |w| run_command(w, "window.themeColors", json!({})),
        first: &["themecolors.accent1"],
        opener: "palette.themecolors.accent1.more",
        upper: "colors.ok",
        close_upper: "colors.cancel",
        close_lower: "themecolors.cancel",
    },
    Pair {
        what: "Page Setup, Spacing",
        lower: || (open("page_setup", Some("layout-and-routing")).unwrap(), None),
        reopen: |w| run_command(w, "window.pageSetup", json!({"tab": "Layout and Routing"})),
        first: &[],
        opener: "pagesetup.routing.spacing",
        upper: "routingspacing.ok",
        close_upper: "routingspacing.cancel",
        close_lower: "pagesetup.cancel",
    },
    Pair {
        what: "Hyperlinks, Sub-address",
        lower: || (open("hyperlinks", None).unwrap(), None),
        reopen: |w| run_command(w, "window.hyperlinks", json!({})),
        first: &[],
        opener: "links.sub_address.browse",
        upper: "link_target.ok",
        close_upper: "link_target.cancel",
        close_lower: "links.cancel",
    },
    Pair {
        what: "Layer Properties, New Layer",
        lower: || (open("layer_properties", None).unwrap(), None),
        reopen: |w| run_command(w, "window.layerProperties", json!({})),
        first: &[],
        opener: "layers.new",
        upper: "new_layer.ok",
        close_upper: "new_layer.cancel",
        close_lower: "layers.cancel",
    },
    Pair {
        what: "Refresh Data, Configure Refresh",
        lower: || {
            let (mut w, dir) = refresh_data_with_its_file();
            select_a_data_set(&mut w);
            (w, Some(dir))
        },
        reopen: |w| {
            run_command(w, "window.refreshData", json!({}));
            select_a_data_set(w);
        },
        first: &[],
        opener: "refreshdata.configure",
        upper: "configure.ok",
        close_upper: "configure.cancel",
        close_lower: "refreshdata.close",
    },
    Pair {
        what: "Configure Refresh, Change Data Source",
        lower: || (configure_open(), None),
        reopen: |w| run_command(w, "window.configureRefresh", json!({})),
        first: &[],
        opener: "configure.change_source",
        upper: "change_source.ok",
        close_upper: "change_source.cancel",
        close_lower: "configure.cancel",
    },
    Pair {
        what: "Add Shape Data Set, the name it asks for",
        lower: || (open("add_shape_data_set", None).unwrap(), None),
        reopen: |w| run_command(w, "window.addShapeDataSet", json!({})),
        first: &[],
        opener: "setadd.ok",
        upper: "setname.ok",
        close_upper: "setname.ok",
        close_lower: "setadd.cancel",
    },
    Pair {
        what: "Spelling, Options",
        lower: || {
            let mut w = proof_dialog::open(&["teh cat"]);
            run_command(&mut w, "window.spelling", json!({}));
            (w, None)
        },
        reopen: |w| run_command(w, "window.spelling", json!({})),
        first: &[],
        opener: "spelling.options",
        upper: "options.ok",
        close_upper: "options.cancel",
        close_lower: "spelling.cancel",
    },
    Pair {
        what: "Publish as PDF, Options",
        lower: || {
            let dir = TempDir::new("stack-pdf");
            let mut w = web_page_export::window_with(dir.file("plan.pdf"), None);
            web_page_export::start_export(&mut w);
            (w, Some(dir))
        },
        reopen: web_page_export::start_export,
        first: &[],
        opener: "publish.options",
        upper: "publishopts.ok",
        close_upper: "publishopts.cancel",
        close_lower: "publish.cancel",
    },
    Pair {
        what: "Picture options, Colors",
        lower: || {
            let dir = TempDir::new("stack-picture");
            let mut w = web_page_export::window_with(dir.file("plan.png"), None);
            web_page_export::start_export(&mut w);
            (w, Some(dir))
        },
        reopen: web_page_export::start_export,
        first: &[],
        opener: "picture.background",
        upper: "colors.ok",
        close_upper: "colors.cancel",
        close_lower: "picture.cancel",
    },
];

/// A dialog that opens another over itself.
struct Pair {
    what: &'static str,
    /// The window with the lower dialog open, and the folder it reads or writes in, when it has one.
    lower: fn() -> (Window, Option<TempDir>),
    /// Opens the lower dialog again after it was closed.
    reopen: fn(&mut Window),
    /// The controls pressed first, as a list the opener hangs from.
    first: &'static [&'static str],
    /// The control that opens the upper dialog.
    opener: &'static str,
    /// A control of the upper dialog.
    upper: &'static str,
    close_upper: &'static str,
    /// A control of the lower dialog that closes it.
    close_lower: &'static str,
}

/// How a person, a touchpad, a keyboard or an assistive program presses a button.
#[derive(Clone, Copy, Debug)]
enum Way {
    OnePass,
    TwoPasses,
    TabSpace,
    TabEnter,
    Accessibility,
}

/// Marks the first data set of the Refresh Data box, which Configure waits for.
fn select_a_data_set(w: &mut Window) {
    let row = elements_named(w, "refreshdata.row.").first().map(|(name, ..)| name.clone()).expect("a data set is listed");
    press(w, &row);
    w.rest();
}

fn reopen_options(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": "Proofing"}));
}

/// A window with a data graphic's Edit Item open on a colour by value item, whose rows have a colour each.
fn coloured_item() -> Window {
    let mut w = edit_window(ITEM_SIZE);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    let id = shape_ids(&w)[0];
    let fields: Value = json!([{"label": "Status", "name": "Status", "type": "string", "value": "On", "sort_key": "1"}]);
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": fields}));
    run_command(&mut w, "data_graphic.define", json!({"name": "Graphic", "items": []}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    reopen_coloured_item(&mut w);
    w
}

fn reopen_coloured_item(w: &mut Window) {
    run_command(w, "window.dataGraphicItem", json!({"name": "Graphic"}));
    press(w, "dgitem.type");
    press(w, "dgitem.type.color_by_value");
    w.rest();
}

fn centre(w: &Window, name: &str) -> Pos2 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center()
}

/// The layer on top at the control `name`.
fn top_at(w: &Window, name: &str) -> LayerId {
    let at = centre(w, name);
    w.ctx.memory(|m| m.layer_id_at(at)).unwrap_or_else(|| panic!("nothing is at {name}"))
}

/// Whether `upper` stands over `lower`.
fn stands_over(w: &Window, upper: LayerId, lower: LayerId) -> bool {
    let order: Vec<LayerId> = w.ctx.memory(|m| m.layer_ids().collect());
    order.iter().position(|layer| *layer == upper) > order.iter().position(|layer| *layer == lower)
}

/// The press and the release of the pointer on `name` in one pass: a tap on a touchpad, a slow frame, a program that sends both together.
fn press_in_one_pass(w: &mut Window, at: Pos2) {
    for _ in 0..3 {
        move_to(w, at);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.step();
    w.rest();
}

/// Opens the upper dialog of `pair` and says in `wrong` when the lower one is on top. → the upper one can be used.
fn open_over(pair: &Pair, w: &mut Window, when: &str, wrong: &mut Vec<String>) -> bool {
    let lower = top_at(w, pair.close_lower);
    for name in pair.first {
        press(w, name);
        w.rest();
    }
    let at = centre(w, pair.opener);
    press_in_one_pass(w, at);
    if w.state().element(pair.upper).is_none() {
        wrong.push(format!("{}, {when}: the upper dialog did not open", pair.what));
        return false;
    }
    let upper = top_at(w, pair.upper);
    let over = upper != lower && stands_over(w, upper, lower);
    if !over {
        wrong.push(format!("{}, {when}: the lower dialog is over the upper one", pair.what));
    }
    over
}

/// Opens the upper dialog, closes it, closes the lower one, opens that again and opens the upper one again.
fn twice(pair: &Pair, wrong: &mut Vec<String>) {
    let (mut w, _dir) = (pair.lower)();
    if !open_over(pair, &mut w, "the first time", wrong) {
        return;
    }
    press(&mut w, pair.close_upper);
    w.rest();
    press(&mut w, pair.close_lower);
    w.rest();
    if w.state().element(pair.close_lower).is_some() {
        wrong.push(format!("{}: the lower dialog did not close", pair.what));
        return;
    }
    (pair.reopen)(&mut w);
    w.rest();
    open_over(pair, &mut w, "after both were closed and the lower one was opened again", wrong);
}

#[test]
fn a_dialog_opened_from_a_dialog_stands_over_it_the_first_time_and_again() {
    let mut wrong = Vec::new();
    for pair in PAIRS {
        twice(pair, &mut wrong);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Tabs to the control `name`.
fn tab_to(w: &mut Window, name: &str) {
    let rect = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    for _ in 0..80 {
        key(w, Key::Tab, Modifiers::NONE);
        let focused = w.ctx.memory(|m| m.focused()).and_then(|id| w.ctx.read_response(id));
        if focused.is_some_and(|response| rect.contains(response.rect.center())) {
            return;
        }
    }
    panic!("Tab does not reach {name}");
}

fn open_by(w: &mut Window, way: Way) {
    let name = "options.proofing.autocorrect";
    match way {
        Way::OnePass => {
            let at = centre(w, name);
            press_in_one_pass(w, at);
        }
        Way::TwoPasses => press(w, name),
        Way::TabSpace => {
            tab_to(w, name);
            key(w, Key::Space, Modifiers::NONE);
        }
        Way::TabEnter => {
            tab_to(w, name);
            key(w, Key::Enter, Modifiers::NONE);
        }
        Way::Accessibility => {
            w.get_by_label("AutoCorrect Options...").click_accesskit();
            w.step();
        }
    }
    w.rest();
}

/// AutoCorrect Options over Options, opened by `way` the first time and after both were closed once, with what was wrong in `wrong`.
fn options_and_autocorrect(way: Way, wrong: &mut Vec<String>) {
    let mut w = open("options", Some("proofing")).unwrap();
    for when in ["the first time", "after AutoCorrect had been open"] {
        let options = top_at(&w, "options.cancel");
        open_by(&mut w, way);
        if w.state().element("autocorrect.ok").is_none() {
            wrong.push(format!("{way:?}, {when}: AutoCorrect did not open"));
            return;
        }
        let autocorrect = top_at(&w, "autocorrect.ok");
        if autocorrect == options || !stands_over(&w, autocorrect, options) {
            wrong.push(format!("{way:?}, {when}: Options is over AutoCorrect"));
            return;
        }
        press(&mut w, "autocorrect.cancel");
        press(&mut w, "options.cancel");
        w.rest();
        reopen_options(&mut w);
    }
}

#[test]
fn autocorrect_stands_over_options_by_every_way_of_pressing_its_button() {
    let mut wrong = Vec::new();
    for way in [Way::OnePass, Way::TwoPasses, Way::TabSpace, Way::TabEnter, Way::Accessibility] {
        options_and_autocorrect(way, &mut wrong);
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// AutoCorrect over Options, after it was open once before: the press and release of the button came in one pass, the worst case.
fn autocorrect_over_options_again() -> Window {
    let mut w = open("options", Some("proofing")).unwrap();
    open_by(&mut w, Way::OnePass);
    press(&mut w, "autocorrect.cancel");
    press(&mut w, "options.cancel");
    w.rest();
    reopen_options(&mut w);
    open_by(&mut w, Way::OnePass);
    assert!(w.state().element("autocorrect.ok").is_some(), "AutoCorrect did not open");
    w
}

#[test]
fn a_press_on_the_lower_dialog_does_not_lift_it_over_the_upper_one() {
    let mut w = autocorrect_over_options_again();
    let autocorrect = top_at(&w, "autocorrect.ok");
    let options = LayerId::new(Order::Foreground, Id::unique("options_dialog"));
    assert_eq!(top_at(&w, "options.cancel"), autocorrect, "Options' buttons are under the shade of AutoCorrect");
    let section = w.state().element("options.section.General").map_or_else(|| centre(&w, "options.page.General"), |e| e.rect.center());
    for at in [Pos2::new(5.0, 5.0), section] {
        press_in_one_pass(&mut w, at);
        assert!(w.state().element("autocorrect.ok").is_some(), "the press at {at:?} closed AutoCorrect");
        assert_eq!(top_at(&w, "autocorrect.ok"), autocorrect, "the press at {at:?}");
        assert!(stands_over(&w, autocorrect, options), "the press at {at:?}");
    }
    assert!(w.state().element("options.proofing.autocorrect").is_some(), "Options still shows its Proofing page");
}

#[test]
fn escape_and_enter_go_to_the_upper_dialog_alone() {
    for pressed in [Key::Escape, Key::Enter] {
        let mut w = autocorrect_over_options_again();
        key(&mut w, pressed, Modifiers::NONE);
        assert!(w.state().element("autocorrect.ok").is_none(), "{pressed:?} left AutoCorrect open");
        assert!(w.state().element("options.cancel").is_some(), "{pressed:?} closed Options too");
    }
}

/// About is made after the questions in a frame: a question that comes up while it is open stands over it all the same.
#[test]
fn a_question_that_comes_up_while_about_is_open_stands_over_it() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0}));
    run_command(&mut w, "app.about", json!({}));
    w.rest();
    let about = top_at(&w, "splash.panel");
    w.input_mut().viewports.entry(ViewportId::ROOT).or_default().events.push(ViewportEvent::Close);
    w.step();
    w.rest();
    assert!(w.state().prompt_open(), "the close asks about the changes");
    let question = top_at(&w, "prompt.cancel");
    assert!(question != about && stands_over(&w, question, about), "About is over the question");
    press(&mut w, "prompt.cancel");
    w.rest();
    assert!(!w.state().prompt_open(), "the question does not take the press");
}

fn visible_layers(w: &Window) -> Vec<LayerId> {
    w.ctx.memory(|m| m.areas().visible_layer_ids().into_iter().collect())
}

#[test]
fn a_menu_of_the_upper_dialog_is_over_it() {
    let mut w = autocorrect_over_options_again();
    let autocorrect = top_at(&w, "autocorrect.ok");
    let before = visible_layers(&w);
    press(&mut w, "autocorrect.language");
    w.rest();
    assert!(egui::Popup::is_any_open(&w.ctx), "the list of languages is open");
    let menus: Vec<LayerId> = visible_layers(&w).into_iter().filter(|layer| layer.order == Order::Foreground && !before.contains(layer)).collect();
    assert!(!menus.is_empty(), "no menu came up");
    for menu in menus {
        assert!(stands_over(&w, menu, autocorrect), "the menu is under its dialog");
        let at = w.ctx.memory(|m| m.area_rect(menu.id)).unwrap().center();
        assert_eq!(w.ctx.memory(|m| m.layer_id_at(at)), Some(menu), "the menu does not take the pointer");
    }
}

#[test]
fn the_help_pane_beside_two_dialogs_takes_the_pointer() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.help", json!({}));
    reopen_options(&mut w);
    open_by(&mut w, Way::OnePass);
    let autocorrect = top_at(&w, "autocorrect.ok");
    let pane = w.state().element("pane.help").expect("the Help pane").rect.center();
    let help = LayerId::new(Order::Foreground, Id::unique("help.over_dialog"));
    assert_eq!(w.ctx.memory(|m| m.layer_id_at(pane)), Some(help), "the Help pane does not take the pointer");
    assert!(stands_over(&w, help, autocorrect), "the Help pane is under a dialog");
}
