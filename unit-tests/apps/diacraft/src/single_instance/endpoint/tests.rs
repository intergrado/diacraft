use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// A folder of the test's own, which goes with it.
struct Folder(std::path::PathBuf);

impl Folder {
    fn new() -> Folder {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!("dc-end-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::SeqCst)));
        std::fs::create_dir_all(&dir).unwrap();
        Folder(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn endpoint(at: At) -> Endpoint {
    Endpoint { at, token: token::fresh().unwrap(), screen: "wayland-0 :0".to_owned() }
}

#[test]
fn the_file_reads_back_and_the_next_one_takes_its_place() {
    let folder = Folder::new();
    assert_eq!(Endpoint::read(&folder.0), None, "no window has run here");
    for written in [endpoint(At::Port(51_234)), endpoint(At::Port(1))] {
        written.write(&folder.0).unwrap();
        assert_eq!(Endpoint::read(&folder.0), Some(written));
    }
    assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 1, "nothing half made is left");
    Endpoint::clear(&folder.0);
    assert_eq!(std::fs::read_dir(&folder.0).unwrap().count(), 0);
}

#[test]
fn a_file_that_says_anything_else_says_nothing() {
    let folder = Folder::new();
    let token = token::fresh().unwrap();
    let cases = [
        String::new(),
        "[]".to_owned(),
        "not JSON".to_owned(),
        json!({"port": 7000, "screen": ""}).to_string(),
        json!({"port": 7000, "token": "short", "screen": ""}).to_string(),
        json!({"port": 7000, "token": token}).to_string(),
        json!({"port": 70_000, "token": token, "screen": ""}).to_string(),
        json!({"port": "7000", "token": token, "screen": ""}).to_string(),
        json!({"token": token, "screen": ""}).to_string(),
        json!({"port": 7000, "token": token, "screen": "x".repeat(20_000)}).to_string(),
    ];
    for text in cases {
        std::fs::write(folder.0.join(FILE), &text).unwrap();
        assert_eq!(Endpoint::read(&folder.0), None, "{}", &text[..text.len().min(80)]);
    }
}

#[cfg(unix)]
#[test]
fn the_file_is_the_person_s_alone_whatever_a_crash_left() {
    use std::os::unix::fs::PermissionsExt;
    let folder = Folder::new();
    // Half made by a start that crashed, and open to everybody.
    let left = folder.0.join(format!("{FILE}.{}.new", std::process::id()));
    std::fs::write(&left, "{}").unwrap();
    std::fs::set_permissions(&left, std::fs::Permissions::from_mode(0o644)).unwrap();
    endpoint(At::Port(1)).write(&folder.0).unwrap();
    assert_eq!(std::fs::metadata(folder.0.join(FILE)).unwrap().permissions().mode() & 0o777, 0o600);
}

/// The file is only a file: the one place it names is taken away when it is a socket of a window, and nothing else is.
#[cfg(unix)]
#[test]
fn only_a_socket_of_a_window_is_taken_away_with_the_file() {
    let folder = Folder::new();
    let (ours, other, plain) = (folder.0.join("instance-1.sock"), folder.0.join("bus.sock"), folder.0.join("instance-2.sock"));
    let _listeners = [&ours, &other].map(|path| std::os::unix::net::UnixListener::bind(path).unwrap());
    std::fs::write(&plain, "a plain file").unwrap();
    for (socket, stays) in [(&ours, false), (&other, true), (&plain, true)] {
        endpoint(At::Socket(socket.clone())).write(&folder.0).unwrap();
        Endpoint::clear(&folder.0);
        assert_eq!((socket.exists(), folder.0.join(FILE).exists()), (stays, false), "{}", socket.display());
    }
}
