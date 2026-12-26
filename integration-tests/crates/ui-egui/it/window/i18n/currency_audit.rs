//! The names of currencies and the Currency list of the Column Settings dialog in another language:
//! the names the window's catalog gives, their order, the currency a new column gets, the find box,
//! and the bytes of the drawing, which are the same in every language.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::data_sets::{Column, ColumnType, Key as RowKey, NewDataSet};
use diacraft_i18n::{Catalogs, install};
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;
use egui::accesskit::Role;
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{key, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window, run_command};

/// The catalog of V11: three names, and no other row.
const CATALOG: &str = "currency\tEuro\tZeta-Euro\ncurrency\tYemeni Rial\tÄlfa\ncurrency\tSwiss Franc\talfb\n";

/// A drawing with the data set Parts, whose column `Qty` is a number, and a rectangle linked to its first row.
fn drawing() -> Session {
    let columns = vec![Column::new("Part", "_VisDM_Part").of_type(ColumnType::String), Column::new("Qty", "_VisDM_Qty").of_type(ColumnType::Number)];
    let rows = vec![vec![Some("Bolt".into()), Some("1.25".into())]];
    let parts = NewDataSet { name: "Parts".to_owned(), source: None, columns, rows, key: RowKey::RowOrder, time_refreshed: None };
    let mut s = diacraft_testkit::fixtures::landscape_session();
    // The time a file was saved is in it.
    s.pin_clock(Some(1_700_000_000));
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(parts).unwrap())).unwrap();
    let shape = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})).unwrap()["id"].clone();
    s.execute("data.link", &json!({"set": 1, "row": 1, "shapes": [shape]})).unwrap();
    s
}

/// A window on [`drawing`] in the language `code`, with the External Data window open.
fn window_in(code: &str) -> Window {
    if code != "en" {
        install(Catalogs::from_owned(code, CATALOG));
    }
    let mut w = fast_window(DiacraftApp::new(drawing(), None).with_inline_pictures(bundled_drawer()), [1280.0, 900.0]);
    w.rest();
    if code != "en" {
        run_command(&mut w, "window.displayLanguage", json!({"code": code}));
    }
    run_command(&mut w, "window.externalData", json!({"shown": true}));
    w
}

fn press_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// Types and Units open for the column `Qty`, with the type Currency chosen.
fn types_of_qty(w: &mut Window) {
    run_command(w, "window.columnSettings", json!({}));
    press_on(w, "columns.line.1");
    press_on(w, "columns.type");
    press_on(w, "types.type");
    press_on(w, "types.type.currency");
}

/// The Currency list open.
fn currency_list(w: &mut Window) {
    types_of_qty(w);
    press_on(w, "types.currency");
}

/// The codes of the entries of the open Currency list, top to bottom.
fn listed(w: &Window) -> Vec<String> {
    let mut entries: Vec<(f32, String)> = elements_named(w, "types.currency.")
        .into_iter()
        .filter_map(|(name, rect, _)| {
            let code = name.strip_prefix("types.currency.")?.to_owned();
            (code.len() == 3 && code.chars().all(|c| c.is_ascii_uppercase())).then_some((rect.top(), code))
        })
        .collect();
    entries.sort_by(|a, b| a.0.total_cmp(&b.0));
    entries.into_iter().map(|(_, code)| code).collect()
}

/// Puts `text` in the find box of the open Currency list, in place of what it holds.
fn find(w: &mut Window, text: &str) {
    press_on(w, "types.currency.filter");
    key(w, Key::A, ctrl());
    if text.is_empty() {
        key(w, Key::Delete, Modifiers::NONE);
    } else {
        type_text(w, text);
    }
}

fn types_state(w: &Window) -> Value {
    w.state().window_state()["externalData"]["columnSettings"]["typesAndUnits"].clone()
}

/// The currency the column `Qty` holds in the drawing.
fn currency_of_qty(w: &Window) -> String {
    let doc = w.state().session().document().expect("a drawing");
    let set = doc.data_sets.get(1).expect("the data set");
    set.columns_in_window()[1].currency.as_deref().unwrap_or_default().to_owned()
}

/// The names of the catalog are shown, English for the rest, in the order of the names: `Älfa` before `alfb` before `Austrian Schilling`, and `Zeta-Euro` near the end.
#[test]
fn a_catalog_names_the_currencies_and_the_list_is_in_the_order_of_the_names() {
    let mut w = window_in("de");
    currency_list(&mut w);
    let order = listed(&w);
    let at = |code: &str| order.iter().position(|c| c == code).unwrap_or_else(|| panic!("{code} is not listed: {order:?}"));
    assert_eq!(order.len(), 190);
    assert!(at("YER") < at("CHF") && at("CHF") < at("ATS"), "Älfa, alfb, Austrian Schilling: {:?}", &order[..8]);
    assert!(at("ZMK") < at("EUR") && at("EUR") < at("ZWD"), "Zeta-Euro stands between Zambian Kwacha and Zimbabwe Dollar");
    for name in ["Älfa", "alfb", "Zeta-Euro", "Austrian Schilling"] {
        w.get_by_label(name);
    }
    // The list is longer than its room: the find box brings the row on view.
    find(&mut w, "Zeta");
    press_on(&mut w, "types.currency.EUR");
    let shown = w.get_by_role_and_label(Role::ComboBox, "Currency").accesskit_node().value();
    assert_eq!(shown.as_deref(), Some("Zeta-Euro"), "the closed box names the currency chosen");
}

/// A new Currency column gets the first of the English list in every language, and the list opens with it in view.
#[test]
fn the_currency_chosen_at_first_is_the_first_of_the_english_list_in_every_language() {
    let mut w = window_in("de");
    types_of_qty(&mut w);
    assert_eq!(types_state(&w)["currency"], "Afghani");
    press_on(&mut w, "types.ok");
    press_on(&mut w, "columns.ok");
    assert_eq!(currency_of_qty(&w), "AFA");
}

/// The find box keeps the entries whose name, English name or code it matches: a part of a name in any place, or the start of a code; case and accents do not count.
#[test]
fn the_find_box_matches_the_name_the_english_name_and_the_start_of_the_code() {
    let mut w = window_in("de");
    currency_list(&mut w);
    for (typed, kept) in [("alfa", vec!["YER"]), ("yemeni", vec!["YER"]), ("eur", vec!["EUR"]), ("CHF", vec!["CHF"]), ("HF", vec![])] {
        find(&mut w, typed);
        assert_eq!(listed(&w), kept, "typed {typed:?}");
    }
}

/// In an English window: only the entries with `Pound` in their names, `gbp` gives British Pound Sterling, nothing found has the Language list's words, and Escape
/// closes the list and leaves the dialog open.
#[test]
fn the_find_box_of_an_english_window_narrows_the_list_and_escape_leaves_the_dialog() {
    let mut w = window_in("en");
    currency_list(&mut w);
    find(&mut w, "pound");
    let codes = listed(&w);
    assert!(!codes.is_empty() && codes.len() < 190, "{codes:?}");
    for code in &codes {
        assert!(["CYP", "EGP", "FKP", "GBP", "GIP", "LBP", "SHP", "SYP"].contains(&code.as_str()), "{code} is listed for pound");
    }
    assert!(codes.contains(&"GBP".to_owned()) && codes.contains(&"EGP".to_owned()), "{codes:?}");
    find(&mut w, "gbp");
    assert_eq!(listed(&w), ["GBP"]);
    find(&mut w, "zzz");
    assert!(listed(&w).is_empty());
    assert!(w.state().element("types.currency.nothing").is_some(), "nothing found says so");
    w.get_by_label("No matches");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().element("types.currency.filter").is_none(), "Escape closes the list");
    assert!(!types_state(&w).is_null(), "and leaves the dialog open");
}

/// Picking a currency sends its code, and the drawing has the same bytes whatever the language of the window.
#[test]
fn the_same_steps_in_two_languages_save_the_same_bytes() {
    let dir = TempDir::new("i18n-currency-bytes");
    let saved = |code: &str, file: &str| {
        let mut w = window_in(code);
        currency_list(&mut w);
        find(&mut w, "euro");
        press_on(&mut w, "types.currency.EUR");
        press_on(&mut w, "types.ok");
        press_on(&mut w, "columns.ok");
        assert_eq!(currency_of_qty(&w), "EUR", "{code}");
        let path = dir.file(file);
        run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
        std::fs::read(&path).unwrap()
    };
    let english = saved("en", "english.vsdx");
    let translated = saved("de", "translated.vsdx");
    assert!(english == translated, "{} and {} bytes differ", english.len(), translated.len());
}

/// The list is made anew when the window's language changes while the dialog is open.
#[test]
fn the_list_follows_the_language_of_the_window_while_the_dialog_is_open() {
    let mut w = window_in("en");
    install(Catalogs::from_owned("de", CATALOG));
    types_of_qty(&mut w);
    run_command(&mut w, "window.displayLanguage", json!({"code": "de"}));
    press_on(&mut w, "types.currency");
    w.get_by_label("Zeta-Euro");
}
