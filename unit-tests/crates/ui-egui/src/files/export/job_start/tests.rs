use diacraft_engine::Session;
use serde_json::json;

use super::drawn_pages;

#[test]
fn every_picture_of_a_drawing_draws_the_words_of_its_pages() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("page.add", &json!({"name": "Notes"})).unwrap();
    let doc = session.document().unwrap();
    let pictures =
        ["png", "jpg", "jpeg", "gif", "tif", "tiff", "bmp", "dib", "emf", "wmf", "emz", "wmz", "svg", "svgz", "pdf", "html", "pptx", "excalidraw"];
    for kind in pictures {
        assert_eq!(drawn_pages(doc, "file.export", &json!({"path": format!("plan.{kind}")})).len(), 2, "{kind}");
    }
    for kind in ["drawio", "dio", "bpmn", "mmd", "Mermaid"] {
        assert!(drawn_pages(doc, "file.export", &json!({"path": format!("plan.{kind}")})).is_empty(), "{kind}");
    }
    let second = doc.pages.get(1).unwrap().id;
    assert_eq!(drawn_pages(doc, "file.export", &json!({"path": "plan.jpg", "page": second})), [second]);
    assert!(drawn_pages(doc, "report.export", &json!({"path": "list.csv"})).is_empty());
}
