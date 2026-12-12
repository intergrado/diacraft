use diacraft_engine::Session;
use serde_json::json;
use std::sync::Arc;

use crate::{native_common::Dir, run, snapshot};

#[test]
fn document_properties_edit_and_remove_in_single_undo_steps() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let before = snapshot(&s);
    run(&mut s, "document.set_properties", json!({}));
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps);
    let set = run(
        &mut s,
        "document.set_properties",
        json!({"title":"Road plan","author":"A. Planner","custom":[
            {"name":"Length","type":"number","value":"3.5"},
            {"name":"Checked","type":"yes_no","value":"true"},
            {"name":"Issue date","type":"date","value":"2026-12-12"}
        ]}),
    );
    assert_eq!(set["title"], "Road plan");
    assert_eq!(set["author"], "A. Planner");
    assert_eq!(set["custom"].as_array().unwrap().len(), 3);
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1);
    let removed = run(&mut s, "document.set_properties", json!({"custom":[{"index":1,"remove":true}]}));
    assert_eq!(removed["custom"][1]["name"], "Issue date");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(run(&mut s, "document.properties", json!({})), set);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn renaming_a_custom_property_keeps_the_exact_original_encoding() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s.edit("Imported metadata", |doc| {
        Arc::make_mut(&mut doc.props).custom.push(diacraft_doc::CustomProp {
            format: diacraft_doc::Format::Vsdx,
            name: Arc::from("Old"),
            value_type: Arc::from("vt:i8"),
            value: Arc::from("9223372036854775807"),
            raw: diacraft_doc::RawAttrs::from_pairs([("pid", "4")]),
        });
        Ok(())
    })
    .unwrap();
    run(
        &mut s,
        "document.set_properties",
        json!({
            "custom":[{"index":0,"name":"New","type":"number","value":"9223372036854775807"}]
        }),
    );
    let prop = &s.document().unwrap().props.custom[0];
    assert_eq!(prop.name.as_ref(), "New");
    assert_eq!(prop.value_type.as_ref(), "vt:i8");
    assert_eq!(prop.value.as_ref(), "9223372036854775807");
    assert_eq!(prop.raw.get("pid"), Some("4"));
}

#[test]
fn document_properties_survive_an_in_place_save_in_each_format() {
    let dir = Dir::new();
    for extension in ["diacraft", "vsdx", "odg"] {
        let path = dir.path(&format!("properties.{extension}"));
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "file.save_as", json!({"path":path}));
        run(&mut s, "file.open", json!({"path":path}));
        run(
            &mut s,
            "document.set_properties",
            json!({
                "title":"Maintenance", "author":"A. Author","manager":"M. Lead","company":"Local Works", "category":"Plans",
                "custom":[{"name":"Signed","type":"yes_no","value":"true"},{"name":"Issue date","type":"date","value":"2026-12-12"}]
            }),
        );
        run(&mut s, "file.save", json!({}));
        run(&mut s, "file.open", json!({"path":path}));
        let properties = run(&mut s, "document.properties", json!({}));
        assert_eq!(properties["title"], "Maintenance", "{extension}");
        assert_eq!(properties["author"], "A. Author", "{extension}");
        assert_eq!(properties["company"], "Local Works", "{extension}");
        assert_eq!(properties["manager"], "M. Lead", "{extension}");
        assert_eq!(properties["category"], "Plans", "{extension}");
        let custom = properties["custom"].as_array().unwrap();
        assert!(custom.iter().any(|entry| entry["name"] == "Signed" && entry["type"] == "yes_no"), "{extension}");
        assert!(custom.iter().any(|entry| entry["name"] == "Issue date" && entry["type"] == "date"), "{extension}");
    }
}
