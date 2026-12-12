use super::*;
use std::io::Write;

#[test]
fn committed_copy_is_hidden_while_live_and_can_be_reopened_after_a_crash() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot =
        Snapshot { title: "Test drawing".to_owned(), original: Some("plan.diacraft".to_owned()), saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"round-trip payload")).unwrap();
    assert!(list(root).unwrap().is_empty(), "a live window's copy is not offered");
    drop(slot);
    let records = list(root).unwrap();
    let record = records.first().unwrap();
    assert_eq!(record.info.as_ref().unwrap().title, "Test drawing");
    assert_eq!(fs::read(&record.drawing).unwrap(), b"round-trip payload");
    discard(root, record).unwrap();
    assert!(list(root).unwrap().is_empty());
}

#[test]
fn clearing_a_live_copy_and_damaged_state_are_independent() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Changed".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    slot.clear().unwrap();
    let damaged = Slot::create(root).unwrap();
    let path = damaged.path.clone();
    drop(damaged);
    fs::write(path.join(INFO), b"malformed").unwrap();
    fs::write(path.join(DRAWING), b"copy").unwrap();
    fs::write(path.join(ACTIVE), b"0").unwrap();
    drop(slot);
    let records = list(root).unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].info.is_none());
    discard(root, &records[0]).unwrap();
}

#[test]
fn a_save_while_the_package_is_writing_cannot_publish_stale_data() {
    let temp = tempfile::tempdir().unwrap();
    let pane = temp.path();
    let mut slot = Slot::create(pane).unwrap();
    let path = slot.path().to_path_buf();
    let snapshot = Snapshot { title: "Work".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&snapshot, |target| {
        fs::File::create(target)?.write_all(b"new")?;
        Slot::retire(&path)
    })
    .unwrap();
    drop(slot);
    assert!(list(pane).unwrap().is_empty());
}

#[test]
fn a_crash_before_the_active_marker_keeps_the_last_complete_pair() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Complete".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"complete")).unwrap();
    let path = slot.path().to_path_buf();
    fs::write(path.join(OTHER_DRAWING), b"incomplete").unwrap();
    fs::write(path.join(OTHER_INFO), b"bad metadata").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Complete");
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"complete");
    assert!(!path.join(OTHER_DRAWING).exists());
    assert!(!path.join(OTHER_INFO).exists());
}

#[test]
fn a_replayed_marker_with_a_missing_payload_salvages_the_other_complete_pair() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let older = Snapshot { title: "Older".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    let newer = Snapshot { title: "Newer".to_owned(), original: None, saved: "2026-12-12T00:10:00Z".to_owned() };
    slot.write(&older, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&newer, |target| fs::File::create(target)?.write_all(b"new")).unwrap();
    fs::write(slot.path().join(ACTIVE), b"0").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Newer");
    let lease = lease(root, recovery).unwrap();
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"new");
    assert!(list(root).unwrap().is_empty());
    drop(lease);
}
