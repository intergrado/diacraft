//! The two times of the font folder scan: the time without a new face and the time of the whole scan, on a clock the test moves.

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use crate::catalog::MAX_ENTRIES;

use super::{Entry, Origin, scan_for};

fn font(family: &str) -> Vec<u8> {
    crate::synth::SynthFont::new(family).ascii(500).build()
}

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-fonts-sys-unit-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(std::fs::create_dir_all(&dir).is_ok(), "create the test folder");
    dir
}

fn write(dir: &Path, name: &str, bytes: &[u8]) {
    assert!(std::fs::write(dir.join(name), bytes).is_ok(), "write {name}");
}

/// A clock that moves a second each time it is asked, so the tests wait for no time at all.
fn ticking(start: Instant) -> (Rc<std::cell::Cell<Instant>>, Box<dyn FnMut() -> Instant>) {
    let at = Rc::new(std::cell::Cell::new(start));
    let seen = Rc::clone(&at);
    let clock = Box::new(move || {
        let now = seen.get();
        seen.set(now + Duration::from_secs(1));
        now
    });
    (at, clock)
}

fn scan(dir: &Path, idle: Duration, total: Duration, clock: &mut dyn FnMut() -> Instant) -> Vec<Entry> {
    let mut out = Vec::new();
    scan_for(std::slice::from_ref(&dir.to_path_buf()), Origin::System, MAX_ENTRIES, &mut out, idle, total, clock);
    out
}

#[test]
fn a_folder_of_slow_fonts_keeps_every_face() {
    let dir = folder("slow");
    for i in 0..20 {
        write(&dir, &format!("f{i:02}.ttf"), &font(&format!("Slow {i}")));
    }
    let (_, mut clock) = ticking(Instant::now());
    let out = scan(&dir, Duration::from_secs(8), Duration::from_secs(60), &mut *clock);
    assert_eq!(out.len(), 20, "twenty faces, a second apart, are all inside both times");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_folder_of_fonts_followed_by_many_other_files_stops_after_the_idle_time() {
    let dir = folder("idle");
    for i in 0..5 {
        write(&dir, &format!("a{i}.ttf"), &font(&format!("First {i}")));
    }
    for i in 0..2000 {
        write(&dir, &format!("m{i:04}.txt"), b"not a font");
    }
    write(&dir, "z.ttf", &font("Too Late"));
    let (at, mut clock) = ticking(Instant::now());
    let start = at.get();
    let out = scan(&dir, Duration::from_secs(8), Duration::from_secs(60), &mut *clock);
    assert_eq!(out.len(), 5, "the five first faces are kept and the late one is not reached");
    let elapsed = at.get() - start;
    assert!(elapsed >= Duration::from_secs(8), "the scan stopped after the idle time, not after {elapsed:?}");
    assert!(elapsed < Duration::from_secs(60), "the scan stopped on the idle time, not the whole time");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_scan_of_fonts_without_an_end_stops_at_the_whole_time() {
    let dir = folder("endless");
    for i in 0..200 {
        write(&dir, &format!("f{i:03}.ttf"), &font(&format!("Endless {i}")));
    }
    let (at, mut clock) = ticking(Instant::now());
    let start = at.get();
    let out = scan(&dir, Duration::from_secs(8), Duration::from_secs(60), &mut *clock);
    let elapsed = at.get() - start;
    assert!(out.len() < 200, "the scan stops rather than reading every face");
    assert!(out.len() > 50, "it kept almost a minute of faces, {} of 200", out.len());
    assert!(elapsed >= Duration::from_secs(60), "it stopped at the whole time, not after {elapsed:?}");
    assert!(elapsed <= Duration::from_secs(62), "it stopped near the whole time, at {elapsed:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_time_of_zero_ends_at_once() {
    let dir = folder("zero");
    write(&dir, "a.ttf", &font("Never"));
    let (_, mut clock) = ticking(Instant::now());
    let none = scan(&dir, Duration::ZERO, Duration::from_secs(60), &mut *clock);
    assert!(none.is_empty(), "an idle time of zero ends the scan before a face");
    let (_, mut clock) = ticking(Instant::now());
    let none = scan(&dir, Duration::from_secs(8), Duration::ZERO, &mut *clock);
    assert!(none.is_empty(), "a whole time of zero ends the scan before a face");
    let _ = std::fs::remove_dir_all(&dir);
}
