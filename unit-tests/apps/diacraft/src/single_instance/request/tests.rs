use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::*;

const TOKEN: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn path(name: &str) -> PathBuf {
    std::env::current_dir().unwrap().join(name)
}

fn request(names: &[&str], activation: Option<&str>) -> Request {
    let files = HandedOver { paths: names.iter().map(|name| path(name)).collect(), activation: activation.map(str::to_owned) };
    Request { files, wait: Duration::from_millis(250) }
}

/// The request for `a.vsdx` as JSON, with `change` made to it.
fn changed(change: impl FnOnce(&mut Map<String, Value>)) -> Vec<u8> {
    let mut said: Value = serde_json::from_slice(&request(&["a.vsdx"], None).line(TOKEN).unwrap()).unwrap();
    change(said.as_object_mut().unwrap());
    said.to_string().into_bytes()
}

#[test]
fn a_request_reads_back_as_it_was_written() {
    for asked in [request(&["a.vsdx"], None), request(&["Café \"#1\" 100%.odg", "\\ b.vsdx", "本.diacraft"], Some("kwin-7_TIME12"))] {
        assert_eq!(Request::read(&asked.line(TOKEN).unwrap(), TOKEN), Some(asked));
    }
}

#[test]
fn a_request_that_is_not_one_of_ours_is_not_read() {
    assert!(Request::read(&changed(|_| ()), TOKEN).is_some(), "unchanged it is one");
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("another token", changed(|said| drop(said.insert("token".to_owned(), json!("f".repeat(64)))))),
        ("no token", changed(|said| drop(said.remove("token")))),
        ("a token that is no text", changed(|said| drop(said.insert("token".to_owned(), json!(5))))),
        ("another key", changed(|said| drop(said.insert("run".to_owned(), json!("app.quit"))))),
        ("no files", changed(|said| drop(said.insert("open".to_owned(), json!([]))))),
        ("no list", changed(|said| drop(said.insert("open".to_owned(), json!(path("a.vsdx")))))),
        ("a file that is no text", changed(|said| drop(said.insert("open".to_owned(), json!([1]))))),
        ("a relative path", changed(|said| drop(said.insert("open".to_owned(), json!(["a.vsdx"]))))),
        ("an address", changed(|said| drop(said.insert("open".to_owned(), json!(["https://example.org/a.vsdx"]))))),
        ("a zero byte", changed(|said| drop(said.insert("open".to_owned(), json!([path("a\0.vsdx")]))))),
        ("no wait", changed(|said| drop(said.remove("wait_ms")))),
        ("a wait before now", changed(|said| drop(said.insert("wait_ms".to_owned(), json!(-1))))),
        ("a list as an activation token", changed(|said| drop(said.insert("activation".to_owned(), json!([]))))),
        ("an activation token of two lines", changed(|said| drop(said.insert("activation".to_owned(), json!("a\nb"))))),
        ("a long activation token", changed(|said| drop(said.insert("activation".to_owned(), json!("a".repeat(MOST_ACTIVATION + 1)))))),
        ("a list", b"[]".to_vec()),
        ("nothing", Vec::new()),
        ("not JSON", b"GET / HTTP/1.1".to_vec()),
        ("deep nesting", b"[".repeat(100_000)),
    ];
    for (what, line) in cases {
        assert_eq!(Request::read(&line, TOKEN), None, "{what}");
    }
}

#[test]
fn a_request_holds_as_many_files_and_as_long_paths_as_the_window_takes_and_no_more() {
    let root = path("");
    let longest = |more: usize| root.join("x".repeat(DocumentOpens::MOST_PATH_BYTES + more - root.join("").as_os_str().len()));
    let of = |paths: Vec<PathBuf>| Request { files: HandedOver { paths, activation: None }, wait: Duration::ZERO };
    let most = of(vec![longest(0); DocumentOpens::MOST_WAITING]);
    let line = most.line(TOKEN).expect("the most files with the longest paths");
    assert!(line.len() <= MOST_BYTES);
    assert_eq!(Request::read(&line, TOKEN), Some(most));
    let too_many = vec![root.clone(); DocumentOpens::MOST_WAITING + 1];
    for refused in [Vec::new(), too_many, vec![longest(1)], vec![PathBuf::from("a.vsdx")]] {
        assert_eq!(of(refused).line(TOKEN), None);
    }
    let many = json!({"token": TOKEN, "wait_ms": 1, "open": vec![root.clone(); DocumentOpens::MOST_WAITING + 1]});
    assert_eq!(Request::read(many.to_string().as_bytes(), TOKEN), None);
    let long = json!({"token": TOKEN, "wait_ms": 1, "open": [longest(1)]});
    assert_eq!(Request::read(long.to_string().as_bytes(), TOKEN), None);
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    /// Whatever the bytes, nothing is read without the token, and nothing panics.
    #[test]
    fn no_bytes_are_a_request_without_the_token(bytes in prop::collection::vec(any::<u8>(), 0..400)) {
        prop_assert_eq!(Request::read(&bytes, TOKEN), None);
    }

    /// With the token, whatever else a line says: what is read holds only files the window takes.
    #[test]
    fn what_is_read_is_only_what_the_window_takes(
        name in ".{0,40}",
        rooted in any::<bool>(),
        wait in any::<i64>(),
        activation in prop::option::of(".{0,40}"),
    ) {
        let file = if rooted { format!("{}{name}", path("").display()) } else { name };
        let mut said = json!({"token": TOKEN, "open": [file], "wait_ms": wait});
        if let Some(token) = &activation {
            said["activation"] = json!(token);
        }
        if let Some(read) = Request::read(said.to_string().as_bytes(), TOKEN) {
            prop_assert!(wait >= 0 && read.files.paths.iter().all(|path| DocumentOpens::takes(path)));
            prop_assert!(read.files.activation.iter().all(|token| is_activation(token)));
            prop_assert_eq!(&read.files.activation, &activation);
        }
    }
}
