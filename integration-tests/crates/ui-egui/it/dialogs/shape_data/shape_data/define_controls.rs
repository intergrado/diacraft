//! The controls of the Define Shape Data dialog: what each type greys, the lists of formats, languages and calendars, and how it draws.

use super::*;

/// Whether the control `name` is drawn.
fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

/// Whether the control `name`, which must be drawn, is live and not greyed.
fn live(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Opens the dialog on the shape selected and adds a field of the type `kind`.
fn new_field(w: &mut Window, kind: &str) {
    run_command(w, "window.defineShapeData", json!({}));
    click_on(w, "data.new");
    if kind != "string" {
        choose_type(w, kind);
    }
}

/// Whether the entry `at` of the open List formats menu reads `words`.
fn entry_reads(w: &Window, at: usize, words: &str) -> bool {
    let entry = rect_of(w, &format!("data.format.{at}"));
    w.query_all_by_label(words).any(|node| entry.contains(node.rect().center()))
}

/// With Run in developer mode off (a new profile) the dialog has no Name box, no Sort key box, no Name or Sort Key column and no Move Up or
/// Move Down; with it on it has all of them, and the Name and Sort key of a new field are blank.
#[test]
fn name_sort_key_and_move_belong_to_developer_mode() {
    const ITS_OWN: [&str; 6] = ["data.name", "data.sort_key", "data.up", "data.down", "data.column.name", "data.column.sort_key"];
    let (mut w, _) = typed();
    run_command(&mut w, "window.defineShapeData", json!({}));
    for name in ITS_OWN {
        assert!(!drawn(&w, name), "{name} is drawn with developer mode off");
    }
    assert!(w.query_by_label("Prop.Owner").is_none(), "no name is shown for a field either");
    assert!(drawn(&w, "data.new") && drawn(&w, "data.delete"), "New and Delete stay");
    click_on(&mut w, "data.cancel");
    developer_mode(&mut w, true);
    run_command(&mut w, "window.defineShapeData", json!({}));
    for name in ITS_OWN {
        assert!(drawn(&w, name), "{name} is not drawn with developer mode on");
    }
    w.get_by_label("Prop.Owner");
    click_on(&mut w, "data.new");
    let new = define_state(&w)["fields"].as_array().unwrap().last().unwrap().clone();
    assert_eq!((new["name"].as_str(), new["sort_key"].as_str()), (Some(""), Some("")), "{new}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Every type shows Language, Calendar and List formats, and greys the ones that do not apply to it.
#[test]
fn each_type_greys_the_controls_that_do_not_apply_to_it() {
    let (mut w, _) = window_with_a_shape();
    new_field(&mut w, "string");
    // (type, Language, Calendar, List formats)
    for (kind, language, calendar, formats) in [
        ("string", true, false, true),
        ("number", false, false, true),
        ("currency", false, false, true),
        ("date", true, true, true),
        ("duration", false, false, true),
        ("boolean", false, false, false),
        ("fixed_list", true, false, false),
        ("variable_list", true, false, false),
    ] {
        choose_type(&mut w, kind);
        let is = (live(&w, "data.language"), live(&w, "data.calendar"), live(&w, "data.formats"));
        assert_eq!(is, (language, calendar, formats), "{kind}: Language, Calendar, List formats");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// A type the dialog does not know has a string's controls, and a string's formats.
#[test]
fn a_type_the_dialog_does_not_know_has_a_strings_controls() {
    let (mut w, _) = window_with_file_forms();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.0");
    assert_eq!((live(&w, "data.language"), live(&w, "data.calendar"), live(&w, "data.formats")), (true, false, true));
    click_on(&mut w, "data.formats");
    click_on(&mut w, "data.format.1");
    assert_eq!(define_state(&w)["fields"][0]["format"], "@+");
}

/// List formats of a date field lists seventeen examples; a pick puts the picture into the Format box, and the value is shown through it.
#[test]
fn list_formats_of_a_date_lists_seventeen_examples_and_a_pick_fills_the_format() {
    let (mut w, id) = window_with_a_shape();
    new_field(&mut w, "date");
    type_in_box(&mut w, "data.label", "Due");
    click_on(&mut w, "data.formats");
    for at in 0..17 {
        assert!(drawn(&w, &format!("data.format.{at}")), "entry {at} is not in the menu");
    }
    assert!(!drawn(&w, "data.format.17"), "seventeen entries and no more");
    for (at, words) in [(0, "10/3/1993"), (4, "1993-10-03"), (7, "Oct. 3, 93"), (16, "17:00:00")] {
        assert!(entry_reads(&w, at, words), "entry {at} reads {words}");
    }
    click_on(&mut w, "data.format.4");
    assert_eq!(define_state(&w)["fields"][0]["format"], "{{yyyy-MM-dd}}");
    assert!(!drawn(&w, "data.format.0"), "the pick closed the menu");
    type_in_box(&mut w, "data.value", "2026-03-04");
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Due")["shown"], "2026-03-04");
}

/// A number's examples are in the unit of the shape's page, and the dialog asks for them each time it opens.
#[test]
fn list_formats_of_a_number_has_examples_in_the_unit_of_the_page() {
    let (mut w, id) = window_with_a_shape();
    new_field(&mut w, "number");
    click_on(&mut w, "data.formats");
    assert!(entry_reads(&w, 3, "Whole number w/ units (3 in.)"), "a drawing in inches");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_on(&mut w, "data.cancel");
    run_command(&mut w, "page.units", json!({"units": "CM"}));
    new_field(&mut w, "number");
    type_in_box(&mut w, "data.label", "Size");
    click_on(&mut w, "data.formats");
    for (at, words) in [
        "General",
        "General units",
        "Whole number (3)",
        "Whole number w/ units (3 cm.)",
        "Floating pt (2.75)",
        "Floating pt w/ units (2.75 cm.)",
        "Fraction (2 3/4)",
        "Fraction w/ units (2 3/4 cm.)",
    ]
    .into_iter()
    .enumerate()
    {
        assert!(entry_reads(&w, at, words), "entry {at} reads {words}");
    }
    click_on(&mut w, "data.format.4");
    assert_eq!(define_state(&w)["fields"][0]["format"], "0.00");
    type_in_box(&mut w, "data.value", "3.14159");
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Size")["shown"], "3.14");
}

/// A new field of any type shows the drawing's language, and OK writes it; only a new date field holds `Calendar` 0.
#[test]
fn a_new_field_gets_the_drawings_language_whatever_its_type() {
    let (mut w, id) = window_with_a_shape();
    new_field(&mut w, "string");
    type_in_box(&mut w, "data.label", "Owner");
    assert_eq!(combo_text(&w, "Language").as_deref(), Some("English (United States)"));
    click_on(&mut w, "data.new");
    choose_type(&mut w, "number");
    type_in_box(&mut w, "data.label", "Qty");
    click_on(&mut w, "data.new");
    choose_type(&mut w, "date");
    type_in_box(&mut w, "data.label", "Due");
    click_on(&mut w, "data.ok");
    let owner = listed_field(&mut w, id, "Owner");
    assert_eq!((owner["lang_id"].as_str(), owner["calendar"].is_null()), (Some("en-US"), true), "a string holds no calendar: {owner}");
    let qty = listed_field(&mut w, id, "Qty");
    assert_eq!(qty["lang_id"], "en-US", "a number gets the drawing's language too: {qty}");
    assert!(qty["calendar"].is_null(), "a number holds no calendar: {qty}");
    let due = listed_field(&mut w, id, "Due");
    assert_eq!((due["lang_id"].as_str(), due["calendar"].as_u64()), (Some("en-US"), Some(0)), "a date holds calendar 0: {due}");
}

/// The language is the drawing's own (`DocLangID`).
#[test]
fn a_new_field_gets_the_language_of_a_drawing_that_is_not_english() {
    let (mut session, id) = session_with_a_shape();
    session
        .edit("a drawing in German", |d| {
            let sheet = std::sync::Arc::make_mut(&mut d.sheet);
            sheet.cells.insert("DocLangID".into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("de-DE")));
            Ok(())
        })
        .unwrap();
    let mut w = window_over(session, id);
    new_field(&mut w, "string");
    type_in_box(&mut w, "data.label", "Owner");
    assert_eq!(combo_text(&w, "Language").as_deref(), Some("German (Germany)"));
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Owner")["lang_id"], "de-DE");
}

/// The Language box is a list of every language by its English name, none left out, and a pick writes its tag.
#[test]
fn the_language_box_lists_every_language_and_a_pick_writes_its_tag() {
    let (mut w, id) = typed();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.0");
    click_on(&mut w, "data.language");
    let all = diacraft_doc::lang::known();
    let missing: Vec<&&str> = all.iter().filter(|tag| !drawn(&w, &format!("data.language.item.{tag}"))).collect();
    assert!(missing.is_empty(), "{} of {} not listed: {missing:?}", missing.len(), all.len());
    type_text(&mut w, "France");
    w.rest();
    click_on(&mut w, "data.language.item.fr-FR");
    assert_eq!(combo_text(&w, "Language").as_deref(), Some("French (France)"));
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Owner")["lang_id"], "fr-FR");
}

/// A number a file holds as a language is shown as its text and has an entry of its own, and it is kept unless another language is picked.
#[test]
fn a_language_the_list_does_not_hold_is_shown_as_its_text_and_kept() {
    let (mut w, id) = window_with_file_forms();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.1");
    assert_eq!(combo_text(&w, "Language").as_deref(), Some("1033"));
    click_on(&mut w, "data.language");
    assert!(drawn(&w, "data.language.item.1033"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    type_in_box(&mut w, "data.label", "Lang two");
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Lang")["lang_id"], "1033", "a box not changed sends nothing");
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.1");
    click_on(&mut w, "data.language");
    // The list is long: its find box brings the entry into view.
    type_text(&mut w, "de-DE");
    w.rest();
    click_on(&mut w, "data.language.item.de-DE");
    // The text the file held stays in the list, so it can be chosen again.
    click_on(&mut w, "data.language");
    assert!(drawn(&w, "data.language.item.1033"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Lang")["lang_id"], "de-DE");
}

/// A date field's Calendar list holds Gregorian alone, and the calendar the field holds when it is another, which OK keeps.
#[test]
fn the_calendar_list_is_gregorian_and_the_calendar_the_field_holds() {
    let (mut w, id) = window_with_file_forms();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.2");
    assert_eq!(combo_text(&w, "Calendar").as_deref(), Some("Gregorian"));
    click_on(&mut w, "data.calendar");
    assert!(drawn(&w, "data.calendar.0"));
    assert!(!drawn(&w, "data.calendar.1") && !drawn(&w, "data.calendar.4"), "Gregorian alone");
    key(&mut w, Key::Escape, Modifiers::NONE);
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Due")["calendar"], 0);
    run_command(&mut w, "shapedata.define", json!({"id": id, "fields": [{"row": "Odd"}, {"row": "Lang"}, {"row": "Due", "calendar": 4}]}));
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.2");
    assert_eq!(combo_text(&w, "Calendar").as_deref(), Some("Japanese Emperor"));
    type_in_box(&mut w, "data.label", "Due date");
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Due")["calendar"], 4, "no change keeps it");
    // Gregorian can be chosen, and the field's own calendar chosen again.
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "data.field.2");
    click_on(&mut w, "data.calendar");
    click_on(&mut w, "data.calendar.0");
    click_on(&mut w, "data.calendar");
    assert!(drawn(&w, "data.calendar.4"));
    click_on(&mut w, "data.calendar.4");
    click_on(&mut w, "data.calendar");
    click_on(&mut w, "data.calendar.0");
    click_on(&mut w, "data.ok");
    assert_eq!(listed_field(&mut w, id, "Due")["calendar"], 0);
}

/// The dialog's Help button opens the help topic of the dialog, which stays open.
#[test]
fn the_help_button_opens_the_dialogs_topic() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "window.defineShapeData", json!({}));
    click_on(&mut w, "dialog.help.define_shape_data");
    let help = w.state().window_state()["help"].clone();
    assert_eq!((help["open"].as_bool(), help["topic"].as_str()), (Some(true), Some("define-shape-data")), "{help}");
    assert!(!define_state(&w).is_null(), "the dialog stays open");
}

/// Writes the window's frame as `<name>.png` into the folder `SHAPEDATA_FRAMES` names, when it names one. Nothing is asserted on it.
fn look(w: &mut Window, textures: &crate::stencils::stencils::Textures, name: &str) {
    let Some(dir) = std::env::var_os("SHAPEDATA_FRAMES") else { return };
    w.advance(std::time::Duration::from_secs(1));
    w.rest();
    let frame = crate::stencils::stencils::paint(w, textures);
    crate::stencils::stencils::save_png(&std::path::PathBuf::from(dir).join(format!("{name}.png")), frame);
}

/// The dialog on a shape with a field of several types, in a wide and a narrow window, with developer mode off and on and with each of its lists open.
#[test]
fn the_define_dialog_draws_in_a_wide_and_a_narrow_window() {
    for (width, height, name) in [(1280.0, 900.0, "wide"), (640.0, 600.0, "narrow")] {
        let textures = crate::stencils::stencils::Textures::default();
        let session = diacraft_testkit::fixtures::landscape_session();
        let app = diacraft_ui_egui::DiacraftApp::new(session, None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [width, height], textures.clone());
        w.rest();
        run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
        let id = shape_ids(&w)[0];
        run_command(&mut w, "edit.select", json!({"ids": [id]}));
        define(
            &mut w,
            id,
            json!([
                {"label": "Owner", "name": "Owner", "type": "string", "prompt": "Who owns it", "value": "Ann Lee", "lang_id": "en-US"},
                {"label": "Quantity", "name": "Qty", "type": "number", "format": "0.00", "value": "12", "sort_key": "0002"},
                {"label": "Due", "name": "Due", "type": "date", "format": "{{yyyy-MM-dd}}", "value": "2026-03-04", "lang_id": "en-US"},
                {"label": "Pick", "name": "Pick", "type": "fixed_list", "format": "Red;Green;Blue"},
            ]),
        );
        run_command(&mut w, "window.defineShapeData", json!({}));
        look(&mut w, &textures, &format!("{name}-1-string"));
        click_on(&mut w, "data.field.1");
        look(&mut w, &textures, &format!("{name}-2-number-greyed"));
        click_on(&mut w, "data.formats");
        look(&mut w, &textures, &format!("{name}-3-number-formats"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "data.field.2");
        click_on(&mut w, "data.formats");
        look(&mut w, &textures, &format!("{name}-4-date-formats"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "data.language");
        look(&mut w, &textures, &format!("{name}-5-language-list"));
        key(&mut w, Key::Escape, Modifiers::NONE);
        click_on(&mut w, "data.cancel");
        developer_mode(&mut w, true);
        run_command(&mut w, "window.defineShapeData", json!({}));
        click_on(&mut w, "data.field.1");
        look(&mut w, &textures, &format!("{name}-6-developer-mode"));
        click_on(&mut w, "data.new");
        look(&mut w, &textures, &format!("{name}-7-developer-new-field"));
        click_on(&mut w, "data.cancel");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
