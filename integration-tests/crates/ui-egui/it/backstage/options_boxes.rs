//! File, Options: the Color theme list on General, and Enable AutoConnect and the Freeform smoothing slider on Advanced
//! (General page). OK sends what was changed, Cancel and Escape change
//! nothing, the settings keep the three choices and the next start shows them. The colors follow the desktop while the choice is the system's.

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::Session;
use diacraft_engine::prefs::{Location, OpenOptions};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use eframe::App;
use egui::{Key, Modifiers, Theme, pos2};
use serde_json::{Value, json};

use crate::edit::text::editing::{at, edit_window, frame_of, hold, shape_ids};
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, button, click, fast_window_at_with, move_to, press, run_command, window};

/// A window of 1,280 by 900 points with no settings, drawn until it settles.
fn plain_window() -> Window {
    let mut w = window(DiacraftApp::new(Session::new(), None), [1280.0, 900.0]);
    w.rest();
    w
}

/// Opens File, Options on `tab`, or turns a dialog that is open to it.
fn open(w: &mut Window, tab: &str) {
    run_command(w, "window.options", json!({"tab": tab}));
}

/// Presses the control named `name` and lets the window settle.
fn choose(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// Clicks the Freeform slider of Options, Advanced at its Loose end, or at its Tight one.
fn slide(w: &mut Window, to_loose: bool) {
    let slider = w.state().element("options.freeformSmoothing").expect("the slider is drawn").rect;
    let x = if to_loose { slider.right() - 1.0 } else { slider.left() + 1.0 };
    click(w, pos2(x, slider.center().y));
    w.rest();
}

/// What the window shows of the three choices: the colors drawn, the program-wide AutoConnect and the Freeform smoothing from 0 to 10.
fn shown(w: &Window) -> (Value, Value, Value) {
    let state = w.state().window_state();
    (state["theme"].clone(), state["autoConnect"]["program"].clone(), state["freeformSmoothing"].clone())
}

/// What a window with nothing chosen shows: light, AutoConnect on, smoothing 5.
fn at_first() -> (Value, Value, Value) {
    (json!("light"), json!(true), json!(5.0))
}

/// Chooses Dark, turns Enable AutoConnect off and moves the slider to its Loose end, with the dialog left open on Advanced.
fn change_all_three(w: &mut Window) {
    open(w, "General");
    choose(w, "options.theme.dark");
    open(w, "Advanced");
    choose(w, "options.enableAutoConnect");
    slide(w, true);
}

/// A profile whose settings are in the folder `dir`, saved with no quiet period. Nothing of the real settings is read or written.
fn folder_profile(dir: &Path) -> Profile<WindowPrefs> {
    let options = OpenOptions::new(Location::Dir(dir.to_path_buf())).locale(LocaleSource::Fixed(None)).debounce(Duration::ZERO);
    let (profile, report) = Profile::<WindowPrefs>::open_with(options);
    assert!(!report.has_problems(), "{report:?}");
    profile
}

/// A press at the first point of the page, the pointer taken through the others, and a release at the last.
fn stroke(w: &mut Window, points: &[(f64, f64)]) {
    let spots: Vec<_> = points.iter().map(|p| at(w, p.0, p.1)).collect();
    for _ in 0..3 {
        move_to(w, spots[0]);
    }
    hold(w, Modifiers::NONE);
    button(w, spots[0], true);
    for spot in &spots[1..] {
        move_to(w, *spot);
    }
    if let Some(last) = spots.last() {
        button(w, *last, false);
    }
    w.rest();
}

/// A level line with a ripple of 0.08 in every 0.8 in, the ripple growing out of the line and going back into it, so that both ends are level.
fn ripple() -> Vec<(f64, f64)> {
    (0..=120_u32)
        .map(|i| {
            let along = f64::from(i) * 0.05;
            let size = ((along - 1.0).min(5.0 - along) / 0.8).clamp(0.0, 1.0);
            (2.0 + along, 4.0 + 0.08 * size * (along * std::f64::consts::TAU / 0.8).sin())
        })
        .collect()
}

/// The height of the curve a Freeform stroke makes of the ripple, with the slider of Options at its Loose end or at its Tight one.
fn height_of_a_stroke(to_loose: bool) -> f64 {
    let mut w = edit_window([1600.0, 900.0]);
    open(&mut w, "Advanced");
    slide(&mut w, to_loose);
    choose(&mut w, "options.ok");
    run_command(&mut w, "tool.freeform", json!({}));
    stroke(&mut w, &ripple());
    let id = shape_ids(&w)[0];
    frame_of(&w, id).3
}

/// The Color theme list is on General: nothing changes before OK, and after it the window is dark and says so.
#[test]
fn the_color_theme_of_general_takes_effect_at_ok() {
    let mut w = plain_window();
    open(&mut w, "General");
    choose(&mut w, "options.theme.dark");
    assert_eq!((w.ctx.theme(), shown(&w).0), (Theme::Light, json!("light")), "nothing before OK");
    choose(&mut w, "options.ok");
    assert_eq!((w.ctx.theme(), shown(&w).0), (Theme::Dark, json!("dark")));
    assert_eq!(w.state().window_state()["theme_choice"], json!("dark"));
    open(&mut w, "General");
    choose(&mut w, "options.theme.light");
    choose(&mut w, "options.ok");
    assert_eq!((w.ctx.theme(), shown(&w).0), (Theme::Light, json!("light")));
}

/// Enable AutoConnect off, then OK: the program-wide setting is off and the View tab's AutoConnect box is greyed out.
#[test]
fn enable_autoconnect_off_greys_the_view_tabs_box() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    assert!(w.state().element("ribbon.View.AutoConnect").unwrap().enabled);
    open(&mut w, "Advanced");
    choose(&mut w, "options.enableAutoConnect");
    assert_eq!(shown(&w).1, json!(true), "nothing before OK");
    choose(&mut w, "options.ok");
    assert_eq!(shown(&w).1, json!(false));
    assert!(!w.state().element("ribbon.View.AutoConnect").unwrap().enabled);
}

/// The slider runs from 0 to 10, and OK gives the window the step it stands on.
#[test]
fn the_slider_sets_the_freeform_smoothing() {
    let mut w = plain_window();
    for (to_loose, want) in [(false, 0.0), (true, 10.0)] {
        open(&mut w, "Advanced");
        slide(&mut w, to_loose);
        choose(&mut w, "options.ok");
        assert_eq!(shown(&w).2, json!(want));
    }
}

#[test]
fn cancel_and_escape_change_nothing() {
    let mut w = plain_window();
    change_all_three(&mut w);
    choose(&mut w, "options.cancel");
    assert_eq!((w.state().window_state()["options"].clone(), shown(&w)), (Value::Null, at_first()));
    change_all_three(&mut w);
    w.key_press(Key::Escape);
    w.rest();
    assert_eq!((w.state().window_state()["options"].clone(), shown(&w)), (Value::Null, at_first()));
}

/// OK sends a command only for what the dialog changed: a value a program set while the dialog was open is not put back to what the dialog opened with.
#[test]
fn ok_leaves_what_the_dialog_did_not_change() {
    let mut w = plain_window();
    open(&mut w, "General");
    run_command(&mut w, "window.theme", json!({"theme": "dark"}));
    run_command(&mut w, "window.enableAutoConnect", json!({"on": false}));
    run_command(&mut w, "window.freeformSmoothing", json!({"smoothing": 3.7}));
    choose(&mut w, "options.ok");
    // The state says the smoothing as a whole step: 4, where the dialog opened on 5.
    assert_eq!(shown(&w), (json!("dark"), json!(false), json!(4.0)));
}

/// What was chosen in the dialog is there at the next start, in its first frame.
#[test]
fn the_three_choices_are_there_at_the_next_start() {
    let dir = TempDir::new("options-choices");
    let start = || window(DiacraftApp::new(Session::new(), None).with_prefs(folder_profile(dir.path())), [1280.0, 900.0]);
    let mut first = start();
    first.rest();
    change_all_three(&mut first);
    choose(&mut first, "options.ok");
    first.state_mut().on_exit();
    drop(first);

    let second = start();
    // No rest: these are the frames the window drew while it started.
    assert_eq!(second.ctx.theme(), Theme::Dark);
    assert_eq!(second.state().window_state()["theme_choice"], json!("dark"));
    assert_eq!(shown(&second), (json!("dark"), json!(false), json!(10.0)));
}

/// A command keeps its value in the settings, as the dialog does.
#[test]
fn what_a_command_sets_is_kept_too() {
    let host = Arc::new(MemoryHost::default());
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(Session::new(), None).with_prefs(profile), [900.0, 600.0]);
    w.rest();
    run_command(&mut w, "window.theme", json!({"theme": "dark"}));
    run_command(&mut w, "window.enableAutoConnect", json!({"on": false}));
    run_command(&mut w, "window.freeformSmoothing", json!({"smoothing": 2}));
    w.state_mut().on_exit();
    let text = host.config_text().unwrap_or_default();
    for line in ["theme = \"dark\"", "enable_autoconnect = false", "freeform_smoothing = 2.0"] {
        assert!(text.contains(line), "{line} in\n{text}");
    }
}

/// A settings file with a word or a number the window cannot take reads the default and says so; a setting it does not hold reads the default and says nothing.
#[test]
fn a_settings_file_with_bad_choices_reads_the_defaults_and_says_so() {
    for smoothing in ["99", "-1", "nan", "inf"] {
        let host = Arc::new(MemoryHost::default());
        host.set_config(&format!("schema_version = 1\n\n[interface]\ntheme = \"blue\"\nfreeform_smoothing = {smoothing}\n"));
        let (profile, report) = Profile::<WindowPrefs>::open_host(host, LocaleSource::Fixed(None));
        let w = window(DiacraftApp::new(Session::new(), None).with_prefs(profile), [900.0, 600.0]);
        assert_eq!((shown(&w), w.state().window_state()["theme_choice"].clone()), (at_first(), json!("system")), "{smoothing}");
        for key in ["interface.theme", "interface.freeform_smoothing"] {
            assert_eq!(report.notes.iter().filter(|note| note.contains(key)).count(), 1, "{key} {smoothing}: {:?}", report.notes);
        }
        assert_eq!(report.notes.len(), 2, "{smoothing}: {:?}", report.notes);
    }
}

/// With the choice "Use system setting" the window follows the desktop's colors at once, and is light where none are told; with Light it does not follow them.
#[test]
fn the_system_choice_follows_the_desktops_colors() {
    let mut w = plain_window();
    for (system, want) in
        [(Some(Theme::Dark), Theme::Dark), (Some(Theme::Light), Theme::Light), (Some(Theme::Dark), Theme::Dark), (None, Theme::Light)]
    {
        w.input_mut().system_theme = system;
        w.step();
        assert_eq!(w.ctx.theme(), want, "{system:?}");
        w.rest();
        assert_eq!(shown(&w).0, json!(if want == Theme::Dark { "dark" } else { "light" }), "{system:?}");
    }
    run_command(&mut w, "window.theme", json!({"theme": "light"}));
    w.input_mut().system_theme = Some(Theme::Dark);
    w.step();
    w.rest();
    assert_eq!((w.ctx.theme(), shown(&w).0), (Theme::Light, json!("light")));
    run_command(&mut w, "window.theme", json!({"theme": "system"}));
    assert_eq!((w.ctx.theme(), shown(&w).0), (Theme::Dark, json!("dark")));
}

#[test]
fn a_freeform_stroke_is_smoothed_by_the_slider() {
    let (tight, loose) = (height_of_a_stroke(false), height_of_a_stroke(true));
    assert!(tight > 0.08, "the tight curve follows the ripple: {tight}");
    assert!(loose < tight * 0.6, "the loose curve takes much of the ripple out: {loose} against {tight}");
}

/// Both pages in both looks, wide and narrow. The slider's number is inside the dialog, and at 480 by 360 the last rows are reached by scrolling. With `OPTIONS_BOXES_SHOTS` set to
/// a folder the frames are painted there for a person to look at.
#[test]
fn the_pages_with_the_new_boxes_can_be_looked_at_in_both_looks() {
    let shots = std::env::var_os("OPTIONS_BOXES_SHOTS").map(std::path::PathBuf::from);
    for size in [[1600.0_f32, 900.0], [480.0, 360.0]] {
        for theme in ["light", "dark"] {
            for tab in ["General", "Advanced"] {
                let textures = Textures::default();
                let mut w = fast_window_at_with(DiacraftApp::new(Session::new(), None), size, 1.0, textures.clone());
                w.rest();
                run_command(&mut w, "window.theme", json!({"theme": theme}));
                open(&mut w, tab);
                let ok = w.state().element("options.ok").expect("the dialog has OK").rect;
                let last = if tab == "General" { "options.note" } else { "options.developerMode" };
                let last = w.state().element(last).expect("the page has its last row").rect;
                assert_eq!(last.top() >= ok.top(), size[1] < 400.0, "{size:?} {theme} {tab}: whether the page scrolls");
                if tab == "Advanced" {
                    let number = w.state().element("options.freeformSmoothing.value").expect("the number is drawn").rect;
                    assert!(number.width() > 4.0 && number.right() <= size[0], "{size:?} {theme}: {number:?}");
                }
                if let Some(dir) = &shots {
                    std::fs::create_dir_all(dir).unwrap();
                    save_png(&dir.join(format!("options-{}-{theme}-{}.png", tab.to_lowercase(), size[0])), paint(&w, &textures));
                }
                assert_eq!(w.state().ui_panics(), 0);
            }
        }
    }
}
