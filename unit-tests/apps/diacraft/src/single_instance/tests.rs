use std::ffi::OsString;
#[cfg(target_os = "linux")]
use std::path::PathBuf;

use super::*;
use crate::args::{Action, parse};

fn options(args: &[&str]) -> Options {
    match parse(args.iter().map(|arg| (*arg).to_owned()), None).unwrap() {
        Action::Run(options) => options,
        other => panic!("{other:?}"),
    }
}

fn asked(args: &[&str], variables: &[(&str, &str)]) -> Result<(Place, HandedOver), String> {
    let env = |name: &str| variables.iter().find(|(key, _)| *key == name).map(|(_, value)| OsString::from(value));
    let (options, around) = (options(args), Surroundings { env: &env, exe_dir: None });
    part::place(&options, &around).and_then(|place| Ok((place, part::files(&options, &around)?)))
}

#[cfg(target_os = "linux")]
#[test]
fn a_start_on_linux_meets_the_others_in_the_settings_folder_and_the_runtime_folder() {
    let session = [("HOME", "/home/a"), ("XDG_RUNTIME_DIR", "/run/user/7"), ("WAYLAND_DISPLAY", "wayland-0"), ("DISPLAY", ":1")];
    let (place, files) = asked(&[], &session).unwrap();
    let transport = Transport::Socket("/run/user/7/diacraft".into());
    let expected = Place { folder: "/home/a/.config/diacraft".into(), transport, screen: "wayland-0 :1".to_owned() };
    assert_eq!((place, files), (expected, HandedOver::default()));
    // With no folder that is the person's alone there is no socket.
    for runtime in [None, Some(""), Some("run/user/7")] {
        let mut variables = vec![("HOME", "/home/a")];
        variables.extend(runtime.map(|dir| ("XDG_RUNTIME_DIR", dir)));
        assert_eq!(asked(&[], &variables), Err("XDG_RUNTIME_DIR names no folder".to_owned()), "{runtime:?}");
    }
}

#[cfg(windows)]
#[test]
fn a_start_on_windows_meets_the_others_in_the_settings_folder_and_on_the_loopback() {
    let (place, _) = asked(&[], &[("APPDATA", "C:\\Users\\a\\AppData\\Roaming")]).unwrap();
    let expected = Place { folder: "C:\\Users\\a\\AppData\\Roaming\\diacraft".into(), transport: Transport::Loopback, screen: String::new() };
    assert_eq!(place, expected);
}

/// The window that runs has another current folder, so a name typed in a terminal is sent as a whole path.
#[cfg(target_os = "linux")]
#[test]
fn a_file_is_handed_over_by_its_whole_path_with_the_token_of_the_start() {
    let session = |token: &'static str| [("HOME", "/home/a"), ("XDG_RUNTIME_DIR", "/run/user/7"), ("XDG_ACTIVATION_TOKEN", token)];
    let here: PathBuf = std::env::current_dir().unwrap().join("plan.vsdx");
    let (_, files) = asked(&["plan.vsdx"], &session("kwin-12")).unwrap();
    assert_eq!(files, HandedOver { paths: vec![here.clone()], activation: Some("kwin-12".to_owned()) });
    for no_token in ["", "two\nlines"] {
        let (_, files) = asked(&["plan.vsdx"], &session(no_token)).unwrap();
        assert_eq!(files, HandedOver { paths: vec![here.clone()], activation: None }, "{no_token:?}");
    }
    assert!(asked(&[""], &session("")).is_err(), "a name of nothing is no file of any window");
}
