//! `diacraft-cli document`: the binary, run over a drawing of a small process made by the engine's own commands (a start event, a task "Pay" and an end event joined in that
//! order, and a second page "Notes" that holds no process). The file it writes is the command's own, the choices the drawing keeps are repeated, and the drawing is not written.

use std::path::{Path, PathBuf};

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

fn run(session: &mut Session, id: &str, params: Value) -> Value {
    session.execute(id, &params).unwrap_or_else(|e| panic!("{id} {params}: {e}"))
}

/// A BPMN shape of `master` on page 1.
fn drop_on(session: &mut Session, master: &str, x: f64) -> u64 {
    let params = json!({"master": format!("bpmn.{master}"), "stencil": "bpmn", "page": 1, "x": x, "y": 5.0});
    run(session, "shape.drop", params)["id"].as_u64().unwrap()
}

/// The drawing saved as `name` in `dir`, after `more` has run on it.
fn drawing(dir: &TempDir, name: &str, more: impl FnOnce(&mut Session)) -> PathBuf {
    let mut session = Session::isolated();
    run(&mut session, "file.new", json!({}));
    let steps = [("start-event", "Start", 1.5), ("task", "Pay", 3.5), ("end-event", "End", 5.5)];
    let ids = steps.map(|(master, words, x)| {
        let id = drop_on(&mut session, master, x);
        run(&mut session, "shape.set_text", json!({"id": id, "text": words}));
        id
    });
    for [from, to] in [[ids[0], ids[1]], [ids[1], ids[2]]] {
        let flow = drop_on(&mut session, "sequence-flow", 1.0);
        for (end, id) in [("begin", from), ("end", to)] {
            run(&mut session, "connector.reconnect", json!({"id": flow, "end": end, "target": {"id": id}}));
        }
    }
    run(&mut session, "page.add", json!({"name": "Notes"}));
    more(&mut session);
    let path = dir.path(name);
    run(&mut session, "file.save_as", json!({"path": s(&path)}));
    path
}

/// The names of the steps among the headings of a web page, in the order they stand.
fn told_steps(path: &Path) -> Vec<&'static str> {
    let html = String::from_utf8(std::fs::read(path).unwrap()).unwrap();
    let headings = html.split("</h").filter_map(|before| before.rsplit_once('>').map(|(_, words)| words.to_owned()));
    headings.filter_map(|words| ["Start", "Pay", "End"].into_iter().find(|step| words.ends_with(step))).collect()
}

/// The choices that the drawing keeps are repeated without being asked for, the file is the command's own, and the drawing's file is as it was.
#[test]
fn the_line_says_what_was_written_and_the_drawing_is_as_it_was() {
    let dir = TempDir::new("document");
    let drawing = drawing(&dir, "order.vsdx", |session| {
        run(session, "process.document_set", json!({"order": "name"}));
    });
    let before = std::fs::read(&drawing).unwrap();
    let out = dir.path("order.html");
    let ran = cli(&["document", s(&drawing), "--out", s(&out)], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let lines = json_lines(&ran.stdout);
    assert_eq!(lines.len(), 1, "one line");
    let line = &lines[0];
    assert_eq!((line["format"].as_str(), line["path"].as_str()), (Some("html"), Some(s(&out))));
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(line["bytes"].as_u64(), Some(u64::try_from(bytes.len()).unwrap()));
    assert_eq!((line["elements"].as_u64(), &line["sheets"]), (Some(3), &Value::Null));
    assert_eq!(told_steps(&out), ["End", "Pay", "Start"], "the order by name, which the drawing keeps");
    assert_eq!(std::fs::read(&drawing).unwrap(), before, "the drawing is not written");

    let other = dir.path("command.html");
    let open = json!({"path": s(&drawing), "edit_template": true}).to_string();
    let write = json!({"path": s(&other)}).to_string();
    let ran = cli(&["run", "--cmd", "file.open", "--params", &open, "--cmd", "process.document", "--params", &write], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(std::fs::read(&other).unwrap(), bytes, "the bytes of the command");
}

/// The choices of the line come before those the drawing keeps, `--no-saved` leaves the drawing's aside, and the ending gives the type in any letter case.
#[test]
fn the_choices_of_the_line_come_before_the_drawings_and_the_ending_gives_the_type() {
    let dir = TempDir::new("document-choices");
    let drawing = drawing(&dir, "order.vsdx", |session| {
        run(session, "process.document_set", json!({"order": "name"}));
    });
    let flow = dir.path("flow.HTM");
    let ran = cli(&["document", s(&drawing), "--out", s(&flow), "--order", "flow"], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(told_steps(&flow), ["Start", "Pay", "End"]);
    let unsaved = dir.path("unsaved.html");
    let ran = cli(&["document", s(&drawing), "--out", s(&unsaved), "--no-saved"], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    assert_eq!(told_steps(&unsaved), ["Start", "Pay", "End"]);

    let pdf = dir.path("order.PDF");
    let options = ["--page", "1", "--title", "Orders", "--kinds", "activities", "--portrait", "--paper", "a4", "--no-contents", "--black-and-white"];
    let mut args = vec!["document", s(&drawing), "--out", s(&pdf)];
    args.extend(options);
    let ran = cli(&args, None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let line = &json_lines(&ran.stdout)[0];
    assert_eq!((line["format"].as_str(), line["elements"].as_u64()), (Some("pdf"), Some(1)), "{line}");
    assert!(line["sheets"].as_u64().unwrap() >= 1, "{line}");
    assert!(std::fs::read(&pdf).unwrap().starts_with(b"%PDF"));
}

/// A name that ends in `.docx`, in any letter case, writes a Word document with no office program: the drawing's choices are repeated and the drawing is not written.
#[test]
fn a_name_that_ends_in_docx_writes_a_word_document() {
    let dir = TempDir::new("document-word");
    let drawing = drawing(&dir, "order.vsdx", |_| {});
    let before = std::fs::read(&drawing).unwrap();
    let out = dir.path("order.DOCX");
    let ran = cli(&["document", s(&drawing), "--out", s(&out), "--paper", "a4"], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
    let line = &json_lines(&ran.stdout)[0];
    assert_eq!((line["format"].as_str(), line["elements"].as_u64(), &line["sheets"]), (Some("docx"), Some(3), &Value::Null), "{line}");
    assert!(std::fs::read(&out).unwrap().starts_with(b"PK"), "a package");
    assert_eq!(std::fs::read(&drawing).unwrap(), before, "the drawing is not written");
}

/// The mistakes in the line are status 2 and say what is wrong; nothing is written.
#[test]
fn mistakes_in_the_line_are_status_two() {
    let dir = TempDir::new("document-mistakes");
    let drawing = drawing(&dir, "order.vsdx", |_| {});
    let (d, out) = (s(&drawing).to_owned(), s(&dir.path("a.html")).to_owned());
    let plain = s(&dir.path("a.txt")).to_owned();
    let cases: [(&[&str], &str); 10] = [
        (&["document"], "give the drawing's file"),
        (&["document", &d], "nowhere to write"),
        (&["document", "--out", &out], "give the drawing's file"),
        (&["document", &d, "--out", &plain], "a web page, a PDF or a Word document"),
        (&["document", &d, "--out", &out, "--order", "shuffled"], "--order must be"),
        (&["document", &d, "--out", &out, "--paper", "a3"], "--paper must be"),
        (&["document", &d, "--out", &out, "--kinds", "activities,notes"], "--kinds takes"),
        (&["document", &d, "--out", &out, "--page", "0"], "--page"),
        (&["document", &d, "--out", &out, "--frobnicate"], "unknown option"),
        (&["document", &d, &d, "--out", &out], "second file"),
    ];
    for (args, words) in cases {
        let ran = cli(args, None);
        assert_eq!(ran.status.code(), Some(2), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stderr).contains(words), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stdout).is_empty(), "{args:?}");
    }
    assert!(!dir.path("a.html").exists() && !dir.path("a.txt").exists());
}

/// A drawing that cannot be read, a page that is not there and a file that cannot be written are status 1, in words.
#[test]
fn a_drawing_that_cannot_be_read_or_a_page_that_is_not_there_is_status_one() {
    let dir = TempDir::new("document-failures");
    let drawing = drawing(&dir, "order.vsdx", |_| {});
    let out = dir.path("a.html");
    let missing = dir.path("missing.vsdx");
    let deep = dir.path("no/such/a.html");
    let cases: [(Vec<&str>, &str); 3] = [
        (vec!["document", s(&missing), "--out", s(&out)], "cannot open the drawing"),
        (vec!["document", s(&drawing), "--out", s(&out), "--page", "3"], "there is no page 3"),
        (vec!["document", s(&drawing), "--out", s(&deep)], "could not be saved"),
    ];
    for (args, words) in cases {
        let ran = cli(&args, None);
        assert_eq!(ran.status.code(), Some(1), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stderr).contains(words), "{args:?}: {}", text(&ran.stderr));
        assert!(text(&ran.stdout).is_empty(), "{args:?}");
    }
    assert!(!out.exists() && !deep.exists());
}

/// A drawing of another program is read by its contents, whatever its name, and opens as a new drawing with no file. The file it was read from is still never written.
#[test]
fn a_document_is_never_written_over_the_imported_drawing_it_is_of() {
    let dir = TempDir::new("document-import");
    let input = dir.path("order.html");
    std::fs::rename(drawing(&dir, "order.drawio", |_| {}), &input).unwrap();
    let bytes = std::fs::read(&input).unwrap();
    std::fs::create_dir(dir.path("sub")).unwrap();
    for out in [input.clone(), dir.path("sub/../order.html")] {
        let ran = cli(&["document", s(&input), "--out", s(&out)], None);
        assert_eq!(ran.status.code(), Some(1), "{}", text(&ran.stdout));
        assert!(text(&ran.stderr).contains("--out is the drawing itself"), "{}", text(&ran.stderr));
        assert_eq!(std::fs::read(&input).unwrap(), bytes);
    }
    let ran = cli(&["document", s(&input), "--out", s(&dir.path("other.html"))], None);
    assert!(ran.status.success(), "{}", text(&ran.stderr));
}
