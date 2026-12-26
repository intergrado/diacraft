//! XPDL packages through `convert`. The files are written here.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::{TempDir, cli, json_lines, s, text};

/// A word that stands wherever a file can hold a text of its own, and in no output.
const SECRET: &str = "Zebrafish";

const NOTES: [(&str, u64); 4] = [("bpmn_layout_made", 1), ("xpdl_version_read", 1), ("xpdl_details_left_out", 1), ("xpdl_extended_left_out", 1)];

/// A package of one task that loses a detail and an extended attribute named by a text of the file.
pub(crate) fn source() -> Vec<u8> {
    format!(
        r#"<Package xmlns="http://www.wfmc.org/2009/XPDL2.2" Id="{SECRET}" Name="{SECRET}"><WorkflowProcesses><WorkflowProcess Id="p" Name="{SECRET}"><Activities><Activity Id="{SECRET}" Name="{SECRET}"><Implementation><Task/></Implementation><Performer>{SECRET}</Performer><ExtendedAttributes><ExtendedAttribute Name="{SECRET}" Value="{SECRET}"/></ExtendedAttributes></Activity></Activities></WorkflowProcess></WorkflowProcesses></Package>"#
    )
    .into_bytes()
}

fn counted(line: &Value) -> Vec<(&str, u64)> {
    let notes = line["imported"]["notes"].as_array().unwrap();
    assert!(notes.iter().all(|note| note["cases"] == json!([])), "{}", line["imported"]);
    notes.iter().map(|note| (note["class"].as_str().unwrap(), note["count"].as_u64().unwrap())).collect()
}

/// A package becomes a drawing by each of its names, and the line tells what was left out by class and count.
#[test]
fn a_package_is_converted_to_a_drawing_and_tells_what_it_left_out() {
    let d = TempDir::new("xpdl-convert");
    for name in ["order.XPDL", "order.xml"] {
        let input = d.write(name, &source());
        let out = d.path(&format!("{name}.vsdx"));
        let r = cli(&["convert", s(&input), "--out", s(&out)], None);
        assert!(r.status.success(), "{}", text(&r.stderr));
        assert!(!text(&r.stdout).contains(SECRET) && !text(&r.stderr).contains(SECRET), "{}{}", text(&r.stdout), text(&r.stderr));
        let line = json_lines(&r.stdout).remove(0);
        assert_eq!((&line["in"], &line["format"]), (&json!("xpdl"), &json!("vsdx")), "{name}");
        assert_eq!(counted(&line), NOTES, "{name}");
        assert!(text(&r.stderr).contains("1 extended attribute is left out."), "{}", text(&r.stderr));
        let mut session = Session::new();
        session.execute("file.open", &json!({"path": out})).unwrap();
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 1, "{name}");
        assert_eq!(std::fs::read(input).unwrap(), source());
    }
}

#[test]
fn a_file_that_is_no_package_is_refused_in_words_and_writes_nothing() {
    let d = TempDir::new("xpdl-refused");
    let input = d.write("a.xpdl", b"<html/>");
    for (command, out) in [("convert", "a.diacraft"), ("export", "a.png")] {
        let r = cli(&[command, s(&input), "--out", s(&d.path(out))], None);
        assert_eq!(r.status.code(), Some(1));
        assert!(text(&r.stderr).contains("a.xpdl is not an XPDL file"), "{}", text(&r.stderr));
        assert!(!d.path(out).exists());
    }
}

/// A file named as XPDL that is larger than the reader takes is refused before it is read whole.
#[test]
fn a_package_larger_than_the_reader_takes_is_refused_by_its_name() {
    let d = TempDir::new("xpdl-large");
    let file = d.write("large.xpdl", b"<Package/>");
    std::fs::OpenOptions::new().write(true).open(&file).unwrap().set_len((16 << 20) + 1).unwrap();
    let out = d.path("large.svg");
    let run = cli(&["convert", s(&file), "--out", s(&out)], None);
    assert_eq!(run.status.code(), Some(1), "{}", text(&run.stderr));
    assert!(text(&run.stderr).contains("larger than 16777216 bytes"), "{}", text(&run.stderr));
    assert!(!out.exists());
}
