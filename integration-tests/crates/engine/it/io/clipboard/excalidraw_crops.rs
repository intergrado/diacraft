//! A cropped picture of a scene keeps its crop through a save.

use serde_json::{Value, json};

use super::excalidraw_write::{png, saved};
use diacraft_testkit_base::base64::base64;

#[test]
fn a_cropped_picture_is_saved_with_the_crop_it_was_opened_with() {
    let data = format!("data:image/png;base64,{}", base64(&png(80, 60)));
    for (x, y, width, height, box_height) in [(40.0, 30.0, 40.0, 30.0, 90.0), (20.0, 15.0, 40.0, 30.0, 90.0), (0.0, 0.0, 80.0, 30.0, 45.0)] {
        let crop = json!({"x":x,"y":y,"width":width,"height":height,"naturalWidth":80.0,"naturalHeight":60.0});
        let source = json!({"type":"excalidraw","version":2,
            "elements":[{"id":"a","type":"image","x":0,"y":0,"width":120,"height":box_height,"fileId":"pic","crop":crop}],
            "files":{"pic":{"id":"pic","mimeType":"image/png","dataURL":data}}});
        let doc = diacraft_scenejson::read(&serde_json::to_vec(&source).unwrap(), &Default::default()).unwrap().doc;
        let written = saved(&doc);
        assert!(written.classes().is_empty(), "{crop}: {:?}", written.classes());
        assert_crop(&written.at(0, "image")["crop"], &crop);
        // Read back and saved once more, it is the same crop.
        assert_crop(&saved(&written.back.doc).at(0, "image")["crop"], &crop);
    }
}

#[track_caller]
fn assert_crop(got: &Value, want: &Value) {
    for (name, want) in want.as_object().unwrap() {
        let near = got[name].as_f64().is_some_and(|got| (got - want.as_f64().unwrap()).abs() < 1e-4);
        assert!(near, "{name} is {} and not {want}: {got}", got[name]);
    }
}
