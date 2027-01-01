//! A group of an `.odg` with no name that has a title and a description (`svg:title` and `svg:desc`, which the rows
//! `visAltText` and `visAltDescription` of the group hold) is saved to `.odg` again after a visit through `.diacraft` or through a VSDX file, and the title and the description come back.
//! The words stand on the group's element, so a change of them needs no name of the group. Each visit is plain: `file.open`, then `file.save_as`, one leg a session.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::leg;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, part_bytes, part_names, part_of};

const TITLE: &str = "<svg:title>Pump group</svg:title>";

const NEW: &str = "<svg:title>Other pump</svg:title><svg:desc>Three boxes</svg:desc>";

/// The group's markup: `name` (an attribute or none), its `title` element when there is one, its description, then two rectangles, the first with `member` inside it.
fn group(name: &str, title: &str, member: &str) -> String {
    format!(
        concat!(
            r#"<draw:g{name}>{title}<svg:desc>Two boxes</svg:desc>"#,
            r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="2cm">{member}</draw:rect>"#,
            r#"<draw:rect draw:style-name="gr1" svg:x="6cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"/></draw:g>"#
        ),
        name = name,
        title = title,
        member = member
    )
}

/// The visit `a` to `b` to `c`, each leg a session of its own; `c` is the last file's text of `content.xml`.
fn visit(source: &[u8], a: &str, b: &str, c: &str) -> String {
    let dir = Dir::new();
    dir.write(a, source);
    leg(&dir, a, b);
    leg(&dir, b, c);
    part_of(&dir.read(c), "content.xml")
}

fn assert_kept(content: &str) {
    assert!(content.contains(TITLE), "{content}");
    assert!(content.contains("<svg:desc>Two boxes</svg:desc>"), "{content}");
}

/// **The vector**, through `.diacraft` and through a VSDX file: the visit finishes, and the file it ends with holds the group's title and description.
#[test]
fn an_unnamed_group_with_a_title_and_a_description_finishes_the_plain_visit_and_keeps_them() {
    let source = Drawing::new().page(&group("", TITLE, "")).bytes();
    assert_kept(&visit(&source, "a.odg", "b.diacraft", "c.odg"));
    assert_kept(&visit(&source, "a.odg", "b.vsdx", "c.odg"));
}

/// The same drawing as a flat `.fodg`.
#[test]
fn the_flat_drawing_of_the_vector_finishes_the_plain_visit_too() {
    let source = Drawing::new().page(&group("", TITLE, "")).flat_bytes();
    assert_kept(&visit(&source, "a.fodg", "b.diacraft", "c.odg"));
}

/// The controls: a group with a name of its own, one with no title (and a description), a title on a member, and a plain Save of the file all finish.
#[test]
fn the_controls_of_the_vector_finish_the_plain_visit() {
    let named = Drawing::new().page(&group(r#" draw:name="Pump""#, TITLE, "")).bytes();
    assert_kept(&visit(&named, "a.odg", "b.diacraft", "c.odg"));
    let no_title = Drawing::new().page(&group("", "", "")).bytes();
    let content = visit(&no_title, "a.odg", "b.diacraft", "c.odg");
    assert!(content.contains("<svg:desc>Two boxes</svg:desc>"), "{content}");
    let on_member = Drawing::new().page(&group("", "", "<svg:title>Box</svg:title>")).bytes();
    assert!(visit(&on_member, "a.odg", "b.diacraft", "c.odg").contains("<svg:title>Box</svg:title>"));
    // A plain Save of the `.odg`.
    let dir = Dir::new();
    dir.write("a.odg", &Drawing::new().page(&group("", TITLE, "")).bytes());
    let mut s = opened(&dir.path("a.odg"));
    let saved = s.execute("file.save", &json!({})).unwrap_or_else(|e| panic!("a plain save: {e}"));
    assert_eq!(saved["edited"], false, "{saved}");
    assert_kept(&part_of(&dir.read("a.odg"), "content.xml"));
}

/// A copy of a group of the file that has a title and a description is saved into the file with both, and the save does not say that something is left out.
#[test]
fn a_copy_of_a_group_with_a_title_is_saved_with_no_warning() {
    let dir = Dir::new();
    dir.write("a.odg", &Drawing::new().page(&group(r#" draw:name="Pump""#, TITLE, "")).bytes());
    let mut s = opened(&dir.path("a.odg"));
    let id =
        s.document().and_then(|d| d.pages.get(0)).and_then(|p| p.shapes.iter().find(|x| !x.children.is_empty()).map(|x| x.id)).expect("the group");
    crate::run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    let saved = crate::run(&mut s, "file.save", json!({}));
    assert!(saved["warnings"].as_array().is_none_or(Vec::is_empty), "{saved}");
    let content = part_of(&dir.read("a.odg"), "content.xml");
    assert_eq!(content.matches(TITLE).count(), 2, "{content}");
}

/// A title changed on the group in the session, then a Save into the file: the new title is **never left out of the file without a word**: the save writes it, or is refused in words (a group
/// the file has with no name has no entry to carry its rows, and the splice leaves the group's elements as they are).
#[test]
fn a_title_changed_on_an_unnamed_group_of_the_file_is_written_or_refused_and_never_dropped() {
    let dir = Dir::new();
    dir.write("a.odg", &Drawing::new().page(&group("", TITLE, "")).bytes());
    let mut s = opened(&dir.path("a.odg"));
    let id =
        s.document().and_then(|d| d.pages.get(0)).and_then(|p| p.shapes.iter().find(|x| !x.children.is_empty()).map(|x| x.id)).expect("the group");
    crate::run(&mut s, "shape.alt_text", json!({ "id": id, "title": "Other pump" }));
    match s.execute("file.save", &json!({})) {
        Ok(_) => assert!(
            part_of(&dir.read("a.odg"), "content.xml").contains("<svg:title>Other pump</svg:title>"),
            "the new title was left out of the file"
        ),
        // The engine's words for a group with no name that holds data: the group first, and the ways out; the writer's own words are the library's.
        Err(e) => assert!(
            e.to_string().contains("the group with no name numbered 1") && e.to_string().contains("has data of its own or a link to a master"),
            "{e}"
        ),
    }
}

/// The drawing whose one group has the name `name` (an attribute or none) and the title and the description of [`group`], opened.
fn titled(dir: &Dir, name: &str, title: &str) -> Session {
    dir.write("a.odg", &Drawing::new().page(&group(name, title, "")).bytes());
    opened(&dir.path("a.odg"))
}

fn group_of(s: &Session) -> u32 {
    s.document().and_then(|d| d.pages.get(0)).and_then(|p| p.shapes.iter().find(|x| !x.children.is_empty()).map(|x| x.id)).expect("the group")
}

fn give(s: &mut Session, title: &str, description: &str) {
    let id = group_of(s);
    crate::run(s, "shape.alt_text", json!({ "id": id, "title": title, "description": description }));
}

fn alt_of(s: &mut Session) -> Value {
    let id = group_of(s);
    let read = crate::run(s, "shape.alt_text", json!({ "id": id }));
    json!([read["title"], read["description"]])
}

/// Whether a part of the package names a row of alt text: DiaCraft's own data would, and the element says the words.
fn names_alt_rows(bytes: &[u8]) -> bool {
    part_names(bytes).iter().filter_map(|name| part_bytes(bytes, name)).any(|part| part.windows(6).any(|w| w == b"visAlt"))
}

/// A title and a description changed on a group of the file, named or not, are written on its element, in place of the old ones, and DiaCraft's data says none of them.
#[test]
fn a_changed_title_and_description_of_a_group_are_written_on_its_element() {
    for name in ["", r#" draw:name="Pump""#] {
        let dir = Dir::new();
        let mut s = titled(&dir, name, TITLE);
        give(&mut s, "Other pump", "Three boxes");
        let saved = crate::run(&mut s, "file.save", json!({}));
        assert_eq!(saved["edited"], true, "{name:?}: {saved}");
        let bytes = dir.read("a.odg");
        let content = part_of(&bytes, "content.xml");
        assert!(content.contains(NEW), "{name:?}: {content}");
        assert_eq!((content.matches("<svg:title>").count(), content.matches("<svg:desc>").count()), (1, 1), "{name:?}: {content}");
        assert!(!names_alt_rows(&bytes), "{name:?}: DiaCraft's data needs none of the words");
        let mut t = opened(&dir.path("a.odg"));
        assert_eq!(alt_of(&mut t), json!(["Other pump", "Three boxes"]), "{name:?}");
        let again = crate::run(&mut t, "file.save", json!({}));
        assert_eq!(again["edited"], false, "{name:?}: a second save is no edit: {again}");
        assert_eq!(dir.read("a.odg"), bytes, "{name:?}: and the file is the same bytes");
    }
}

/// Words taken out take their element out, and words given to a group that had none stand first in its element, the title before the description.
#[test]
fn a_title_taken_out_of_a_group_or_given_to_one_changes_its_element() {
    for name in ["", r#" draw:name="Pump""#] {
        let dir = Dir::new();
        let mut s = titled(&dir, name, TITLE);
        give(&mut s, "", "");
        crate::run(&mut s, "file.save", json!({}));
        let content = part_of(&dir.read("a.odg"), "content.xml");
        assert!(!content.contains("<svg:title") && !content.contains("<svg:desc"), "{name:?}: {content}");
        let mut t = opened(&dir.path("a.odg"));
        assert_eq!(alt_of(&mut t), json!(["", ""]), "{name:?}");
        give(&mut t, "Other pump", "Three boxes");
        crate::run(&mut t, "file.save", json!({}));
        let bytes = dir.read("a.odg");
        let content = part_of(&bytes, "content.xml");
        assert!(
            content.split("<draw:g").nth(1).is_some_and(|g| g.split_once('>').is_some_and(|(_, kids)| kids.starts_with(NEW))),
            "{name:?}: {content}"
        );
        assert!(!names_alt_rows(&bytes), "{name:?}: DiaCraft's data needs none of the words");
        assert_eq!(alt_of(&mut opened(&dir.path("a.odg"))), json!(["Other pump", "Three boxes"]), "{name:?}");
    }
}

/// A group drawn in the session with alt text, a copy of a group whose words changed, and the drawing saved as DiaCraft's own file and then as `.odg`: each element says its words.
#[test]
fn a_group_of_a_new_drawing_and_a_copy_of_a_group_say_their_words_on_their_elements() {
    let dir = Dir::new();
    let mut s = titled(&dir, "", TITLE);
    give(&mut s, "Other pump", "Three boxes");
    let id = group_of(&s);
    crate::run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    crate::run(&mut s, "file.save", json!({}));
    let bytes = dir.read("a.odg");
    assert_eq!(part_of(&bytes, "content.xml").matches(NEW).count(), 2);
    assert!(!names_alt_rows(&bytes));
    crate::run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut back = opened(&dir.path("b.diacraft"));
    crate::run(&mut back, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let bytes = dir.read("c.odg");
    assert_eq!(part_of(&bytes, "content.xml").matches(NEW).count(), 2);
    assert!(!names_alt_rows(&bytes));
}
