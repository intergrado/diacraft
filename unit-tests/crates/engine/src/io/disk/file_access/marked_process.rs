//! Work carried or repeated in a process that is marked as automation, by a thread that was told nothing.
//!
//! Tests may unwrap and panic: a failing assertion is the point of a test.

use std::path::Path;

use super::super::{Access, Refusal, ScopeHandle, allow, confine_process, unconfined};
use super::UNREACHED;

/// An empty handle says nothing of whose work it is, so in a marked process it has the process's scope, and every way of running it refuses what the process refuses, on
/// whatever thread; the person's own handle stays the person's. Run in a process of its own, since the mark is for good.
#[test]
fn a_marked_process_holds_carried_work_that_was_told_nothing() {
    const CHILD: &str = "DIACRAFT_TEST_MARKED_CARRIED_WORK";
    const NAME: &str = "io::disk::file_access::tests::marked_process::a_marked_process_holds_carried_work_that_was_told_nothing";
    if std::env::var_os(CHILD).is_some() {
        assert!(confine_process(None));
        let empty = std::thread::spawn(ScopeHandle::capture).join().unwrap();
        let share = || allow(Path::new(UNREACHED[0]), Access::Read);
        let refused = Err(Refusal::Network(Access::Read));
        assert_eq!(empty.clone().run(share), refused, "run");
        assert_eq!(empty.clone().run_beneath(share), refused, "run_beneath");
        assert_eq!(empty.clone().run_replay(share), refused, "run_replay");
        assert_eq!(unconfined(|| empty.run_replay(share)), refused, "run_replay inside the person's work");
        assert!(unconfined(ScopeHandle::capture).run_replay(share).is_ok(), "the person's work repeated stays theirs");
        return;
    }
    let this = std::env::current_exe().unwrap();
    let child = std::process::Command::new(this).args(["--exact", NAME, "--nocapture"]).env(CHILD, "1").output().unwrap();
    let said = String::from_utf8_lossy(&child.stdout);
    assert!(child.status.success(), "{said}{}", String::from_utf8_lossy(&child.stderr));
    assert!(said.contains("1 passed"), "the child did not run the test: {said}");
}
