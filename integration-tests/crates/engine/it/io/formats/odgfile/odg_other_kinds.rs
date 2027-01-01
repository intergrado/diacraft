//! A file named as a drawing that another kind of OpenDocument document wrote says what it is, and a body named `office:graphics` opens as a drawing.

use diacraft_engine::{EngineError, ImportRefusal, OpenProblem, Session};
use serde_json::{Value, json};

use crate::support::odg_build::{DRAWING, Dir, Drawing, open_drawing, package, rect};
use crate::{check_session, run, snapshot};

const KINDS: [(&str, &str); 3] = [("presentation", "a presentation"), ("spreadsheet", "a spreadsheet"), ("text", "a text document")];

fn one() -> Drawing {
    Drawing::new().page(&rect("A", (2.0, 3.0, 4.0, 2.0), "one"))
}

fn media_of(kind: &str) -> String {
    format!("application/vnd.oasis.opendocument.{kind}")
}

/// `d`'s package of type `media`, with the body of `content.xml` called `body`.
fn with_body(d: &Drawing, media: &str, body: &str) -> Vec<u8> {
    let content = d.content_xml().replace("office:drawing", body);
    let files = vec![("content.xml".to_owned(), content.into_bytes()), ("styles.xml".to_owned(), d.styles_xml().into_bytes())];
    package(media, files)
}

/// `command` is refused with `words`, which name what the file is, and the open drawing is as it was.
#[track_caller]
fn command_refused_as(s: &mut Session, command: &str, params: &Value, words: &str) {
    let before = snapshot(s);
    let e = s.execute(command, params).unwrap_err();
    // The words are the person's too: a window shows them (`ImportRefusal`).
    let told = matches!(&e, EngineError::CannotOpen { problem: OpenProblem::NotAPackage, refusal: Some(ImportRefusal::Refused), .. });
    assert!(told, "{command} {params}: {e:?}");
    assert!(e.to_string().contains(words), "{command} {params}: {e}: wanted {words}");
    assert_eq!(snapshot(s), before, "{command} {params}: a refused open changed the session");
    check_session(s).unwrap();
}

/// Both ways to open the file in `bytes` are refused with `words`.
#[track_caller]
fn refused_as(s: &mut Session, dir: &Dir, name: &str, bytes: &[u8], words: &str) {
    let path = dir.write(name, bytes);
    command_refused_as(s, "file.open", &json!({ "path": path }), words);
    command_refused_as(s, "file.new", &json!({ "template": path }), words);
}

#[test]
fn a_presentation_a_spreadsheet_and_a_text_document_named_as_drawings_say_what_they_are() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &one());
    for (kind, what) in KINDS {
        let words = format!("this is {what}, not a drawing (not_a_drawing)");
        let body = format!("office:{kind}");
        refused_as(&mut s, &dir, &format!("{kind}.odg"), &with_body(&one(), &media_of(kind), &body), &words);
        refused_as(&mut s, &dir, &format!("{kind}_template.odg"), &with_body(&one(), &format!("{}-template", media_of(kind)), &body), &words);
        let flat = one().flat_xml(&media_of(kind)).replace("office:drawing", &body);
        refused_as(&mut s, &dir, &format!("{kind}.fodg"), flat.as_bytes(), &words);
        // The media type is a drawing's, and the body is the other kind's: opening says what the body is. As a template the file is judged by the type it states.
        let path = dir.write(&format!("{kind}_body.odg"), &with_body(&one(), DRAWING, &body));
        command_refused_as(&mut s, "file.open", &json!({ "path": path }), &words);
        let before = snapshot(&s);
        let e = s.execute("file.new", &json!({ "template": path })).unwrap_err();
        assert!(e.to_string().contains("this is an OpenDocument drawing, not a template"), "{kind}: {e}");
        assert_eq!(snapshot(&s), before, "{kind}: a refused new changed the session");
    }
}

#[test]
fn a_drawing_whose_body_is_office_graphics_opens_as_the_same_drawing() {
    let dir = Dir::new();
    let plain = open_drawing(&dir, &one());
    let wanted = plain.document().unwrap().pages.len();
    let files = with_body(&one(), DRAWING, "office:graphics");
    let flat = one().flat_xml(DRAWING).replace("office:drawing", "office:graphics");
    for (name, bytes) in [("old.odg", files), ("old.fodg", flat.into_bytes())] {
        let path = dir.write(name, &bytes);
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({ "path": path }));
        assert_eq!(s.document().unwrap().pages.len(), wanted, "{name}");
        assert_eq!(s.document().unwrap().pages.get(0).unwrap().shapes.len(), 1, "{name}");
        check_session(&s).unwrap();
    }
}
