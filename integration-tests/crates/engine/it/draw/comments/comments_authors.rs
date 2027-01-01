//! What a written file holds once comments are deleted: an author leaves it with their last comment, the whole comments part with the drawing's
//! last one, the session keeps the list whole, and an author the file listed with no comment stays. Every byte of every part of a saved package is
//! searched.

use diacraft_container::zip::Archive;
use diacraft_container::{Limits, Work};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::drop_shape;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

const ANN: Who = ("Annelise Quarmby", "ZQAN");
const BOB: Who = ("Bertrand Oakhurst", "ZQBO");
const CY: Who = ("Cyrilla Vantongeren", "ZQCY");
const DORA: Who = ("Dorothea Pemberton", "ZQDO");

const FILES: [&str; 3] = ["a.vsdx", "a.odg", "a.diacraft"];

/// What a package says of comments when it holds any: a VSDX relationship or content type for the comments part, an `.odg` annotation, a
/// `.diacraft` comment list.
const SAID_OF_COMMENTS: [&str; 4] = ["relationships/comments", "vnd.ms-visio.comments+xml", "office:annotation", "comment-list"];

/// The names a written file holds that it must not, gathered so that one run says it of every format.
#[derive(Default)]
struct Left(Vec<String>);

/// Authors by their number and name.
type NumberedNames = Vec<(u32, String)>;

/// A person who writes comments: a name and initials that nothing else in a drawing holds.
type Who = (&'static str, &'static str);

impl Left {
    fn absent(&mut self, bytes: &[u8], who: Who, file: &str) {
        let found = entries_naming(bytes, who);
        if !found.is_empty() {
            self.0.push(format!("{file}: {} is still in {found:?}", who.0));
        }
    }

    fn no_comments(&mut self, bytes: &[u8], file: &str) {
        let found = comment_traces(bytes);
        if !found.is_empty() {
            self.0.push(format!("{file}: comments are still in the list of parts or named in {found:?}"));
        }
    }

    fn none(self) {
        assert!(self.0.is_empty(), "{:#?}", self.0);
    }
}

fn author(s: &mut Session, who: Who) {
    run(s, "comment.author", json!({"name": who.0, "initials": who.1}));
}

fn comment(s: &mut Session, who: Who, params: Json) -> u64 {
    author(s, who);
    run(s, "comment.add", params)["comment"]["id"].as_u64().unwrap()
}

fn reply(s: &mut Session, who: Who, to: u64) {
    author(s, who);
    run(s, "comment.reply", json!({"comment": to, "text": "agreed"}));
}

/// A drawing three people have commented on: Ann on a shape, Bob on the page and in a reply to Ann, Cy on the page. Bob is the second author, between the two who stay.
fn reviewed() -> Session {
    let mut s = blank_session();
    s.pin_clock(Some(1_930_000_000));
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let first = comment(&mut s, ANN, json!({"id": shape, "text": "check this"}));
    comment(&mut s, BOB, json!({"text": "about the page"}));
    reply(&mut s, BOB, first);
    comment(&mut s, CY, json!({"text": "one more"}));
    s
}

/// The comments of the session as author, initials and text, in order.
fn said(s: &mut Session) -> Vec<(String, String, String)> {
    let listed = run(s, "comment.list", json!({}));
    let field = |c: &Json, name: &str| c[name].as_str().unwrap().to_owned();
    listed["comments"].as_array().unwrap().iter().map(|c| (field(c, "author"), field(c, "initials"), field(c, "text"))).collect()
}

fn ids_of(s: &mut Session, who: Who) -> Vec<u64> {
    let listed = run(s, "comment.list", json!({}));
    listed["comments"].as_array().unwrap().iter().filter(|c| c["author"] == who.0).map(|c| c["id"].as_u64().unwrap()).collect()
}

/// Deletes every comment of `who`, one step each, and says how many steps that was.
fn delete_all_of(s: &mut Session, who: Who) -> usize {
    let ids = ids_of(s, who);
    for id in &ids {
        run(s, "comment.delete", json!({"comment": id}));
    }
    ids.len()
}

/// The entries of the package that hold the name or the initials of `who`.
fn entries_naming(bytes: &[u8], who: Who) -> Vec<String> {
    entries_holding(bytes, &[who.0, who.1])
}

fn entries_holding(bytes: &[u8], words: &[&str]) -> Vec<String> {
    let mut archive = Archive::read(bytes, &Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|e| e.name.clone()).collect();
    let mut found = Vec::new();
    for (at, name) in names.into_iter().enumerate() {
        let data = archive.inflate(at, &mut Work::default()).unwrap();
        if words.iter().any(|w| data.windows(w.len()).any(|seen| seen == w.as_bytes())) {
            found.push(name);
        }
    }
    found
}

/// The entries of the package that are a comments part or say anything of one.
fn comment_traces(bytes: &[u8]) -> Vec<String> {
    let archive = Archive::read(bytes, &Limits::default()).unwrap();
    let parts = archive.entries().iter().map(|e| e.name.clone()).filter(|name| name.to_ascii_lowercase().contains("comment"));
    parts.chain(entries_holding(bytes, &SAID_OF_COMMENTS)).collect()
}

fn delete_every_comment(s: &mut Session) -> usize {
    [ANN, BOB, CY].into_iter().map(|who| delete_all_of(s, who)).sum()
}

fn assert_named(bytes: &[u8], who: Who, file: &str) {
    assert!(!entries_naming(bytes, who).is_empty(), "{file}: {} is in no part of the file", who.0);
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).unwrap_or_else(|e| panic!("{path} did not open: {e}"));
    s
}

#[test]
fn an_author_with_no_comment_left_is_in_no_part_of_a_new_file_and_the_others_are() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        let mut s = reviewed();
        delete_all_of(&mut s, BOB);
        let others = said(&mut s);
        run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
        let bytes = dir.read(file);
        left.absent(&bytes, BOB, file);
        assert_named(&bytes, ANN, file);
        assert_named(&bytes, CY, file);
        // The numbers the comments use for their authors are still the authors'.
        assert_eq!(said(&mut opened(&dir.path(file))), others, "{file}");
    }
    left.none();
}

#[test]
fn a_save_into_the_opened_file_takes_the_name_out_and_a_second_save_writes_the_same_file() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(file) }));
        assert_named(&dir.read(file), BOB, file);
        let mut s = opened(&dir.path(file));
        delete_all_of(&mut s, BOB);
        let others = said(&mut s);
        run(&mut s, "file.save", json!({}));
        let bytes = dir.read(file);
        left.absent(&bytes, BOB, file);
        assert_named(&bytes, ANN, file);
        assert_named(&bytes, CY, file);
        assert_eq!(said(&mut opened(&dir.path(file))), others, "{file}");
        run(&mut s, "file.save", json!({}));
        assert_eq!(dir.read(file), bytes, "{file}: a save with no change writes the file as it was");
    }
    left.none();
}

#[test]
fn a_save_as_of_an_opened_file_in_another_format_takes_the_name_out() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for from in FILES {
        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(from) }));
        for to in ["b.vsdx", "b.odg", "b.diacraft"] {
            let mut s = opened(&dir.path(from));
            delete_all_of(&mut s, BOB);
            run(&mut s, "file.save_as", json!({ "path": dir.path(to) }));
            let what = format!("{from} to {to}");
            left.absent(&dir.read(to), BOB, &what);
            assert_named(&dir.read(to), ANN, &what);
        }
    }
    left.none();
}

#[test]
fn undo_after_the_save_brings_the_comments_and_their_author_back_and_the_next_save_has_both() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(file) }));
        let mut s = opened(&dir.path(file));
        let before = said(&mut s);
        let steps = delete_all_of(&mut s, BOB);
        run(&mut s, "file.save", json!({}));
        left.absent(&dir.read(file), BOB, file);
        for _ in 0..steps {
            run(&mut s, "edit.undo", json!({}));
        }
        assert_eq!(said(&mut s), before, "{file}: the comments are back with their author");
        run(&mut s, "file.save", json!({}));
        assert_named(&dir.read(file), BOB, file);
        assert_eq!(said(&mut opened(&dir.path(file))), before, "{file}");
    }
    left.none();
}

#[test]
fn a_comment_edited_by_another_person_takes_its_authors_name_with_it_and_the_editor_was_never_listed() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        let mut s = blank_session();
        let of_ann = comment(&mut s, ANN, json!({"text": "first"}));
        comment(&mut s, CY, json!({"text": "stays"}));
        author(&mut s, BOB);
        run(&mut s, "comment.edit", json!({"comment": of_ann, "text": "first, reworded"}));
        run(&mut s, "comment.delete", json!({"comment": of_ann}));
        run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
        let bytes = dir.read(file);
        left.absent(&bytes, ANN, file);
        left.absent(&bytes, BOB, file);
        assert_named(&bytes, CY, file);
    }
    left.none();
}

#[test]
fn the_last_comment_of_a_deleted_page_or_shape_takes_its_authors_name_with_it() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        let mut s = blank_session();
        comment(&mut s, ANN, json!({"text": "stays"}));
        let two = run(&mut s, "page.add", json!({"name": "Two"}));
        let page = two["page"].as_u64().or_else(|| two["id"].as_u64()).unwrap();
        comment(&mut s, BOB, json!({"page": page, "text": "on the second page"}));
        let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        comment(&mut s, CY, json!({"id": shape, "page": 1, "text": "on the shape"}));
        run(&mut s, "page.delete", json!({"id": page}));
        run(&mut s, "shape.delete", json!({"ids": [shape], "page": 1}));
        run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
        let bytes = dir.read(file);
        left.absent(&bytes, BOB, file);
        left.absent(&bytes, CY, file);
        assert_named(&bytes, ANN, file);
    }
    left.none();
}

/// A VSDX file that lists Ann, Bob with an address, Dora, who has written no comment, and Cy; Ann, Bob and Cy have one comment each, on a shape of
/// its own: the comments of one place with no record of threads are read as one thread, which goes whole with its first comment.
fn listed_vsdx() -> Vec<u8> {
    use diacraft_testkit::package::{NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder, shape};
    let authors: String = [(1, ANN, ""), (2, BOB, r#" SMTP="bertrand@example.org""#), (3, DORA, ""), (4, CY, "")]
        .iter()
        .map(|(id, who, more)| format!(r#"<AuthorEntry ID="{id}" Name="{}" Initials="{}"{more}/>"#, who.0, who.1))
        .collect();
    let comments: String = [(1, "of Ann"), (2, "of Bob"), (4, "of Cy")]
        .iter()
        .map(|(n, text)| {
            format!(r#"<CommentEntry AuthorID="{n}" PageID="1" ShapeID="{n}" Date="2031-03-0{n}T10:00:00Z" CommentID="{n}">{text}</CommentEntry>"#)
        })
        .collect();
    let xml =
        format!(r#"<Comments xmlns="{NS_2012}" xmlns:r="{NS_R}"><AuthorList>{authors}</AuthorList><CommentList>{comments}</CommentList></Comments>"#);
    let extra = Pkg::new().part("/visio/comments.xml", "application/vnd.ms-visio.comments+xml", &xml).rel(
        "/visio/document.xml",
        "rId91",
        &format!("{VIS}comments"),
        "comments.xml",
    );
    let shapes: String = [1, 2, 4].map(|id| shape(id, "")).concat();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).with(extra).build()
}

/// A VSDX file whose comments part lists Dora and holds no comment.
fn vsdx_listing_dora_alone() -> Vec<u8> {
    use diacraft_testkit::package::{NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder};
    let xml = format!(
        r#"<Comments xmlns="{NS_2012}" xmlns:r="{NS_R}"><AuthorList><AuthorEntry ID="1" Name="{}" Initials="{}"/></AuthorList><CommentList/></Comments>"#,
        DORA.0, DORA.1
    );
    let extra = Pkg::new().part("/visio/comments.xml", "application/vnd.ms-visio.comments+xml", &xml).rel(
        "/visio/document.xml",
        "rId91",
        &format!("{VIS}comments"),
        "comments.xml",
    );
    VsdxBuilder::new().page(PageSpec::new(1, "P")).with(extra).build()
}

#[test]
fn an_author_the_opened_file_listed_with_no_comment_stays_and_one_a_deletion_left_without_goes() {
    let (dir, mut left) = (Dir::new(), Left::default());
    let mut s = opened(&dir.write("a.vsdx", &listed_vsdx()));
    delete_all_of(&mut s, BOB);
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.vsdx");
    left.absent(&bytes, BOB, "a.vsdx");
    if !entries_holding(&bytes, &["bertrand@example.org"]).is_empty() {
        left.0.push("a.vsdx: his address is still in the file".to_owned());
    }
    assert_named(&bytes, DORA, "a.vsdx");

    // The list goes on as it was through a `.diacraft` file and back.
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    left.absent(&dir.read("b.diacraft"), BOB, "b.diacraft");
    assert_named(&dir.read("b.diacraft"), DORA, "b.diacraft");
    let mut again = opened(&dir.path("b.diacraft"));
    delete_all_of(&mut again, ANN);
    assert_eq!(said(&mut again).len(), 1, "the comment of Cy stays");
    run(&mut again, "file.save_as", json!({ "path": dir.path("c.vsdx") }));
    left.absent(&dir.read("c.vsdx"), ANN, "c.vsdx");
    assert_named(&dir.read("c.vsdx"), DORA, "c.vsdx");

    // She writes a comment here and takes it back: the file she was listed in without one has her as it had.
    let mine = comment(&mut again, DORA, json!({"text": "mine"}));
    run(&mut again, "comment.delete", json!({"comment": mine}));
    run(&mut again, "file.save", json!({}));
    assert_named(&dir.read("c.vsdx"), DORA, "c.vsdx");
    left.none();
}

#[test]
fn an_odg_save_says_nothing_of_the_address_of_an_author_it_does_not_write() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", &listed_vsdx()));
    delete_all_of(&mut s, BOB);
    let saved = run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let words: Vec<&str> = saved["warnings"].as_array().unwrap().iter().filter_map(Json::as_str).collect();
    assert!(words.iter().all(|w| !w.contains("comment author")), "{words:?}");
}

/// Ada (1) has comments 1 and 3 and Ben (2) comment 2, each on a shape of its own, and Cara (3) is listed with none.
fn three_authors_vsdx() -> Vec<u8> {
    use diacraft_testkit::package::{NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder, shape};
    let authors: String = [(1, "Ada Query", "AQ"), (2, "Ben Query", "BQ"), (3, "Cara Query", "CQ")]
        .iter()
        .map(|(id, name, initials)| format!(r#"<AuthorEntry ID="{id}" Name="{name}" Initials="{initials}"/>"#))
        .collect();
    let comments: String = [(1, 1), (2, 2), (3, 1)]
        .iter()
        .map(|(id, by)| {
            format!(r#"<CommentEntry AuthorID="{by}" PageID="1" ShapeID="{id}" Date="2031-03-0{id}T10:00:00Z" CommentID="{id}">c{id}</CommentEntry>"#)
        })
        .collect();
    let xml =
        format!(r#"<Comments xmlns="{NS_2012}" xmlns:r="{NS_R}"><AuthorList>{authors}</AuthorList><CommentList>{comments}</CommentList></Comments>"#);
    let extra = Pkg::new().part("/visio/comments.xml", "application/vnd.ms-visio.comments+xml", &xml).rel(
        "/visio/document.xml",
        "rId91",
        &format!("{VIS}comments"),
        "comments.xml",
    );
    let shapes: String = (1..=3).map(|id| shape(id, "")).collect();
    VsdxBuilder::new().page(PageSpec::new(1, "P").shapes(&shapes)).with(extra).build()
}

/// The authors of a VSDX file as number and name, and its comments as number and author's number, each in number order.
fn numbers(bytes: &[u8]) -> (NumberedNames, Vec<(u32, u32)>) {
    let (read, _) = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).unwrap();
    let mut authors: Vec<(u32, String)> = read.comments.authors().map(|a| (a.id, a.name.to_string())).collect();
    let mut comments: Vec<(u32, u32)> = read.comments.iter().map(|c| (c.id, c.author)).collect();
    authors.sort();
    comments.sort_unstable();
    (authors, comments)
}

#[test]
fn the_other_authors_keep_their_numbers_and_an_undone_delete_brings_the_first_back_with_hers() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.vsdx", &three_authors_vsdx()));
    let named = |ids: &[(u32, &str)]| ids.iter().map(|(id, name)| (*id, (*name).to_owned())).collect::<Vec<_>>();
    run(&mut s, "comment.delete", json!({"comment": 1}));
    run(&mut s, "comment.delete", json!({"comment": 3}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(numbers(&dir.read("a.vsdx")), (named(&[(2, "Ben Query"), (3, "Cara Query")]), vec![(2, 2)]));
    assert!(entries_holding(&dir.read("a.vsdx"), &["Ada Query"]).is_empty(), "no entry holds her name");

    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "file.save", json!({}));
    let all = named(&[(1, "Ada Query"), (2, "Ben Query"), (3, "Cara Query")]);
    assert_eq!(numbers(&dir.read("a.vsdx")), (all, vec![(1, 1), (2, 2), (3, 1)]));

    for comment in 1..=3 {
        run(&mut s, "comment.delete", json!({"comment": comment}));
    }
    run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.vsdx");
    assert!(comment_traces(&bytes).is_empty(), "no comments part: {:?}", comment_traces(&bytes));
    assert!(entries_holding(&bytes, &["Cara Query"]).is_empty(), "and so no Cara");
}

#[test]
fn with_the_last_comment_the_comments_part_leaves_the_package_and_stays_gone() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        let mut new = reviewed();
        delete_every_comment(&mut new);
        run(&mut new, "file.save_as", json!({ "path": dir.path(file) }));
        left.no_comments(&dir.read(file), &format!("a new {file}"));

        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(file) }));
        assert!(!comment_traces(&dir.read(file)).is_empty(), "{file}: a file with comments shows them to the search");
        let mut s = opened(&dir.path(file));
        delete_every_comment(&mut s);
        run(&mut s, "file.save", json!({}));
        left.no_comments(&dir.read(file), file);
        // It stays gone after the file is opened again and saved once more.
        let mut again = opened(&dir.path(file));
        drop_shape(&mut again, "rectangle", 1.0, 1.0);
        run(&mut again, "file.save", json!({}));
        left.no_comments(&dir.read(file), &format!("{file}, saved again"));
        for who in [ANN, BOB, CY] {
            left.absent(&dir.read(file), who, file);
        }
    }
    left.none();
}

#[test]
fn a_drawing_that_lost_its_last_comment_names_no_comments_part_in_any_format_it_goes_on_to() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for from in FILES {
        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(from) }));
        for to in ["b.vsdx", "b.odg", "b.diacraft"] {
            let mut s = opened(&dir.path(from));
            delete_every_comment(&mut s);
            run(&mut s, "file.save_as", json!({ "path": dir.path(to) }));
            left.no_comments(&dir.read(to), &format!("{from} to {to}"));
            // And from the file written to a VSDX one, which takes whatever rows of the first the file carried.
            run(&mut opened(&dir.path(to)), "file.save_as", json!({ "path": dir.path("c.vsdx") }));
            left.no_comments(&dir.read("c.vsdx"), &format!("{from} to {to} to c.vsdx"));
        }
    }
    left.none();
}

#[test]
fn undo_after_the_part_has_gone_brings_it_back_with_the_comments_and_their_authors() {
    let (dir, mut left) = (Dir::new(), Left::default());
    for file in FILES {
        run(&mut reviewed(), "file.save_as", json!({ "path": dir.path(file) }));
        let mut s = opened(&dir.path(file));
        let before = said(&mut s);
        let steps = delete_every_comment(&mut s);
        run(&mut s, "file.save", json!({}));
        left.no_comments(&dir.read(file), file);
        for _ in 0..steps {
            run(&mut s, "edit.undo", json!({}));
        }
        run(&mut s, "file.save", json!({}));
        assert!(!comment_traces(&dir.read(file)).is_empty(), "{file}: the comments are in the file again");
        assert_eq!(said(&mut opened(&dir.path(file))), before, "{file}");
    }
    left.none();
}

#[test]
fn the_part_goes_with_the_authors_listed_with_no_comment_too_and_stays_where_nothing_was_deleted() {
    let (dir, mut left) = (Dir::new(), Left::default());
    // Dora is listed with no comment; with the last comment of the others, the part she was listed in goes.
    let mut s = opened(&dir.write("a.vsdx", &listed_vsdx()));
    delete_every_comment(&mut s);
    run(&mut s, "file.save", json!({}));
    left.no_comments(&dir.read("a.vsdx"), "a.vsdx");
    left.absent(&dir.read("a.vsdx"), DORA, "a.vsdx");

    // A file whose part held no comment as it was read keeps it: nobody deleted one here.
    let mut listed_alone = opened(&dir.write("b.vsdx", &vsdx_listing_dora_alone()));
    drop_shape(&mut listed_alone, "rectangle", 1.0, 1.0);
    run(&mut listed_alone, "file.save", json!({}));
    assert!(!comment_traces(&dir.read("b.vsdx")).is_empty(), "b.vsdx: the part is as it was");
    assert_named(&dir.read("b.vsdx"), DORA, "b.vsdx");
    left.none();
}

#[test]
fn the_recovery_copy_holds_no_author_a_deletion_left_without_a_comment() {
    let (dir, mut left) = (Dir::new(), Left::default());
    let mut s = reviewed();
    run(&mut s, "file.save_as", json!({ "path": dir.path("saved.diacraft") }));
    delete_all_of(&mut s, BOB);
    let others = said(&mut s);
    let copy = dir.path("copy.diacraft");
    s.recovery_capture().expect("a drawing with unsaved changes gives a copy").write(std::path::Path::new(&copy)).unwrap();
    let bytes = dir.read("copy.diacraft");
    left.absent(&bytes, BOB, "the recovery copy");
    assert_named(&bytes, CY, "the recovery copy");
    let mut back = blank_session();
    back.accept_recovery(diacraft_engine::recovery::read(std::path::Path::new(&copy)).unwrap()).unwrap();
    assert_eq!(said(&mut back), others);

    delete_every_comment(&mut s);
    let empty = dir.path("empty.diacraft");
    s.recovery_capture().expect("a drawing with unsaved changes gives a copy").write(std::path::Path::new(&empty)).unwrap();
    left.no_comments(&dir.read("empty.diacraft"), "the recovery copy with no comment left");
    left.none();
}
