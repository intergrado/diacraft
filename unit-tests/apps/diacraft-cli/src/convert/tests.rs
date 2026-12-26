use super::*;

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use diacraft_engine::test_support::disk_write::{confirm, leave_unconfirmed};

/// A folder for one test, removed when it goes.
struct Scratch(PathBuf);

impl Scratch {
    fn new(what: &str) -> Scratch {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-cli-{what}-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    fn file(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

/// A drawing with one shape at `path`.
fn a_drawing(path: &str) {
    let mut session = crate::new_session();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})).unwrap();
    session.execute("file.save_as", &json!({ "path": path })).unwrap();
}

/// What `convert` of `file` to `out` answers: its line, and the sentences for standard error.
fn converted(file: &str, out: &str) -> (Value, Vec<String>) {
    match drawing(file, out, "vsdx", (false, false, false, false)) {
        Ok(done) => done,
        Err(Failure::Message(words)) => panic!("{words}"),
        Err(Failure::Closed) => panic!("closed"),
    }
}

#[test]
fn a_convert_into_a_folder_that_is_not_confirmed_succeeds_and_says_so_in_one_line() {
    let (from, to) = (Scratch::new("convert-from"), Scratch::new("convert-to"));
    let input = from.file("plan.diacraft");
    a_drawing(&input);
    let out = to.file("plan.vsdx");
    leave_unconfirmed(&to.0);
    let (line, said) = converted(&input, &out);
    assert_eq!(said, ["This folder does not confirm that the file is on the disk."]);
    assert_eq!(line["bytes"].as_u64(), Some(std::fs::metadata(&out).unwrap().len()), "the file is written");
    confirm(&to.0);
    let (_, said) = converted(&input, &to.file("again.vsdx"));
    assert!(said.is_empty(), "{said:?}");
}
