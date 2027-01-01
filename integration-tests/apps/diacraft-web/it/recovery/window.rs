//! The page's window with its recovery copies in the browser's database: a visit that draws nothing leaves nothing, and what a visit left the next one offers.

use std::sync::Arc;
use std::time::Duration;

use diacraft_browser::page::{new_app, with_prefs_in_browser, with_recovery_in_browser};
use diacraft_browser::prefs::StorageHost;
use diacraft_browser::recovery_store::PageRecovery;
use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::clock::Clock;
use egui_kittest::Harness;
use serde_json::json;

use super::origin::Origin;
use super::tab::Tab;

/// A visit of the page: its window, after a few frames, its clock and its tab. The page ends when all are dropped.
struct Visit {
    window: Window,
    clock: Clock,
    store: Arc<PageRecovery>,
    _tab: Arc<Tab>,
}

type Window = Harness<'static, DiacraftApp>;

impl Visit {
    fn to(origin: &Arc<Origin>) -> Visit {
        let (tab, store) = Tab::of(origin);
        let clock = Clock::manual();
        let settings = Arc::new(StorageHost::new(origin.local.clone()));
        let app = with_recovery_in_browser(with_prefs_in_browser(new_app(), settings), store.clone()).with_clock(clock.clone());
        let window = Harness::builder().with_size([1280.0, 900.0]).build_eframe(move |_| app);
        let mut visit = Visit { window, clock, store, _tab: tab };
        visit.frames();
        visit
    }

    /// Draws a few frames: enough for an answer of the store and what follows from it.
    fn frames(&mut self) {
        for _ in 0..6 {
            self.window.step();
        }
    }

    /// Lets the time between two copies go by.
    fn pass_the_interval(&mut self) {
        self.clock.advance(Duration::from_secs(120));
        self.frames();
    }

    fn draw(&mut self) {
        self.run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
        self.frames();
    }

    #[track_caller]
    fn run(&mut self, command: &str, params: serde_json::Value) {
        self.window.state_mut().execute(command, &params).unwrap_or_else(|e| panic!("{command}: {e}"));
    }

    /// Presses the element `name` with the pointer.
    #[track_caller]
    fn press(&mut self, name: &str) {
        let at = self.window.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
        self.window.input_mut().events.push(egui::Event::PointerMoved(at));
        self.window.step();
        for pressed in [true, false] {
            let button = egui::PointerButton::Primary;
            self.window.input_mut().events.push(egui::Event::PointerButton { pos: at, button, pressed, modifiers: egui::Modifiers::NONE });
            self.window.step();
        }
        self.frames();
    }

    /// The copies the window offers, and whether the card with them is open.
    fn offered(&self) -> (u64, bool) {
        let state = self.window.state().window_state();
        (state["recovery"]["copies"].as_u64().unwrap(), state["recovery"]["card"].as_bool().unwrap())
    }

    fn shapes(&self) -> usize {
        self.window.state().session().document().unwrap().first_foreground_page().unwrap().shapes.len()
    }
}

/// The privacy page says so: who draws nothing leaves nothing behind, however long the page is open and however it ends.
#[test]
fn a_visit_that_draws_nothing_leaves_nothing_in_the_browser() {
    let origin = Origin::new();
    let mut visit = Visit::to(&origin);
    for _ in 0..3 {
        visit.pass_the_interval();
    }
    visit.store.leave(true);
    visit.frames();
    assert_eq!(visit.offered(), (0, false));
    assert!(origin.is_empty(), "{:?}", origin.local.names());
}

/// The whole way: a drawing with a change, a page that ends with no word, and the card in the next visit.
#[test]
fn a_drawing_that_was_not_saved_is_offered_and_opened() {
    let origin = Origin::new();
    let mut visit = Visit::to(&origin);
    visit.draw();
    assert_eq!(origin.keys(), Vec::<String>::new(), "no copy before its time");
    visit.pass_the_interval();
    assert_eq!(origin.keys().len(), 1);
    drop(visit);

    origin.pass(60_000.0);
    let mut visit = Visit::to(&origin);
    assert_eq!(visit.offered(), (1, true));
    visit.press("recovery.open.0");
    assert_eq!((visit.offered(), visit.shapes()), ((0, false), 1));
    assert_eq!(origin.keys().len(), 1, "the copy stays until the drawing is saved");
    let other = Visit::to(&origin);
    assert_eq!(other.offered(), (0, false), "another tab is not offered a drawing that is open");
}

/// A page that is hidden or left writes the change that no copy holds in that step, with no time gone by.
#[test]
fn a_page_that_is_left_writes_its_copy() {
    let origin = Origin::new();
    let mut visit = Visit::to(&origin);
    visit.draw();
    visit.store.leave(true);
    visit.window.step();
    assert_eq!(origin.keys().len(), 1);
}

#[test]
fn a_copy_that_is_discarded_is_gone_for_good() {
    let origin = Origin::new();
    let mut visit = Visit::to(&origin);
    visit.draw();
    visit.pass_the_interval();
    drop(visit);
    let mut visit = Visit::to(&origin);
    visit.press("recovery.discard.0");
    assert_eq!(origin.keys(), Vec::<String>::new());
    drop(visit);
    assert_eq!(Visit::to(&origin).offered(), (0, false));
}

/// The details of a copy that a later DiaCraft wrote have fields this one does not know: the copy is offered and opened all the same.
#[test]
fn a_copy_of_a_later_diacraft_is_offered_and_opened() {
    let origin = Origin::new();
    let mut visit = Visit::to(&origin);
    visit.draw();
    visit.pass_the_interval();
    drop(visit);
    let [id] = <[String; 1]>::try_from(origin.keys()).unwrap();
    let (info, length, written, bytes) = origin.copy(&id);
    let mut later: serde_json::Value = serde_json::from_str(&info).unwrap();
    later["title"] = json!("From tomorrow");
    later["pages"] = json!([{"name": "Page-1"}]);
    later["thumbnail"] = json!({"width": 64, "height": 48});
    origin.put(&id, &later.to_string(), &bytes, length, written);

    let mut visit = Visit::to(&origin);
    assert_eq!(visit.offered(), (1, true));
    visit.press("recovery.open.0");
    assert_eq!(visit.shapes(), 1);
    assert!(visit.window.state().display_name().contains("From tomorrow"), "{}", visit.window.state().display_name());
}
