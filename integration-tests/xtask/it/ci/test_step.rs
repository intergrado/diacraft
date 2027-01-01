//! `cargo xtask test`: the workspace tests need cargo-nextest, which gives each test its own process. On a small machine their biggest
//! programs are compiled one at a time.

use std::ffi::{OsStr, OsString};
#[cfg(unix)]
use std::fs::{File, OpenOptions};
#[cfg(unix)]
use std::io::{BufRead, BufReader, Read, Write};
#[cfg(unix)]
use std::os::fd::AsRawFd;
use std::path::Path;
use std::process::Command;
#[cfg(unix)]
use std::process::{Child, Stdio};
#[cfg(unix)]
use std::sync::mpsc;
#[cfg(unix)]
use std::time::Duration;

use xtask::require_nextest;
#[cfg(unix)]
use xtask::test_step::Jobserver;
use xtask::test_step::{ALONE, CompilerGate, SMALL_MACHINE_ENV, Turn, test_command, turn_of};

/// Without cargo-nextest the step fails, names the tool and its install line, and runs no test: a single-process
/// `cargo test` of the engine's integration binary fails the stencil tests that share one process.
#[test]
fn the_test_step_refuses_without_cargo_nextest_and_runs_nothing() {
    let err = require_nextest(false, || panic!("the tests must not run without cargo-nextest")).unwrap_err();
    assert!(err.contains("cargo-nextest"), "{err}");
    assert!(err.contains("cargo install cargo-nextest --locked --version 0.9.152"), "{err}");
}

#[test]
fn the_test_step_runs_the_tests_when_nextest_is_there() {
    assert_eq!(require_nextest(true, || Ok(())), Ok(()));
    assert_eq!(require_nextest(true, || Err("1 test failed".into())), Err("1 test failed".to_string()));
}

/// The arguments of a compiler call for the crate `crate_name`, as cargo writes them.
fn call(crate_name: &str, tests: bool) -> Vec<OsString> {
    let mut args = vec!["--crate-name".into(), crate_name.into(), "--edition=2024".into()];
    args.extend(tests.then(|| "--test".into()));
    args
}

#[test]
fn every_listed_compile_takes_the_machine_alone_and_no_other_does() {
    for (package, crate_name, test) in ALONE {
        assert_eq!(turn_of(package, &call(crate_name, test)), Some(Turn::Alone), "{package} {crate_name} {test}");
    }
    assert!(ALONE.contains(&("diacraft-engine", "it", true)) && ALONE.contains(&("diacraft-engine", "diacraft_engine", true)));
    // The engine's library is a compile of its own, as big as its test programs.
    assert!(ALONE.contains(&("diacraft-engine", "diacraft_engine", false)));
    // `it` is the name of every crate's integration tests, and a small crate runs beside others.
    assert_eq!(turn_of("diacraft-sim", &call("it", true)), Some(Turn::Together));
    assert_eq!(turn_of("diacraft-odg", &call("diacraft_odg", false)), Some(Turn::Together));
    // A call that compiles no crate takes no turn.
    assert_eq!(turn_of("diacraft-engine", &["-vV".into()]), None);
    assert_eq!(turn_of("diacraft-engine", &["--crate-name".into()]), None);
}

/// A renamed or moved target would drop off the list unseen, and the runner would run out of memory again.
#[test]
fn every_listed_compile_is_a_target_of_the_workspace() {
    let meta = xtask::metadata().unwrap();
    let packages = meta["packages"].as_array().unwrap();
    for (package, crate_name, test) in ALONE {
        let targets = packages.iter().find(|p| p["name"] == package).and_then(|p| p["targets"].as_array());
        let targets = targets.unwrap_or_else(|| panic!("no package {package}"));
        // The library other crates use is a `lib` target; a test program is a target that is tested.
        let built = targets.iter().any(|t| {
            t["name"].as_str().is_some_and(|n| n.replace('-', "_") == crate_name)
                && if test { t["test"] == true } else { t["kind"].as_array().is_some_and(|kinds| kinds.iter().any(|k| k == "lib")) }
        });
        assert!(built, "{package} has no {crate_name} to compile (test program: {test})");
    }
}

#[test]
fn a_small_machine_builds_through_the_gate_and_no_other_machine_does() {
    let dir = crate::TempDir::new("gate-command");
    let gate = CompilerGate::copy_of(Path::new(env!("CARGO_BIN_EXE_xtask")), dir.path()).unwrap();
    let wrapper = |command: &Command| command.get_envs().find(|(name, _)| *name == "RUSTC_WRAPPER").map(|(_, value)| value.map(OsStr::to_owned));
    let usual = test_command(None);
    assert_eq!(wrapper(&usual), None, "a developer's machine loses no time");
    let small = test_command(Some(&gate));
    assert_eq!(wrapper(&small), Some(Some(gate.program().into())));
    let args = |command: &Command| command.get_args().map(OsStr::to_owned).collect::<Vec<_>>();
    // The same selection of packages and targets: another one would resolve other features and compile the workspace again.
    assert_eq!(args(&small), args(&usual));
    assert!(args(&usual).iter().any(|a| a == "--workspace"));
}

/// The lines of the gate job of `ci.yml`.
fn gate_job() -> String {
    let ci = std::fs::read_to_string(xtask::root().join(".github/workflows/ci.yml")).unwrap();
    let gate = ci.split("\n  gate:\n").nth(1).and_then(|jobs| jobs.split("\n  windows:\n").next()).expect("ci.yml has a gate job");
    gate.to_owned()
}

/// The gate job of `ci.yml` runs on a machine with 16 GB, so it sets the switch; the other jobs run no tests.
#[test]
fn ci_yml_switches_the_gate_on_for_the_gate_job() {
    let gate = gate_job();
    let value = gate.lines().find_map(|line| line.trim().strip_prefix(&format!("{SMALL_MACHINE_ENV}: ")));
    assert!(CompilerGate::switched_on(value.map(OsStr::new)), "{value:?}");
    assert!(!CompilerGate::switched_on(None) && !CompilerGate::switched_on(Some(OsStr::new("0"))));
}

/// The log of the gate job says what memory the runner has, and only a runner with no swap gets a file of its own, both before the gate.
#[test]
fn ci_yml_says_what_memory_the_runner_has_and_adds_swap_only_where_there_is_none() {
    let gate = gate_job();
    let (before, _) = gate.split_once("run: cargo xtask ci\n").expect("the gate job runs the gate");
    let (printed, added) = before.split_once("if [ -z \"$(swapon --show --noheadings)\" ]; then\n").expect("swap is added under a condition");
    assert!(printed.contains("free -m\n") && printed.contains("swapon --show\n"), "{printed}");
    assert!(added.contains("sudo fallocate -l 4G /gate-swapfile\n") && added.contains("sudo swapon /gate-swapfile\n"), "{added}");
    assert!(!printed.contains("sudo swapon"), "nothing is added outside the condition");
}

/// The gate at work on the test program `crate_name` of `package`: its compiler is a shell that says it runs, waits for a line and ends
/// with the code 3.
#[cfg(unix)]
fn gate_call(gate: &CompilerGate, package: &str, crate_name: &str) -> Command {
    let mut command = Command::new(gate.program());
    command.args(["/bin/sh", "-c", "echo started; read line; exit 3", "rustc"]).args(call(crate_name, true));
    command.env("CARGO_PKG_NAME", package).env_remove("CARGO_MAKEFLAGS").env_remove("DIACRAFT_COMPILER_GATE_HELD");
    command.stdin(Stdio::piped()).stdout(Stdio::piped());
    command
}

/// Waits until the compiler of [`gate_call`] says it runs.
#[cfg(unix)]
fn started(child: &mut Child) {
    let mut said = String::new();
    BufReader::new(child.stdout.take().unwrap()).read_line(&mut said).unwrap();
    assert_eq!(said, "started\n", "the compiler runs and its output passes");
}

/// Ends the compiler of [`gate_call`] and takes its exit code through the gate.
#[cfg(unix)]
fn end(mut child: Child) {
    child.stdin.take().unwrap().write_all(b"\n").unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(3), "the compiler's exit code passes");
}

/// The file the gate's turns are locks of, opened as another compiler's wrapper would open it.
#[cfg(unix)]
fn turns(gate: &CompilerGate) -> File {
    OpenOptions::new().create(true).truncate(false).write(true).open(gate.lock_path()).unwrap()
}

/// Looks at the lock while the compiler of `command` runs, and gives what the look found: whether another compiler could share the
/// machine, and whether one could take it alone.
#[cfg(unix)]
fn locked_while_compiling(gate: &CompilerGate, mut command: Command) -> (bool, bool) {
    let mut child = command.spawn().unwrap();
    started(&mut child);
    let probe = turns(gate);
    let shared = probe.try_lock_shared().is_ok();
    probe.unlock().unwrap();
    let alone = probe.try_lock().is_ok();
    probe.unlock().unwrap();
    end(child);
    (shared, alone)
}

#[cfg(unix)]
#[test]
fn the_gate_keeps_the_machine_for_a_listed_compiler_and_shares_it_for_any_other() {
    let dir = crate::TempDir::new("gate-run");
    let gate = CompilerGate::copy_of(Path::new(env!("CARGO_BIN_EXE_xtask")), dir.path()).unwrap();
    assert_eq!(locked_while_compiling(&gate, gate_call(&gate, "diacraft-engine", "it")), (false, false), "nothing runs beside it");
    assert_eq!(locked_while_compiling(&gate, gate_call(&gate, "diacraft-sim", "it")), (true, false), "others run beside it, no listed one");
    // A compiler that a compiler starts takes no turn: waiting for its own parent's would never end.
    let mut inner = gate_call(&gate, "diacraft-engine", "it");
    inner.env("DIACRAFT_COMPILER_GATE_HELD", "1");
    assert_eq!(locked_while_compiling(&gate, inner), (true, true));
}

/// Cargo counts a waiting wrapper as a job: without this the compiler that runs alone would have one thread for as long as others wait.
#[cfg(unix)]
#[test]
fn a_waiting_compiler_gives_its_job_token_back_and_takes_one_before_it_compiles() {
    let dir = crate::TempDir::new("gate-tokens");
    let gate = CompilerGate::copy_of(Path::new(env!("CARGO_BIN_EXE_xtask")), dir.path()).unwrap();
    let fifo = dir.path().join("jobs");
    assert!(Command::new("mkfifo").arg(&fifo).status().unwrap().success());
    let mut jobs = OpenOptions::new().read(true).write(true).open(&fifo).unwrap();
    let other = turns(&gate);
    other.lock().unwrap();
    let mut command = gate_call(&gate, "diacraft-sim", "it");
    command.env("CARGO_MAKEFLAGS", format!("-j --jobserver-auth=fifo:{}", fifo.display()));
    let mut child = command.spawn().unwrap();
    // Read on a thread of its own: a gate that gives nothing fails here and does not hang the test.
    let (sender, receiver) = mpsc::channel();
    let mut reader = jobs.try_clone().unwrap();
    std::thread::spawn(move || {
        let mut token = [0];
        let _ = reader.read_exact(&mut token).map(|()| sender.send(token[0]));
    });
    assert_eq!(receiver.recv_timeout(Duration::from_secs(60)), Ok(b'|'), "the waiting compiler gives its token back");
    jobs.write_all(b"+").unwrap();
    other.unlock().unwrap();
    started(&mut child);
    // The token it took is gone: the next one in the pipe is the one written now.
    jobs.write_all(b"x").unwrap();
    let mut left = [0];
    jobs.read_exact(&mut left).unwrap();
    assert_eq!(&left, b"x", "the compiler took a token before it ran");
    end(child);
}

#[cfg(unix)]
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "a descriptor cargo hands down is opened by its name in /proc/self/fd, which only Linux has: elsewhere a waiting compiler keeps its job"
)]
fn the_jobserver_whose_descriptors_cargo_names_is_used() {
    let (mut reader, mut writer) = std::io::pipe().unwrap();
    let flags = format!("-j --jobserver-fds={0},{1} --jobserver-auth={0},{1}", reader.as_raw_fd(), writer.as_raw_fd());
    let jobs = Jobserver::named(&flags).expect("the descriptors of a pipe");
    jobs.give().unwrap();
    let mut token = [0];
    reader.read_exact(&mut token).unwrap();
    assert_eq!(&token, b"|");
    writer.write_all(b"+").unwrap();
    jobs.take().unwrap();
}

/// Numbers that name a file, not a pipe, are never written to.
#[cfg(unix)]
#[test]
fn what_is_no_pipe_is_no_jobserver() {
    let dir = crate::TempDir::new("gate-jobserver");
    dir.write("file", "");
    let file = OpenOptions::new().read(true).write(true).open(dir.path().join("file")).unwrap();
    let not_a_pipe = format!("--jobserver-auth={0},{0}", file.as_raw_fd());
    let not_a_fifo = format!("--jobserver-auth=fifo:{}", dir.path().join("file").display());
    for flags in ["", "-j4", "--jobserver-auth=-2,-2", "--jobserver-auth=fifo:/no/such/fifo", &not_a_pipe, &not_a_fifo] {
        assert!(Jobserver::named(flags).is_none(), "{flags}");
    }
}
