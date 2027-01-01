use crate::{run, support::native_common::Dir};
use diacraft_engine::{Session, drawiofile, import};
use serde_json::json;
#[test]
fn existing_import_json_and_words_are_unchanged() {
    let v = json!({"name":"a.drawio","notes":[{"class":"drawio_effect_dropped","count":2,"cases":[]}],"routed":0,"left_unrouted":0});
    let dto = import::Imported::from_json(&v).unwrap();
    assert_eq!(dto.to_json(), v);
    assert_eq!(import::words(&dto), drawiofile::words(&dto));
    assert_eq!(import::what_changed(&dto), ["2 hand-drawn, glass or comic looks are drawn plain."]);
}

/// What the card says of `count` scene notes of one class.
fn scene_sentence(class: &str, count: u64) -> String {
    let v = json!({"name":"a.excalidraw","notes":[{"class":format!("scenejson_{class}"),"count":count,"cases":[]}],"routed":0,"left_unrouted":0});
    import::what_changed(&import::Imported::from_json(&v).unwrap()).concat()
}

#[test]
fn a_count_of_one_is_said_in_the_singular() {
    assert_eq!(
        [scene_sentence("elements_missing", 1), scene_sentence("element_dropped", 1)],
        ["1 scene with no elements opened as an empty drawing.", "1 element of an unknown type left out."]
    );
    assert_eq!(scene_sentence("element_dropped", 2), "2 elements of an unknown type left out.");
}

#[test]
fn every_scene_class_has_words_for_one_and_for_more() {
    let classes = [
        "sketch_approximated",
        "fill_approximated",
        "style_defaulted",
        "font_substituted",
        "text_wrap_approximated",
        "text_sanitized",
        "link_dropped",
        "degenerate_shape",
        "group_flattened",
        "frame_clipping_approximated",
        "frame_coupling_approximated",
        "frame_membership_unresolved",
        "page_background_approximated",
        "image_opacity_approximated",
        "image_unavailable",
        "image_mime_mismatch",
        "image_crop_approximated",
        "image_corners_approximated",
        "freehand_approximated",
        "pressure_approximated",
        "label_approximated",
        "label_detached",
        "label_inconsistent",
        "binding_approximated",
        "binding_unresolved",
        "curve_approximated",
        "corner_approximated",
        "arrow_approximated",
        "element_approximated",
        "sticky_approximated",
        "element_dropped",
        "elements_missing",
        "id_repaired",
        "geometry_defaulted",
        "size_repaired",
        "path_repaired",
        "stroke_dropped",
        "label_position_clamped",
        "label_owner_conflict",
        "key_repeated",
        "empty_element_dropped",
    ];
    for class in classes {
        let (one, two) = (scene_sentence(class, 1), scene_sentence(class, 2));
        assert!(!one.contains("no words for"), "{class}: {one}");
        assert_ne!(one.strip_prefix("1 "), two.strip_prefix("2 "), "{class} says one as it says two: {one}");
    }
}

#[test]
fn a_count_of_shapes_frames_or_texts_is_said_of_them() {
    for (class, one, more) in [
        ("corner_approximated", "1 shape's rounded corners drawn as circular arcs.", "2 shapes' rounded corners drawn as circular arcs."),
        (
            "frame_coupling_approximated",
            "1 frame's memberships left separate to preserve existing groups and drawing order.",
            "2 frames' memberships left separate to preserve existing groups and drawing order.",
        ),
        ("text_sanitized", "1 text with invalid control characters replaced.", "2 texts with invalid control characters replaced."),
        (
            "label_owner_conflict",
            "1 label listed by two shapes kept with the shape it names, or with the first that can hold it if it names none.",
            "2 labels listed by two shapes kept with the shapes they name, or with the first that can hold them if they name none.",
        ),
        (
            "label_detached",
            "1 label kept as free text because it has no shape that can hold it.",
            "2 labels kept as free text because they have no shape that can hold them.",
        ),
    ] {
        assert_eq!([scene_sentence(class, 1), scene_sentence(class, 2)], [one, more], "{class}");
    }
}

#[test]
fn keys_written_twice_and_empty_elements_are_said_for_one_and_for_several() {
    assert_eq!(
        [scene_sentence("key_repeated", 1), scene_sentence("key_repeated", 3)],
        ["1 element says one thing twice; the last one was used.", "3 elements say one thing twice; the last one was used."]
    );
    assert_eq!(
        [scene_sentence("empty_element_dropped", 1), scene_sentence("empty_element_dropped", 2)],
        [
            "1 empty element left out: a text with no words or a shape with no size.",
            "2 empty elements left out: texts with no words and shapes with no size."
        ]
    );
}

#[test]
fn what_is_still_near_is_said_in_words_that_fit_it() {
    for (class, one, more) in [
        (
            "sketch_approximated",
            "1 line with too many points for the hand-drawn look drawn clean.",
            "2 lines with too many points for the hand-drawn look drawn clean.",
        ),
        ("fill_approximated", "1 zigzag fill drawn as straight hatching.", "2 zigzag fills drawn as straight hatching."),
        ("degenerate_shape", "1 element without a width or a height given a small one.", "2 elements without a width or a height given a small one."),
    ] {
        assert_eq!([scene_sentence(class, 1), scene_sentence(class, 2)], [one, more], "{class}");
    }
}

/// What was left out is said first, then what was repaired, then what was approximated.
#[test]
fn an_opened_file_says_what_was_left_out_then_what_was_repaired() {
    let elements = [
        r##"{"id":"s","type":"rectangle","x":0,"y":0,"width":96,"height":48,"backgroundColor":"#a5d8ff","fillStyle":"zigzag"}"##,
        r#"{"id":"u","type":"hexagon","x":100,"y":0,"width":96,"height":48}"#,
        r#"{"id":"e","type":"rectangle","x":200,"y":0,"width":0,"height":0}"#,
        r#"{"id":"r","type":"rectangle","x":300,"y":0,"x":310,"width":96,"height":48}"#,
        r#"{"id":"f","type":"rectangle","x":500,"y":0,"width":0,"height":48}"#,
    ];
    let scene = format!(r#"{{"type":"excalidraw","version":2,"elements":[{}]}}"#, elements.join(","));
    let dir = Dir::new();
    let path = dir.write("order.excalidraw", scene.as_bytes());
    let mut s = Session::new();
    let r = run(&mut s, "file.open", json!({"path":path}));
    let imported = import::Imported::from_json(&r["imported"]).unwrap();
    let classes: Vec<&str> = imported.notes.iter().map(|n| n.class.as_str()).collect();
    assert_eq!(
        classes,
        [
            "scenejson_element_dropped",
            "scenejson_empty_element_dropped",
            "scenejson_key_repeated",
            "scenejson_degenerate_shape",
            "scenejson_fill_approximated"
        ]
    );
    let words = import::what_changed(&imported).join(" ");
    for part in ["1 empty element left out: a text with no words or a shape with no size.", "1 element says one thing twice; the last one was used."]
    {
        assert!(words.contains(part), "{part} in {words}");
    }
}
