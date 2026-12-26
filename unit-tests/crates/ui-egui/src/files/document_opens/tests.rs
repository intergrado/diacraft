use std::thread::JoinHandle;

use super::*;

/// How long a hand-over waits where a frame is to take it: a hang ends the test, and no test waits so long otherwise.
const LONG: Duration = Duration::from_secs(60);

fn files(names: &[&str]) -> HandedOver {
    let root = std::env::current_dir().unwrap();
    HandedOver { paths: names.iter().map(|name| root.join(name)).collect(), activation: None }
}

/// Offers `files` on a thread of its own, as another start's connection does, and returns once they wait for a frame.
fn offered(opens: &DocumentOpens, files: HandedOver) -> JoinHandle<bool> {
    let before = opens.0.lock().unwrap().offers.len();
    let sender = opens.clone();
    let thread = std::thread::spawn(move || sender.hand_over(files, LONG));
    while opens.0.lock().unwrap().offers.len() == before {
        assert!(!thread.is_finished(), "the hand-over ended before it was offered");
        std::thread::yield_now();
    }
    thread
}

#[test]
fn the_oldest_paths_survive_overflow_and_the_warning_keeps_its_place() {
    let opens = DocumentOpens::default();
    let root = std::env::current_dir().unwrap();
    for n in 0..MAX_PENDING + 100 {
        opens.push(&root.join(n.to_string()));
    }
    assert_eq!(opens.next(), Some(Request::Open(root.join("0"))));
    assert_eq!(opens.next(), Some(Request::Open(root.join("1"))));
    opens.push(&root.join("after"));
    for n in 2..MAX_PENDING {
        assert_eq!(opens.next(), Some(Request::Open(root.join(n.to_string()))));
    }
    assert_eq!(opens.next(), Some(Request::Full));
    assert_eq!(opens.next(), Some(Request::Open(root.join("after"))));
    assert_eq!(opens.next(), None);
}

#[test]
fn a_bad_path_is_reported_in_order_and_never_reinterpreted_as_a_local_name() {
    let opens = DocumentOpens::default();
    let root = std::env::current_dir().unwrap();
    for path in [PathBuf::new(), PathBuf::from("https://example.org/a.diacraft"), root.join("bad\0name"), root.join("x".repeat(MAX_PATH_BYTES))] {
        opens.push(&path);
        assert!(matches!(opens.next(), Some(Request::Refused(_))));
    }
    let path = root.join("Café + 100%20 #.diacraft");
    opens.push(&path);
    assert_eq!(opens.next(), Some(Request::Open(path)));
}

#[test]
fn an_event_wakes_the_attached_idle_window_and_decoder_errors_keep_their_place() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let opens = DocumentOpens::default();
    let ctx = Context::default();
    let _app = DiacraftApp::new(diacraft_engine::Session::new(), None).with_document_opens(opens.clone(), &ctx);
    for _ in 0..4 {
        let mut frame = ctx.run_ui(egui::RawInput::default(), |_| {});
        frame.textures_delta.clear();
    }
    let woke = Arc::new(AtomicBool::new(false));
    let called = Arc::clone(&woke);
    ctx.set_request_repaint_callback(move |_| called.store(true, Ordering::SeqCst));
    let path = std::env::current_dir().unwrap().join("warm.diacraft");
    opens.push(&path);
    opens.reject("not a local file URL");
    assert!(woke.load(Ordering::SeqCst), "a parked event loop must receive a repaint request");
    assert_eq!(opens.next(), Some(Request::Open(path)));
    assert!(matches!(opens.next(), Some(Request::Refused(reason)) if reason.contains("not a local file URL")));
}

#[cfg(unix)]
#[test]
fn non_utf8_file_names_reach_the_reader_byte_for_byte() {
    use std::os::unix::ffi::OsStrExt;
    let opens = DocumentOpens::default();
    let path = Path::new(std::ffi::OsStr::from_bytes(b"/test/A\xff.diacraft"));
    opens.push(path);
    assert_eq!(opens.next(), Some(Request::Open(path.to_owned())));
}

#[test]
fn a_hand_over_is_answered_when_a_frame_queues_its_files() {
    let opens = DocumentOpens::default();
    let both = HandedOver { activation: Some("token".to_owned()), ..files(&["a.diacraft", "b.diacraft"]) };
    let other_start = offered(&opens, both.clone());
    assert!(!opens.waiting(), "nothing is queued before a frame takes it");
    assert_eq!(opens.take_offers(), Some(both.clone()));
    assert!(other_start.join().unwrap());
    for path in both.paths {
        assert_eq!(opens.next(), Some(Request::Open(path)));
    }
    assert_eq!((opens.next(), opens.take_offers()), (None, None));
}

#[test]
fn a_hand_over_no_frame_takes_is_withdrawn_and_never_opens_here() {
    let opens = DocumentOpens::default();
    assert!(!opens.hand_over(files(&["a.diacraft"]), Duration::ZERO));
    assert_eq!((opens.take_offers(), opens.next()), (None, None));
}

#[test]
fn a_hand_over_waits_whole_for_room_in_the_queue() {
    let opens = DocumentOpens::default();
    for n in 0..MAX_PENDING - 1 {
        opens.push(&std::env::current_dir().unwrap().join(n.to_string()));
    }
    let other_start = offered(&opens, files(&["a.diacraft", "b.diacraft"]));
    assert_eq!(opens.take_offers(), None, "there is room for one");
    assert!(opens.next().is_some());
    assert_eq!(opens.take_offers().map(|taken| taken.paths.len()), Some(2));
    assert!(other_start.join().unwrap());
    // One that no queue can hold is refused at once, and so nobody is told that it was taken.
    let many: Vec<String> = (0..=MAX_PENDING).map(|n| n.to_string()).collect();
    assert!(!opens.hand_over(files(&many.iter().map(String::as_str).collect::<Vec<_>>()), LONG));
}

#[test]
fn the_end_refuses_what_waits_and_gives_back_what_was_taken_and_not_opened() {
    let opens = DocumentOpens::default();
    let given_back = Arc::new(Mutex::new(Vec::new()));
    let hook = Arc::clone(&given_back);
    opens.at_the_end(move |left| hook.lock().unwrap().push(left));
    let taken = offered(&opens, files(&["taken.diacraft"]));
    assert!(opens.take_offers().is_some());
    assert!(taken.join().unwrap());
    opens.push_dropped(&std::env::current_dir().unwrap().join("dropped.diacraft"));
    let waiting = offered(&opens, files(&["waiting.diacraft"]));
    opens.end();
    assert!(!waiting.join().unwrap(), "its start opens it");
    assert!(!opens.hand_over(files(&["late.diacraft"]), LONG), "nothing is taken after the end");
    opens.end();
    assert_eq!(*given_back.lock().unwrap(), [files(&["taken.diacraft"]).paths], "once, and a file dropped on the window is not started for");
}
