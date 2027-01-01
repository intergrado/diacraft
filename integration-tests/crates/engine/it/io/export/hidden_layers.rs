//! A hidden layer in the SVG of `file.export`: written and not drawn, and in no
//! picture of a selection, of a `.drawio.svg` or of a web page.

use serde_json::json;

use crate::draw::copy::clip_picture::rectangle;
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run};

#[test]
fn an_svg_of_the_page_holds_the_shapes_of_a_hidden_layer_and_says_how_many() {
    let dir = Dir::new();
    let mut s = blank_session();
    rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "");
    let hidden = rectangle(&mut s, 3.0, 5.0, 1.0, 1.0, "");
    run(&mut s, "shape.format", json!({"ids": [hidden], "fill": "#00ff00"}));
    run(&mut s, "layer.add", json!({"name": "hid", "page": 1, "visible": false}));
    run(&mut s, "layer.assign", json!({"ids": [hidden], "layers": [0]}));
    let answer = run(&mut s, "file.export", json!({"path": dir.path("a.svg")}));
    assert_eq!(answer["hidden_shapes"], 1, "{answer}");
    let text = std::fs::read_to_string(dir.path("a.svg")).unwrap();
    assert!(text.contains("display=\"none\"") && text.contains("#00ff00"));
    for (name, params) in [("b.drawio.svg", json!({})), ("c.html", json!({}))] {
        let mut params = params;
        params["path"] = json!(dir.path(name));
        let answer = run(&mut s, "file.export", params);
        assert!(answer.get("hidden_shapes").is_none(), "{name}: {answer}");
        let text = std::fs::read_to_string(dir.path(name)).unwrap();
        assert!(!text.contains("display=\"none\""), "{name}");
    }
}

#[test]
fn a_drawing_with_no_hidden_layer_says_nothing_of_hidden_shapes() {
    let dir = Dir::new();
    let mut s = blank_session();
    rectangle(&mut s, 1.0, 5.0, 1.0, 1.0, "");
    let answer = run(&mut s, "file.export", json!({"path": dir.path("a.svg")}));
    assert!(answer.get("hidden_shapes").is_none(), "{answer}");
}
