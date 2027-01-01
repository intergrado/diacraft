//! Pictures for a whole chart from a folder (`orgchart.pictures_from_folder`): a file of a person's name goes on that person's position in one undo step, the answer says who has
//! none, and the folder's files are untrusted. All names and pictures are invented.

use std::path::PathBuf;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Media, Owner, RowKey, SheetRef, Value as CellValue};
use diacraft_engine::Session;
use diacraft_engine::draw::relayout::org_group;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::{Dir, PINNED};
use crate::{Snapshot, blank_session, check_session, run, snapshot};

const COMMAND: &str = "orgchart.pictures_from_folder";

/// A scratch folder of its own, to hold the files of the photos.
struct Folder(Dir);

impl Folder {
    fn new() -> Folder {
        Folder(Dir::new())
    }

    fn path(&self) -> String {
        self.0.path("")
    }

    fn file(&self, name: &str, bytes: &[u8]) -> PathBuf {
        PathBuf::from(self.0.write(name, bytes))
    }
}

/// A PNG of one grey, 16 by 24 pixels: two shades are two pictures.
fn png(shade: u8) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 16, 24);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[shade; 16 * 24 * 4]).unwrap();
    bytes
}

/// Drops an Organization Chart position on `page` with the name `name`; an empty name is a position with no name.
fn position(s: &mut Session, master: &str, page: u32, n: usize, name: &str) -> u32 {
    #[expect(clippy::cast_precision_loss, reason = "a handful of positions on a test page")]
    let (x, y) = (1.5 + 2.5 * (n % 3) as f64, 9.0 - 1.8 * (n / 3) as f64);
    let id = id_of(&run(s, "shape.drop", json!({"master": format!("orgchart.{master}"), "page": page, "x": x, "y": y})));
    run(s, "shapedata.set", json!({"page": page, "id": id, "row": "Name", "value": name}));
    id
}

/// Positions of managers with `names` on page 1.
fn chart(s: &mut Session, names: &[&str]) -> Vec<u32> {
    names.iter().enumerate().map(|(n, name)| position(s, "manager", 1, n, name)).collect()
}

/// The media the picture frame of position `id` of page `page` holds.
fn media_on(d: &Document, page: u32, id: u32) -> Option<Arc<Media>> {
    let at = d.find_shape(Owner::Page(page), id)?;
    let frame = org_group::parts(d, &at).frame().and_then(|m| d.shape(&m.at))?;
    frame.foreign.as_deref().and_then(|f| f.picture.clone())
}

fn pictures(d: &Document, ids: &[u32]) -> Vec<bool> {
    ids.iter().map(|id| media_on(d, 1, *id).is_some()).collect()
}

/// Holds the session to `before`, but for the journal, which holds the call as it holds every call that succeeds: no step, no unsaved mark.
#[track_caller]
fn assert_unchanged(s: &Session, before: &Snapshot) {
    assert_eq!(&Snapshot { journal: before.journal.clone(), ..snapshot(s) }, before);
}

/// Gives position `id` of page 1 the name `name` as a file holds it, whatever it holds: the commands refuse a control character.
fn name_of_a_file(s: &mut Session, id: u32, name: &str) {
    s.edit("test: a name of a file", |d| {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        let addr = CellAddr::in_row("Property", None, RowKey::name("Name"), "Value");
        d.counted_mut(&at).unwrap().set_cell(&addr, Cell::constant(CellValue::from_text(name))).unwrap();
        Ok(())
    })
    .unwrap();
}

fn from_folder(s: &mut Session, folder: &str) -> Value {
    run(s, COMMAND, json!({"folder": folder}))
}

/// The refusal of the folder, with nothing changed.
fn refusal(s: &mut Session, params: Value) -> String {
    let before = snapshot(s);
    let error = s.execute(COMMAND, &params).unwrap_err().to_string();
    assert_eq!(snapshot(s), before, "a refused call changes nothing: {error}");
    error
}

/// The `file` or `id` of each entry of `passed_over`, with its reason.
fn passed_over(answer: &Value) -> Vec<(String, String)> {
    answer["passed_over"]["first"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let what = e["file"].as_str().map_or_else(|| e["id"].to_string(), str::to_owned);
            (what, e["why"].as_str().unwrap().to_owned())
        })
        .collect()
}

#[test]
fn the_names_of_the_files_go_on_their_positions_in_one_step() {
    // The chart: two positions named Ana Silva, Rui Costa, Eva Lima and one with no name.
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva", "Ana Silva", "Rui Costa", "Eva Lima", ""]);
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    folder.file("ana silva.jpg", &png(20));
    folder.file("Rui Costa.PNG", &png(30));
    folder.file("Nobody.png", &png(40));
    folder.file("Eva Lima.png", b"a text, and no picture");
    folder.file("notes.txt", b"not a picture either");
    std::fs::create_dir(PathBuf::from(folder.path()).join("old")).unwrap();
    std::fs::write(PathBuf::from(folder.path()).join("old/Eva Lima.png"), png(50)).unwrap();
    let steps = snapshot(&s).undo_steps;

    let answer = from_folder(&mut s, &folder.path());

    let why = answer["passed_over"]["first"][0]["why"].as_str().unwrap().to_owned();
    assert!(why.starts_with("the file is not a picture DiaCraft holds"), "{why}");
    assert_eq!(
        answer,
        json!({
            "page": 1,
            "positions": 5,
            "given": 3,
            "held": 0,
            "files": 2,
            "without_picture": {"count": 1, "first": ["Eva Lima"]},
            "without_position": {"count": 1, "first": ["Nobody.png"]},
            "passed_over": {"count": 1, "files": 1, "positions": 0, "first": [{"file": "Eva Lima.png", "why": why}]},
            "notes": ["1 file was not used: another file of the same name was"],
        })
    );
    assert_eq!(snapshot(&s).undo_steps, steps + 1, "one step for all of them");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Insert Picture"));
    let d = doc(&s);
    assert_eq!(pictures(d, &ids), [true, true, true, false, false]);
    let (first, second) = (media_on(d, 1, ids[0]).unwrap(), media_on(d, 1, ids[1]).unwrap());
    assert!(Arc::ptr_eq(&first, &second), "one picture for two positions of one name, held once");
    assert_eq!(&first.bytes[..], &png(10)[..]);
    check_session(&s).unwrap();

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(pictures(doc(&s), &ids), [false; 5], "one undo takes all three away");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(pictures(doc(&s), &ids), [true, true, true, false, false], "and one redo puts them back");
}

#[test]
fn a_folder_with_no_file_of_a_persons_name_changes_nothing() {
    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    folder.file("Nobody.png", &png(10));
    let before = snapshot(&s);
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!((answer["given"].clone(), answer["files"].clone()), (json!(0), json!(0)), "{answer}");
    assert_eq!(answer["without_position"], json!({"count": 1, "first": ["Nobody.png"]}), "{answer}");
    assert_unchanged(&s, &before);

    let empty = Folder::new();
    let answer = from_folder(&mut s, &empty.path());
    assert_eq!((answer["given"].clone(), answer["without_picture"]["count"].clone()), (json!(0), json!(1)), "{answer}");
    assert_unchanged(&s, &before);
}

#[test]
fn a_folder_that_is_not_there_and_a_file_given_as_a_folder_are_refused() {
    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    let file = folder.file("Ana Silva.png", &png(10));
    let gone = refusal(&mut s, json!({"folder": PathBuf::from(folder.path()).join("gone").to_str().unwrap()}));
    assert!(gone.contains("there is no such folder"), "{gone}");
    let not_one = refusal(&mut s, json!({"folder": file.to_str().unwrap()}));
    assert!(not_one.contains("is not a folder"), "{not_one}");
    let empty = refusal(&mut s, json!({"folder": ""}));
    assert!(empty.contains("folder"), "{empty}");
    let missing = refusal(&mut s, json!({}));
    assert!(missing.contains("missing `folder`"), "{missing}");
}

#[test]
fn a_picture_that_was_there_is_replaced_and_a_hidden_one_is_shown() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva", "Rui Costa"]);
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    folder.file("Rui Costa.png", &png(20));
    from_folder(&mut s, &folder.path());
    run(&mut s, "orgchart.picture_hide", json!({"id": ids[1]}));
    folder.file("Ana Silva.png", &png(30));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(2), "{answer}");
    assert_eq!(&media_on(doc(&s), 1, ids[0]).unwrap().bytes[..], &png(30)[..], "replaced");
    let info = run(&mut s, "orgchart.info", json!({"ids": [ids[1]]}));
    assert_eq!(info["selected"][0]["picture"], json!({"has": true, "hidden": false}), "shown again: {info}");
}

#[test]
fn a_compact_card_keeps_none_and_a_vacancy_keeps_its_picture_undrawn() {
    let mut s = blank_session();
    let vacancy = position(&mut s, "vacancy", 1, 0, "Rui Costa");
    let folder = Folder::new();
    folder.file("Rui Costa.png", &png(10));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!((answer["given"].clone(), answer["held"].clone()), (json!(1), json!(1)), "{answer}");
    assert!(answer["notes"].to_string().contains("no size"), "{answer}");
    assert!(media_on(doc(&s), 1, vacancy).is_some(), "kept");

    let page = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let manager = position(&mut s, "manager", page, 0, "Ana Silva");
    run(&mut s, "orgchart.change_family", json!({"family": "compact", "page": page, "layout": false}));
    folder.file("Ana Silva.png", &png(20));
    let before = snapshot(&s);
    let answer = run(&mut s, COMMAND, json!({"folder": folder.path(), "page": page}));
    assert_eq!((answer["page"].clone(), answer["given"].clone()), (json!(page), json!(0)), "{answer}");
    let told = passed_over(&answer);
    assert_eq!(told.len(), 1, "{answer}");
    assert_eq!(told[0].0, manager.to_string(), "{answer}");
    assert!(told[0].1.contains("no picture frame"), "{answer}");
    assert_unchanged(&s, &before);
}

#[test]
fn a_position_on_a_locked_layer_keeps_none_and_the_others_take_theirs() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva", "Rui Costa", "Eva Lima"]);
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [ids[1]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let folder = Folder::new();
    for (name, shade) in [("Ana Silva", 10), ("Rui Costa", 20), ("Eva Lima", 30)] {
        folder.file(&format!("{name}.png"), &png(shade));
    }
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(2), "{answer}");
    let told = passed_over(&answer);
    assert_eq!(told.len(), 1, "{answer}");
    assert_eq!(told[0].0, ids[1].to_string(), "{answer}");
    assert!(told[0].1.contains("Frozen") && told[0].1.contains("locked"), "{answer}");
    assert_eq!(answer["without_picture"], json!({"count": 1, "first": ["Rui Costa"]}), "{answer}");
    assert_eq!(pictures(doc(&s), &ids), [true, false, true]);
}

#[test]
fn a_position_whose_picture_box_is_guarded_keeps_none_and_the_others_take_theirs() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva", "Rui Costa"]);
    let frame = {
        let d = doc(&s);
        let at = d.find_shape(Owner::Page(1), ids[1]).unwrap();
        org_group::parts(d, &at).frame().unwrap().id
    };
    run(&mut s, "sheet.set_cell", json!({"id": frame, "cell": "ImgWidth", "formula": "GUARD(0.1 in)"}));
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    folder.file("Rui Costa.png", &png(20));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(1), "{answer}");
    let told = passed_over(&answer);
    assert_eq!(told.len(), 1, "{answer}");
    assert_eq!(told[0].0, ids[1].to_string(), "{answer}");
    assert!(told[0].1.contains("GUARD"), "{answer}");
    assert_eq!(pictures(doc(&s), &ids), [true, false], "the guarded position is left as it was, with no picture");
    check_session(&s).unwrap();
}

#[test]
fn the_first_type_that_can_be_read_is_used_for_a_name_with_two_files() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva", "Rui Costa"]);
    let folder = Folder::new();
    folder.file("Ana Silva.png", b"broken");
    folder.file("Ana Silva.jpg", &png(20));
    folder.file("Rui Costa.jpg", &png(40));
    folder.file("Rui Costa.png", &png(30));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!((answer["given"].clone(), answer["files"].clone()), (json!(2), json!(2)), "{answer}");
    assert_eq!(passed_over(&answer).first().map(|p| p.0.clone()), Some("Ana Silva.png".to_owned()), "{answer}");
    let d = doc(&s);
    assert_eq!(&media_on(d, 1, ids[0]).unwrap().bytes[..], &png(20)[..], "the next of a name is tried when the first fails");
    assert_eq!(&media_on(d, 1, ids[1]).unwrap().bytes[..], &png(30)[..], "a PNG goes before a JPEG");
    assert!(answer["notes"].to_string().contains("1 file"), "the file that was not used is counted: {answer}");
}

#[test]
fn a_name_that_no_file_name_can_hold_finds_no_file() {
    let mut s = blank_session();
    chart(&mut s, &["AC/DC"]);
    let folder = Folder::new();
    std::fs::create_dir(PathBuf::from(folder.path()).join("AC")).unwrap();
    std::fs::write(PathBuf::from(folder.path()).join("AC/DC.png"), png(10)).unwrap();
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(0), "{answer}");
    assert_eq!(answer["without_picture"], json!({"count": 1, "first": ["AC/DC"]}), "{answer}");
}

#[test]
fn a_composed_name_matches_a_file_name_that_holds_it_as_two_characters() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["  Jos\u{e9} "]);
    let folder = Folder::new();
    folder.file("Jose\u{301}.png", &png(10));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(1), "{answer}");
    assert!(media_on(doc(&s), 1, ids[0]).is_some());
}

#[cfg(unix)]
#[test]
fn a_link_in_the_folder_is_passed_over_and_its_picture_stays_out() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Rui Costa"]);
    let outside = Folder::new();
    let target = outside.file("secret.png", &png(10));
    let folder = Folder::new();
    std::os::unix::fs::symlink(target, PathBuf::from(folder.path()).join("Rui Costa.png")).unwrap();
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(0), "{answer}");
    assert_eq!(passed_over(&answer), [("Rui Costa.png".to_owned(), "a link is not followed".to_owned())], "{answer}");
    assert!(media_on(doc(&s), 1, ids[0]).is_none(), "the picture outside the folder is not in the drawing");
}

#[cfg(unix)]
#[test]
fn a_pipe_in_the_folder_is_not_opened() {
    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    let fifo = PathBuf::from(folder.path()).join("Ana Silva.png");
    // No `mkfifo` on the machine is no pipe to test with.
    if !diacraft_testkit_base::tool::is_here("mkfifo") {
        return;
    }
    assert!(std::process::Command::new("mkfifo").arg(&fifo).status().is_ok_and(|status| status.success()));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(0), "{answer}");
    assert_eq!(passed_over(&answer), [("Ana Silva.png".to_owned(), "this is not a file".to_owned())], "{answer}");
}

#[cfg(unix)]
#[test]
fn a_file_name_that_is_not_text_is_counted_among_those_passed_over() {
    use std::os::unix::ffi::OsStrExt;

    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    let name = std::ffi::OsStr::from_bytes(b"\xff\xfe.png");
    // A file system that takes only text has no such name to meet.
    if std::fs::write(PathBuf::from(folder.path()).join(name), png(10)).is_err() {
        return;
    }
    let answer = from_folder(&mut s, &folder.path());
    let told = passed_over(&answer);
    assert_eq!(told.len(), 1, "{answer}");
    assert_eq!(told[0].1, "the file's name is not text", "{answer}");
}

#[test]
fn a_file_larger_than_a_picture_may_be_is_passed_over_by_its_length() {
    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    let file = folder.file("Ana Silva.png", b"");
    // A sparse file: the length is there and no block of it.
    std::fs::File::options().write(true).open(file).unwrap().set_len(64 * 1024 * 1024 + 1).unwrap();
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(0), "{answer}");
    assert_eq!(
        passed_over(&answer),
        [("Ana Silva.png".to_owned(), "the file is 65 MiB, and a picture may be at most 64 MiB".to_owned())],
        "{answer}"
    );
}

#[cfg(unix)]
#[test]
fn a_file_that_matches_nobody_is_not_opened() {
    use std::os::unix::fs::PermissionsExt;

    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    let locked = folder.file("Nobody.png", &png(20));
    // No permission to read it: a file that were opened would be passed over with that reason.
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["without_position"], json!({"count": 1, "first": ["Nobody.png"]}), "{answer}");
    assert_eq!(answer["passed_over"], json!({"count": 0, "files": 0, "positions": 0, "first": []}), "{answer}");
}

#[test]
fn a_folder_of_more_than_ten_thousand_entries_is_refused_before_a_file_is_opened() {
    let mut s = blank_session();
    chart(&mut s, &["Ana Silva"]);
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    for n in 0..10_000 {
        std::fs::File::create(PathBuf::from(folder.path()).join(format!("{n}.txt"))).unwrap();
    }
    let words = refusal(&mut s, json!({"folder": folder.path()}));
    assert!(words.contains("more than 10000 entries"), "{words}");
}

#[test]
fn the_answer_names_at_most_fifty_of_each_list_cut_and_cleaned() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ana Silva"]);
    name_of_a_file(&mut s, ids[0], "Ana\u{7}Silva");
    let folder = Folder::new();
    for n in 0..51 {
        folder.file(&format!("z{n:02}.png"), &png(10));
    }
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["without_position"]["count"], json!(51), "{answer}");
    let first = answer["without_position"]["first"].as_array().unwrap();
    assert_eq!((first.len(), first[0].as_str()), (50, Some("z00.png")), "{answer}");
    let name = answer["without_picture"]["first"][0].as_str().unwrap();
    assert!(!name.contains('\u{7}') && name.contains("Ana"), "a control character is escaped: {name}");
}

#[test]
fn the_order_the_folder_was_made_in_does_not_change_the_answer() {
    let names = ["Zed Nobody", "Ana Silva", "Rui Costa", "Alpha Nobody", "Eva Lima"];
    let answer = |order: &[usize]| {
        let mut s = blank_session();
        chart(&mut s, &["Ana Silva", "Rui Costa", "Eva Lima"]);
        let folder = Folder::new();
        for n in order {
            folder.file(&format!("{}.png", names[*n]), &png(10));
            folder.file(&format!("{}.bmp", names[*n]), b"broken");
        }
        from_folder(&mut s, &folder.path())
    };
    assert_eq!(answer(&[0, 1, 2, 3, 4]), answer(&[4, 3, 2, 1, 0]));
}

/// Where the pictures of the chart are after a save and an open.
fn reopened_pictures(path: &str, ids: &[u32]) -> Vec<Option<Vec<u8>>> {
    let mut s = Session::isolated();
    s.pin_clock(Some(PINNED));
    run(&mut s, "file.open", json!({"path": path}));
    let page = s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    ids.iter().map(|id| media_on(s.document().unwrap(), page, *id).map(|m| m.bytes.to_vec())).collect()
}

#[test]
fn the_pictures_stay_in_a_saved_diacraft_vsdx_and_odg_file_and_in_an_opened_odg() {
    let dir = Dir::new();
    let folder = Folder::new();
    folder.file("Ana Silva.png", &png(10));
    folder.file("Rui Costa.png", &png(20));
    let want = vec![Some(png(10)), Some(png(20))];
    for extension in ["diacraft", "vsdx", "odg"] {
        let mut s = blank_session();
        s.pin_clock(Some(PINNED));
        let ids = chart(&mut s, &["Ana Silva", "Rui Costa"]);
        from_folder(&mut s, &folder.path());
        let path = dir.path(&format!("chart.{extension}"));
        run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(reopened_pictures(&path, &ids), want, "{extension}");
    }
    // Into an `.odg` that was opened: a position that is a group takes a photo there.
    let mut s = blank_session();
    s.pin_clock(Some(PINNED));
    let ids = chart(&mut s, &["Ana Silva", "Rui Costa"]);
    let path = dir.path("opened.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = Session::isolated();
    opened.pin_clock(Some(PINNED));
    run(&mut opened, "file.open", json!({"path": path}));
    let page = opened.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id;
    let answer = run(&mut opened, COMMAND, json!({"folder": folder.path(), "page": page}));
    assert_eq!(answer["given"], json!(2), "{answer}");
    run(&mut opened, "file.save", json!({}));
    assert_eq!(reopened_pictures(&path, &ids), want, "into the opened .odg");
}

/// Where `Ann Lee.png` and `ann lee.jpg` lie side by side, the answer of the folder and the pictures the cards of `names` took.
fn ann_lee_takes(names: &[&str]) -> (Value, Vec<Option<Vec<u8>>>) {
    let mut s = blank_session();
    let ids = chart(&mut s, names);
    let folder = Folder::new();
    folder.file("Ann Lee.png", &png(10));
    folder.file("ann lee.jpg", &png(20));
    let answer = from_folder(&mut s, &folder.path());
    let taken = ids.iter().map(|id| media_on(doc(&s), 1, *id).map(|m| m.bytes.to_vec())).collect();
    (answer, taken)
}

/// What the answer says when one of the two files of Ann Lee was used and nobody else had a file.
#[track_caller]
fn assert_one_file_of_the_two(answer: &Value) {
    assert_eq!((answer["files"].clone(), answer["without_position"]["count"].clone()), (json!(1), json!(0)), "{answer}");
    assert_eq!(answer["notes"], json!(["1 file was not used: another file of the same name was"]), "{answer}");
}

#[test]
fn a_name_matches_a_file_whatever_the_letter_case_of_either() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["BOB"]);
    let folder = Folder::new();
    folder.file("Bob.png", &png(10));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!((answer["given"].clone(), answer["without_position"]["count"].clone()), (json!(1), json!(0)), "{answer}");
    assert_eq!(&media_on(doc(&s), 1, ids[0]).unwrap().bytes[..], &png(10)[..]);
}

#[test]
fn the_file_spelled_exactly_like_the_name_goes_first() {
    let (answer, taken) = ann_lee_takes(&["Ann Lee"]);
    assert_eq!(taken, [Some(png(10))], "{answer}");
    assert_one_file_of_the_two(&answer);

    let (answer, taken) = ann_lee_takes(&["ann lee"]);
    assert_eq!(taken, [Some(png(20))], "the JPEG is spelled so, though a PNG comes before it in the list of types: {answer}");
    assert_one_file_of_the_two(&answer);
}

#[test]
fn where_no_file_is_spelled_like_the_name_the_list_of_types_decides() {
    let (answer, taken) = ann_lee_takes(&["ANN LEE"]);
    assert_eq!(taken, [Some(png(10))], "{answer}");
    assert_one_file_of_the_two(&answer);
}

#[test]
fn positions_whose_names_differ_in_case_alone_each_take_the_file_spelled_like_their_own() {
    let (answer, taken) = ann_lee_takes(&["Ann Lee", "ann lee", "ANN LEE"]);
    assert_eq!(taken, [Some(png(10)), Some(png(20)), Some(png(10))], "{answer}");
    assert_eq!((answer["given"].clone(), answer["files"].clone(), answer["notes"].clone()), (json!(3), json!(2), json!([])), "{answer}");
}

#[test]
fn a_file_spelled_like_the_name_that_is_no_picture_leaves_the_name_to_another_case() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Ann Lee"]);
    let folder = Folder::new();
    folder.file("Ann Lee.png", b"a text, and no picture");
    folder.file("ann lee.jpg", &png(20));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(&media_on(doc(&s), 1, ids[0]).unwrap().bytes[..], &png(20)[..], "{answer}");
    assert_eq!(passed_over(&answer).first().map(|p| p.0.clone()), Some("Ann Lee.png".to_owned()), "{answer}");
}

#[test]
fn a_name_in_capitals_matches_a_file_that_holds_its_accent_as_two_characters() {
    let mut s = blank_session();
    let ids = chart(&mut s, &["Jos\u{e9}"]);
    let folder = Folder::new();
    folder.file("JOSE\u{301}.png", &png(10));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(1), "{answer}");
    assert!(media_on(doc(&s), 1, ids[0]).is_some());
}

#[test]
fn the_dotted_capital_and_the_dotless_small_i_take_only_their_own_files() {
    let mut s = blank_session();
    // İ (U+0130) and ı (U+0131): each of the three takes its own file, and the file of `ipek` is not theirs.
    let ids = chart(&mut s, &["\u{130}pek", "\u{131}pek", "IPEK"]);
    let folder = Folder::new();
    folder.file("ipek.png", &png(10));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(1), "{answer}");
    assert_eq!(pictures(doc(&s), &ids), [false, false, true], "only IPEK is the name of ipek: {answer}");

    folder.file("\u{130}PEK.jpg", &png(20));
    folder.file("\u{131}PEK.bmp", &png(30));
    let answer = from_folder(&mut s, &folder.path());
    assert_eq!(answer["given"], json!(3), "{answer}");
    for (id, shade) in ids.iter().zip([20, 30, 10]) {
        assert_eq!(&media_on(doc(&s), 1, *id).unwrap().bytes[..], &png(shade)[..], "{answer}");
    }
}
