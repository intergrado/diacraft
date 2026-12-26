//! A start with a file gives it to the window that runs (`single_instance`), on Windows and Linux. The tests play both sides: later starts are threads of the test,
//! or processes of their own where one must die, and a frame of the window is a call.
//!
//! Every test has folders of its own and short waits. No test asserts how long something took: a limit only ends one that would hang.

use std::ffi::OsString;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::channel;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use diacraft_desktop::args::{Action, Environment, Options, parse_with};
use diacraft_desktop::single_instance::{Launch, Place, Running, Surroundings, TIMING, Timing, Transport, claim, handed_over_in};
use diacraft_ui_egui::{DocumentOpens, HandedOver};
use proptest::prelude::*;
use proptest::test_runner::{Config, TestRunner};
use serde_json::{Value, json};

use crate::{capture_logs, logged};

/// The waits of a test whose window answers: long, so that a loaded machine fails nothing.
const PATIENT: Timing =
    Timing { handoff: Duration::from_secs(60), silence: Duration::from_secs(60), frame: Duration::from_secs(60), request: Duration::from_secs(20) };

/// The waits of a test whose window does not.
const SHORT: Timing = Timing {
    handoff: Duration::from_millis(1500),
    silence: Duration::from_millis(300),
    frame: Duration::from_millis(400),
    request: Duration::from_millis(400),
};

/// The end of a wait that would hang.
const HANGS: Duration = Duration::from_secs(90);

/// The folder of the fixture below, which holds the lock until it is ended. Unset, the fixture does nothing.
const FIXTURE: &str = "DIACRAFT_INSTANCE_FIXTURE";

/// The folders of one test, which go with it.
struct Home(PathBuf);

/// A start that takes no part: its arguments, a variable, whether the program has the `portable` file, and the words of the log.
type Row = (&'static [&'static str], Option<(&'static str, &'static str)>, bool, &'static str);

impl Home {
    fn new() -> Home {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        // Short: a socket's path has room for about 100 bytes.
        let dir = std::env::temp_dir().join(format!("dc-one-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        Home(dir)
    }

    fn place(&self) -> Place {
        place_in(&self.0)
    }

    /// What the window's file says, as JSON.
    fn said(&self) -> Value {
        serde_json::from_slice(&std::fs::read(self.place().folder.join("instance.json")).unwrap()).unwrap()
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn place_in(dir: &Path) -> Place {
    #[cfg(unix)]
    let transport = Transport::Socket(dir.join("run"));
    #[cfg(not(unix))]
    let transport = Transport::Loopback;
    Place { folder: dir.join("settings"), transport, screen: "a screen".to_owned() }
}

fn files(names: &[&str]) -> HandedOver {
    let root = std::env::current_dir().unwrap();
    HandedOver { paths: names.iter().map(|name| root.join(name)).collect(), activation: None }
}

/// The first start: its window takes the files, once `opens` has frames.
fn first(place: &Place, opens: &DocumentOpens, timing: Timing) -> Running {
    match claim(place, &HandedOver::default(), opens, timing) {
        Launch::First(running) => running,
        Launch::HandedOver => panic!("nobody was there to take anything"),
        Launch::Apart(why) => panic!("{why}"),
    }
}

/// A later start with `files`, on a thread of its own.
fn start(place: &Place, files: HandedOver, timing: Timing) -> JoinHandle<Launch> {
    let place = place.clone();
    std::thread::spawn(move || claim(&place, &files, &DocumentOpens::default(), timing))
}

/// Draws frames of the window of `opens` until `done`.
fn frames_until(opens: &DocumentOpens, mut done: impl FnMut() -> bool) {
    let began = Instant::now();
    while !done() {
        assert!(began.elapsed() < HANGS, "the starts did not end");
        opens.frame();
        std::thread::sleep(Duration::from_millis(2));
    }
}

fn words(launch: &Launch) -> String {
    match launch {
        Launch::First(_) => "first".to_owned(),
        Launch::HandedOver => "handed over".to_owned(),
        Launch::Apart(why) => format!("apart: {why}"),
    }
}

/// A connection to the window as any program can make one, and the end of its first read: what the window answered before it closed.
#[cfg(unix)]
fn send(home: &Home, bytes: &[u8]) -> Vec<u8> {
    let socket = home.said()["socket"].as_str().unwrap().to_owned();
    talk(std::os::unix::net::UnixStream::connect(socket).unwrap(), bytes)
}

#[cfg(not(unix))]
fn send(home: &Home, bytes: &[u8]) -> Vec<u8> {
    let port = u16::try_from(home.said()["port"].as_u64().unwrap()).unwrap();
    talk(std::net::TcpStream::connect(("127.0.0.1", port)).unwrap(), bytes)
}

fn talk(mut stream: impl Read + Write, bytes: &[u8]) -> Vec<u8> {
    // The window may close at any byte: what it answered by then is what counts.
    let _ = stream.write_all(bytes);
    let mut answer = Vec::new();
    let _ = stream.read_to_end(&mut answer);
    answer
}

#[test]
fn the_second_start_hands_its_file_over_and_ends() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, PATIENT);
    let sent = HandedOver { activation: Some("kwin-12".to_owned()), ..files(&["Café \"1\" 100%.vsdx", "b.odg"]) };
    let second = start(&home.place(), sent.clone(), PATIENT);
    let mut taken = None;
    let began = Instant::now();
    // A start that ended with nothing taken has failed: there is nothing to wait for.
    while taken.is_none() && !second.is_finished() {
        assert!(began.elapsed() < HANGS, "no file came");
        taken = opens.frame();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(taken, Some(sent.clone()), "the paths and the token of the start");
    assert_eq!(words(&second.join().unwrap()), "handed over");
    assert_eq!(opens.open_all(), sent.paths);
}

#[test]
fn three_starts_at_once_leave_one_window_with_three_files() {
    let home = Home::new();
    let (tell, told) = channel();
    for name in ["a.vsdx", "b.vsdx", "c.vsdx"] {
        let (place, tell, opens) = (home.place(), tell.clone(), DocumentOpens::default());
        std::thread::spawn(move || {
            let launch = claim(&place, &files(&[name]), &opens, PATIENT);
            tell.send((name, launch, opens)).unwrap();
        });
    }
    // The first to end has the lock: the others wait for a frame of its window.
    let (own, launch, opens) = told.recv_timeout(HANGS).unwrap();
    assert_eq!(words(&launch), "first");
    let mut others = Vec::new();
    frames_until(&opens, || {
        others.extend(told.try_iter());
        others.len() == 2
    });
    assert_eq!(others.iter().map(|(_, launch, _)| words(launch)).collect::<Vec<_>>(), ["handed over", "handed over"]);
    let mut opened = opens.open_all();
    opened.extend(files(&[own]).paths);
    opened.sort();
    assert_eq!(opened, files(&["a.vsdx", "b.vsdx", "c.vsdx"]).paths);
}

#[test]
fn a_window_that_does_not_answer_leads_to_a_second_window_and_no_lost_file() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, SHORT);
    // No frame is drawn: the window hangs.
    let second = claim(&home.place(), &files(&["a.vsdx"]), &DocumentOpens::default(), SHORT);
    assert!(words(&second).starts_with("apart: the window that runs did not take the file"), "{}", words(&second));
    // It opened there, so the window does not open it as well when it comes to itself.
    assert_eq!(opens.frame(), None);
    assert_eq!(opens.open_all(), Vec::<PathBuf>::new());
}

#[test]
fn a_start_with_no_file_opens_a_window_of_its_own_at_once() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, PATIENT);
    // No frame is drawn, and the waits are long: it asks the window for nothing.
    let second = claim(&home.place(), &HandedOver::default(), &DocumentOpens::default(), PATIENT);
    assert_eq!(words(&second), "apart: it has no file to give to the window that runs");
}

#[test]
fn a_window_on_another_screen_is_left_alone() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, PATIENT);
    let elsewhere = Place { screen: "over the network".to_owned(), ..home.place() };
    let second = claim(&elsewhere, &files(&["a.vsdx"]), &DocumentOpens::default(), PATIENT);
    assert_eq!(words(&second), "apart: the window that runs did not take the file (it is on another screen)");
}

/// Not a test until [`FIXTURE`] names a folder: a window that runs there until its process is ended.
#[test]
fn fixture_window() {
    let Some(dir) = std::env::var_os(FIXTURE) else { return };
    let _running = first(&place_in(Path::new(&dir)), &DocumentOpens::default(), PATIENT);
    println!("@runs");
    std::io::stdout().flush().unwrap();
    std::thread::sleep(HANGS * 2);
}

#[test]
fn a_lock_left_by_a_dead_process_is_taken() {
    let home = Home::new();
    let mut dead = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "single_instance::fixture_window", "--nocapture", "--test-threads=1"])
        .env(FIXTURE, &home.0)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let runs = BufReader::new(dead.stdout.take().unwrap()).lines().any(|line| line.unwrap().contains("@runs"));
    let while_it_runs = claim(&home.place(), &HandedOver::default(), &DocumentOpens::default(), PATIENT);
    dead.kill().unwrap();
    dead.wait().unwrap();
    assert!(runs, "the fixture ended before it had the lock");
    assert_eq!(words(&while_it_runs), "apart: it has no file to give to the window that runs", "the lock is between processes");
    let left = home.said();
    let after = claim(&home.place(), &files(&["a.vsdx"]), &DocumentOpens::default(), PATIENT);
    assert_eq!(words(&after), "first");
    assert_ne!(home.said()["token"], left["token"], "and what the dead one left is not used again");
}

#[test]
fn the_lock_is_free_when_the_close_begins() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let mut running = first(&home.place(), &opens, PATIENT);
    opens.at_the_end(move |_| running.end());
    // One start waits for a frame when the window begins to close: it is not told that its file was taken.
    let waiting = start(&home.place(), files(&["a.vsdx"]), PATIENT);
    std::thread::sleep(Duration::from_millis(200));
    opens.end();
    assert_eq!(words(&waiting.join().unwrap()), "first", "it takes the place of the window that ends");
    let next = claim(&home.place(), &HandedOver::default(), &DocumentOpens::default(), PATIENT);
    assert_eq!(words(&next), "first", "and leaves it to the next when it ends itself");
}

#[test]
fn a_connection_that_says_nothing_holds_up_no_other() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, PATIENT);
    #[cfg(unix)]
    let _silent: Vec<_> = (0..3).map(|_| std::os::unix::net::UnixStream::connect(home.said()["socket"].as_str().unwrap()).unwrap()).collect();
    #[cfg(not(unix))]
    let _silent: Vec<_> =
        (0..3).map(|_| std::net::TcpStream::connect(("127.0.0.1", u16::try_from(home.said()["port"].as_u64().unwrap()).unwrap())).unwrap()).collect();
    let next = start(&home.place(), files(&["a.vsdx"]), PATIENT);
    frames_until(&opens, || next.is_finished());
    assert_eq!(words(&next.join().unwrap()), "handed over");
}

/// What is no request of a start of this person is closed without a word, and the window goes on.
#[test]
fn a_wrong_token_an_endless_line_and_a_request_with_other_keys_are_dropped() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, SHORT);
    let token = home.said()["token"].as_str().unwrap().to_owned();
    let file = files(&["a.vsdx"]).paths;
    let line = |value: Value| format!("{value}\n").into_bytes();
    let cases = [
        ("a wrong token", line(json!({"token": "0".repeat(64), "open": file, "wait_ms": 100}))),
        ("other keys", line(json!({"token": token, "open": file, "wait_ms": 100, "method": "app.quit"}))),
        ("a relative path", line(json!({"token": token, "open": ["a.vsdx"], "wait_ms": 100}))),
        ("an endless line", vec![b'x'; 6 * 1024 * 1024]),
        ("a line with no end", format!("{{\"token\": \"{token}\"").into_bytes()),
        ("a web page's request", b"POST / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n".to_vec()),
    ];
    for (what, bytes) in cases {
        assert_eq!(send(&home, &bytes), b"", "{what} is answered with nothing");
        assert_eq!(opens.frame(), None, "{what}");
    }
    let good = start(&home.place(), files(&["b.vsdx"]), PATIENT);
    frames_until(&opens, || good.is_finished());
    assert_eq!((words(&good.join().unwrap()), opens.open_all()), ("handed over".to_owned(), files(&["b.vsdx"]).paths));
}

#[test]
fn no_random_bytes_open_anything_or_stop_the_window() {
    let (home, opens) = (Home::new(), DocumentOpens::default());
    let _running = first(&home.place(), &opens, SHORT);
    let mut runner = TestRunner::new(Config { cases: 48, failure_persistence: None, ..Config::default() });
    let lines = prop::collection::vec(any::<u8>(), 0..2000).prop_map(|mut bytes| {
        bytes.push(b'\n');
        bytes
    });
    runner
        .run(&lines, |bytes| {
            prop_assert_eq!(send(&home, &bytes), Vec::<u8>::new());
            prop_assert_eq!(opens.frame(), None);
            Ok(())
        })
        .unwrap();
    let good = start(&home.place(), files(&["b.vsdx"]), PATIENT);
    frames_until(&opens, || good.is_finished());
    assert_eq!(words(&good.join().unwrap()), "handed over");
}

#[cfg(unix)]
#[test]
fn the_socket_and_the_file_with_the_token_are_the_person_s_alone() {
    use std::os::unix::fs::PermissionsExt;
    let mode = |path: &Path| std::fs::symlink_metadata(path).unwrap().permissions().mode() & 0o777;
    let (home, opens) = (Home::new(), DocumentOpens::default());
    // A folder that was open to others is closed to them.
    let run = home.0.join("run");
    std::fs::create_dir(&run).unwrap();
    std::fs::set_permissions(&run, std::fs::Permissions::from_mode(0o755)).unwrap();
    let mut running = first(&home.place(), &opens, PATIENT);
    let said = home.said();
    assert!(said.get("port").is_none(), "Linux listens on no port: {said}");
    let socket = PathBuf::from(said["socket"].as_str().unwrap());
    assert_eq!(socket.parent(), Some(run.as_path()));
    assert_eq!((mode(&run), mode(&socket), mode(&home.place().folder.join("instance.json"))), (0o700, 0o600, 0o600));
    running.end();
    assert!(!socket.exists() && !home.place().folder.join("instance.json").exists(), "they go with the window");
}

/// A folder that is a link leads elsewhere, perhaps to another person's: no window listens there.
#[cfg(unix)]
#[test]
fn a_runtime_folder_that_is_a_link_is_not_used() {
    let home = Home::new();
    std::fs::create_dir(home.0.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(home.0.join("elsewhere"), home.0.join("run")).unwrap();
    let launch = claim(&home.place(), &HandedOver::default(), &DocumentOpens::default(), PATIENT);
    assert!(words(&launch).starts_with("apart: no socket can be made in"), "{}", words(&launch));
    assert_eq!(std::fs::read_dir(home.0.join("elsewhere")).unwrap().count(), 0);
}

fn options(args: &[OsString], control_port: Option<&str>) -> Options {
    match parse_with(args.iter().cloned(), Environment { control_port: control_port.map(OsString::from), ..Environment::default() }).unwrap() {
        Action::Run(options) => options,
        other => panic!("{other:?}"),
    }
}

/// The starts with a process of their own, each with the words of the log.
#[test]
fn each_start_that_takes_no_part_says_why_in_the_log() {
    capture_logs();
    let home = Home::new();
    let portable = home.0.join("program");
    std::fs::create_dir(&portable).unwrap();
    std::fs::write(portable.join("portable"), "").unwrap();
    let settings = home.0.join("home");
    let session = |more: Option<&(&'static str, &'static str)>| {
        let mut variables = ["HOME", "APPDATA", "XDG_RUNTIME_DIR"].map(|name| (name, settings.clone().into_os_string())).to_vec();
        variables.extend(more.map(|(name, value)| (*name, OsString::from(value))));
        variables
    };
    let table: [Row; 10] = [
        (&["--new-window", "a.vsdx"], None, false, "--new-window asks for a window of its own"),
        (&["--control", "7997", "a.vsdx"], None, false, "a program drives it (--control or DIACRAFT_CONTROL_PORT)"),
        (&["--reset-graphics", "a.vsdx"], None, false, "--reset-graphics holds for one start"),
        (&["--lang", "en", "a.vsdx"], None, false, "--lang or DIACRAFT_LANG holds for one start"),
        (&["a.vsdx"], Some(("DIACRAFT_CONFIG_DIR", "/elsewhere")), false, "DIACRAFT_CONFIG_DIR gives it settings of its own"),
        (&["a.vsdx"], Some(("DIACRAFT_CONFIG_DIR", "")), false, "DIACRAFT_CONFIG_DIR gives it settings of its own"),
        (&["a.vsdx"], Some(("DIACRAFT_NO_PREFS", "")), false, "DIACRAFT_NO_PREFS keeps it from writing anything"),
        (&["a.vsdx"], Some(("DIACRAFT_I18N_DIR", "/words")), false, "DIACRAFT_I18N_DIR holds for one start"),
        (&["a.vsdx"], Some(("DIACRAFT_GPU_PROBE_FAIL", "UHD:abort")), false, "DIACRAFT_GPU_PROBE_FAIL holds for one start"),
        (&["a.vsdx"], None, true, "the file named portable gives it settings of its own"),
    ];
    for (args, variable, is_portable, why) in table {
        let variables = session(variable.as_ref());
        let env = |name: &str| variables.iter().find(|(key, _)| *key == name).map(|(_, value)| value.clone());
        let around = Surroundings { env: &env, exe_dir: is_portable.then_some(portable.as_path()) };
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        let before = logged().len();
        assert!(!handed_over_in(&options(&args, None), &DocumentOpens::default(), &around, SHORT), "{why}");
        let said = format!("INFO this start hands no file over and takes none: {why}");
        assert!(logged()[before..].contains(&said), "{why}: {:?}", &logged()[before..]);
        assert!(!settings.exists(), "{why}: it leaves nothing on the disk");
    }
    // The variable of the port counts as the option does.
    assert_eq!(options(&["a.vsdx".into()], Some("7997")).control_port, Some(7997));
    // And a start that is told none of these takes part.
    let variables = session(None);
    let env = |name: &str| variables.iter().find(|(key, _)| *key == name).map(|(_, value)| value.clone());
    let opens = DocumentOpens::default();
    assert!(!handed_over_in(&options(&[], None), &opens, &Surroundings { env: &env, exe_dir: None }, SHORT));
    assert!(logged().contains(&"INFO a file that is opened from now on opens in this window".to_owned()));
    opens.end();
}

/// The whole way of the program: the first start opens a window, the second ends, and a third opens its own once the first has ended.
#[test]
fn a_start_of_the_program_ends_only_when_the_window_has_its_file() {
    let home = Home::new();
    let variables = ["HOME", "APPDATA", "XDG_RUNTIME_DIR"].map(|name| (name, home.0.clone().into_os_string()));
    let handed_over = move |args: &[&str], opens: &DocumentOpens| {
        let env = |name: &str| variables.iter().find(|(key, _)| *key == name).map(|(_, value)| value.clone());
        let args: Vec<OsString> = args.iter().map(OsString::from).collect();
        handed_over_in(&options(&args, None), opens, &Surroundings { env: &env, exe_dir: None }, PATIENT)
    };
    let opens = DocumentOpens::default();
    assert!(!handed_over(&[], &opens), "the first has a window");
    let second = {
        let handed_over = handed_over.clone();
        std::thread::spawn(move || handed_over(&["plan.vsdx"], &DocumentOpens::default()))
    };
    frames_until(&opens, || second.is_finished());
    assert!(second.join().unwrap(), "the second ends");
    assert_eq!(opens.open_all(), files(&["plan.vsdx"]).paths);
    opens.end();
    let third = DocumentOpens::default();
    assert!(!handed_over(&["plan.vsdx"], &third), "the third has a window, and opens its file itself");
    third.end();
}

/// A window that is only just being made has time to answer before a start gives up, and the start hears of it.
#[test]
fn the_waits_of_the_program_fit_into_each_other() {
    assert!(TIMING.frame < TIMING.handoff && TIMING.silence < TIMING.handoff && TIMING.request < TIMING.frame);
}
