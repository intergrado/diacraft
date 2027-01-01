use std::num::NonZeroU32;

use diacraft_engine::file_access::{AutomationRoots, confine_automation};
use diacraft_testkit::fixtures::blank_session;
use serde_json::json;

use super::*;

/// A folder of one test, removed when it ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("diacraft-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        Folder(path)
    }

    fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn id(number: u32) -> DrawingId {
    DrawingId(NonZeroU32::new(number).unwrap())
}

#[test]
fn a_file_is_found_by_its_name_and_by_where_its_path_leads() {
    let dir = Folder::new("already-open");
    let (plan, other) = (dir.file("plan.diacraft"), dir.file("other.diacraft"));
    for path in [&plan, &other] {
        std::fs::write(path, b"x").unwrap();
    }
    std::fs::create_dir(dir.file("sub")).unwrap();
    let gone = dir.file("gone.diacraft");
    let open = OpenFiles(vec![(id(1), gone.clone()), (id(2), plan.clone())]);
    assert_eq!(open.holding(&plan), Some(id(2)));
    assert_eq!(open.holding(&dir.file("sub").join("..").join("plan.diacraft")), Some(id(2)));
    assert_eq!(open.holding(&gone), Some(id(1)), "the drawing of a file that is gone is open still");
    assert_eq!((open.holding(&other), open.holding(&dir.file("no.diacraft"))), (None, None));
    assert_eq!(OpenFiles::default().holding(&plan), None);
}

/// A program learns nothing of a file outside the folders it may read, not even that it is open.
#[test]
fn a_programs_path_outside_its_read_folders_is_not_looked_for() {
    let dir = Folder::new("already-open-roots");
    let (granted, plan) = (dir.file("granted"), dir.file("plan.diacraft"));
    std::fs::create_dir(&granted).unwrap();
    std::fs::write(&plan, b"x").unwrap();
    let open = OpenFiles(vec![(id(1), plan.clone())]);
    let write_only = AutomationRoots::new(&[granted.as_path()], &[dir.0.as_path()]).unwrap().unwrap();
    assert_eq!(confine_automation(Some(&write_only), || open.holding(&plan)), None);
    let readable = AutomationRoots::new(&[dir.0.as_path()], &[]).unwrap().unwrap();
    assert_eq!(confine_automation(Some(&readable), || open.holding(&plan)), Some(id(1)));
}

/// A template that is open to be changed is that file, and opening the file makes a new drawing from it.
#[test]
fn a_template_that_is_open_itself_is_not_gone_to() {
    let dir = Folder::new("already-open-template");
    let (house, plan) = (dir.file("house.diacraft-template"), dir.file("plan.diacraft"));
    let mut app = DiacraftApp::new(blank_session(), None);
    app.execute("file.save_as", &json!({"path": house})).unwrap();
    app.add_drawing(blank_session()).unwrap();
    app.execute("file.save_as", &json!({"path": plan})).unwrap();
    let open = app.open_files();
    assert_eq!((open.holding(&house), open.holding(&plan)), (None, app.drawings.front()));
    assert!(app.drawing_of_file(&house).is_some_and(|open| Some(open) != app.drawings.front()), "it is open, and is not deleted under the window");
}
