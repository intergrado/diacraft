//! The command line's global allocator is mimalloc: the built binary says so when mimalloc is asked to be
//! verbose, so a change that dropped the `#[global_allocator]` (or put it behind the wrong `cfg`) fails here.
//! On Linux it asks the kernel for no huge pages.

#[cfg(target_os = "linux")]
use std::io::{BufRead, BufReader, Write};
use std::process::Command;
#[cfg(target_os = "linux")]
use std::process::Stdio;

#[cfg(target_os = "linux")]
use serde_json::json;

use crate::BIN;

/// A child that is killed and reaped when the test ends, however it ends.
#[cfg(target_os = "linux")]
struct Ended(std::process::Child);

#[cfg(target_os = "linux")]
impl Drop for Ended {
    fn drop(&mut self) {
        // A child that has exited cannot be killed, and there is nothing else to do about one that cannot be reaped.
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// mimalloc prints its own start-up lines on standard error when `MIMALLOC_VERBOSE` is set; the default allocator prints nothing.
#[test]
fn the_binary_runs_on_mimalloc_when_it_is_asked_to_say_so() {
    let out = Command::new(BIN).arg("--version").env("MIMALLOC_VERBOSE", "1").env_remove("RUST_LOG").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("mimalloc"), "the binary was asked for mimalloc's words and said none: {stderr:?}");
    // The allocator changes nothing a person or a script reads: the version line is as it was.
    assert!(String::from_utf8_lossy(&out.stdout).starts_with("diacraft-cli "), "{out:?}");
}

/// Without the variable mimalloc is silent, so the check above is about the allocator and not about the build.
#[test]
fn mimalloc_says_nothing_unless_it_is_asked() {
    let out = Command::new(BIN).arg("--version").env_remove("MIMALLOC_VERBOSE").env_remove("RUST_LOG").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("mimalloc"), "{out:?}");
}

/// Linux marks a mapping that was given `MADV_HUGEPAGE` with `hg` in the `VmFlags` lines of the process's `smaps`. The program asks for none: where the
/// free memory is in pieces the kernel may compact it inside a page fault, and the program waits. The test says what it saw. A kernel with no huge pages
/// has no such flag, a kernel with them switched off (`never`) has nothing that the program asks for either, and a container may let nobody read `smaps`.
#[cfg(target_os = "linux")]
#[test]
fn the_binary_asks_linux_for_no_huge_pages() {
    let setting = std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled");
    let setting = setting.as_deref().map_or("this kernel tells of none", str::trim);
    let mut child = Ended(
        Command::new(BIN)
            .args(["mcp", "--headless"])
            // The variable stops the request by itself, so a shell that sets it would hide what the build does.
            .env_remove("MIMALLOC_ALLOW_THP")
            .env_remove("RUST_LOG")
            .env("DIACRAFT_NO_PREFS", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap(),
    );
    // Its answer to `initialize` says that the program is up, with its memory.
    let client = json!({"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}});
    writeln!(child.0.stdin.as_mut().unwrap(), "{}", json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": client})).unwrap();
    let mut reply = String::new();
    BufReader::new(child.0.stdout.as_mut().unwrap()).read_line(&mut reply).unwrap();
    assert!(reply.contains("\"id\":1"), "no answer to initialize: {reply:?}");
    let smaps = match std::fs::read_to_string(format!("/proc/{}/smaps", child.0.id())) {
        Ok(smaps) => smaps,
        Err(e) => return eprintln!("seen: `smaps` cannot be read here ({e}); huge pages: {setting}"),
    };
    let flags: Vec<&str> = smaps.lines().filter_map(|line| line.strip_prefix("VmFlags:")).collect();
    let marked = flags.iter().filter(|mapping| mapping.split_whitespace().any(|flag| flag == "hg")).count();
    eprintln!("seen: {marked} of {} mappings marked `hg`; huge pages: {setting}", flags.len());
    assert_eq!(marked, 0, "the program asked Linux for huge pages");
}
