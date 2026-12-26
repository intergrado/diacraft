//! The stencils of a drawing that is opened beside another: the files open there are open in it too, and one that is open for editing stays with its drawing.

use super::*;
use crate::files::fixture;

/// Saves a stencil of the masters of Basic Shapes as `dir/name`. → its path.
fn stencil(dir: &TempDir, name: &str) -> PathBuf {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let id = session.execute("stencil.new", &json!({})).unwrap()["id"].as_str().unwrap().to_owned();
    session.execute("master.new", &json!({"stencil": id})).unwrap();
    let path = dir.file(name);
    session.execute("stencil.save_as", &json!({"stencil": id, "path": path})).unwrap();
    path
}

/// The stencil files that the drawing `number` has open: the name of each, and whether it is open for editing with changes.
fn stencil_files(w: &Window, number: u64) -> Vec<(String, bool)> {
    let session = w.state().session_numbered(number).unwrap();
    let changed = |id: &str| session.editable_stencils().any(|stencil| stencil.id == id && stencil.unsaved);
    session.stencils().iter().map(|open| (open.to_json()["name"].to_string(), changed(open.id()))).collect()
}

/// The one shown is shown in the new drawing too, and each drawing closes its own. The drawing is another program's: it names no stencils of its own, the first of which would be shown instead.
#[test]
fn a_stencil_file_is_open_in_the_drawing_that_is_opened_beside_it() {
    let dir = TempDir::new("open-with-stencil");
    let plan = fixture::write(dir.path(), "plan.vsdx", &fixture::two_pages_vsdx());
    let pipes = stencil(&dir, "Pipes.diacraft-stencil");
    let mut w = window_near(landscape_session(), &plan, &DocumentOpens::default());
    run_command(&mut w, "stencil.open", json!({"path": pipes}));
    let before = stencil_files(&w, 1);
    assert_eq!(before.len(), 1);
    open_by_the_dialog(&mut w);
    assert_eq!(titles(&w), ["Drawing1", "plan.vsdx"]);
    assert_eq!((stencil_files(&w, 1), stencil_files(&w, 2)), (before.clone(), before.clone()));
    let shown = w.state().window_state()["stencil"].as_str().unwrap().to_owned();
    assert!(shown.starts_with("file-"), "the stencil that was shown is shown: {shown}");
    run_command(&mut w, "stencil.close", json!({"id": shown}));
    assert_eq!((stencil_files(&w, 1), stencil_files(&w, 2)), (before, Vec::new()));
}

/// The new drawing opens the file for reading, as it is on the disk, and the changes stay where they were made.
#[test]
fn a_stencil_open_for_editing_stays_with_its_drawing() {
    let dir = TempDir::new("open-with-edited-stencil");
    let (plan, pipes) = (saved(&dir, "plan.diacraft", 2), stencil(&dir, "Pipes.diacraft-stencil"));
    let mut w = window_near(landscape_session(), &plan, &DocumentOpens::default());
    let id = w.state_mut().execute("stencil.open", &json!({"path": pipes})).unwrap()["id"].as_str().unwrap().to_owned();
    run_command(&mut w, "stencil.edit", json!({"stencil": id}));
    run_command(&mut w, "master.new", json!({"stencil": id}));
    let edited = stencil_files(&w, 1);
    assert!(edited.len() == 1 && edited[0].1, "{edited:?}");
    open_by_the_dialog(&mut w);
    assert!(!w.state().prompt_open(), "nothing is lost");
    assert_eq!(titles(&w), ["Drawing1", "plan.diacraft"]);
    assert_eq!(stencil_files(&w, 1), edited, "its drawing keeps it, with its changes");
    let (first, second) = (w.state().session_numbered(1).unwrap(), w.state().session_numbered(2).unwrap());
    assert_eq!((first.editable_stencils().count(), second.editable_stencils().count()), (1, 0), "open for reading in the new one");
    let masters = |session: &Session| session.stencils().iter().next().map(|open| open.master_count());
    assert_eq!((masters(first), masters(second)), (Some(2), Some(1)), "as the file is on the disk");
}
