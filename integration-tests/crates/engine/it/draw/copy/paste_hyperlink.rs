//! Paste as Hyperlink's side of the engine (
//! vector V11): `edit.paste_hyperlink` puts one hyperlink on the shapes named, or on the page itself, in one undo step and makes no shape, the address Paste as Hyperlink takes from
//! text, and a copy that names its drawing's file in the shapes format (fragment version 4); version 1 is refused.

mod page_links;
mod page_links_files;

use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_engine::draw::links::address_in;
use diacraft_engine::{ClipboardOffer, Session, find_command, native_fragment, param_keys};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::{blank_session, run, snapshot};

/// A folder of its own under the temporary folder, removed when it goes.
struct Dir(std::path::PathBuf);

impl Dir {
    fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        loop {
            let n = NEXT.fetch_add(1, Ordering::Relaxed);
            let dir = std::env::temp_dir().join(format!("diacraft-engine-hyperlink-{}-{}", std::process::id(), n));
            match std::fs::create_dir(&dir) {
                Ok(()) => break Dir(dir),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("a scratch folder: {e}"),
            }
        }
    }

    fn path(&self, name: &str) -> String {
        self.0.join(name).to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ids(answer: &Value) -> Vec<u32> {
    answer["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

fn links(s: &mut Session, id: u32) -> Vec<Value> {
    run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone()
}

/// The links of page `page` itself.
fn page_links(s: &mut Session, page: u32) -> Vec<Value> {
    run(s, "hyperlink.list", json!({"page": page}))["links"].as_array().unwrap().clone()
}

/// What each link of a list is called and where it goes: its row, its address, its description and its sub-address.
fn told(links: &[Value]) -> Vec<[&str; 4]> {
    links.iter().map(|link| ["name", "address", "description", "sub_address"].map(|key| link[key].as_str().unwrap())).collect()
}

fn drop_rectangles(s: &mut Session) {
    for x in [2.0, 5.0] {
        run(s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}));
    }
}

/// The words of a refusal, and that it left the drawing and its history as they were.
#[track_caller]
fn refused(s: &mut Session, params: Value) -> String {
    let before = snapshot(s);
    let words = s.execute("edit.paste_hyperlink", &params).expect_err("refused").to_string();
    assert_eq!(snapshot(s), before, "{params}: nothing changes");
    words
}

/// The clipboard's text `  https://example.org/a  ` with no shape named gives the page one Hyperlink row whose address and description are that text trimmed, in one
/// undo step. No shape is made, and the rectangle that was there is unchanged.
#[test]
fn an_address_with_no_shape_named_is_a_link_of_the_page() {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}));
    let before = snapshot(&s);
    let address = address_in("  https://example.org/a  ").expect("an address");
    assert_eq!(address, "https://example.org/a", "the spaces at its ends are trimmed");
    let answer = run(&mut s, "edit.paste_hyperlink", json!({"address": address}));
    assert_eq!(answer, json!({"page": 1, "on": "page", "ids": [], "added": 1, "link": "Row_1"}), "the answer says where the row went");
    assert_eq!(told(&page_links(&mut s, 1)), [["Row_1", "https://example.org/a", "https://example.org/a", ""]]);
    assert_eq!(doc(&s).page(1).unwrap().shapes, before.document.as_ref().unwrap().page(1).unwrap().shapes, "no shape is made, and none is changed");
    let history = s.history().unwrap();
    assert_eq!(history.undo_len(), before.undo_steps + 1, "one undo step");
    assert_eq!(history.next_undo_label(), Some("Paste as Hyperlink"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.document.as_ref(), "one undo takes it back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(page_links(&mut s, 1).len(), 1);
}

/// With shapes named the row goes on each of them, after the links it has, in one undo step. No shape is made and the page gets no link.
#[test]
fn each_shape_named_gets_the_link_after_those_it_has() {
    let mut s = blank_session();
    drop_rectangles(&mut s);
    run(&mut s, "hyperlink.set", json!({"id": 1, "links": [{"address": "https://example.org/old", "description": "Old", "default": true}]}));
    let before = snapshot(&s);
    let path = r"C:\Users\a\l1.txt";
    let answer = run(&mut s, "edit.paste_hyperlink", json!({"address": path, "ids": [2, 1, 2]}));
    assert_eq!(answer, json!({"page": 1, "on": "shapes", "ids": [2, 1], "added": 2}));
    assert_eq!(
        told(&links(&mut s, 1)),
        [["Row_1", "https://example.org/old", "Old", ""], ["Row_2", path, path, ""]],
        "the link it had is kept, and first"
    );
    assert_eq!(told(&links(&mut s, 2)), [["Row_1", path, path, ""]]);
    assert!(page_links(&mut s, 1).is_empty(), "the page gets none");
    assert_eq!(doc(&s).page(1).unwrap().shapes.len(), 2, "no shape is made");
    assert_eq!(s.history().unwrap().undo_len(), before.undo_steps + 1, "one undo step for both");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Paste as Hyperlink"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.document.as_ref());
}

/// A shape on a locked layer gets no link: it is left out and named with why, and the others get theirs. With none left the call is refused, and the page gets none either. A lock of the
/// `Protection` section keeps no link off, as for `hyperlink.add`.
#[test]
fn a_shape_on_a_locked_layer_is_left_out_and_named() {
    let mut s = blank_session();
    for x in [1.0, 3.0, 5.0] {
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 6.0}));
    }
    run(&mut s, "shape.rename", json!({"id": 3, "name": "Plan"}));
    for lock in ["LockFormat", "LockCustProp"] {
        run(&mut s, "sheet.set_cell", json!({"id": 2, "cell": lock, "formula": "1"}));
    }
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [3], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let answer = run(&mut s, "edit.paste_hyperlink", json!({"address": "/home/a/l1.txt", "ids": [1, 2, 3]}));
    assert_eq!((&answer["ids"], &answer["locked"], &answer["added"]), (&json!([1, 2]), &json!([3]), &json!(2)), "{answer}");
    assert_eq!(answer["says"], json!("Plan is on the locked layer \"Frozen\", so it was not changed"));
    assert_eq!([1, 2, 3].map(|id| links(&mut s, id).len()), [1, 1, 0]);
    let words = refused(&mut s, json!({"address": "/home/a/l2.txt", "ids": [3]}));
    assert!(words.contains("\"Frozen\"") && words.contains("unlock the layer first"), "{words}");
    assert!(page_links(&mut s, 1).is_empty(), "a link with no shape to go on does not go on the page");
}

/// A path is written as the system gives it: no blank, sign or letter outside ASCII becomes a percent sequence or is lost. Each paste adds a row of its own.
#[test]
fn a_path_is_kept_as_it_is() {
    let mut s = blank_session();
    drop_rectangles(&mut s);
    let paths = [
        "/home/a/my plan #1 50% \u{fc}ber.txt",
        "/Users/a/Zeichnungen/\u{56f3}.pdf",
        r"C:\Users\a b\100% #2.docx",
        r"\\server\share\r&d; <q>.txt",
        "/home/a/%41.txt",
    ];
    for path in paths {
        run(&mut s, "edit.paste_hyperlink", json!({"address": path}));
        run(&mut s, "edit.paste_hyperlink", json!({"address": path, "ids": [1]}));
    }
    let want: Vec<[String; 4]> =
        paths.iter().enumerate().map(|(at, path)| [format!("Row_{}", at + 1), (*path).to_owned(), (*path).to_owned(), String::new()]).collect();
    assert_eq!(told(&page_links(&mut s, 1)), want.iter().map(|row| row.each_ref().map(String::as_str)).collect::<Vec<_>>());
    assert_eq!(told(&links(&mut s, 1)), want.iter().map(|row| row.each_ref().map(String::as_str)).collect::<Vec<_>>());
    let refused = s.execute("hyperlink.follow", &json!({"page": 1})).unwrap_err().to_string();
    assert!(
        refused.contains("my plan #1 50%") && refused.contains("is a file or a path, and is not followed"),
        "a click says where it goes and opens nothing: {refused}"
    );
}

/// The page is the one named, a background page among them; with no page named it is the first with the shapes, else the first that is not a background.
#[test]
fn the_link_goes_on_the_page_named() {
    let mut s = blank_session();
    run(&mut s, "page.add", json!({"name": "Behind", "background": true}));
    run(&mut s, "page.add", json!({"name": "Second"}));
    let named = |s: &Session, name: &str| doc(s).pages.iter().find(|page| &*page.name == name).unwrap().id;
    let (behind, second) = (named(&s, "Behind"), named(&s, "Second"));
    let shape = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": second, "x": 2.0, "y": 6.0}))["id"].as_u64().unwrap();
    run(&mut s, "edit.paste_hyperlink", json!({"address": "/a", "page": behind}));
    run(&mut s, "edit.paste_hyperlink", json!({"address": "/b", "description": "The second", "page": second}));
    assert_eq!(told(&page_links(&mut s, behind)), [["Row_1", "/a", "/a", ""]], "a background page has links of its own");
    assert_eq!(told(&page_links(&mut s, second)), [["Row_1", "/b", "The second", ""]]);
    assert!(page_links(&mut s, 1).is_empty());
    let answer = run(&mut s, "edit.paste_hyperlink", json!({"address": "/c", "ids": [shape]}));
    assert_eq!(answer["page"], json!(second), "the page that holds the shape");
}

/// The command's params doc names the keys it takes.
#[test]
fn the_params_doc_names_the_keys() {
    let keys = param_keys(find_command("edit.paste_hyperlink").unwrap().params).unwrap();
    assert_eq!(keys, ["address", "description", "ids", "page"]);
}

/// A link the engine refuses changes nothing and says why. An address is data: one with a line break, a control character or an invisible mark, and one that is too long, are refused in words
/// for a person, on a shape and on the page.
#[test]
fn a_link_that_is_refused_changes_nothing() {
    let mut s = blank_session();
    drop_rectangles(&mut s);
    let long = format!("/home/a/{}", "a".repeat(32_000));
    for (params, says) in [
        (json!({}), "missing `address`"),
        (json!({"address": ""}), "must not be empty"),
        (json!({"address": "   "}), "must not be empty"),
        (json!({"address": 5}), "`address` must be text"),
        (json!({"address": "/home/a/two\nlines.txt"}), "holds a line break, a control character or an invisible mark"),
        (json!({"address": "/home/a/\u{7}.txt"}), "holds a line break, a control character or an invisible mark"),
        (json!({"address": "/home/a/\u{202e}txt.exe"}), "holds a line break, a control character or an invisible mark"),
        (json!({"address": long}), "is longer than 4096 characters"),
        (json!({"address": "/a", "description": "two\u{0}parts"}), "must not hold control characters"),
        (json!({"address": "/a", "page": 9}), "9"),
        (json!({"address": "/a", "ids": [77]}), "has no shape 77"),
        (json!({"address": "/a", "ids": []}), "`ids` must hold between 1 and"),
        (json!({"address": "/a", "ids": "1"}), "`ids` must be an array"),
        (json!({"address": "/a", "x": 1.0, "y": 2.0}), "unknown parameter"),
    ] {
        let words = refused(&mut s, params.clone());
        assert!(words.contains(says), "{params}: {words}");
        if params.get("ids").is_none() && params.get("page").is_none() {
            let mut on_a_shape = params;
            on_a_shape["ids"] = json!([1]);
            let words = refused(&mut s, on_a_shape);
            assert!(words.contains(says), "on a shape: {words}");
        }
    }
}

/// A page holds at most 256 links, as a shape does.
#[test]
fn a_full_page_takes_no_more_links() {
    let mut s = blank_session();
    let full: Vec<Value> = (0..256).map(|n| json!({"address": format!("/{n}")})).collect();
    run(&mut s, "hyperlink.set", json!({"page": 1, "links": full}));
    let words = refused(&mut s, json!({"address": "/one more"}));
    assert!(words.contains("a page holds at most 256 hyperlinks"), "{words}");
}

/// A copy of two rectangles from a drawing never saved names no file; once the drawing is saved, a copy and a cut name its
/// absolute path, and a paste in another drawing keeps it.
#[test]
fn a_copy_names_the_file_of_a_saved_drawing_and_none_for_one_never_saved() {
    let dir = Dir::new();
    let mut s = blank_session();
    drop_rectangles(&mut s);
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    let unsaved = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&unsaved).unwrap(), None, "a drawing never saved names no file");
    let path = dir.path("plan.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    run(&mut s, "edit.copy", json!({"ids": [1, 2]}));
    let saved = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&saved).unwrap().as_deref(), Some(path.as_str()), "the fragment names the file");
    assert_eq!(s.clipboard().unwrap().source(), Some(path.as_str()));
    run(&mut s, "edit.cut", json!({"ids": [2]}));
    let cut = s.clipboard_fragment().unwrap().unwrap().fragment;
    assert_eq!(native_fragment::source_of(&cut).unwrap().as_deref(), Some(path.as_str()), "a cut too");
    // Another drawing that takes the copy keeps what it names, and still pastes the shapes.
    let mut other = blank_session();
    other.receive_clipboard(ClipboardOffer::Shapes(&saved)).unwrap();
    assert_eq!(other.clipboard().unwrap().source(), Some(path.as_str()));
    assert_eq!(ids(&run(&mut other, "edit.paste", json!({}))).len(), 2);
}

/// CRC-32 (IEEE 802.3), the checksum the fragment's header holds.
pub(crate) fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0_u32;
    for byte in bytes {
        crc ^= u32::from(*byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
        }
    }
    !crc
}

/// The meta block and the package of the fragment `bytes`, and a fragment of `version` made of them.
fn split(bytes: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let meta = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    (bytes[24..24 + meta].to_vec(), bytes[24 + meta..].to_vec())
}

fn build(version: u16, meta: &[u8], package: &[u8]) -> Vec<u8> {
    let mut body = meta.to_vec();
    body.extend_from_slice(package);
    let mut out = native_fragment::MAGIC.to_vec();
    out.extend_from_slice(&version.to_le_bytes());
    out.extend_from_slice(&0_u16.to_le_bytes());
    out.extend_from_slice(&u32::try_from(meta.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&u32::try_from(package.len()).unwrap().to_le_bytes());
    out.extend_from_slice(&crc32(&body).to_le_bytes());
    out.extend_from_slice(&body);
    out
}

/// A version-4 fragment of two rectangles with a path length of 0 pastes both. A version-1 one,
/// a version-5 one (refused in words that a newer DiaCraft copied it) and one whose path length passes its meta block are refused, and none changes anything.
#[test]
fn an_older_a_newer_or_a_hostile_fragment_changes_nothing() {
    let mut source = blank_session();
    drop_rectangles(&mut source);
    run(&mut source, "edit.copy", json!({"ids": [1, 2]}));
    let two = source.clipboard_fragment().unwrap().unwrap().fragment;
    let (meta, package) = split(&two);
    assert_eq!(&meta[meta.len() - 4..], &[0, 0, 0, 0], "a drawing never saved: a path length of 0");
    let mut s = blank_session();
    s.receive_clipboard(ClipboardOffer::Shapes(&two)).unwrap_or_else(|e| panic!("version 4 with no path: {e}"));
    assert_eq!(s.clipboard().unwrap().source(), None);
    assert_eq!(ids(&run(&mut s, "edit.paste", json!({}))).len(), 2, "both rectangles");
    let one = build(1, &meta[..meta.len() - 4], &package);
    let five = build(5, &meta, &package);
    let mut past = meta[..meta.len() - 4].to_vec();
    past.extend_from_slice(&1_000_u32.to_le_bytes());
    past.extend_from_slice(b"/home/a/plan.diacraft");
    let hostile = build(4, &past, &package);
    for (what, bytes, says) in [("version 1", &one, "version"), ("version 5", &five, "newer DiaCraft"), ("a path past its block", &hostile, "path")] {
        let mut s = blank_session();
        let before = snapshot(&s);
        let refused = s.receive_clipboard(ClipboardOffer::Shapes(bytes)).expect_err(what).to_string();
        assert!(refused.contains(says), "{what}: {refused}");
        assert_eq!(snapshot(&s), before, "{what}: nothing changes");
        assert!(s.clipboard().is_none(), "{what}: the session's copy is as it was");
    }
}
