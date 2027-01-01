//! The memory a stencil of many pictures takes where its masters are read one at a time, beside what a whole read takes. **Each way in is measured in a process of its own**: the parent makes the
//! file and starts the test binary again as a child, which prints the peak the read added to its process (`VmHWM` after a reset, less what was resident before) with the file already in it.
//! The memory limit of a child process is a thing of Unix.

#[cfg(target_os = "linux")]
use std::io::Write;
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};

use diacraft_testkit_base::cost;
use diacraft_vsdx::{LazyStencil, Limits, read};

use super::memory_price::child_input;
#[cfg(target_os = "linux")]
use crate::read::lazy_masters::stencils::{noise, picture_master, stencil};

/// The environment variable of a child: the way in.
const WAY: &str = "DIACRAFT_VSDX_WAY_IN";

/// The peak that reading `bytes` by the way `way` adds to a process, in KiB.
#[cfg(target_os = "linux")]
fn added(bytes: &[u8], way: &str) -> u64 {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "read::cost::lazy_memory::child", "--ignored", "--nocapture", "--test-threads=1"])
        .env(WAY, way)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    input.write_all(&(bytes.len() as u64).to_le_bytes()).unwrap();
    input.write_all(bytes).unwrap();
    drop(input);
    let out = child.wait_with_output().unwrap();
    let printed = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(out.status.success(), "{way}: {printed}");
    let figure = printed.lines().find_map(|line| line.split_once("ADDED ")?.1.trim().parse().ok());
    figure.unwrap_or_else(|| panic!("{way}: no figure in {printed}"))
}

#[test]
#[ignore = "run as a child of the test that measures the ways in"]
fn child() {
    let Ok(way) = std::env::var(WAY) else { return };
    let bytes = child_input();
    let limits = Limits::default();
    let _ = std::fs::write("/proc/self/clear_refs", "5");
    let before = cost::status_kib("VmRSS:").unwrap_or(0);
    let masters = match way.as_str() {
        "whole" => read(&bytes, &limits).unwrap().0.masters.len(),
        "open" => LazyStencil::open(bytes, &limits).unwrap().master_count(),
        "checked" => LazyStencil::open_checked(bytes, &limits, &mut |_, _, _| {}).unwrap().master_count(),
        other => panic!("no way in is {other}"),
    };
    let after = cost::status_kib("VmHWM:").unwrap_or(0);
    println!("\nMASTERS {masters}\nADDED {}", after.saturating_sub(before));
}

#[test]
#[cfg(target_os = "linux")]
fn an_open_and_a_check_of_500_pictures_take_a_small_part_of_the_memory_of_a_whole_read() {
    let bytes = stencil((1..=500).map(|id| picture_master(id, &format!("i{id}.png"))), (1..=500).map(|id| (format!("i{id}.png"), noise(id, 50_000))));
    let [whole, open, checked] = ["whole", "open", "checked"].map(|way| added(&bytes, way));
    println!("a file of {} KiB: a whole read adds {whole} KiB, an open {open} KiB, a checked open {checked} KiB", bytes.len() >> 10);
    assert!(whole > 24_000, "the 25 MB of pictures are in the document: {whole} KiB");
    assert!(open < whole / 4 && checked < whole / 4, "whole {whole} KiB, open {open} KiB, checked {checked} KiB");
}
