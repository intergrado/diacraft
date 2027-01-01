//! A link in the text of an `.odg` stays on its words, whichever file the drawing is kept in: the `.odg` itself, a `.diacraft` or a `.vsdx`. A word of its paragraph is changed, the drawing is saved,
//! opened again and saved as a new `.odg`, and the link is where a person left it, with its address, at each of those steps.

use diacraft_doc::{Document, Text, TextPart};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::{leg, named};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, id_of, read_back, rect};

/// The files a drawing is kept in, each as this test calls it.
const KINDS: [&str; 3] = ["a.odg", "a.diacraft", "a.vsdx"];

/// A command and its parameters but for the shape.
pub(super) type Edit = (&'static str, Value);

/// Text as LibreOffice writes it, `[words]` of it a link to a page.
pub(super) fn markup(text: &str) -> String {
    text.replace('[', r#"<text:a xlink:type="simple" xlink:href="https://example.org/page">"#).replace(']', "</text:a>")
}

/// A drawing of the shape `A` with the paragraph `text` ([`markup`]).
fn drawing(text: &str) -> Vec<u8> {
    Drawing::new().page(&rect("A", (2.0, 3.0, 6.0, 2.0), &markup(text))).bytes()
}

/// The characters of `text` with each of its links in brackets: `See [this page] first`.
fn shown(text: &Text) -> String {
    shown_under(text, "xlink:href")
}

/// [`shown`] for a text whose links say their address under the attribute `href`.
pub(super) fn shown_under(text: &Text, href: &str) -> String {
    let characters: String = text
        .parts
        .iter()
        .filter_map(|part| match part {
            TextPart::Chars(shown) | TextPart::Fld { text: shown, .. } => Some(&**shown),
            _ => None,
        })
        .collect();
    let links = diacraft_odg::links_of(text, &mut 0);
    let line = |(number, line): (usize, &str)| {
        let letters: Vec<char> = line.chars().collect();
        let mut marked = String::new();
        for at in 0..=letters.len() {
            for link in links.iter().filter(|link| link.at.paragraph == number && link.at.to == at) {
                assert_eq!(link.element.attrs.get(href), Some("https://example.org/page"));
                marked.push(']');
            }
            if links.iter().any(|link| link.at.paragraph == number && link.at.from == at) {
                marked.push('[');
            }
            marked.extend(letters.get(at));
        }
        marked
    };
    characters.split('\n').enumerate().map(line).collect::<Vec<_>>().join("\n")
}

/// The texts of the shapes of `doc`, the members of a group in its place.
fn texts(doc: &Document) -> Vec<String> {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk());
    shapes.filter_map(|(shape, _)| shape.text.as_deref().map(shown)).filter(|text| !text.is_empty()).collect()
}

fn held(s: &Session) -> Vec<String> {
    texts(s.document().unwrap())
}

/// The warnings of a save that name a link of the text of a shape.
fn link_warnings(said: &Value) -> Vec<String> {
    let warnings = said["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str);
    warnings.filter(|words| words.contains("of the text of shape")).map(str::to_owned).collect()
}

/// The drawing `source`, an `.odg`, opened from the file `kind` that it was saved as.
fn kept_as(dir: &Dir, kind: &str, source: &[u8]) -> Session {
    dir.write("a.odg", source);
    if kind != "a.odg" {
        no_link_is_named(&leg(dir, "a.odg", kind), kind, "as it was read");
    }
    opened(&dir.path(kind))
}

pub(super) fn typed(start: usize, end: usize, text: &str) -> Edit {
    ("shape.set_text", json!({ "text": text, "start": start, "end": end }))
}

pub(super) fn bold(start: usize, end: usize) -> Edit {
    ("text.format", json!({ "start": start, "end": end, "bold": true }))
}

/// Makes `edit` on the shape `id`.
pub(super) fn make(s: &mut Session, id: u32, (command, params): &Edit) {
    let mut params = params.clone();
    if *command == "text.format" {
        params["ids"] = json!([id]);
    } else {
        params["id"] = json!(id);
    }
    run(s, command, params);
}

/// Saves the drawing of `s` in its own file `kind`. The check after it names no link. **A drawing of a `.diacraft` saved as one is not checked**: the file holds the whole model, so there is nothing to
/// compare, and the links are asked for in the file by whoever calls this.
#[track_caller]
fn saved_in_its_own_file(s: &mut Session, kind: &str, what: &str) -> Value {
    let said = run(s, "file.save", json!({}));
    if kind == "a.diacraft" {
        assert_eq!(said["checked"], Value::Null, "{kind}, {what}: {said}");
    } else {
        no_link_is_named(&said, kind, what);
    }
    said
}

/// The check after a save names no link, and nothing at all of an `.odg` or a `.diacraft`.
#[track_caller]
fn no_link_is_named(said: &Value, kind: &str, what: &str) {
    assert_eq!(said["checked"]["done"], json!(true), "{kind}, {what}: {said}");
    let names = named(said);
    assert!(!names.iter().any(|class| class == "hyperlinks"), "{kind}, {what}: {said}");
    assert!(kind == "a.vsdx" || names.is_empty(), "{kind}, {what}: {said}");
}

/// Saves the drawing of `s` in its own file `kind`, opens that again and saves it as a new `.odg`: the texts are `now` in both, and no check names a link.
#[track_caller]
fn saved_and_written_anew(s: &mut Session, dir: &Dir, kind: &str, now: &[&str], what: &str) {
    assert_eq!(held(s), now, "{kind}, {what}: as edited");
    saved_in_its_own_file(s, kind, what);
    assert_eq!(held(&opened(&dir.path(kind))), now, "{kind}, {what}: opened again");
    no_link_is_named(&leg(dir, kind, "new.odg"), kind, what);
    assert_eq!(texts(&read_back(&dir.read("new.odg")).0), now, "{kind}, {what}: a new .odg");
}

/// What a person does to "See [this page] first", and what the text is then.
fn changes() -> Vec<(&'static str, Vec<Edit>, &'static str)> {
    vec![
        ("nothing", vec![], "See [this page] first"),
        ("a word after it changed", vec![typed(14, 19, "now")], "See [this page] now"),
        ("a word made bold", vec![bold(0, 3)], "See [this page] first"),
        ("typed before it", vec![typed(0, 0, "Now ")], "Now See [this page] first"),
        ("typed at its start", vec![typed(4, 4, "all ")], "See all [this page] first"),
        ("typed right after it", vec![typed(13, 13, "s")], "See [this page]s first"),
        ("typed in it", vec![typed(9, 9, "web ")], "See [this web page] first"),
        ("a word of it changed", vec![typed(9, 13, "site")], "See [this site] first"),
        ("a word of it deleted", vec![typed(4, 9, "")], "See [page] first"),
        ("its words deleted", vec![typed(4, 13, "")], "See  first"),
        ("a part of it bold", vec![bold(9, 13)], "See [this page] first"),
        ("Enter pressed in it", vec![typed(8, 9, "\n")], "See [this]\n[page] first"),
        ("Enter pressed in it and the space typed again", vec![typed(8, 9, "\n"), typed(8, 9, " ")], "See [this page] first"),
        ("words before and after it changed", vec![typed(0, 19, "Look at this page now")], "Look at [this page] now"),
        ("a word after it changed, and all of it bold", vec![typed(14, 19, "now"), bold(0, 17)], "See [this page] now"),
    ]
}

/// **One table for the three files.** Each edit is made in a drawing that is kept as the `.odg` itself, as a `.diacraft` and as a `.vsdx`: the link is on the same words in the file saved and in an
/// `.odg` written anew from it, and a save with no edit writes the same bytes.
#[test]
fn an_edit_leaves_the_link_on_the_same_words_in_every_file() {
    for kind in KINDS {
        for (what, edits, now) in changes() {
            let dir = Dir::new();
            let mut s = kept_as(&dir, kind, &drawing("See [this page] first"));
            let id = id_of(s.document().unwrap(), 0, "A");
            for edit in &edits {
                make(&mut s, id, edit);
            }
            saved_and_written_anew(&mut s, &dir, kind, &[now], what);
            let written = dir.read(kind);
            run(&mut opened(&dir.path(kind)), "file.save", json!({}));
            assert!(dir.read(kind) == written, "{kind}, {what}: a save with no edit changed the file");
        }
    }
}

/// Five steps of typing, saved after each and at the end alone, and each of them undone.
#[test]
fn a_link_follows_step_after_step_and_each_undo() {
    let steps = [
        ("before it", typed(0, 0, "Now "), "Now See [this page] first"),
        ("after it", typed(23, 23, "!"), "Now See [this page] first!"),
        ("in it", typed(13, 13, "web "), "Now See [this web page] first!"),
        ("Enter in it", typed(12, 13, "\n"), "Now See [this]\n[web page] first!"),
        ("Backspace", typed(12, 13, ""), "Now See [thisweb page] first!"),
    ];
    for kind in KINDS {
        for each in [true, false] {
            let dir = Dir::new();
            let mut s = kept_as(&dir, kind, &drawing("See [this page] first"));
            let id = id_of(s.document().unwrap(), 0, "A");
            let mut before = vec!["See [this page] first"];
            for (what, edit, now) in &steps {
                make(&mut s, id, edit);
                assert_eq!(held(&s), [*now], "{kind}, {what}");
                if each {
                    saved_and_written_anew(&mut s, &dir, kind, &[now], what);
                }
                before.push(now);
            }
            saved_and_written_anew(&mut s, &dir, kind, &[steps[4].2], "all five");
            before.pop();
            while let Some(now) = before.pop() {
                run(&mut s, "edit.undo", json!({}));
                assert_eq!(held(&s), [now], "{kind}: undone");
                if each {
                    saved_and_written_anew(&mut s, &dir, kind, &[now], "undone");
                }
            }
            saved_and_written_anew(&mut s, &dir, kind, &["See [this page] first"], "all undone");
        }
    }
}

/// A letter typed and deleted leaves the text with what it was read with, and nothing beside it.
#[test]
fn a_letter_typed_and_deleted_leaves_what_was_read() {
    let dir = Dir::new();
    let mut s = kept_as(&dir, "a.diacraft", &drawing("See [this page] first"));
    let id = id_of(s.document().unwrap(), 0, "A");
    let beside = |s: &Session| s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().text.as_ref().unwrap().ext.clone();
    let read = beside(&s);
    make(&mut s, id, &typed(9, 9, "x"));
    assert_ne!(beside(&s), read);
    make(&mut s, id, &typed(9, 10, ""));
    assert_eq!(beside(&s), read);
}

/// The other commands that change a text: several ranges in one call, find and replace, a word changed through the document, and a batch.
#[test]
fn every_command_that_changes_a_text_takes_the_link_along() {
    type Change = fn(u32) -> Edit;
    let cases: [(&str, Change, &str); 5] = [
        (
            "ranges before, in and after it",
            |id| {
                let edits =
                    json!([{"start": 0, "end": 3, "text": "Read"}, {"start": 9, "end": 9, "text": "web "}, {"start": 14, "end": 19, "text": "now"}]);
                ("shape.set_text", json!({ "id": id, "edits": edits }))
            },
            "Read [this web page] now",
        ),
        ("find and replace beside it", |_| ("edit.replace", json!({ "what": "first", "with": "at once" })), "See [this page] at once"),
        ("find and replace in it", |_| ("edit.replace", json!({ "what": "page", "with": "sheet" })), "See [this sheet] first"),
        ("a spelling correction", |_| ("spelling.change_all", json!({ "word": "first", "to": "last" })), "See [this page] last"),
        (
            "a batch",
            |id| {
                let step = |start: usize, text: &str| json!({ "command": "shape.set_text", "params": { "id": id, "text": text, "start": start, "end": start } });
                ("command.batch", json!({ "commands": [step(0, "Now "), step(23, "!")] }))
            },
            "Now See [this page] first!",
        ),
    ];
    for kind in KINDS {
        for (what, change, now) in &cases {
            let dir = Dir::new();
            let mut s = kept_as(&dir, kind, &drawing("See [this page] first"));
            let (command, params) = change(id_of(s.document().unwrap(), 0, "A"));
            run(&mut s, command, params);
            saved_and_written_anew(&mut s, &dir, kind, &[now], what);
        }
    }
}

/// A page number before a link takes another digit when its page goes to the end: the link goes along, though no person typed.
#[test]
fn a_page_number_that_changes_moves_the_link_after_it() {
    let text = "Page <text:page-number>1</text:page-number> of [the plan]";
    let first = Drawing::new().page(&rect("A", (2.0, 3.0, 6.0, 2.0), &markup(text)));
    let ten = (1..10).fold(first, |drawing, _| drawing.page(""));
    let dir = Dir::new();
    let mut s = kept_as(&dir, "a.diacraft", &ten.bytes());
    assert_eq!(held(&s), ["Page 1 of [the plan]"]);
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "page.move", json!({ "id": page, "to": 9 }));
    saved_and_written_anew(&mut s, &dir, "a.diacraft", &["Page 10 of [the plan]"], "the page moved");
}

/// A copy of a shape has the link where the shape has it, and each follows its own edits.
#[test]
fn a_copy_of_a_shape_has_the_link_where_the_shape_has_it() {
    for kind in ["a.odg", "a.diacraft"] {
        let dir = Dir::new();
        let mut s = kept_as(&dir, kind, &drawing("See [this page] first"));
        let id = id_of(s.document().unwrap(), 0, "A");
        make(&mut s, id, &typed(0, 0, "Now "));
        run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
        saved_and_written_anew(&mut s, &dir, kind, &["Now See [this page] first", "Now See [this page] first"], "copied");
        let copy = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).find(|other| *other != id).unwrap();
        make(&mut s, copy, &typed(8, 12, "that"));
        saved_and_written_anew(&mut s, &dir, kind, &["Now See [this page] first", "Now See [that page] first"], "the copy edited");
    }
}

/// The text of a member of a group is edited as any other.
#[test]
fn a_member_of_a_group_keeps_its_link() {
    let shapes = [("A", 3.0, "See [this page] first"), ("B", 9.0, "plain")];
    let shapes: String = shapes.iter().map(|(name, y, text)| rect(name, (2.0, *y, 6.0, 2.0), &markup(text))).collect();
    let dir = Dir::new();
    let mut s = kept_as(&dir, "a.diacraft", &Drawing::new().page(&shapes).bytes());
    let [a, b] = ["A", "B"].map(|name| id_of(s.document().unwrap(), 0, name));
    run(&mut s, "shape.group", json!({ "ids": [a, b] }));
    make(&mut s, a, &typed(14, 19, "now"));
    saved_and_written_anew(&mut s, &dir, "a.diacraft", &["See [this page] now", "plain"], "in a group");
}

/// "here" twice, the second of them a link, in a text that is typed over whole: the link is on the second.
#[test]
fn a_link_goes_to_the_same_one_of_its_words() {
    for kind in KINDS {
        let dir = Dir::new();
        let mut s = kept_as(&dir, kind, &drawing("go here or [here] now"));
        let id = id_of(s.document().unwrap(), 0, "A");
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "come here and here then" }));
        saved_and_written_anew(&mut s, &dir, kind, &["come here and [here] then"], "typed over");
    }
    let dir = Dir::new();
    let mut s = kept_as(&dir, "a.diacraft", &drawing("go [here] or [here] now"));
    let id = id_of(s.document().unwrap(), 0, "A");
    make(&mut s, id, &typed(0, 2, "come"));
    saved_and_written_anew(&mut s, &dir, "a.diacraft", &["come [here] or [here] now"], "two links on one word");
}

/// A text typed over with one that has none of the link's words has no link. A `.diacraft` says nothing of it, and the `.odg` written from it says so once.
#[test]
fn a_text_replaced_whole_loses_its_link_and_the_odg_says_so_once() {
    let dir = Dir::new();
    let mut s = kept_as(&dir, "a.diacraft", &drawing("See [this page] first"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Nothing of it" }));
    let of_links = |said: &Value| {
        let warnings = said["warnings"].as_array().into_iter().flatten().filter_map(Value::as_str);
        warnings.filter(|words| words.contains("of the text of shape")).map(str::to_owned).collect::<Vec<_>>()
    };
    let saved = saved_in_its_own_file(&mut s, "a.diacraft", "replaced");
    assert_eq!(of_links(&saved), Vec::<String>::new());
    assert_eq!(held(&opened(&dir.path("a.diacraft"))), ["Nothing of it"]);
    let new = leg(&dir, "a.diacraft", "new.odg");
    no_link_is_named(&new, "a.odg", "replaced");
    let said = of_links(&new);
    assert!(said.len() == 1 && said[0].starts_with("1 link of the text of shape"), "{new}");
    assert_eq!(texts(&read_back(&dir.read("new.odg")).0), ["Nothing of it"]);
}

/// A package and a flat drawing, with the link in a paragraph, in an item of a list and in a heading.
#[test]
fn a_link_in_a_list_a_heading_and_a_flat_drawing_stays_on_its_words() {
    let text = markup("See [this page] first");
    let forms = [
        ("a paragraph", format!("<text:p>{text}</text:p>")),
        ("an item of a list", format!("<text:list><text:list-item><text:p>{text}</text:p></text:list-item></text:list>")),
        ("a heading", format!(r#"<text:h text:outline-level="1">{text}</text:h>"#)),
    ];
    for (what, form) in forms {
        for flat in [false, true] {
            let shape = rect("A", (2.0, 3.0, 6.0, 2.0), "@").replace("<text:p>@</text:p>", &form);
            let drawing = Drawing::new().page(&shape);
            let (own, source) = if flat { ("a.fodg", drawing.flat_bytes()) } else { ("a.odg", drawing.bytes()) };
            for kind in [own, "a.diacraft"] {
                let dir = Dir::new();
                dir.write(own, &source);
                if kind != own {
                    no_link_is_named(&leg(&dir, own, kind), kind, what);
                }
                let mut s = opened(&dir.path(kind));
                let id = id_of(s.document().unwrap(), 0, "A");
                make(&mut s, id, &typed(9, 13, "site"));
                saved_and_written_anew(&mut s, &dir, kind, &["See [this site] first"], &format!("{what} of {own}"));
            }
        }
    }
}

/// Two links in a text, the text emptied and saved, an Undo, and a text in which one link's words do not stand: the save names that link and writes the other.
#[test]
fn a_link_left_out_after_a_save_and_an_undo_is_told() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing("[alpha] [beta]"));
    let mut s = opened(&dir.path("a.odg"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "x alpha two" }));
    let saved = run(&mut s, "file.save", json!({}));
    let said = link_warnings(&saved);
    assert_eq!(said.len(), 1, "{saved}");
    assert!(said[0].starts_with("1 link of the text of shape 1 on page 1 is not in the file"), "{saved}");
    assert_eq!(held(&opened(&dir.path("a.odg"))), ["x [alpha] two"]);
}

/// The same with the words of both links gone: the save names two links.
#[test]
fn both_links_left_out_after_a_save_and_an_undo_are_told() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing("[alpha] [beta]"));
    let mut s = opened(&dir.path("a.odg"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "gamma delta" }));
    let saved = run(&mut s, "file.save", json!({}));
    let said = link_warnings(&saved);
    assert_eq!(said.len(), 1, "{saved}");
    assert!(said[0].starts_with("2 links of the text of shape 1 on page 1 are not in the file"), "{saved}");
    assert_eq!(held(&opened(&dir.path("a.odg"))), ["gamma delta"]);
}

/// The same without the save after the text was emptied: the save names one link as before.
#[test]
fn a_link_left_out_without_the_first_save_is_told_as_before() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing("[alpha] [beta]"));
    let mut s = opened(&dir.path("a.odg"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "x alpha two" }));
    let saved = run(&mut s, "file.save", json!({}));
    let said = link_warnings(&saved);
    assert_eq!(said.len(), 1, "{saved}");
    assert!(said[0].starts_with("1 link of the text of shape 1 on page 1 is not in the file"), "{saved}");
    assert_eq!(held(&opened(&dir.path("a.odg"))), ["x [alpha] two"]);
}

/// An Undo after the save that emptied the text, with nothing typed after it: both links are in the file and the save names none.
#[test]
fn links_undone_after_a_save_with_nothing_typed_are_in_the_file_again() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing("[alpha] [beta]"));
    let mut s = opened(&dir.path("a.odg"));
    let id = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "" }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(link_warnings(&saved), Vec::<String>::new(), "{saved}");
    assert_eq!(held(&opened(&dir.path("a.odg"))), ["[alpha] [beta]"]);
}
