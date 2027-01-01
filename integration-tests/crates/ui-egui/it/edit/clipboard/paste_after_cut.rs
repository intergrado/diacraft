//! The first paste after a Cut in the window: to the old place, or to the middle of the view when nothing of the old place is in sight or the Cut made the page bigger.

use diacraft_engine::Session;
use diacraft_engine::draw::shape_frame;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape};
use egui::{Event, Key, Modifiers};
use serde_json::json;

use super::clipboard::{at_middle, centre_of, hit, page_step, three};
use crate::edit::text::editing::{edit_window, edit_window_on, frame_of, key, legacy_drop, shape_ids};
use crate::support::{Rest, TempDir, Window, call, controlled, press, run_command};

const CTRL: Modifiers = Modifiers::COMMAND;

/// A point of the page far from the rectangle at (3, 6) that [`three`] has selected.
const FAR: (f64, f64) = (8.0, 3.0);

const SMALL_AUTO_SIZE_PAGE: &str = r#"<Cell N="PageWidth" V="7.5"/><Cell N="PageHeight" V="6"/><Cell N="DrawingResizeType" V="1"/><Cell N="PageLeftMargin" V="0.25"/><Cell N="PageRightMargin" V="0.25"/><Cell N="PageTopMargin" V="0.25"/><Cell N="PageBottomMargin" V="0.25"/>"#;

const WHOLE_SHEET_PAGE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="DrawingResizeType" V="1"/><Cell N="PaperKind" V="1"/><Cell N="PrintPageOrientation" V="1"/><Cell N="PageLeftMargin" V="0"/><Cell N="PageRightMargin" V="0"/><Cell N="PageTopMargin" V="0"/><Cell N="PageBottomMargin" V="0"/>"#;

const TWO_SHEET_PAGE: &str = r#"<Cell N="PageWidth" V="17"/><Cell N="PageHeight" V="11"/><Cell N="DrawingResizeType" V="1"/><Cell N="PaperKind" V="1"/><Cell N="PrintPageOrientation" V="1"/><Cell N="PageLeftMargin" V="0"/><Cell N="PageRightMargin" V="0"/><Cell N="PageTopMargin" V="0"/><Cell N="PageBottomMargin" V="0"/>"#;

/// A way a person asks for Paste, and its name in a failure.
type Route = (&'static str, fn(&mut Window));

/// Zooms to 400 % and scrolls until the page point `to`, in paper inches, is in the middle of the drawing area.
pub(super) fn look_at(w: &mut Window, to: (f64, f64)) {
    run_command(w, "view.zoom", json!({"percent": 400}));
    let (view, _) = w.state().shown_view().expect("the page has a view");
    let scale = view.scale();
    run_command(w, "view.pan", json!({"dx": (view.center.0 - to.0) * scale, "dy": (to.1 - view.center.1) * scale}));
}

/// The middle of the drawing area, in paper inches of the page on view.
pub(super) fn middle(w: &Window) -> (f64, f64) {
    w.state().shown_view().expect("the page has a view").0.center
}

/// Whether any part of the box `(left, bottom, width, height)`, in paper inches, is in the drawing area.
pub(super) fn in_sight(w: &Window, (x, y, width, height): (f64, f64, f64, f64)) -> bool {
    let (view, room) = w.state().shown_view().expect("the page has a view");
    let (low, high) = view.visible(room);
    x <= high.0 && x + width >= low.0 && y <= high.1 && y + height >= low.1
}

/// The middle of the box of the last shape of the page at `index`.
pub(super) fn last_on_page(w: &Window, index: usize) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(index).unwrap();
    let f = shape_frame(doc, page.id, page.shapes.iter().next_back().expect("the page holds a shape").id).unwrap();
    (f.x + f.width / 2.0, f.y + f.height / 2.0)
}

pub(super) fn close(a: (f64, f64), b: (f64, f64)) -> bool {
    (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5
}

fn boxed(id: u32, (x, y): (f64, f64)) -> String {
    let cells = [("PinX", x), ("PinY", y), ("Width", 1.2), ("Height", 0.8), ("LocPinX", 0.6), ("LocPinY", 0.4)];
    shape(id, &cells.iter().map(|(name, value)| format!(r#"<Cell N="{name}" V="{value}"/>"#)).collect::<String>())
}

fn opened_page(dir: &TempDir, sheet: &str, pins: &[(f64, f64)], selected: &[u32]) -> Window {
    let boxes: String = pins.iter().zip(1..).map(|(pin, id)| boxed(id, *pin)).collect();
    let file = dir.file("page.vsdx");
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "Page-1").sheet(sheet).shapes(&boxes)).build();
    std::fs::write(&file, bytes).unwrap();
    let mut session = Session::isolated();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    w.state_mut().select(selected);
    w.rest();
    w
}

fn page_size(w: &Window) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let setup = diacraft_engine::draw::read_setup(doc, doc.pages.get(0).unwrap().id).unwrap();
    (setup.width, setup.height)
}

fn centre_view(w: &mut Window, percent: u32, at: (f64, f64)) {
    run_command(w, "view.zoom", json!({"percent": percent}));
    let (view, _) = w.state().shown_view().expect("the page has a view");
    let scale = view.scale();
    run_command(w, "view.pan", json!({"dx": (view.center.0 - at.0) * scale, "dy": (at.1 - view.center.1) * scale}));
}

/// The old place is scrolled out of sight: a paste by Ctrl+V, by the event a desktop sends for it, by the ribbon and by the ribbon's menu puts the middle of the
/// copy in the middle of the view, and the next paste steps on from there.
#[test]
fn a_paste_after_a_cut_goes_into_the_view_when_the_old_place_is_out_of_sight() {
    let routes: [Route; 4] = [
        ("Ctrl+V", |w| key(w, Key::V, CTRL)),
        ("the desktop's event", |w| {
            w.input_mut().events.push(Event::Paste("text".to_owned()));
            w.step();
            w.rest();
        }),
        ("the ribbon", |w| {
            press(w, "ribbon.Home.PasteMenu.main");
            w.rest();
        }),
        ("the ribbon's menu", |w| {
            hit(w, "ribbon.Home.PasteMenu.menu");
            hit(w, "menu.Paste");
        }),
    ];
    for (route, paste) in routes {
        let (mut w, ids) = three();
        let old = frame_of(&w, ids[0]);
        press(&mut w, "ribbon.Home.Cut");
        w.rest();
        look_at(&mut w, FAR);
        assert!(!in_sight(&w, old), "{route}: the old place is out of sight");
        let (x, y) = middle(&w);
        paste(&mut w);
        assert_eq!(shape_ids(&w).len(), 3, "{route}");
        let first = *shape_ids(&w).last().unwrap();
        assert_eq!(w.state().selection(), [first], "{route}");
        assert!(at_middle(&w, first, (x, y)), "{route}: {:?} is not {:?}", centre_of(&w, first), (x, y));
        let step = page_step(&w);
        paste(&mut w);
        let second = *shape_ids(&w).last().unwrap();
        assert!(at_middle(&w, second, (x + step, y - step)), "{route}: {:?}", centre_of(&w, second));
    }
}

/// A page with Auto Size on lost the sheet the shape stood on: the copy would come back on the sheet that is left, out of sight though
/// the old place is in view, so it goes into the view.
#[test]
fn a_paste_after_a_cut_that_shrank_the_page_goes_into_the_view() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "page.auto_size", json!({"on": true, "page": page}));
    // The shape that stays holds the first sheet. A far shape alone would leave that sheet empty, and the page would give it back and carry the drawing.
    legacy_drop(&mut w, "rectangle", 3.0, 3.0);
    let far = legacy_drop(&mut w, "rectangle", 14.0, 3.0);
    let width = |w: &Window| {
        let setup = diacraft_engine::draw::read_setup(w.state().session().document().unwrap(), page).unwrap();
        setup.drawing_width / setup.units_per_inch
    };
    assert!(width(&w) > 13.0, "the far shape has a second sheet");
    run_command(&mut w, "edit.select", json!({"ids": [far]}));
    look_at(&mut w, (14.0, 3.0));
    let old = frame_of(&w, far);
    press(&mut w, "ribbon.Home.Cut");
    w.rest();
    assert!(width(&w) < 13.0, "the page lost its second sheet");
    assert!(in_sight(&w, old), "the old place is in view");
    let (x, y) = middle(&w);
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, pasted, (x, y)), "{:?} is not {:?}", centre_of(&w, pasted), (x, y));
}

#[test]
fn a_paste_after_a_cut_goes_to_the_old_place_while_a_part_of_it_is_in_sight() {
    let (mut w, ids) = three();
    let (left, bottom, width, height) = frame_of(&w, ids[0]);
    press(&mut w, "ribbon.Home.Cut");
    w.rest();
    // The right edge of the old place stands 0.2 in inside the left edge of the drawing area.
    look_at(&mut w, FAR);
    let (view, room) = w.state().shown_view().unwrap();
    let (low, high) = view.visible(room);
    look_at(&mut w, (left + width - 0.2 + (high.0 - low.0) / 2.0, bottom + height / 2.0));
    assert!(in_sight(&w, (left, bottom, width, height)), "a part of the old place is in sight");
    assert!(!in_sight(&w, (left, bottom, width / 2.0, height)), "but not its left half");
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, pasted, (3.0, 6.0)), "{:?}", centre_of(&w, pasted));
}

#[test]
fn a_paste_after_a_copy_steps_from_the_original_though_it_is_out_of_sight() {
    let (mut w, ids) = three();
    let old = frame_of(&w, ids[0]);
    key(&mut w, Key::C, CTRL);
    look_at(&mut w, FAR);
    assert!(!in_sight(&w, old));
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    let step = page_step(&w);
    assert!(at_middle(&w, pasted, (3.0 + step, 6.0 - step)), "{:?}", centre_of(&w, pasted));
}

/// A program over the control channel gives its own place or none: with none the paste goes to the old place, in sight or not.
#[test]
fn a_program_s_paste_after_a_cut_goes_to_the_old_place_though_it_is_out_of_sight() {
    let (mut w, tx) = controlled();
    let program = |w: &mut Window, command: &str, params| {
        call(w, &tx, "engine.execute", json!({"command": command, "params": params})).unwrap();
    };
    program(&mut w, "file.new", json!({}));
    program(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 8.0}));
    program(&mut w, "edit.select", json!({"ids": [1]}));
    program(&mut w, "clipboard.cut", json!({}));
    w.rest();
    look_at(&mut w, (6.0, 2.0));
    assert!(!in_sight(&w, (1.0, 7.0, 2.0, 2.0)), "nothing of the old place, round (2, 8), is in sight");
    program(&mut w, "clipboard.paste", json!({}));
    assert!(close(last_on_page(&w, 0), (2.0, 8.0)), "{:?}", last_on_page(&w, 0));
}

#[test]
fn a_paste_after_a_cut_that_made_the_page_bigger_goes_into_the_view() {
    let dir = TempDir::new("paste-after-cut-bigger");
    let mut w = opened_page(&dir, SMALL_AUTO_SIZE_PAGE, &[(2.0, 3.0)], &[1]);
    centre_view(&mut w, 100, (3.75, 3.0));
    let old = frame_of(&w, 1);
    assert!(in_sight(&w, old), "the whole small page is in view");
    key(&mut w, Key::X, CTRL);
    assert!(close(page_size(&w), (8.5, 11.0)), "the Cut made the page whole sheets: {:?}", page_size(&w));
    assert!(in_sight(&w, old), "the old place is still in sight");
    let (x, y) = middle(&w);
    key(&mut w, Key::V, CTRL);
    let first = *shape_ids(&w).last().unwrap();
    assert_eq!(w.state().selection(), [first]);
    assert!(at_middle(&w, first, (x, y)), "the paste went to the middle of the view: {:?} is not {:?}", centre_of(&w, first), (x, y));
    let step = page_step(&w);
    key(&mut w, Key::V, CTRL);
    let second = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, second, (x + step, y - step)), "the next paste stepped on: {:?} is not {:?}", centre_of(&w, second), (x + step, y - step));
}

#[test]
fn a_paste_after_a_cut_on_a_page_of_whole_sheets_goes_to_the_old_place() {
    let dir = TempDir::new("paste-after-cut-whole-sheet");
    let mut w = opened_page(&dir, WHOLE_SHEET_PAGE, &[(2.0, 3.0)], &[1]);
    centre_view(&mut w, 50, (4.25, 5.5));
    let old = frame_of(&w, 1);
    assert!(in_sight(&w, old), "the old place is in view");
    key(&mut w, Key::X, CTRL);
    assert!(close(page_size(&w), (8.5, 11.0)), "the page did not change: {:?}", page_size(&w));
    let (x, y) = middle(&w);
    assert!(!close((x, y), (2.0, 3.0)), "the old place is not the middle of the view");
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, pasted, (2.0, 3.0)), "the paste went to the old place: {:?}", centre_of(&w, pasted));
}

#[test]
fn a_cut_undone_and_cut_again_on_the_small_page_goes_into_the_view_again() {
    let dir = TempDir::new("paste-after-cut-again");
    let mut w = opened_page(&dir, SMALL_AUTO_SIZE_PAGE, &[(2.0, 3.0)], &[1]);
    centre_view(&mut w, 100, (3.75, 3.0));
    key(&mut w, Key::X, CTRL);
    assert!(close(page_size(&w), (8.5, 11.0)), "the first Cut made whole sheets");
    key(&mut w, Key::Z, CTRL);
    assert!(close(page_size(&w), (7.5, 6.0)), "the Undo put the small page back: {:?}", page_size(&w));
    assert_eq!(shape_ids(&w), [1], "the shape came back");
    w.state_mut().select(&[1]);
    w.rest();
    key(&mut w, Key::X, CTRL);
    assert!(close(page_size(&w), (8.5, 11.0)), "the second Cut made whole sheets again");
    let (x, y) = middle(&w);
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, pasted, (x, y)), "the paste went to the middle of the view: {:?} is not {:?}", centre_of(&w, pasted), (x, y));
}

#[test]
fn a_paste_after_a_cut_that_made_a_page_of_two_sheets_smaller_goes_to_the_old_place() {
    let dir = TempDir::new("paste-after-cut-smaller");
    let mut w = opened_page(&dir, TWO_SHEET_PAGE, &[(3.0, 5.0), (12.0, 5.0)], &[2]);
    key(&mut w, Key::X, CTRL);
    assert!(close(page_size(&w), (8.5, 11.0)), "the emptied second sheet went: {:?}", page_size(&w));
    centre_view(&mut w, 50, (4.25, 5.5));
    assert!(in_sight(&w, (2.9, 4.6, 1.2, 0.8)), "the old place is in view");
    let (x, y) = middle(&w);
    assert!(!close((x, y), (3.5, 5.0)), "the old place is not the middle of the view");
    key(&mut w, Key::V, CTRL);
    let pasted = *shape_ids(&w).last().unwrap();
    assert!(at_middle(&w, pasted, (3.5, 5.0)), "the paste went to the old place: {:?}", centre_of(&w, pasted));
}
