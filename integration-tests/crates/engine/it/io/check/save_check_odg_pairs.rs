//! **Two edits of a drawing's look, one after the other, are both saved into its `.odg` file, whatever the file is and whatever stands in its styles.** Each file is opened, edited, saved, opened again, edited again and saved again, for
//! every ordered pair of the ordinary edits of a look: no save is refused, and the drawing read from each file is the drawing that was saved. What the first save writes beside the markup is what the second one is held against.
//!
//! The box is a group in some of the files, whose data in DiaCraft's document file is found by its name: a new name is one of the edits.
//!
//! The files of other programs are composed here. Their looks stand in common styles, which say what an edit writes into the shape's own style as well: a fill, none, a hatch, a gradient, a picture, and a fill two styles above.

mod edits;
mod files;

use diacraft_engine::Session;
use serde_json::json;

use crate::io::check::save_check_odg_splice::names_nothing;
use crate::io::formats::odgfile::odg_file::found_by_the_check;
use crate::support::native_common::{Dir, opened};
use edits::{EDITS, Edit};
use files::Start;

/// A test for each file and each quarter of the first edits, so that none takes long on a slow machine.
macro_rules! every_pair {
    ($($name:ident: $start:expr;)*) => {$(
        mod $name {
            use super::{EDITS, files, pairs};

            #[test]
            fn after_one_of_the_first_edits() {
                let made = pairs(&$start, &EDITS[..EDITS.len() / 4]);
                assert!(made > 40, "{made} pairs");
            }

            #[test]
            fn after_one_of_the_next_edits() {
                let made = pairs(&$start, &EDITS[EDITS.len() / 4..EDITS.len() / 2]);
                assert!(made > 40, "{made} pairs");
            }

            #[test]
            fn after_one_of_the_later_edits() {
                let made = pairs(&$start, &EDITS[EDITS.len() / 2..EDITS.len() * 3 / 4]);
                assert!(made > 40, "{made} pairs");
            }

            #[test]
            fn after_one_of_the_last_edits() {
                let made = pairs(&$start, &EDITS[EDITS.len() * 3 / 4..]);
                assert!(made > 40, "{made} pairs");
            }
        }
    )*};
}

every_pair! {
    a_file_of_another_program: files::foreign(files::SOLID);
    a_file_whose_words_run_down: files::words_down();
    a_file_whose_style_has_no_fill: files::foreign(files::NO_FILL);
    a_file_whose_style_has_a_hatch: files::foreign(files::HATCH);
    a_file_whose_style_has_a_gradient: files::foreign(files::GRADIENT);
    a_file_whose_style_has_a_picture: files::foreign(files::PICTURE);
    a_file_whose_shapes_have_two_styles_above: files::two_styles_above();
    a_file_whose_shapes_have_a_shadow_said_twice: files::a_shadow_said_twice();
    a_file_of_another_program_with_a_theme_and_a_shadow_said_twice: files::with_a_theme(files::a_shadow_said_twice());
    a_file_whose_shapes_have_a_dash_and_no_cap: files::dashed(true);
    a_file_whose_style_has_a_dash_and_no_cap: files::dashed(false);
    a_file_of_an_older_version_whose_master_has_a_dash: files::with_a_dashed_master();
    a_file_of_an_older_version_whose_master_had_a_dash: files::with_a_master_dashed_before();
    a_file_of_another_program_with_a_theme: files::with_a_theme(files::foreign(files::SOLID));
    a_file_of_another_program_with_quick_styles: files::with_quick_styles(files::foreign(files::SOLID));
    a_file_of_another_program_with_a_master_dropped: files::with_a_master_dropped();
    a_file_of_another_program_whose_box_is_a_group: files::foreign_group(r#" draw:name="Box""#);
    a_file_of_another_program_whose_box_is_a_group_with_a_look: files::foreign_group(r#" draw:name="Box" draw:style-name="gr1""#);
    a_file_of_its_own_whose_box_is_a_group: files::with_a_group(files::own(&[]));
    a_file_of_its_own: files::own(&[]);
    a_file_of_its_own_with_a_theme: files::own(&[files::THEME]);
    a_file_of_its_own_with_quick_styles: files::with_quick_styles(files::own(&[files::THEME]));
}

/// What an edit of the file `path` leaves there.
enum Edited {
    /// The file is saved, and reads as the drawing that was saved.
    Saved,
    /// The drawing has nothing that the edit changes: it says so, and there is nothing to save.
    NotMade,
    /// The words of a save that is refused, or of a difference that its check finds.
    Wrong(String),
}

/// **A group with no name, as other programs write most of theirs, has no place for data until it has a name.** Once it is given one, each edit is saved.
#[test]
fn a_group_with_no_name_takes_every_edit_after_a_name() {
    for attributes in ["", r#" draw:style-name="gr1""#] {
        let made = pairs(&files::foreign_group(attributes), &EDITS[EDITS.len() - 2..]);
        assert!(made > 20, "{made} pairs");
    }
}

/// The places of the box and the line among the shapes of the page. An edit can give the box another number, and leaves it in its place.
fn places(start: &Start, path: &str) -> [usize; 2] {
    let session = opened(path);
    let shapes = &session.document().unwrap().pages.get(0).unwrap().shapes;
    [start.the_box, start.the_line].map(|id| shapes.iter().position(|shape| u64::from(shape.id) == id).unwrap())
}

/// Opens the file, makes the edit and saves it. The check of the save reads the file back as an Open does and compares every shape with the drawing.
fn edited(path: &str, edit: &Edit, places: [usize; 2]) -> Edited {
    let mut session: Session = opened(path);
    let shapes = &session.document().unwrap().pages.get(0).unwrap().shapes;
    let (command, params) = edit.on(places.map(|at| shapes.get(at).unwrap().id));
    if session.execute(command, &params).is_err() {
        return Edited::NotMade;
    }
    match session.execute("file.save", &json!({})) {
        Err(refused) => Edited::Wrong(refused.to_string()),
        Ok(saved) => match names_nothing(&saved) {
            Ok(()) => Edited::Saved,
            Err(words) => Edited::Wrong(format!("{words}{}", found_by_the_check(&session, &saved))),
        },
    }
}

/// Every ordered pair whose first edit is one of `firsts`, on the file `start`, and how many of them were made.
fn pairs(start: &Start, firsts: &[Edit]) -> usize {
    let dir = Dir::new();
    let (mut made, mut wrong) = (0, Vec::new());
    let places = places(start, &dir.write("a.odg", &start.bytes));
    for first in firsts {
        let path = dir.write("a.odg", &start.bytes);
        match edited(&path, first, places) {
            Edited::Saved => {}
            Edited::NotMade => continue,
            Edited::Wrong(words) => {
                wrong.push(format!("{} alone: {words}", first.name));
                continue;
            }
        }
        let after_the_first = std::fs::read(&path).unwrap();
        for second in &EDITS {
            match edited(&dir.write("a.odg", &after_the_first), second, places) {
                Edited::Saved => made += 1,
                Edited::NotMade => {}
                Edited::Wrong(words) => wrong.push(format!("{}, then {}: {words}", first.name, second.name)),
            }
        }
    }
    assert!(wrong.is_empty(), "{} pairs are wrong:\n{}", wrong.len(), wrong.join("\n"));
    made
}
