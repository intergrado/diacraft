//! A free text of a scene keeps its element's width and place through a save.

use serde_json::{Value, json};

use super::excalidraw_write::saved;

#[test]
fn a_free_text_is_saved_as_wide_as_it_was_opened() {
    // A box wider than the words, and one narrower, for each alignment.
    for align in ["left", "center", "right"] {
        for width in [300.0, 10.0] {
            let source = json!({"type":"excalidraw","version":2,"elements":[
                {"id":"r","type":"rectangle","x":0,"y":0,"width":20,"height":20},
                {"id":"t","type":"text","x":100,"y":50,"width":width,"height":25,"text":"Some words","originalText":"Some words",
                 "fontSize":20,"fontFamily":1,"textAlign":align,"autoResize":true}]});
            let mut doc = diacraft_scenejson::read(&serde_json::to_vec(&source).unwrap(), &Default::default()).unwrap().doc;
            // Saved, opened and saved again: what a save adds to the width must not add up.
            for trip in 1..=2 {
                let written = saved(&doc);
                let (anchor, text) = (written.at(0, "rectangle"), written.at(1, "text"));
                let from = |a: &Value, b: &Value, name: &str| a[name].as_f64().unwrap() - b[name].as_f64().unwrap();
                assert!((from(text, anchor, "x") - 100.0).abs() < 1e-4, "{align} {width}, trip {trip}: {text}");
                assert!((text["width"].as_f64().unwrap() - width).abs() < 1e-4, "{align} {width}, trip {trip}: {text}");
                assert_eq!(text["autoResize"], json!(true), "{align} {width}, trip {trip}");
                doc = written.back.doc;
            }
        }
    }
}
