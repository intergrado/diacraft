//! The desktop's opener of a written picture or PDF: what it refuses and what it hands to the system's program. Nothing is started.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::OpenError;

use super::*;

/// A folder of this test's own, gone when it is dropped.
struct Scratch(PathBuf);

/// What the test's start was given.
type Started = Arc<Mutex<Vec<PathBuf>>>;

impl Scratch {
    fn new(what: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("diacraft-open-written-{what}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }

    /// A file of `name` in the folder, written.
    fn file(&self, name: &str) -> PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, b"x").unwrap();
        path
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).ok();
    }
}

fn recording(started: &Started) -> FileOpener {
    let started = Arc::clone(started);
    opener_with(move |path| {
        started.lock().unwrap().push(path.to_path_buf());
        Ok(())
    })
}

#[track_caller]
fn refused(shows: &FileOpener, path: &Path) {
    assert!(matches!(shows(path), Err(OpenError::Refused(_))), "{}: {:?}", path.display(), shows(path));
}

#[test]
fn a_picture_or_a_pdf_that_was_written_is_handed_over_once_in_any_case_of_its_type() {
    let (dir, started) = (Scratch::new("types"), Started::default());
    let shows = recording(&started);
    let names = [
        "a.png", "a.jpg", "a.jpeg", "a.jpe", "a.jfif", "a.gif", "a.tif", "a.tiff", "a.bmp", "a.dib", "a.svg", "a.svgz", "a.emf", "a.emz", "a.wmf",
        "a.wmz", "a.pdf", "B.PNG",
    ];
    for name in names {
        let path = dir.file(name);
        assert_eq!(shows(&path), Ok(()), "{name}");
        assert_eq!(started.lock().unwrap().pop(), Some(path), "{name}");
    }
}

#[test]
fn a_relative_path_a_missing_file_a_folder_and_other_types_are_refused_and_nothing_is_started() {
    let (dir, started) = (Scratch::new("refused"), Started::default());
    let shows = recording(&started);
    refused(&shows, Path::new("plan.png"));
    refused(&shows, &dir.0.join("gone.png"));
    std::fs::create_dir(dir.0.join("folder.png")).unwrap();
    refused(&shows, &dir.0.join("folder.png"));
    for name in ["run.sh", "start.desktop", "setup.exe", "page.html", "plan", "plan.png.sh"] {
        refused(&shows, &dir.file(name));
    }
    assert!(started.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn a_link_is_refused_even_to_a_picture() {
    let (dir, started) = (Scratch::new("link"), Started::default());
    let shows = recording(&started);
    let real = dir.file("real.png");
    let link = dir.0.join("link.png");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    refused(&shows, &link);
    assert!(started.lock().unwrap().is_empty());
}

#[test]
fn a_start_that_fails_is_a_program_that_was_not_started() {
    let dir = Scratch::new("fails");
    let shows = opener_with(|_| Err("no program".to_owned()));
    assert_eq!(shows(&dir.file("a.png")), Err(OpenError::NotStarted("no program".to_owned())));
}

/// The path is one argument of the system's program, whatever its name holds, and there is no shell between them.
#[cfg(unix)]
#[test]
fn the_path_is_one_argument_for_a_name_with_spaces_quotes_and_a_leading_dash() {
    for name in ["my plan.png", "a \"quoted\" 'name'.png", "-rf $(x) ;&.png"] {
        let path = PathBuf::from("/tmp/a folder").join(name);
        let command = command_for(&path);
        assert_eq!(command.get_args().collect::<Vec<_>>(), [path.as_os_str()], "{name}");
        let program = if cfg!(target_os = "macos") { "/usr/bin/open" } else { "xdg-open" };
        assert_eq!(command.get_program(), program);
    }
}
