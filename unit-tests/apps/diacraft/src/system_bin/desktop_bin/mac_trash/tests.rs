use std::path::{Path, PathBuf};

use super::super::super::tests::offered;
#[cfg(unix)]
use super::super::super::tests::scratch;
use super::*;

const SYSTEM_WORDS: &str = "The operation could not be completed. (NSCocoaErrorDomain error 3328.)";

/// A disk the system finds a Trash for: the file may be moved, and the system is asked about the path made whole.
#[test]
fn a_disk_with_a_trash_lets_the_file_be_moved() {
    let asked = std::cell::RefCell::new(Vec::new());
    let verdict = trash_check(
        Path::new("/Volumes/stick/plan.vsdx"),
        |chosen| Some(Path::new("/private").join(chosen.strip_prefix("/").unwrap())),
        |whole| {
            asked.borrow_mut().push(whole.to_owned());
            Ok(())
        },
        |_| panic!("a disk with a Trash is not asked about"),
    );
    assert_eq!(asked.into_inner(), [PathBuf::from("/private/Volumes/stick/plan.vsdx")]);
    assert_eq!(verdict, None);
}

/// A share the system finds no Trash for: a permanent delete is offered, in words of ours and none of the system's.
#[test]
fn a_disk_with_no_trash_is_offered_a_permanent_delete_in_words_of_ours() {
    let verdict = trash_check(Path::new("/Volumes/share/plan.vsdx"), |chosen| Some(chosen.to_owned()), |_| Err(SYSTEM_WORDS.to_owned()), |_| false);
    assert_eq!(offered(verdict), "no Trash was found for the disk it is on");
}

/// A disk of this machine that has no Trash folder yet has none to name, and Finder makes one when it takes a file: the file may be moved, and the disk is asked
/// about by the path made whole.
#[test]
fn a_disk_of_this_machine_with_no_trash_folder_yet_is_given_to_finder() {
    let asked = std::cell::RefCell::new(Vec::new());
    let verdict = trash_check(
        Path::new("/Volumes/stick/plan.vsdx"),
        |chosen| Some(chosen.to_owned()),
        |_| Err(SYSTEM_WORDS.to_owned()),
        |whole| {
            asked.borrow_mut().push(whole.to_owned());
            true
        },
    );
    assert_eq!(verdict, None);
    assert_eq!(asked.into_inner(), [PathBuf::from("/Volumes/stick/plan.vsdx")]);
}

/// A folder that cannot be made whole is a plain refusal in the words of Windows' check, and the system is not asked.
#[test]
fn a_folder_that_cannot_be_reached_is_a_plain_refusal_and_the_system_is_not_asked() {
    let verdict = trash_check(Path::new("/gone/plan.vsdx"), |_| None, |_| panic!("the system was asked"), |_| panic!("the disk was asked about"));
    assert_eq!(verdict, Some(Verdict::Refused("its folder could not be reached".to_owned())));
}

/// A link is judged by the folder it is in, not by where its target is (on another disk, perhaps): the folder is made whole and the link's own name is kept.
#[cfg(unix)]
#[test]
fn a_link_is_judged_by_the_folder_it_is_in() {
    let dir = scratch("link-folder");
    let (inside, elsewhere) = (dir.join("inside"), dir.join("elsewhere"));
    std::fs::create_dir_all(&inside).unwrap();
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("plan.vsdx"), b"x").unwrap();
    let link = inside.join("link.vsdx");
    std::os::unix::fs::symlink(elsewhere.join("plan.vsdx"), &link).unwrap();
    let asked = std::cell::RefCell::new(Vec::new());
    let verdict = trash_check(
        &link,
        folder_made_whole,
        |whole| {
            asked.borrow_mut().push(whole.to_owned());
            Ok(())
        },
        |_| panic!("a disk with a Trash is not asked about"),
    );
    assert_eq!(asked.into_inner(), [std::fs::canonicalize(&inside).unwrap().join("link.vsdx")]);
    assert_eq!(verdict, None);
    std::fs::remove_dir_all(&dir).ok();
}

/// A folder that leads elsewhere is made whole to where it leads, and a path in no folder has none to make whole.
#[cfg(unix)]
#[test]
fn a_folder_that_is_a_link_is_made_whole_to_where_it_leads() {
    let dir = scratch("folder-link");
    let real = dir.join("real");
    std::fs::create_dir_all(&real).unwrap();
    let through = dir.join("through");
    std::os::unix::fs::symlink(&real, &through).unwrap();
    assert_eq!(folder_made_whole(&through.join("plan.vsdx")), Some(std::fs::canonicalize(&real).unwrap().join("plan.vsdx")));
    assert_eq!(folder_made_whole(&dir.join("gone").join("plan.vsdx")), None);
    assert_eq!(folder_made_whole(Path::new("/")), None);
    std::fs::remove_dir_all(&dir).ok();
}
