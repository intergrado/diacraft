//! The first moments of a visit in the browser, before the page has the list of the built-in stencils' shapes (`stencil-masters`).
//!
//! The window asks for it once it has drawn, whether or not a person needs it yet. Until it is here a search says that it goes on, and a file, a paste and a shape of
//! another stencil wait for it; where it cannot be had, each says why and the built-in stencils work on. The hosts are the tests' own and answer when a test says.
//! What a test opens or pastes is made while the program still has every row; each test has a process of its own.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::memfs::{self, Keep};
use diacraft_engine::stencil::store::rows;
use diacraft_engine::test_support::first_rows;
use diacraft_engine::{EngineError, Session};
use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{Asset, AssetHost, Bytes, Delivered, DiacraftApp, DroppedFile, Fetch, FileHost, Want, place};
use egui::Context;
use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::edit::clipboard::clipboard_shapes::{Host, Shared, settle};
use crate::host::assets::Fake as Assets;
use crate::host::stencil_fetch::{Fake as Stencils, file, has_tile, in_the_browser, shapes_on_page};
use crate::stencils::shape_search::{headings, state};
use crate::stencils::stencil_wait::{Files, Folder, Memory, card_says, frames};
use crate::support::{Rest, Window, press, run_command, window};

const SEARCHING: &str = "Searching the other stencils…";
const FAILED: &str = "The list of shapes could not be loaded. Check the connection and try again, or reload the page.";
/// A shape of a stencil whose rows are fetched.
const ARROW: &str = "arrows.simple";

/// The page's side of the assets, which notes in which frame the rows were first asked for.
#[derive(Default)]
struct Framed(Mutex<Option<u64>>);

/// The page's side of the files where a person has chosen one, and what was let go.
struct Chosen {
    file: PathBuf,
    released: Mutex<Vec<PathBuf>>,
}

impl AssetHost for Framed {
    fn want(&self, ctx: &Context, asset: Asset) {
        if asset == Asset::StencilMasters {
            self.0.lock().unwrap().get_or_insert_with(|| ctx.cumulative_frame_nr());
        }
    }

    fn state(&self, _asset: Asset) -> Fetch {
        Fetch::Waiting
    }
}

impl FileHost for Chosen {
    fn choose(&self, _ctx: &Context, _want: Want) -> Receiver<Option<PathBuf>> {
        let (answer, chosen) = channel();
        answer.send(Some(self.file.clone())).unwrap();
        chosen
    }

    fn deliver(&self, _ctx: &Context, _path: &Path) -> Receiver<Result<Delivered, String>> {
        channel().1
    }

    fn dropped(&self) -> Vec<DroppedFile> {
        Vec::new()
    }

    fn refusals(&self) -> Vec<String> {
        Vec::new()
    }

    fn release(&self, path: &Path) {
        self.released.lock().unwrap().push(path.to_path_buf());
        memfs::remove(path);
    }
}

/// The file of the rows, as the page hands it over.
pub(crate) fn the_rows() -> Fetch {
    Fetch::Ready(Bytes::Shared(Arc::from(first_rows::file())))
}

fn blank() -> Session {
    let mut session = Session::new();
    session.execute("file.new", &json!({ "units": "us" })).unwrap();
    session
}

/// A drawing with one shape of a stencil whose rows are fetched.
fn with_an_arrow() -> Session {
    let mut session = blank();
    session.execute("shape.drop", &json!({ "master": ARROW, "page": 1, "x": 3.0, "y": 4.0 })).unwrap();
    session
}

/// [`with_an_arrow`] as a file.
fn file_with_an_arrow() -> Vec<u8> {
    let folder = Folder::new("rows");
    let path = folder.path("arrow.diacraft");
    with_an_arrow().execute("file.save_as", &json!({ "path": path })).unwrap();
    std::fs::read(path).unwrap()
}

/// The browser's window over a blank drawing, before the page has handed over anything, with the page's two hosts and what `build` adds.
fn first_moment(build: impl FnOnce(DiacraftApp) -> DiacraftApp) -> (Window, Arc<Assets>, Arc<Stencils>) {
    first_rows::come_alone();
    let (assets, stencils) = (Arc::new(Assets::default()), Arc::new(Stencils::default()));
    let app = DiacraftApp::new(blank(), None).with_asset_host(assets.clone()).with_stencil_host(stencils.clone());
    let mut w = window(build(app), [1280.0, 800.0]);
    w.rest();
    assert!(!rows::are_here());
    (w, assets, stencils)
}

/// The names of the drawing's masters.
fn masters(w: &Window) -> Vec<String> {
    w.state().session().document().unwrap().masters.iter().map(|master| master.name.as_deref().unwrap_or_default().to_owned()).collect()
}

/// Drops the arrow at `x` inches, with its stencil's file here.
fn drop_arrow(w: &mut Window, stencils: &Stencils, x: f64) {
    stencils.answer("arrows", file("arrows"));
    let _ = w.state_mut().execute("shape.drop", &json!({ "master": ARROW, "page": 1, "x": x, "y": 4.0 }));
    frames(w, 4);
    w.rest();
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ the fetch

/// The rows are asked for after the first frame, and nobody has to need them.
#[test]
fn the_rows_are_asked_for_once_the_window_has_drawn() {
    in_the_browser(|| {
        first_rows::come_alone();
        let assets = Arc::new(Framed::default());
        let mut w = window(DiacraftApp::new(blank(), None).with_asset_host(assets.clone()), [1280.0, 800.0]);
        w.rest();
        let first = assets.0.lock().unwrap().expect("asked for");
        assert!(first >= 1, "not in the first frame: {first}");
    });
}

/// They are handed to the engine once and let go, and are not asked for again. A program that has them asks for none.
#[test]
fn the_rows_are_taken_once_and_let_go() {
    in_the_browser(|| {
        let desktop = Arc::new(Assets::default());
        let mut whole = window(DiacraftApp::new(blank(), None).with_asset_host(desktop.clone()), [1280.0, 800.0]);
        whole.rest();
        assert_eq!(desktop.wanted(Asset::StencilMasters), 0, "a program with every row");
        let (mut w, assets, _) = first_moment(|app| app);
        assert!(assets.wanted(Asset::StencilMasters) > 0);
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 2);
        w.rest();
        assert!(rows::are_here());
        assert_eq!(assets.taken(Asset::StencilMasters), 1);
        let asked = assets.wanted(Asset::StencilMasters);
        frames(&mut w, 5);
        assert_eq!(assets.wanted(Asset::StencilMasters), asked);
        assert_eq!(w.state().ui_panics(), 0);
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ a search

/// A search in the first second shows what is here and that it goes on; when the rows have come it is made again by itself. The words a person types meanwhile stay.
#[test]
fn a_search_in_the_first_second_goes_on_when_the_rows_come() {
    in_the_browser(|| {
        let (mut w, assets, _) = first_moment(|app| app);
        run_command(&mut w, "shapes.search", json!({ "text": "rectangle" }));
        w.get_by_label(SEARCHING);
        assert!(has_tile(&w), "what is here is shown");
        let before = headings(&w);
        assert!(!before.is_empty() && state(&w)["shapeSearch"]["complete"] == json!(false), "{before:?}");
        run_command(&mut w, "shapes.search", json!({ "text": "server" }));
        w.get_by_label(SEARCHING);
        assert!(w.query_by_label("No matches").is_none(), "nobody knows that yet");
        w.state_mut().execute("window.shapeFilter", &json!({ "query": "serverx" })).unwrap();
        w.rest();
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 2);
        w.rest();
        assert!(w.query_by_label(SEARCHING).is_none());
        assert!(!headings(&w).is_empty(), "the other stencils' shapes are there");
        let search = state(&w)["shapeSearch"].clone();
        assert_eq!((&search["text"], &search["complete"]), (&json!("server"), &json!(true)));
        assert_eq!(state(&w)["shapeFilter"], json!("serverx"), "the box keeps what was typed");
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// Rows that cannot be fetched: More Shapes and the built-in stencils work, a search says why it is short, and Try Again gets the rest.
#[test]
fn a_fetch_that_fails_leaves_the_window_working_and_a_search_says_why_it_is_short() {
    in_the_browser(|| {
        let (mut w, assets, _) = first_moment(|app| app);
        assets.answer(Asset::StencilMasters, Fetch::Failed("the server answered 404".to_owned()));
        frames(&mut w, 2);
        w.rest();
        let asked = assets.wanted(Asset::StencilMasters);
        frames(&mut w, 5);
        assert_eq!(assets.wanted(Asset::StencilMasters), asked, "not asked for again by itself");
        assert_eq!(assets.taken(Asset::StencilMasters), 1, "the page forgets the failure");
        assert!(has_tile(&w));
        run_command(&mut w, "shape.drop", json!({ "master": "rectangle", "page": 1, "x": 3.0, "y": 4.0 }));
        assert_eq!(shapes_on_page(&w), 1);
        run_command(&mut w, "stencil.open", json!({ "id": "arrows" }));
        assert!(w.state_mut().show_stencil("arrows"), "More Shapes lists and opens it");
        w.rest();
        w.get_by_label(FAILED);
        run_command(&mut w, "shapes.search", json!({ "text": "arrow" }));
        w.get_by_label(FAILED);
        assert!(w.query_by_label(SEARCHING).is_none());
        assets.answer(Asset::StencilMasters, Fetch::Waiting);
        press(&mut w, "shapes.tryAgain");
        w.rest();
        assert!(assets.wanted(Asset::StencilMasters) > asked, "asked for once more");
        w.get_by_label(SEARCHING);
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 2);
        w.rest();
        assert!(rows::are_here() && w.query_by_label(FAILED).is_none());
        assert!(headings(&w).iter().any(|name| name == "Arrow Shapes"), "{:?}", headings(&w));
        assert_eq!(w.state().ui_panics(), 0);
    });
}

// ------------------------------------------------------------------------------------------------------------------------------------------------ what waits

/// A shape of another stencil is dropped once the rows and then its stencil's file have come.
#[test]
fn a_drop_by_id_waits_for_the_rows_and_then_for_the_file() {
    in_the_browser(|| {
        let (mut w, assets, stencils) = first_moment(|app| app);
        let error = w.state_mut().execute("shape.drop", &json!({ "master": ARROW, "page": 1, "x": 3.0, "y": 4.0 })).unwrap_err();
        assert!(matches!(&error, EngineError::NotLoaded { stencil, .. } if stencil == rows::ID), "{error:?}");
        frames(&mut w, 2);
        assert_eq!(w.state().notice(), Some("Loading the list of shapes…"));
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 3);
        assert_eq!((w.state().notice(), stencils.wanted("arrows")), (Some("Loading Arrow Shapes…"), 1));
        stencils.answer("arrows", file("arrows"));
        frames(&mut w, 3);
        w.rest();
        assert_eq!((shapes_on_page(&w), masters(&w).len()), (1, 1));
    });
}

/// A file opened in the first second is kept behind the card and read when the rows have come. Its shape is then the built-in stencil's: the same shape dropped again uses
/// its master, as in a drawing opened later.
#[test]
fn a_file_opened_in_the_first_second_waits_and_its_shapes_stay_known() {
    let bytes = file_with_an_arrow();
    let _memory = Memory::on();
    let path = place("arrow.diacraft");
    in_the_browser(|| {
        let files = Arc::new(Files::default());
        let (mut w, assets, stencils) = first_moment(|app| app.with_file_host(files.clone()));
        memfs::put(&path, bytes, Keep::Once).unwrap();
        let ctx = w.ctx.clone();
        w.state_mut().open_path(&ctx, path.clone());
        frames(&mut w, 12);
        card_says(&w, "Loading the list of shapes for arrow.diacraft…");
        assert_eq!(shapes_on_page(&w), 0, "the drawing on view is as it was");
        assert!(memfs::contains(&path) && files.released.lock().unwrap().is_empty(), "the file is kept");
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 12);
        w.rest();
        assert!(!w.state().is_gathering_stencils());
        let held = masters(&w);
        assert_eq!((shapes_on_page(&w), held.len()), (1, 1));
        drop_arrow(&mut w, &stencils, 6.0);
        assert_eq!((shapes_on_page(&w), masters(&w)), (2, held));
        assert_eq!(w.state().ui_panics(), 0);
    });
}

/// Without the rows no file is opened: the reason is said, the drawing on view stays, and the file is let go. Opened again, it is read once the rows have come.
#[test]
fn a_file_is_not_opened_without_the_rows() {
    let bytes = file_with_an_arrow();
    let _memory = Memory::on();
    let path = place("arrow.diacraft");
    in_the_browser(|| {
        let files = Arc::new(Files::default());
        let (mut w, assets, _) = first_moment(|app| app.with_file_host(files.clone()));
        let ctx = w.ctx.clone();
        for answer in [Fetch::Failed("the server answered 404".to_owned()), the_rows()] {
            let here = matches!(answer, Fetch::Ready(_));
            memfs::put(&path, bytes.clone(), Keep::Once).unwrap();
            assets.answer(Asset::StencilMasters, Fetch::Waiting);
            w.state_mut().open_path(&ctx, path.clone());
            frames(&mut w, 12);
            assert!(w.state().is_gathering_stencils());
            assets.answer(Asset::StencilMasters, answer);
            frames(&mut w, 12);
            w.rest();
            assert!(!w.state().is_gathering_stencils());
            assert_eq!(shapes_on_page(&w), usize::from(here));
            assert_eq!(w.state().notice() == Some(FAILED), !here, "{:?}", w.state().notice());
            assert!(!memfs::contains(&path), "the file is let go");
        }
    });
}

/// Shapes copied in another window of the program are pasted once the rows have come, where the paste was asked.
#[test]
fn shapes_pasted_in_the_first_second_wait_for_the_rows() {
    let desk = Shared::default();
    let copied =
        DiacraftApp::new(with_an_arrow(), None).with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(1, Arc::clone(&desk))));
    let mut source = window(copied, [1280.0, 800.0]);
    source.rest();
    let id = source.state().session().document().unwrap().page(1).unwrap().shapes.iter().next().unwrap().id;
    run_command(&mut source, "edit.select", json!({ "ids": [id] }));
    source.state_mut().execute("clipboard.copy", &json!({})).unwrap();
    settle(&mut source);
    in_the_browser(|| {
        let (mut w, assets, stencils) =
            first_moment(|app| app.with_inline_pictures(bundled_drawer()).with_system_clipboard(Box::new(Host(2, Arc::clone(&desk)))));
        w.state_mut().execute("clipboard.paste", &json!({ "x": 5.0, "y": 6.0 })).unwrap();
        frames(&mut w, 6);
        card_says(&w, "Loading the list of shapes for the pasted shapes…");
        assert_eq!(shapes_on_page(&w), 0);
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 6);
        w.rest();
        assert!(!w.state().is_gathering_stencils());
        assert_eq!(shapes_on_page(&w), 1);
        drop_arrow(&mut w, &stencils, 2.0);
        assert_eq!((shapes_on_page(&w), masters(&w).len()), (2, 1), "one master for both");
    });
}

/// A stencil file a person chooses is kept while it waits, and opened then.
#[test]
fn a_stencil_file_chosen_in_the_first_second_is_kept_and_opened() {
    let _memory = Memory::on();
    in_the_browser(|| {
        let path = place("mine.diacraft-stencil");
        let files = Arc::new(Chosen { file: path.clone(), released: Mutex::default() });
        let bytes = diacraft_engine::stencil::files::build("arrows").unwrap().bytes;
        let (mut w, assets, _) = first_moment(|app| app.with_file_host(files.clone()));
        memfs::put(&path, bytes, Keep::Held).unwrap();
        w.state_mut().execute("shapes.openStencil", &json!({})).unwrap();
        frames(&mut w, 4);
        assert_eq!(w.state().notice(), Some("Loading the list of shapes…"));
        assert!(files.released.lock().unwrap().is_empty(), "the file is kept");
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 4);
        w.rest();
        assert_eq!(w.state().session().stencils().iter().count(), 1, "{:?}", w.state().notice());
    });
}

/// A template from the New screen says how many stencils it waits for, as at any other time, and is made when the rows and the files are here.
#[test]
fn a_template_chosen_in_the_first_second_waits_for_the_rows_and_its_files() {
    in_the_browser(|| {
        let (mut w, assets, stencils) = first_moment(|app| app);
        for id in ["blocks", "blocks-raised"] {
            stencils.answer(id, file(id));
        }
        run_command(&mut w, "window.templateDetail", json!({ "template": "block_diagram" }));
        press(&mut w, "backstage.detail.create");
        frames(&mut w, 3);
        card_says(&w, "Loading 2 stencils for Block Diagram…");
        assets.answer(Asset::StencilMasters, the_rows());
        frames(&mut w, 6);
        w.rest();
        assert!(!w.state().is_gathering_stencils());
        assert_eq!(w.state().session().stencils().open_builtins(), ["blocks-raised", "blocks"]);
    });
}
