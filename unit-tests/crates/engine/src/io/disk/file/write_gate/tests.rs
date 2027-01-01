use std::sync::Arc;
use std::sync::mpsc::channel;

use super::*;

use crate::file::write_target;

use super::super::tests::scratch;

/// A folder of the test's own, empty.
fn folder(name: &str) -> std::path::PathBuf {
    let dir = scratch(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn a_shut_gate_refuses_a_write_that_has_not_begun_and_leaves_the_folder_as_it_was() {
    let dir = folder("gate-shut");
    let target = dir.join("a.bin");
    std::fs::write(&target, b"old").unwrap();
    let gate = Arc::new(WriteGate::default());
    assert!(gate.shut(), "no write is under way");
    assert_eq!(gate.around(|| write_target(&target, b"new")), Err(SaveError::Stopped));
    assert_eq!(std::fs::read(&target).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1, "no temporary file");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_open_gate_lets_a_write_through_and_it_is_the_threads_own() {
    let dir = folder("gate-open");
    let gate = Arc::new(WriteGate::default());
    gate.around(|| write_target(&dir.join("a.bin"), b"one")).unwrap();
    assert_eq!(std::fs::read(dir.join("a.bin")).unwrap(), b"one");
    assert!(gate.shut());
    // Outside the gate, and on another thread, a write is not stopped.
    write_target(&dir.join("b.bin"), b"two").unwrap();
    let other = dir.join("c.bin");
    std::thread::spawn(move || write_target(&other, b"three")).join().unwrap().unwrap();
    assert!(dir.join("b.bin").exists() && dir.join("c.bin").exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_gate_shut_while_a_write_is_under_way_says_so_until_it_has_ended() {
    let gate = Arc::new(WriteGate::default());
    let (started, begun) = channel::<()>();
    let (release, held) = channel::<()>();
    let writer = {
        let gate = Arc::clone(&gate);
        std::thread::spawn(move || {
            gate.around(|| {
                guarded(|| {
                    started.send(()).unwrap();
                    held.recv().unwrap();
                    Ok(())
                })
            })
        })
    };
    begun.recv().unwrap();
    assert!(!gate.shut(), "a write is under way and is not cut off");
    release.send(()).unwrap();
    writer.join().unwrap().unwrap();
    assert!(gate.shut(), "it has ended");
}
