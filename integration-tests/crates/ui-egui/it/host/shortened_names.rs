//! What the window of a browser says when a file is not written under the name that was given: the card that asks for the name shows the name before the save, and the notice says it after.

use std::sync::Arc;

use diacraft_fonts::synth::SynthFont;
use diacraft_ui_egui::fonts::{font_definitions, strong_family};
use diacraft_ui_egui::{Delivered, FileHost, place};
use egui::{Event, FontData, FontFamily, Key};
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::dialogs::reports::shape_reports::{choose_csv, fixture_r, open_step};
use crate::edit::text::editing::{edit_window_with, key};
use crate::files::fixture;
use crate::files::saving::{ctrl, ctrl_shift};
use crate::host::file_host::{Memory, Page};
use crate::panes::effects_pane::type_in;
use crate::support::{Rest, Window, press, run_command};

const CUT: &str = "This name is too long for a file name. The file will be named:";
const REPLACED: &str = "A file name cannot hold some of these characters. The file will be named:";
const CARRIED: &str = "The name of the drawing's file was too long, so it was shortened. The file will be named:";

/// A window on a drawing whose files go through `page`.
fn window_with(page: &Arc<Page>) -> Window {
    let host: Arc<dyn FileHost> = Arc::clone(page) as Arc<dyn FileHost>;
    edit_window_with([1280.0, 900.0], |app| app.with_file_host(host))
}

/// Gives the window a face with the letters of these names that the bundled faces lack, behind its proportional faces, as the window takes one from the machine.
fn with_name_face(w: &mut Window) {
    let mut definitions = font_definitions();
    let face = SynthFont::new("Test Name Face").chars("\u{5d0}\u{1f600}", 600).build();
    definitions.font_data.insert("Test-Name".to_owned(), Arc::new(FontData::from_owned(face)));
    for family in [FontFamily::Proportional, strong_family()] {
        definitions.families.entry(family).or_default().push("Test-Name".to_owned());
    }
    w.ctx.set_fonts(definitions);
    w.step();
}

/// Puts `name` in the card's box in place of what stands there.
fn type_name(w: &mut Window, name: &str) {
    press(w, "name_card.name");
    key(w, Key::A, ctrl());
    w.input_mut().events.push(Event::Text(name.to_owned()));
    w.step();
    w.step();
}

/// Whether the card says `why` and, below it, the name `name`.
fn card_says(w: &Window, why: &str, name: &str) -> bool {
    w.state().element("name_card.written").is_some() && w.query_all_by_label(why).next().is_some() && w.query_all_by_label(name).next().is_some()
}

fn save(w: &mut Window) {
    press(w, "name_card.save");
    w.rest();
}

/// The name of the file a place keeps for `name`.
fn kept_as(name: &str) -> String {
    place(name).file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned()
}

#[test]
fn a_long_name_with_emoji_is_shown_as_it_will_be_written_and_the_save_goes_on_with_it() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    with_name_face(&mut w);
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, &"\u{1f600}".repeat(50));
    let written = format!("{}.diacraft", "\u{1f600}".repeat(37));
    assert!(card_says(&w, CUT, &written), "the card shows the name before the save");
    save(&mut w);
    assert_eq!(page.delivered_names(), [written.as_str()]);
    // The person saw the name, so the notice does not say it again.
    assert_eq!(w.state().notice(), Some(format!("Saved {written}. Your browser has downloaded the file.").as_str()));
}

#[test]
fn a_right_to_left_name_is_cut_between_letters_and_shown_with_its_type() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    with_name_face(&mut w);
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, &format!("{}.vsdx", "\u{5d0}".repeat(100)));
    let written = format!("{}.vsdx", "\u{5d0}".repeat(77));
    assert!(card_says(&w, CUT, &written), "the card shows the name before the save");
    save(&mut w);
    assert_eq!(page.delivered_names(), [written]);
}

#[test]
fn a_character_a_file_name_cannot_hold_is_shown_as_it_will_be_written() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, "q1/q2 plan");
    assert!(card_says(&w, REPLACED, "q1_q2 plan.diacraft"), "the card shows the name before the save");
    save(&mut w);
    assert_eq!(page.delivered_names(), ["q1_q2 plan.diacraft"]);
}

#[test]
fn a_name_that_is_written_as_it_was_typed_says_nothing() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    key(&mut w, Key::S, ctrl());
    assert!(w.state().element("name_card.written").is_none(), "the suggested name is written as it is");
    for typed in ["My plan", "  plan.vsdx  ", "plan.", ""] {
        type_name(&mut w, typed);
        assert!(w.state().element("name_card.written").is_none(), "{typed:?}");
    }
}

/// A name that the box once cut without a word, its type with it: the whole of it stays in the box, and the cut is in the name's stem.
#[test]
fn a_name_longer_than_the_box_s_old_limit_keeps_its_type() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, &format!("{}.vsdx", "x".repeat(300)));
    let written = format!("{}.vsdx", "x".repeat(155));
    assert!(card_says(&w, CUT, &written), "the card shows the name before the save");
    save(&mut w);
    assert_eq!(page.delivered_names(), [written]);
}

#[test]
fn a_long_title_is_shown_as_it_will_be_written_as_soon_as_the_card_opens() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    run_command(&mut w, "document.set_properties", json!({"title": "p".repeat(200)}));
    key(&mut w, Key::S, ctrl());
    let written = kept_as(&format!("{}.diacraft", "p".repeat(200)));
    assert!(card_says(&w, CUT, &written), "the card shows the name before the save");
    save(&mut w);
    assert_eq!(page.delivered_names(), [written]);
}

#[test]
fn a_drawing_opened_from_a_long_named_file_says_the_shortened_name_when_it_is_saved() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick(&format!("{}.vsdx", "é".repeat(100)), fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    key(&mut w, Key::O, ctrl());
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Renamed"}));
    key(&mut w, Key::S, ctrl());
    let written = format!("{}.vsdx", "é".repeat(77));
    assert_eq!(page.delivered_names(), [written.as_str()]);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains(&format!("The name was too long, so it was shortened to {written}.")), "{said}");
}

#[test]
fn a_file_written_where_the_person_chose_keeps_its_name_so_nothing_is_said_of_a_cut() {
    let _memory = Memory::on();
    let mut page = Page::default();
    page.delay_delivery = true;
    let page = Arc::new(page);
    page.will_pick(&format!("{}.vsdx", "é".repeat(100)), fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    key(&mut w, Key::O, ctrl());
    run_command(&mut w, "page.rename", json!({"id": 1, "name": "Renamed"}));
    key(&mut w, Key::S, ctrl());
    let answer = page.delivery_answers.lock().unwrap().pop_front().unwrap();
    answer.send(Ok(Delivered::Wrote)).unwrap();
    w.step();
    w.step();
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(said.contains("It was written to the file you chose."), "{said}");
    assert!(!said.contains("shortened"), "{said}");
}

/// The card of Save As offers the name of the file that was opened, which was cut when it was read: it says so before the save.
#[test]
fn the_card_of_a_drawing_whose_file_name_was_cut_says_so_before_the_save() {
    let _memory = Memory::on();
    let page = Page::new();
    page.will_pick(&format!("{}.vsdx", "é".repeat(100)), fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    key(&mut w, Key::O, ctrl());
    key(&mut w, Key::S, ctrl_shift());
    let written = format!("{}.vsdx", "é".repeat(77));
    assert!(card_says(&w, CARRIED, &written), "the card shows the name before the save");
    // A name of the person's own is another matter.
    type_name(&mut w, "mine.vsdx");
    assert!(w.state().element("name_card.written").is_none());
}

/// The suggested name is the whole name of the file, not the part of it that the window's title has room for.
#[test]
fn save_as_export_and_print_suggest_the_whole_name_of_a_long_named_file() {
    let _memory = Memory::on();
    let page = Page::new();
    let stem = format!("{}end", "A long plan name ".repeat(5));
    page.will_pick(&format!("{stem}.vsdx"), fixture::two_pages_vsdx());
    let mut w = window_with(&page);
    key(&mut w, Key::O, ctrl());
    key(&mut w, Key::S, ctrl_shift());
    assert!(w.state().element("name_card.written").is_none(), "nothing is cut");
    save(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    press(&mut w, "backstage.Export");
    w.rest();
    save(&mut w);
    crate::files::picture_export::accept_options(&mut w);
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    save(&mut w);
    assert_eq!(page.delivered_names(), [format!("{stem}.vsdx"), format!("{stem}.png"), format!("{stem}.pdf")]);
}

#[test]
fn the_run_report_step_of_a_browser_shows_the_name_its_file_will_have() {
    let _memory = Memory::on();
    let page = Page::new();
    let mut w = window_with(&page);
    fixture_r(&mut w);
    open_step(&mut w, "asset-report");
    choose_csv(&mut w);
    assert!(w.state().element("runreport.written").is_none(), "the suggested name is written as it is");
    type_in(&mut w, "runreport.path", "a/b");
    assert!(w.state().element("runreport.written").is_some(), "a folder is taken off");
    assert!(w.query_all_by_label(REPLACED).next().is_some() && w.query_all_by_label("b.csv").next().is_some());
    type_in(&mut w, "runreport.path", &"y".repeat(200));
    let written = format!("{}.csv", "y".repeat(156));
    assert!(w.query_all_by_label(CUT).next().is_some() && w.query_all_by_label(&written).next().is_some());
    press(&mut w, "runreport.ok");
    w.rest();
    assert_eq!(page.delivered_names(), [written]);
    let said = w.state().notice().unwrap_or_default().to_owned();
    assert!(!said.contains("shortened"), "the step said it before: {said}");
}

/// The card with the note in a small window: all of it is on the screen, and the note stands between the box and the kinds without lying over them.
#[test]
fn the_card_with_a_note_fits_a_small_window() {
    let _memory = Memory::on();
    let page = Page::new();
    let host: Arc<dyn FileHost> = Arc::clone(&page) as Arc<dyn FileHost>;
    let mut w = edit_window_with([640.0, 480.0], |app| app.with_file_host(host));
    with_name_face(&mut w);
    key(&mut w, Key::S, ctrl());
    type_name(&mut w, &"\u{1f600}".repeat(50));
    w.rest();
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 480.0));
    let rect = |name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is drawn")).rect;
    let (name_box, note, first_kind) = (rect("name_card.name"), rect("name_card.written"), rect("name_card.kind.diacraft"));
    for part in [name_box, note, first_kind, rect("name_card.save"), rect("name_card.cancel")] {
        assert!(screen.contains_rect(part), "{part:?} is on the screen");
    }
    assert!(note.top() >= name_box.bottom() && first_kind.top() >= note.bottom(), "{name_box:?} {note:?} {first_kind:?}");
    assert!(rect("name_card.save").top() >= first_kind.bottom());
}
