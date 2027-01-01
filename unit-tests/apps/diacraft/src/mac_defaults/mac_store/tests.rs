use std::path::PathBuf;
use std::process::{Command, Stdio};

use super::*;

/// A preference domain of one test, never the app's own: emptied before the test and after it, when an assertion fails too.
struct Throwaway {
    domain: String,
}

impl Throwaway {
    fn new(test: &str) -> Self {
        let throwaway = Self { domain: format!("app.diacraft.storetest.{test}") };
        throwaway.delete();
        throwaway
    }

    /// A domain that is not there cannot be deleted, so nothing is checked.
    fn delete(&self) {
        let _ = Command::new(DEFAULTS).args(["delete", &self.domain]).stdin(Stdio::null()).output();
    }

    fn run(&self, verb: &str, args: &[&str]) -> Vec<u8> {
        let output = Command::new(DEFAULTS).arg(verb).arg(&self.domain).args(args).stdin(Stdio::null()).output().unwrap();
        assert!(output.status.success(), "defaults {verb} {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        output.stdout
    }

    /// The domain as the system's tool writes it, read by a process of its own.
    fn contents(&self) -> String {
        String::from_utf8(self.run("export", &["-"])).unwrap()
    }
}

impl Drop for Throwaway {
    fn drop(&mut self) {
        self.delete();
        // The system leaves an empty file for a domain that was deleted. A file that is not there is not a fault.
        if let Some(home) = std::env::var_os("HOME") {
            let _ = std::fs::remove_file(PathBuf::from(home).join("Library/Preferences").join(format!("{}.plist", self.domain)));
        }
    }
}

/// A value of every kind a property list holds is changed, one key is removed and one is added after the store is read, as the panels of a run would: at the end
/// the domain holds what it held, each value of its own kind.
#[test]
fn a_real_store_is_put_back_after_a_run_changes_it() {
    let store = Throwaway::new("changes");
    store.run("write", &["lastFolder", "-string", "~/Documents & <Drawings>"]);
    store.run("write", &["panel Size", "-string", "{712, 448}"]);
    store.run("write", &["expanded", "-bool", "true"]);
    store.run("write", &["width", "-int", "712"]);
    store.run("write", &["scale", "-float", "1.5"]);
    store.run("write", &["bookmark", "-data", "0fbd777d1c2735ae"]);
    store.run("write", &["opened", "-date", "2026-12-24 00:00:00 +0000"]);
    store.run("write", &["recent", "-array", "a", "b"]);
    store.run("write", &["columns", "-dict", "name", "200"]);
    let before = store.contents();
    let kept = Kept::of(MacStore::of(&store.domain)).unwrap();
    for (key, value) in
        [("lastFolder", "/private/tmp/test-run"), ("panel Size", "{1, 2}"), ("width", "1"), ("bookmark", "1"), ("columns", "1"), ("recent", "1")]
    {
        store.run("write", &[key, "-string", value]);
    }
    store.run("delete", &["opened"]);
    store.run("delete", &["expanded"]);
    store.run("write", &["panelExpanded", "-string", "yes"]);
    drop(kept);
    assert_eq!(store.contents(), before);
}

#[test]
fn a_real_store_that_held_nothing_is_left_holding_nothing() {
    let store = Throwaway::new("empty");
    let kept = Kept::of(MacStore::of(&store.domain)).unwrap();
    store.run("write", &["panelSize", "-string", "800 600"]);
    drop(kept);
    let left = store.contents();
    assert!(!left.contains("<key>"), "{left}");
}
