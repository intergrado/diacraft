//! A reference Class list of a file and the Automatic Resize rows: it is a list, so the reference's row is not read.

use serde_json::json;

use crate::draw::container::classifier_files::{
    CLASS, CLASS_H, CLASS_W, LEFT, MEMBER_H, TOLERANCE, TOP, listed, mm, opened, reference_class, reopened,
};
use crate::draw::container::container::boxed;
use crate::draw::shapes::edit::doc;
use crate::run;

/// A reference Class list keeps the layout it had and does not read its `User.msvSDContainerResize` 2 as the container's Automatic Resize.
#[test]
fn a_reference_class_list_keeps_its_layout_and_ignores_the_reference_resize_row() {
    for ext in ["vsdx", "diacraft"] {
        let (mut s, dir, _path) = opened(&reference_class());
        if ext == "diacraft" {
            let saved = dir.path("classifier.diacraft");
            run(&mut s, "file.save_as", json!({"path": saved}));
            s = reopened(&saved);
        }
        let info = run(&mut s, "container.info", json!({"ids": [CLASS], "page": 1}));
        assert_eq!(info["containers"][0]["resize"], "expand", "{ext}: a list does not read the reference row");
        let before = boxed(doc(&s), CLASS);
        let x = LEFT + mm(CLASS_W / 2.0);
        let new =
            run(&mut s, "shape.drop", json!({"master": "uml-class.member", "stencil": "uml-class", "page": 1, "x": x, "y": TOP - mm(CLASS_H - 0.5)}));
        let new = u32::try_from(new["id"].as_u64().unwrap()).unwrap();
        let after = boxed(doc(&s), CLASS);
        assert!((after.3 - before.3).abs() < TOLERANCE, "{ext}: the top edge stays");
        assert!(((after.3 - after.1) - (before.3 - before.1) - mm(MEMBER_H)).abs() < TOLERANCE, "{ext}: taller by the new Member: {after:?}");
        assert!(listed(&mut s, CLASS).contains(&new), "{ext}: the drop joins the list");
    }
}
