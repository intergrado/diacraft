//! Generated scene inputs through the actual command-line binary.
use crate::{TempDir, cli, json_lines, s, text};
use diacraft_engine::Session;
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value, json};
fn source() -> Vec<u8> {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["type"] = json!("embeddable");
    // Smooth, so the one note is the embedded element's: a missing `roughness` is 1, and its sketch note would be said first.
    e["roughness"] = json!(0);
    encoded(&[e])
}
fn run(command: &str, input: &std::path::Path, out: &std::path::Path) -> Value {
    let r = cli(&[command, s(input), "--out", s(out)], None);
    assert!(r.status.success(), "{}", text(&r.stderr));
    json_lines(&r.stdout).remove(0)
}
#[test]
fn converts_to_three_drawing_types() {
    let d = TempDir::new("scene-convert");
    let bytes = source();
    let input = d.write("scene.data", &bytes);
    for ext in ["diacraft", "vsdx", "odg"] {
        let out = d.path(&format!("out.{ext}"));
        let r = run("convert", &input, &out);
        assert_eq!(r["in"], "excalidraw");
        let mut session = Session::new();
        let opened = session.execute("file.open", &json!({"path":out})).unwrap();
        assert!(opened.get("imported").is_none());
        assert_eq!(session.document().unwrap().pages.get(0).unwrap().shapes.len(), 1);
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}
#[test]
fn export_and_convert_read_scene_bytes() {
    let d = TempDir::new("scene-pictures");
    let bytes = source();
    let input = d.write("scene.data", &bytes);
    for command in ["export", "convert"] {
        for ext in ["png", "svg", "pdf", "pptx"] {
            let out = d.path(&format!("{command}.{ext}"));
            let r = run(command, &input, &out);
            if command == "convert" {
                assert_eq!(r["in"], "excalidraw");
            }
            let bytes = std::fs::read(out).unwrap();
            match ext {
                "png" => assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n")),
                "pdf" => assert!(bytes.starts_with(b"%PDF-")),
                "pptx" => {
                    assert!(bytes.starts_with(b"PK"));
                    assert!(!r["imported"].is_null(), "the line of a presentation holds the notes of the import too");
                }
                _ => assert!(String::from_utf8(bytes).unwrap().contains("<svg")),
            };
        }
    }
    assert_eq!(std::fs::read(input).unwrap(), bytes);
}
#[test]
fn warnings_are_not_lost() {
    let d = TempDir::new("scene-notes");
    let input = d.write("scene.json", &source());
    for command in ["convert", "export"] {
        let r = run(command, &input, &d.path(&format!("{command}.svg")));
        assert_eq!(r["imported"]["notes"][0]["class"], "scenejson_element_approximated");
        assert_eq!(r["imported"]["notes"][0]["count"], 1);
    }
    let r = run("convert", &input, &d.path("out.diacraft"));
    assert_eq!(r["imported"]["notes"][0]["count"], 1);
}
#[test]
fn a_case_that_is_text_of_the_file_stays_out_of_the_line() {
    let d = TempDir::new("scene-cases");
    let mut first = rect("Secret-Shape-Name", 0., 0., 96., 48.);
    first["roughness"] = json!(0);
    let mut second = rect("Secret-Shape-Name", 120., 0., 96., 48.);
    second["roughness"] = json!(0);
    let input = d.write("scene.json", &encoded(&[first, second]));
    for (command, ext) in [("export", "png"), ("export", "pptx"), ("convert", "vsdx")] {
        let out = d.path(&format!("{command}.{ext}"));
        let run = cli(&[command, s(&input), "--out", s(&out)], None);
        assert!(run.status.success(), "{command} {ext}: {}", text(&run.stderr));
        let line = json_lines(&run.stdout).remove(0);
        let note = &line["imported"]["notes"][0];
        assert_eq!((note["class"].clone(), note["count"].clone()), (json!("scenejson_id_repaired"), json!(1)), "{command} {ext}: {line}");
        assert_eq!(note["cases"], json!([]), "{command} {ext}: {line}");
        let said = format!("{}\n{}", text(&run.stdout), text(&run.stderr));
        let written = String::from_utf8_lossy(&std::fs::read(&out).unwrap()).into_owned();
        assert!(
            !said.contains("Secret-Shape-Name") && !written.contains("Secret-Shape-Name"),
            "{command} {ext} repeats the element's id: {said} {written}"
        );
    }
}
#[test]
fn refuses_output_over_input() {
    let d = TempDir::new("scene-self");
    let bytes = source();
    let input = d.write("scene.svg", &bytes);
    for command in ["convert", "export"] {
        let r = cli(&[command, s(&input), "--out", s(&input)], None);
        assert!(!r.status.success());
        assert!(text(&r.stderr).contains("drawing itself"));
        assert_eq!(std::fs::read(&input).unwrap(), bytes);
    }
}
#[test]
fn a_damaged_scene_is_refused_in_words_and_nothing_is_written() {
    let d = TempDir::new("scene-damaged");
    let input = d.write("broken.excalidraw", br#"{"type":"excalidraw","version":2,"elements":["#);
    for (command, ext) in [("export", "png"), ("convert", "diacraft")] {
        let out = d.path(&format!("{command}.{ext}"));
        let r = cli(&[command, s(&input), "--out", s(&out)], None);
        assert!(!r.status.success(), "{command}");
        let said = text(&r.stderr);
        assert!(said.contains("damaged") && said.contains("scenejson_malformed"), "{command}: {said}");
        assert!(!out.exists(), "{command} wrote nothing");
    }
}

#[test]
fn a_picture_export_opens_as_shapes_when_converted_back() {
    let d = TempDir::new("scene-inside");
    let scene = encoded(&[rect("a", 0., 0., 96., 48.), rect("b", 120., 0., 48., 48.)]);
    let input = d.write("drawing.excalidraw", &scene);
    for ext in ["png", "svg"] {
        let picture = d.path(&format!("page.excalidraw.{ext}"));
        run("export", &input, &picture);
        for target in ["diacraft", "pdf"] {
            let out = d.path(&format!("{ext}.{target}"));
            let result = run("convert", &picture, &out);
            assert_eq!(result["in"], "excalidraw");
            if target == "diacraft" {
                let mut session = Session::new();
                session.execute("file.open", &json!({"path":out})).unwrap();
                let page = session.document().unwrap().first_foreground_page().unwrap();
                assert_eq!(page.shapes.len(), 2);
                assert!(page.shapes.iter().all(|shape| shape.foreign.is_none()));
            }
        }
    }
}

#[test]
fn a_picture_that_gives_no_scene_is_refused_in_words() {
    let d = TempDir::new("scene-no-picture");
    let plain = diacraft_testkit::scenejson_media::png();
    let damaged = diacraft_container::png_text::insert(&plain, b"application/vnd.excalidraw+json", b"{}", 4096).unwrap();
    for (name, bytes, why) in [
        ("photo.png", plain, "This picture holds no scene or diagram to open. To use it, open or make a drawing and choose Insert > Pictures."),
        (
            "plan.png",
            damaged,
            "this file is damaged (scenejson_picture_damaged): the scene inside the picture is damaged or cut short; the picture itself can be inserted into a drawing",
        ),
    ] {
        let input = d.write(name, &bytes);
        let out = d.path("out.diacraft");
        let r = cli(&["convert", s(&input), "--out", s(&out)], None);
        assert!(!r.status.success(), "{name}");
        assert!(text(&r.stderr).contains(why), "{name}: {}", text(&r.stderr));
        assert!(!out.exists(), "{name}");
    }
}
