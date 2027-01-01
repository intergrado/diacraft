//! A drawing written as a BPMN process model by the command line. The drawings come from BPMN files written here, opened and saved as
//! `.diacraft`.

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// The first sentence of every summary.
const FIRST: &str = "The file holds the BPMN shapes and flows of the drawing with their places, names, colors and shape data. Fonts, line styles, effects, themes, layers, comments and \
                     links are not in it.";

/// A model of two processes, each with a diagram of its own: `Proc` with a task, and `Second` with another.
fn source(executable: bool) -> Vec<u8> {
    let page = |id: &str, task: &str| {
        format!(
            r#"<di:BPMNDiagram><di:BPMNPlane bpmnElement="{id}"><di:BPMNShape bpmnElement="{task}"><dc:Bounds x="0" y="0" width="100" height="80"/></di:BPMNShape></di:BPMNPlane></di:BPMNDiagram>"#
        )
    };
    format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:di="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" targetNamespace="urn:t">
<process id="Proc" isExecutable="{executable}"><task id="a" name="Pay"/></process><process id="Second"><task id="b" name="Ship"/></process>{}{}</definitions>"#,
        page("Proc", "a"),
        page("Second", "b")
    )
    .into_bytes()
}

/// The drawing made of the model, saved as `.diacraft`.
fn drawing(d: &TempDir) -> PathBuf {
    let input = d.write("source.bpmn", &source(false));
    let out = d.path("drawing.diacraft");
    let r = cli(&["convert", s(&input), "--out", s(&out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    out
}

/// The line of a run that was to succeed, with what went to standard error, one sentence a line.
fn done(args: &[&str]) -> (Value, Vec<String>) {
    let r = cli(args, None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    (json_lines(&r.stdout).remove(0), text(&r.stderr).lines().map(str::to_owned).collect())
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn a_drawing_is_exported_as_a_process_model_with_its_summary() {
    let d = TempDir::new("bpmn-export-model");
    let input = drawing(&d);
    let out = d.path("plan.bpmn");
    let (line, said) = done(&["export", s(&input), "--out", s(&out)]);
    assert_eq!((&line["format"], &line["out"]), (&json!("bpmn"), &json!(s(&out))));
    assert_eq!(line["pages"].as_array().unwrap().len(), 2, "every page that holds a BPMN shape");
    assert!(line["written"].is_object(), "{line}");
    assert_eq!(said.first().map(String::as_str), Some(FIRST), "{said:?}");
    // One sentence a line: the first, then one for each class the line counts.
    assert_eq!(said.len(), 1 + line["written"]["notes"].as_array().unwrap().len(), "{said:?}");
    assert!(read(&out).contains("Pay") && read(&out).contains("Ship"));
}

#[test]
fn an_export_takes_one_page_and_can_leave_the_shape_data_out() {
    let d = TempDir::new("bpmn-export-page");
    let input = drawing(&d);
    let out = d.path("one.bpmn");
    let (line, said) = done(&["export", s(&input), "--out", s(&out), "--page", "2", "--no-details", "--no-simulation"]);
    assert_eq!(line["pages"].as_array().unwrap().len(), 1, "{line}");
    assert!(read(&out).contains("Ship") && !read(&out).contains("Pay"));
    assert!(said.first().is_some_and(|first| !first.contains("shape data")), "{said:?}");
}

/// A fuller file of the same model is not replaced without `--drop-unread`.
#[test]
fn a_fuller_file_of_the_model_is_replaced_only_when_asked() {
    let d = TempDir::new("bpmn-export-fuller");
    let input = drawing(&d);
    let out = d.path("fuller.bpmn");
    for command in ["export", "convert"] {
        std::fs::write(&out, source(true)).unwrap();
        let r = cli(&[command, s(&input), "--out", s(&out)], None);
        assert_eq!(r.status.code(), Some(1), "{command}: {}", text(&r.stderr));
        let words = text(&r.stderr);
        assert!(
            words.contains("fuller.bpmn holds things that DiaCraft did not open, and this save would remove them: 1 technical detail."),
            "{words}"
        );
        assert!(words.contains("say drop_unread: true."), "{words}");
        assert_eq!(std::fs::read(&out).unwrap(), source(true), "{command}: nothing is written");
        let (_, said) = done(&[command, s(&input), "--out", s(&out), "--drop-unread"]);
        assert_eq!(said.first().map(String::as_str), Some(FIRST), "{said:?}");
        assert_ne!(std::fs::read(&out).unwrap(), source(true), "{command}");
    }
}

/// The choices of a process model are no other type's, and a picture's choices are not a process model's: each is a mistake in the line.
#[test]
fn the_choices_of_one_type_are_refused_for_another() {
    let d = TempDir::new("bpmn-export-choices");
    let input = d.write("source.bpmn", &source(false));
    for (command, out, option, words) in [
        ("export", "a.png", &["--no-details"][..], "--no-details is for a .bpmn file"),
        ("export", "a.svg", &["--no-simulation"], "--no-simulation is for a .bpmn file"),
        ("export", "a.pdf", &["--drop-unread"], "--drop-unread is for a .bpmn file"),
        ("export", "a.bpmn", &["--dpi", "96"], "are for a picture"),
        ("export", "a.bpmn", &["--transparent"], "are for a picture"),
        ("convert", "a.vsdx", &["--drop-unread"], "--drop-unread is for a .bpmn file"),
        ("convert", "a.png", &["--drop-unread"], "--drop-unread is for a .bpmn file"),
    ] {
        let out = d.path(out);
        let mut args = vec![command, s(&input), "--out", s(&out)];
        args.extend_from_slice(option);
        let r = cli(&args, None);
        assert_eq!(r.status.code(), Some(2), "{args:?}: {}", text(&r.stderr));
        assert!(text(&r.stderr).contains(words), "{args:?}: {}", text(&r.stderr));
        assert!(!out.exists(), "{args:?}");
    }
}
