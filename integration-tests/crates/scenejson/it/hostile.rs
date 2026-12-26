mod deep_groups;

use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
fn refuse(bytes: &[u8], l: &Limits, class: &str, word: &str) {
    let Err(e) = read(bytes, l) else {
        panic!("hostile data admitted");
    };
    assert_eq!(e.class, class);
    assert!(e.words.contains(word), "{e}");
}
#[test]
fn damaged_unicode_and_numbers_refuse() {
    for b in [
        b"\xff".as_slice(),
        br#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"text","x":0,"y":0,"width":9,"height":9,"text":"\ud800"}]}"#,
    ] {
        refuse(b, &Limits::default(), "scenejson_malformed", "damaged");
    }
    let mut s = String::from_utf8(encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    s = s.replace("\"x\":0.0", "\"x\":1e999");
    refuse(s.as_bytes(), &Limits::default(), "scenejson_malformed", "damaged");
}
/// A broken escape in an entry that is no element is never read as text: the entry is left out as any other of its kind.
#[test]
fn a_broken_escape_in_an_entry_that_is_no_element_is_left_out_with_it() {
    let scene = br#"{"type":"excalidraw","version":2,"elements":["\ud800",{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":96}]}"#;
    let r = read(scene, &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_element_dropped"].count, 1);
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
}
#[test]
fn decoded_text_link_and_name_caps_are_enforced() {
    for key in ["text", "originalText", "link", "name"] {
        let mut e = rect("a", 0., 0., 96., 96.);
        e[key] = json!("abc");
        let l = Limits { max_label_bytes: 2, ..Default::default() };
        refuse(&encoded(&[e]), &l, "scenejson_too_complex", "limit");
    }
}
#[test]
fn decoded_frame_and_file_ids_are_bounded() {
    for key in ["frameId", "fileId"] {
        let mut e = rect("a", 0., 0., 96., 96.);
        e[key] = json!("ab");
        refuse(&encoded(&[e]), &Limits { max_id_bytes: 1, ..Default::default() }, "scenejson_too_complex", "limit");
    }
}
#[test]
fn a_background_or_file_field_written_twice_takes_the_last() {
    let cases = [
        br##"{"type":"excalidraw","version":2,"elements":[],"appState":{"viewBackgroundColor":"#ffffff","viewBackgroundColor":"#000000"}}"##.as_slice(),
        br#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"image","x":0,"y":0,"width":1,"height":1,"fileId":"pic"}],"files":{"pic":{"dataURL":"data:image/png;base64,","dataURL":"data:image/png;base64,"}}}"#,
        br#"{"type":"excalidraw","version":2,"elements":[{"id":"a","type":"image","x":0,"y":0,"width":1,"height":1,"fileId":"pic"}],"files":{"pic":{},"pic":{}}}"#,
    ];
    for b in cases {
        let r = read(b, &Limits::default()).unwrap();
        assert_eq!(r.report.notes["scenejson_key_repeated"].count, 1, "{}", String::from_utf8_lossy(b));
    }
}
#[test]
fn of_two_pictures_of_one_id_the_second_is_the_picture() {
    let mut scene: serde_json::Value =
        serde_json::from_slice(&super::images::scene(&[super::images::image("a", "pic")], &super::images::png(), "image/png")).unwrap();
    let good = serde_json::to_string(&scene["files"]["pic"]).unwrap();
    scene["files"] = json!({});
    let text =
        serde_json::to_string(&scene).unwrap().replace("\"files\":{}", &format!("\"files\":{{\"pic\":{{\"dataURL\":\"nothing\"}},\"pic\":{good}}}"));
    let r = read(text.as_bytes(), &Limits::default()).unwrap();
    assert!(!r.report.notes.contains_key("scenejson_image_unavailable"), "{:?}", r.report.notes);
    assert!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().foreign.is_some());
}
#[test]
fn escaped_strings_obey_decoded_byte_cap() {
    let mut e = rect("a", 0., 0., 96., 96.);
    e["text"] = json!("é");
    assert!(read(&encoded(&[e.clone()]), &Limits { max_label_bytes: 2, ..Default::default() }).is_ok());
    e["text"] = json!("éa");
    refuse(&encoded(&[e]), &Limits { max_label_bytes: 2, ..Default::default() }, "scenejson_too_complex", "limit");
}

#[test]
fn caller_limits_accept_boundary_and_refuse_one_past() {
    let simple = encoded(&[rect("ab", 0., 0., 96., 96.)]);
    let mut label = rect("ab", 0., 0., 96., 96.);
    label["type"] = json!("text");
    label["text"] = json!("ab");
    let text = encoded(&[label]);
    let mut group = rect("ab", 0., 0., 96., 96.);
    group["groupIds"] = json!(["inner", "outer"]);
    let groups = encoded(&[group]);
    let mut wire = rect("ab", 0., 0., 96., 96.);
    wire["type"] = json!("arrow");
    wire["points"] = json!([[0, 0], [96, 96]]);
    let path = encoded(&[wire]);
    let mut rounded = rect("ab", 0., 0., 96., 96.);
    rounded["roundness"] = json!({"type":3});
    let notes = encoded(&[rounded]);
    let picture = super::images::png();
    let image = super::images::scene(&[super::images::image("a", "pic")], &picture, "image/png");
    let cases = vec![
        (
            simple.clone(),
            Limits { max_file_bytes: simple.len(), ..Default::default() },
            Limits { max_file_bytes: simple.len() - 1, ..Default::default() },
        ),
        (simple.clone(), Limits { max_elements: 1, ..Default::default() }, Limits { max_elements: 0, ..Default::default() }),
        (simple.clone(), Limits { max_id_bytes: 2, ..Default::default() }, Limits { max_id_bytes: 1, ..Default::default() }),
        (text, Limits { max_label_bytes: 2, ..Default::default() }, Limits { max_label_bytes: 1, ..Default::default() }),
        (groups, Limits { max_group_depth: 2, ..Default::default() }, Limits { max_group_depth: 1, ..Default::default() }),
        (path.clone(), Limits { max_points_each: 2, ..Default::default() }, Limits { max_points_each: 1, ..Default::default() }),
        (path, Limits { max_points_total: 2, ..Default::default() }, Limits { max_points_total: 1, ..Default::default() }),
        (simple.clone(), Limits { max_coord: 96., ..Default::default() }, Limits { max_coord: 95., ..Default::default() }),
        (simple, Limits { max_page_extent: 146., ..Default::default() }, Limits { max_page_extent: 145., ..Default::default() }),
        (notes, Limits { max_classes: 1, ..Default::default() }, Limits { max_classes: 0, ..Default::default() }),
        (
            image.clone(),
            Limits { max_image_bytes: picture.len(), ..Default::default() },
            Limits { max_image_bytes: picture.len() - 1, ..Default::default() },
        ),
        (
            image.clone(),
            Limits { max_media_bytes: picture.len(), ..Default::default() },
            Limits { max_media_bytes: picture.len() - 1, ..Default::default() },
        ),
        (image.clone(), Limits { max_image_pixels: 1, ..Default::default() }, Limits { max_image_pixels: 0, ..Default::default() }),
        (image, Limits { max_total_image_pixels: 1, ..Default::default() }, Limits { max_total_image_pixels: 0, ..Default::default() }),
        (
            br#"{"type":"excalidraw","version":2,"elements":[]}"#.to_vec(),
            Limits { max_tokens: 14, max_json_depth: 2, ..Default::default() },
            Limits { max_tokens: 13, ..Default::default() },
        ),
        (
            br#"{"type":"excalidraw","version":2,"elements":[]}"#.to_vec(),
            Limits { max_json_depth: 2, ..Default::default() },
            Limits { max_json_depth: 1, ..Default::default() },
        ),
    ];
    for (i, (bytes, at, past)) in cases.into_iter().enumerate() {
        let r = read(&bytes, &at);
        assert!(r.is_ok(), "boundary {i}: {:?}", r.err());
        let err = read(&bytes, &past).err().unwrap();
        assert!(err.words.contains("limit") || err.words.contains("range"), "case {i}: {err}");
    }
}
#[test]
fn note_examples_obey_post_escape_caps() {
    let mut a = rect("\n\"ab", 0., 0., 96., 96.);
    a["roundness"] = json!({"type":3});
    let mut z = a.clone();
    z["id"] = json!("z");
    let l = Limits { max_cases: 1, max_case_chars: 3, ..Default::default() };
    let r = read(&encoded(&[a, z]), &l).unwrap();
    let n = &r.report.notes["scenejson_corner_approximated"];
    assert_eq!(n.count, 2);
    assert_eq!(n.cases.len(), 1);
    assert_eq!(n.cases[0].chars().count(), 3);
    let r = read(&encoded(&[rect("a", 0., 0., 96., 96.)]), &Limits { max_cases: 0, max_case_chars: 0, ..Default::default() }).unwrap();
    assert!(r.report.notes.values().all(|n| n.cases.is_empty()));
}
#[test]
fn changed_frame_name_reports_sanitization() {
    let mut e = rect("f", 0., 0., 96., 96.);
    e["type"] = json!("frame");
    e["name"] = json!("a\u{1}b");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_text_sanitized"].count, 1);
}
