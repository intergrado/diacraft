//! Recent Colors kept with the person's settings: a color picked from More Colors stands in the Fill, Line and Font Color menus of every drawing, and again after a new start.

use std::sync::Arc;

use diacraft_engine::formatting::Rgb;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use egui::{Key, Modifiers};

use crate::edit::text::editing::{edit_window_with, key, three_shapes, type_text};
use crate::support::{Rest, Window, click, elements_named};

const WIDE: [f32; 2] = [1280.0, 900.0];

fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// A window with the person's settings in `host`, three shapes with the last selected, and the notes the settings file gave.
fn window_on(host: &Arc<MemoryHost>) -> (Window, Vec<String>) {
    let (profile, report) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = edit_window_with(WIDE, |app| app.with_prefs(profile));
    three_shapes(&mut w);
    (w, report.notes)
}

/// A window with no settings, three shapes with the last selected.
fn bare_window() -> Window {
    let mut w = edit_window_with(WIDE, |app| app);
    three_shapes(&mut w);
    w
}

/// Picks `hex` in the Colors dialog from More Colors... of the Fill menu.
fn pick_fill_color(w: &mut Window, hex: &str) {
    hit(w, "ribbon.Home.FillColorGallery");
    hit(w, "palette.fill.more");
    hit(w, "colors.tab.custom");
    hit(w, "colors.hex");
    key(w, Key::A, Modifiers::COMMAND);
    type_text(w, hex);
    key(w, Key::Enter, Modifiers::NONE);
    hit(w, "colors.ok");
}

/// Opens the color menu of `button` and gives the names of its Recent Colors swatches.
fn recent_swatches(w: &mut Window, button: &str, palette: &str) -> Vec<String> {
    hit(w, button);
    let names = elements_named(w, &format!("palette.{palette}.recent.")).into_iter().map(|(name, ..)| name).collect();
    key(w, Key::Escape, Modifiers::NONE);
    names
}

/// A color picked in one window stands in the Fill, Line and Font Color menus of a second window made with the same settings.
#[test]
fn a_color_picked_in_one_window_stands_in_every_menu_of_a_second_window() {
    let host = Arc::new(MemoryHost::default());
    let (mut first, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    pick_fill_color(&mut first, "#336699");
    assert_eq!(first.state().recent_colours(), vec![Rgb(0x33, 0x66, 0x99)]);
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);

    let (mut second, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    for (button, palette) in
        [("ribbon.Home.FillColorGallery", "fill"), ("ribbon.Home.LineColorGallery", "line"), ("ribbon.Home.FontColorGallery.menu", "color")]
    {
        let names = recent_swatches(&mut second, button, palette);
        assert!(names.contains(&format!("palette.{palette}.recent.#336699")), "{palette}: {names:?}");
    }
    assert_eq!(second.state().recent_colours(), vec![Rgb(0x33, 0x66, 0x99)]);
    assert_eq!(second.state().ui_panics(), 0);
}

/// The settings file holds the Recent Colors newest first, once each and ten at most.
#[test]
fn the_settings_file_holds_recent_colors_newest_first_once_each_and_ten_at_most() {
    let host = Arc::new(MemoryHost::default());
    let (mut first, _) = window_on(&host);
    for n in 1..=12u8 {
        pick_fill_color(&mut first, &format!("#0000{n:02x}"));
    }
    pick_fill_color(&mut first, "#000005");
    first.state_mut().prefs_mut().unwrap().flush().unwrap();
    drop(first);

    let text = host.config_text().unwrap();
    let kept = ["#000005", "#00000c", "#00000b", "#00000a", "#000009", "#000008", "#000007", "#000006", "#000004", "#000003"];
    let line = format!("recent_colors = [{}]", kept.iter().map(|hex| format!("\"{hex}\"")).collect::<Vec<_>>().join(", "));
    assert!(text.contains(&line), "{line} in\n{text}");
    assert_eq!(text.matches("#000005").count(), 1, "once each: {text}");

    let (second, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    let want: Vec<Rgb> = kept.iter().map(|hex| Rgb::parse(hex).unwrap()).collect();
    assert_eq!(second.state().recent_colours(), want, "newest first, ten at most");
    assert_eq!(second.state().ui_panics(), 0);
}

/// A settings file with bad entries reads the ten first good colors, says so in a note, and still opens.
#[test]
fn a_settings_file_with_bad_recent_colors_reads_the_ten_first_good_ones_and_still_opens() {
    let host = Arc::new(MemoryHost::default());
    let mut entries = vec!["#ff0000".to_owned(), "red-ish".to_owned(), String::new(), "#ff0000".to_owned()];
    entries.extend((1..=12u8).map(|n| format!("#0000{n:02x}")));
    let quoted: Vec<String> = entries.iter().map(|entry| format!("{entry:?}")).collect();
    host.set_config(&format!("[interface]\nrecent_colors = [{}]\n", quoted.join(", ")));

    let (w, notes) = window_on(&host);
    let mut want = vec![Rgb(0xff, 0x00, 0x00)];
    want.extend((1..=9u8).map(|n| Rgb(0, 0, n)));
    assert_eq!(w.state().recent_colours(), want, "the ten first good ones");
    assert!(notes.iter().any(|n| n.contains("interface.recent_colors")), "{notes:?}");
    assert!(w.state().prefs().is_some() && w.state().session().document().is_some(), "the settings file and the drawing still open");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A settings file with no Recent Colors reads none.
#[test]
fn a_settings_file_with_no_recent_colors_reads_none() {
    let host = Arc::new(MemoryHost::default());
    host.set_config("[interface]\nrecent_count = 3\n");
    let (mut w, notes) = window_on(&host);
    assert!(notes.is_empty(), "{notes:?}");
    assert!(w.state().recent_colours().is_empty());
    assert!(recent_swatches(&mut w, "ribbon.Home.FillColorGallery", "fill").is_empty());
    assert_eq!(w.state().ui_panics(), 0);
}

/// A window without settings keeps its own list for its life.
#[test]
fn a_window_with_no_settings_keeps_its_recent_colors() {
    let mut w = bare_window();
    pick_fill_color(&mut w, "#336699");
    assert_eq!(w.state().recent_colours(), vec![Rgb(0x33, 0x66, 0x99)]);
    let names = recent_swatches(&mut w, "ribbon.Home.FillColorGallery", "fill");
    assert!(names.contains(&"palette.fill.recent.#336699".to_owned()), "{names:?}");
    w.state_mut().open_beside(diacraft_testkit::fixtures::landscape_session()).unwrap();
    w.rest();
    assert_eq!(w.state().recent_colours(), vec![Rgb(0x33, 0x66, 0x99)], "the other drawing's window offers it too");
    assert_eq!(w.state().ui_panics(), 0);
}
