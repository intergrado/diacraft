use std::ffi::OsString;

use super::*;

/// The command lines `start_each` gave for `files`, of which every second start fails.
fn commands(files: &[PathBuf], program: std::io::Result<PathBuf>) -> Vec<Vec<OsString>> {
    let mut seen = Vec::new();
    start_each(files, program, |command| {
        seen.push(std::iter::once(command.get_program()).chain(command.get_args()).map(OsString::from).collect());
        if seen.len() % 2 == 0 { Err(std::io::Error::other("no more processes")) } else { Ok(()) }
    });
    seen
}

#[test]
fn each_file_that_waited_gets_a_start_of_its_own_and_one_that_fails_stops_no_other() {
    let files = ["/plans/a.vsdx", "/plans/-b.vsdx", "/plans/c d.vsdx"].map(PathBuf::from);
    let expected = files.each_ref().map(|file| vec![OsString::from("/opt/diacraft"), "--".into(), file.into()]);
    assert_eq!(commands(&files, Ok("/opt/diacraft".into())), expected);
}

#[test]
fn a_program_that_is_gone_starts_nothing() {
    assert!(commands(&["/plans/a.vsdx".into()], Err(std::io::Error::other("gone"))).is_empty());
}
