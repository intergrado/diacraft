//! Several drawings in one page of a browser: a page of its own takes Ctrl+W for the tab in front, a tab of the browser keeps it, the browser asks before the page is left while
//! any drawing has changes, a save it has not finished holds the tabs, dropped files open in tabs, and a drawing that does not fit leaves the others. The window is the whole
//! one of the browser: a page host and a file host of the tests' own stand in for the page.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::memfs::{self, Keep};
use diacraft_engine::memory::Budget;
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Browser, Delivered, DiacraftApp, DroppedFile, FileHost, PageHost, SaveRequest, Want, place};
use egui::os::OperatingSystem;
use egui::{Context, Key, Modifiers};
use serde_json::{Value, json};

use crate::drawings::opening::{drawings, titles};
use crate::drawings::strip::{beside, front, hover, new_view, show, windows_of};
use crate::edit::text::editing::{key, key_without_waiting};
use crate::files::fixture;
use crate::files::open::step_until;
use crate::files::saving::ctrl;
use crate::host::file_host::{Memory, Page as Files};
use crate::host::page_host::Page as WebPage;
use crate::support::{Rest, Window, click, fast_window, press, run_command};

/// What the person calls the drawing that is opened by [`with_plans`].
const PLANS: &str = "plans.vsdx";

/// Command on a Mac: what egui reports for it.
const COMMAND: Modifiers = Modifiers { mac_cmd: true, command: true, ..Modifiers::NONE };

/// The page's side of the files, as [`Files`] plays it, which also holds the files a test drops on the page and notes what the window lets go of.
#[derive(Default)]
struct Page {
    files: Arc<Files>,
    drops: Mutex<Vec<(String, Vec<u8>)>>,
    released: Mutex<Vec<String>>,
    forgotten: Mutex<Vec<String>>,
}

impl Page {
    /// One that hands a file over only when the test answers ([`Page::answer`]).
    fn delaying() -> Arc<Page> {
        let mut files = Files::new();
        Arc::get_mut(&mut files).unwrap().delay_delivery = true;
        Arc::new(Page { files, ..Page::default() })
    }

    fn drop_file(&self, name: &str, bytes: Vec<u8>) {
        self.drops.lock().unwrap().push((name.to_owned(), bytes));
    }

    /// The browser's answer to the oldest hand-over that waits.
    fn answer(&self, answer: Result<Delivered, String>) {
        let waiting: Sender<Result<Delivered, String>> = self.files.delivery_answers.lock().unwrap().pop_front().unwrap();
        waiting.send(answer).unwrap();
    }

    fn released(&self) -> Vec<String> {
        self.released.lock().unwrap().clone()
    }

    /// The files of closed drawings the window told the page to forget.
    fn forgotten(&self) -> Vec<String> {
        self.forgotten.lock().unwrap().clone()
    }
}

impl FileHost for Page {
    fn choose(&self, ctx: &Context, want: Want) -> Receiver<Option<PathBuf>> {
        self.files.choose(ctx, want)
    }

    fn names_saves(&self) -> bool {
        self.files.names_saves()
    }

    fn choose_save(&self, ctx: &Context, request: &SaveRequest) -> Receiver<Option<PathBuf>> {
        self.files.choose_save(ctx, request)
    }

    fn deliver(&self, ctx: &Context, path: &Path) -> Receiver<Result<Delivered, String>> {
        self.files.deliver(ctx, path)
    }

    fn give_up(&self, path: &Path) {
        self.files.give_up(path);
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        let drops = std::mem::take(&mut *self.drops.lock().unwrap());
        drops
            .into_iter()
            .map(|(name, bytes)| {
                let path = place(&name);
                memfs::put(&path, bytes, Keep::Once).unwrap();
                DroppedFile { path, at: None }
            })
            .collect()
    }

    fn refusals(&self) -> Vec<String> {
        self.files.refusals()
    }

    fn release(&self, path: &Path) {
        self.released.lock().unwrap().push(name_of(path));
        self.files.release(path);
    }

    fn forget_drawing(&self, path: &Path) {
        self.forgotten.lock().unwrap().push(name_of(path));
        self.release(path);
    }
}

fn name_of(path: &Path) -> String {
    path.file_name().unwrap().to_string_lossy().into_owned()
}

/// The window in a page, on a PC, with the page's side of the window and of the files. It starts on the untouched blank drawing the program makes itself, which an open
/// replaces.
fn browser_window(page: &Arc<WebPage>, files: &Arc<Page>) -> Window {
    let page: Arc<dyn PageHost> = page.clone();
    let files: Arc<dyn FileHost> = Arc::clone(files) as Arc<dyn FileHost>;
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let app = DiacraftApp::new(session, None).with_inline_pictures(bundled_drawer()).with_page_host(page).with_file_host(files);
    let mut w = fast_window(app, [1280.0, 900.0]);
    w.ctx.set_os(OperatingSystem::Nix);
    w.rest();
    w
}

/// A page in a window of its own, where the browser passes every key to it.
fn own_window() -> Arc<WebPage> {
    let page = WebPage::new(Browser::Chromium);
    page.set_own_window(true);
    page
}

/// Opens [`PLANS`] through the page's chooser, in the place of the start's drawing.
fn with_plans(w: &mut Window, files: &Page) {
    files.files.will_pick(PLANS, fixture::two_pages_vsdx());
    key_without_waiting(w, Key::O, ctrl());
    step_until(w, 30, "the open", |w| titles(w) == [PLANS]);
    w.rest();
}

fn change(w: &mut Window) {
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0}));
}

fn press_tab(w: &mut Window, view: u64) {
    let rect = w.state().element(&format!("view-tab.{view}")).unwrap_or_else(|| panic!("no tab {view}")).rect;
    click(w, rect.center());
    w.rest();
}

fn press_cross(w: &mut Window, view: u64) {
    let rect = w.state().element(&format!("view-tab.{view}.close")).unwrap_or_else(|| panic!("no cross of tab {view}")).rect;
    click(w, rect.center());
    w.rest();
}

/// Ctrl+W (Command+W on a Mac) closes the window in front and its drawing with its last window, as on the desktop. With one tab it closes the page's window.
#[test]
fn ctrl_w_closes_the_tab_in_front_and_the_window_with_the_last() {
    let _memory = Memory::on();
    let page = own_window();
    let mut w = browser_window(&page, &Arc::default());
    beside(&mut w);
    new_view(&mut w);
    assert_eq!(windows_of(&w).iter().map(Vec::len).collect::<Vec<_>>(), [1, 2], "three tabs");

    // Ctrl+Tab steps along the row.
    let (drawing, view) = front(&w);
    key(&mut w, Key::Tab, ctrl());
    assert_ne!(front(&w), (drawing, view), "Ctrl+Tab goes to the next tab");
    show(&mut w, view);

    key(&mut w, Key::W, ctrl());
    assert_eq!(
        (page.closes(), windows_of(&w).iter().map(Vec::len).collect::<Vec<_>>()),
        (0, vec![1, 1]),
        "the window in front, and the drawing stays"
    );
    change(&mut w);
    key(&mut w, Key::W, ctrl());
    assert!(w.state().prompt_open(), "a drawing with changes asks first");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!((page.closes(), titles(&w).len()), (0, 1), "the tab is gone and the page stays");

    key(&mut w, Key::W, ctrl());
    assert_eq!(page.closes(), 1, "with one tab the key closes the window of the page");

    // Command+W on a Mac.
    let page = own_window();
    let mut w = browser_window(&page, &Arc::default());
    w.ctx.set_os(OperatingSystem::Mac);
    w.rest();
    beside(&mut w);
    key(&mut w, Key::W, COMMAND);
    assert_eq!((page.closes(), titles(&w).len()), (0, 1));
    key(&mut w, Key::W, COMMAND);
    assert_eq!(page.closes(), 1);
}

/// In a tab of the browser the browser keeps Ctrl+W, and the tip of the cross of the tab in front says so; in a window of its own the tip shows the key.
#[test]
fn in_a_browser_tab_the_cross_says_who_has_the_key() {
    let _memory = Memory::on();
    let page = WebPage::new(Browser::Chromium);
    let mut w = browser_window(&page, &Arc::default());
    beside(&mut w);
    let (_, view) = front(&w);
    let painted = hover(&mut w, &format!("view-tab.{view}.close"));
    assert!(painted.iter().any(|text| text.contains("Ctrl+W belongs to the browser in a tab")), "{painted:?}");
    let behind = windows_of(&w)[0][0];
    let painted = hover(&mut w, &format!("view-tab.{behind}.close"));
    assert!(painted.iter().any(|text| text.starts_with("Close ")), "{painted:?}");
    assert!(!painted.iter().any(|text| text.contains("Ctrl+W")), "the key closes the tab in front, not this one: {painted:?}");

    page.set_own_window(true);
    w.rest();
    let painted = hover(&mut w, &format!("view-tab.{view}.close"));
    assert!(painted.iter().any(|text| text.starts_with("Close ") && text.ends_with("(Ctrl+W)")), "{painted:?}");
}

/// The browser asks before the page is left while any drawing has changes, one behind too, and stops asking when all are saved. Close Window asks about each drawing
/// before it asks the browser to close.
#[test]
fn the_page_is_guarded_for_a_hidden_drawing_and_free_when_all_are_saved() {
    let _memory = Memory::on();
    let page = own_window();
    let files = Arc::new(Page::default());
    let mut w = browser_window(&page, &files);
    change(&mut w);
    let first = front(&w).1;
    beside(&mut w);
    assert!(!w.state().is_dirty() && page.guard_on(), "the drawing behind has changes, so the browser asks");
    show(&mut w, first);
    key(&mut w, Key::S, ctrl());
    press(&mut w, "name_card.save");
    w.rest();
    assert!(!page.guard_on(), "both are saved");

    change(&mut w);
    let second = windows_of(&w)[1][0];
    show(&mut w, second);
    change(&mut w);
    run_command(&mut w, "app.closeWindow", json!({}));
    assert!(w.state().prompt_open(), "asks about the one in front");
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert!(w.state().prompt_open(), "and about the other");
    assert_eq!(page.closes(), 0);
    press(&mut w, "prompt.dont_save");
    w.rest();
    assert_eq!((page.closes(), page.guard_at_close()), (1, vec![false]));
}

/// While the browser takes a save no tab switches and no tab closes, and the words say which drawing it is saving.
#[test]
fn no_tab_switches_while_the_browser_takes_a_save() {
    let _memory = Memory::on();
    let page = own_window();
    let files = Page::delaying();
    let mut w = browser_window(&page, &files);
    with_plans(&mut w, &files);
    let plans = front(&w).1;
    new_view(&mut w);
    let second_window = front(&w).1;
    show(&mut w, plans);
    beside(&mut w);
    let other = front(&w).1;
    show(&mut w, plans);
    change(&mut w);
    key(&mut w, Key::S, ctrl());
    let words = format!("The browser is still saving {PLANS}. Wait for the save to finish, and then ask again.");
    let held = (windows_of(&w), front(&w));

    let says = |w: &mut Window, what: &str| {
        assert_eq!((windows_of(w), front(w)), held, "{what}");
        assert!(w.state().notice().is_some_and(|notice| notice.contains(&words)), "{what}: {:?}", w.state().notice());
        assert!(!w.state().prompt_open(), "{what}");
        // A command that does something takes the notice away, so that the next refusal is seen to say it anew.
        w.state_mut().execute("window.fullScreen", &json!({"on": false})).unwrap();
        assert!(w.state().notice().is_none(), "{what}");
    };
    press_tab(&mut w, other);
    says(&mut w, "the other drawing's tab");
    press_tab(&mut w, second_window);
    says(&mut w, "another window of the drawing");
    key(&mut w, Key::Tab, ctrl());
    says(&mut w, "Ctrl+Tab");
    press_cross(&mut w, other);
    says(&mut w, "the cross of another drawing");
    press_cross(&mut w, second_window);
    says(&mut w, "the cross of another window");
    press_cross(&mut w, plans);
    says(&mut w, "the cross of the drawing being saved");
    key(&mut w, Key::W, ctrl());
    says(&mut w, "Ctrl+W");
    let refused = w.state_mut().execute("window.closeDrawing", &json!({"discard": true})).unwrap_err().to_string();
    assert!(refused.contains(&words), "{refused}");

    files.answer(Ok(Delivered::Downloaded));
    w.rest();
    press_tab(&mut w, other);
    assert_eq!(front(&w).1, other, "with the save taken the tabs switch");
}

/// A save that the browser refuses leaves the drawing unsaved, also after a switch to another, and a close asks about it.
#[test]
fn a_refused_save_stays_unsaved() {
    let _memory = Memory::on();
    let page = own_window();
    let files = Page::delaying();
    let mut w = browser_window(&page, &files);
    with_plans(&mut w, &files);
    let plans = front(&w).1;
    beside(&mut w);
    let other = front(&w).1;
    show(&mut w, plans);
    change(&mut w);
    key(&mut w, Key::S, ctrl());
    files.answer(Err("the disk is full".to_owned()));
    w.rest();

    show(&mut w, other);
    assert_eq!(drawings(&w)[0], (PLANS.to_owned(), true), "the refused save is not a save");
    assert!(page.guard_on());
    press_cross(&mut w, plans);
    assert!(w.state().prompt_open(), "a close asks about it");
    assert_eq!(front(&w).1, plans, "on view");
    press(&mut w, "prompt.cancel");
    w.rest();
    assert_eq!(titles(&w).len(), 2);
    show(&mut w, other);
    run_command(&mut w, "app.closeWindow", json!({}));
    assert!(w.state().prompt_open(), "Close Window asks about it too");
    assert_eq!((front(&w).1, page.closes()), (plans, 0));
}

/// Files dropped on the page open in tabs in the order dropped, and the page lets go of each. A drawing that closes lets go of its file.
#[test]
fn three_dropped_drawings_open_in_three_tabs_and_their_files_are_let_go() {
    let _memory = Memory::on();
    let page = own_window();
    let files = Arc::new(Page::default());
    let mut w = browser_window(&page, &files);
    for name in ["a.vsdx", "b.vsdx", "c.vsdx"] {
        files.drop_file(name, fixture::two_pages_vsdx());
    }
    step_until(&mut w, 30, "the three drawings", |w| titles(w) == ["a.vsdx", "b.vsdx", "c.vsdx"]);
    w.rest();
    assert_eq!(memfs::entries(), 0, "the engine holds the bytes, the page nothing");
    assert_eq!(files.released(), ["a.vsdx", "b.vsdx", "c.vsdx"]);
    assert!(files.forgotten().is_empty(), "nothing is closed yet");

    let second = windows_of(&w)[1][0];
    press_cross(&mut w, second);
    assert_eq!(titles(&w), ["a.vsdx", "c.vsdx"]);
    assert_eq!(files.forgotten(), ["b.vsdx"], "the file of the drawing that closed, and of no other");

    // A drawing with no file has none to let go.
    key(&mut w, Key::N, ctrl());
    assert_eq!(titles(&w).len(), 3);
    let new = windows_of(&w).last().unwrap()[0];
    press_cross(&mut w, new);
    assert_eq!(files.forgotten(), ["b.vsdx"]);
}

/// A drawing that does not fit is refused in words, which with several open say that closing one makes room, and the drawings that were open stay as they were.
#[test]
fn a_drawing_past_the_budget_leaves_the_others() {
    let _memory = Memory::on();
    let page = own_window();
    let files = Arc::new(Page::default());
    let mut w = browser_window(&page, &files);
    with_plans(&mut w, &files);
    change(&mut w);
    beside(&mut w);
    let before: (Vec<(String, bool)>, Value) = (drawings(&w), w.state().window_state()["drawings"].clone());
    // The process holds all the memory a read may use, as a page whose drawings have taken it does (each test runs in a process of its own).
    let held = Budget::process().hold(1 << 40);
    files.drop_file("big.vsdx", fixture::two_pages_vsdx());
    step_until(&mut w, 30, "the refusal", |w| w.state().open_error().is_some());
    w.rest();
    let words = w.state().open_error().unwrap().to_owned();
    assert!(words.starts_with("There is not enough memory to open big.vsdx."), "{words}");
    assert!(words.ends_with("Closing a drawing makes room."), "{words}");
    assert_eq!((drawings(&w), w.state().window_state()["drawings"].clone()), before);
    assert_eq!(memfs::entries(), 0, "the page lets go of the file that was refused");
    drop(held);
    files.drop_file("big.vsdx", fixture::two_pages_vsdx());
    step_until(&mut w, 30, "the open", |w| titles(w).len() == 3);
}
