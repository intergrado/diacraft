use super::*;

#[test]
fn a_look_is_split_between_the_two_commands_and_leaves_out_what_it_has_no_value_for() {
    let look = json!({
        "id": 3, "fill": "#cfe2f3", "line": "none", "weight": 0.0, "pattern": 1, "begin_arrow": 0, "end_arrow": 4, "begin_arrow_size": 2, "end_arrow_size": 5, "rounding": 0.1,
        "font": null, "size": 12.0, "bold": true, "italic": false, "underline": false, "strike": false, "color": "#000000", "align": "center", "valign": "middle",
    });
    let (shape, text) = held_from(&look);
    assert_eq!(shape.get("fill"), Some(&json!("#cfe2f3")));
    assert_eq!(shape.get("line"), Some(&json!("none")), "a line that paints nothing is held, so that it is painted away");
    assert_eq!(shape.get("weight"), Some(&json!(0.0)), "a weight of 0 pt is a weight, and is painted as any other");
    assert_eq!(shape.get("end_arrow"), Some(&json!(4)));
    assert_eq!(
        (shape.get("begin_arrow_size"), shape.get("end_arrow_size")),
        (Some(&json!(2)), Some(&json!(5))),
        "the size of a line end is carried too"
    );
    assert!(!shape.contains_key("id"), "the shape's own id is not a formatting: {shape:?}");
    assert!(!text.contains_key("font"), "a face the cells do not name is not copied: {text:?}");
    assert_eq!(text.get("bold"), Some(&json!(true)));
    assert_eq!(text.get("valign"), Some(&json!("middle")));
    assert_eq!(text.len(), 8);
}

#[test]
fn a_hatch_a_transparency_a_gradient_and_a_shadow_are_held_and_a_missing_shadow_is_painted_away() {
    let look = json!({
        "fill": "#336699", "line": "#cc0000", "weight": 1.5, "pattern": 1, "fill_transparency": 25.0, "line_transparency": 10.0, "line_cap": "square", "compound": "double",
        "fill_pattern": 6, "fill_background": "#ffff00",
        "gradient": {"direction": 0, "kind": "linear", "origin": "", "angle": 90.0, "rotate_with_shape": true, "stops": [{"position": 0.0, "color": "#ff0000", "transparency": 0.0}]},
        "line_gradient": null,
        "shadow": {"color": "#000000", "transparency": 60.0, "size": 100.0, "blur": 4.0, "angle": 45.0, "distance": 4.0, "kind": 1},
    });
    let (shape, _) = held_from(&look);
    assert_eq!(shape.get("fill_pattern"), Some(&json!(6)));
    assert_eq!(shape.get("fill_background"), Some(&json!("#ffff00")));
    assert_eq!((shape.get("line_cap"), shape.get("compound")), (Some(&json!("square")), Some(&json!("double"))));
    assert_eq!(shape.get("fill_transparency"), Some(&json!(25.0)));
    let extra = extras_from(&look);
    assert_eq!(
        extra.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        ["shape.gradient", "shape.shadow", "shape.reflection", "shape.glow", "shape.soft_edges", "shape.bevel", "shape.rotation_3d"],
        "no gradient of the line to make; a source with no effect of the five takes each of them away"
    );
    assert_eq!(extra[0].1.get("target"), Some(&json!("fill")));
    assert_eq!(extra[0].1.get("stops").map(|s| s.as_array().map(Vec::len)), Some(Some(1)));
    assert_eq!(extra[1].1.get("angle"), Some(&json!(45.0)));
    // A source with no shadow and no effect of the five: each is taken away. A legacy pattern the commands do not take is left out.
    let plain = json!({"fill": "#ffffff", "fill_pattern": 30, "gradient": null, "line_gradient": null, "shadow": null});
    let (shape, _) = held_from(&plain);
    assert!(!shape.contains_key("fill_pattern"));
    let commands = extras_from(&plain);
    assert_eq!(
        commands.iter().map(|(c, _)| *c).collect::<Vec<_>>(),
        ["shape.shadow", "shape.reflection", "shape.glow", "shape.soft_edges", "shape.bevel", "shape.rotation_3d"]
    );
    assert_eq!(commands[0].1, json!({"on": false}).as_object().cloned().unwrap_or_default());
    assert_eq!(commands[1].1.get("preset"), Some(&json!("none")), "no reflection");
    assert_eq!(commands[2].1.get("preset"), Some(&json!("none")), "no glow");
    assert_eq!(commands[3].1.get("preset"), Some(&json!("none")), "no soft edges");
    assert_eq!(commands[4].1, json!({"top": "none", "bottom": "none"}).as_object().cloned().unwrap_or_default(), "no bevel");
    assert_eq!(commands[5].1.get("preset"), Some(&json!("none")), "no 3-D rotation");
}

/// The switch the source draws with is sent as a value, with `fresh_seed` for a seed of the painted shape's own and the source's never, and each amount as the source takes it: one it holds as its value, one it takes from a
/// style named in `from_style`, one the theme answers in the theme link. A source that draws none paints what it holds as off.
#[test]
fn the_sketch_a_source_draws_is_sent_as_it_takes_each_amount_and_a_source_that_draws_none_writes_what_it_holds() {
    let sketched = |look: &Value| extras_from(look).into_iter().find(|(c, _)| *c == "shape.sketch").map(|(_, p)| Value::Object(p));
    let six = json!({"on": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0, "seed": 0.0});
    // The source follows its style and holds no cell: the amounts are the style's.
    assert_eq!(
        sketched(&json!({ "sketch": six })),
        Some(json!({"on": true, "fresh_seed": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0,
            "from_style": ["amount", "line", "fill", "weight"], "only": true}))
    );
    // An amount the source holds itself is its own value.
    let held = json!({"sketch": six, "sketch_held": {"on": true, "amount": 4.0}});
    assert_eq!(
        sketched(&held),
        Some(json!({"on": true, "fresh_seed": true, "amount": 4.0, "line": 20.0, "fill": 20.0, "weight": 0.0,
            "from_style": ["line", "fill", "weight"], "only": true}))
    );
    // An amount the theme answers is no value: the link says so, held or not.
    let link = json!({"cells": ["SketchAmount", "SketchLineChange", "SketchFillChange"], "quick": {"QuickStyleEffectsMatrix": 1}});
    let themed = json!({"sketch": six, "sketch_held": {"amount": 4.0}, "effects_theme": {"sketch": link}});
    assert_eq!(
        sketched(&themed),
        Some(json!({"on": true, "fresh_seed": true, "weight": 0.0, "from_style": ["weight"], "theme": link, "only": true}))
    );
    // A switch held as off is painted too, and alone. A seed the source holds is not sent, and a source that holds a seed and nothing else sends nothing.
    assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"on": false}})), Some(json!({"on": false, "only": true})));
    assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"on": false, "seed": 21386.0}})), Some(json!({"on": false, "only": true})));
    assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {"seed": 21386.0}})), None);
    assert_eq!(
        sketched(&json!({"sketch": {"on": true, "amount": 4.0, "seed": 21386.0}})).and_then(|sent| sent.get("seed").cloned()),
        None,
        "the source's seed is never sent"
    );
    // The source draws none and holds nothing: nothing is sent.
    assert_eq!(sketched(&json!({"sketch": null})), None);
    assert_eq!(sketched(&json!({"sketch": null, "sketch_held": {}})), None);
}

/// A shadow the source takes from the theme is sent with its link; one set by hand is constants.
#[test]
fn a_shadow_that_follows_the_theme_is_sent_with_its_link_and_one_set_by_hand_is_not() {
    let shadow = json!({"color": "#203040", "transparency": 60.0, "size": 100.0, "blur": 3.0, "angle": 45.0, "distance": 2.0, "kind": 1});
    let link = json!({"cells": ["ShdwPattern", "ShapeShdwBlur"], "quick": {"QuickStyleEffectsMatrix": 1, "QuickStyleShadowColor": 100}});
    let params = |look: &Value| extras_from(look).into_iter().find(|(c, _)| *c == "shape.shadow").map(|(_, p)| p).unwrap_or_default();
    let themed = params(&json!({"shadow": shadow, "shadow_theme": link}));
    assert_eq!(themed.get("theme"), Some(&link));
    assert_eq!(themed.get("on"), Some(&json!(true)));
    assert_eq!(themed.get("blur"), Some(&json!(3.0)), "the constants go with the link: the cells the theme does not answer take them");
    let by_hand = params(&json!({"shadow": shadow}));
    assert!(!by_hand.contains_key("theme"), "{by_hand:?}");
    // A source with no shadow takes the shadow away, unless it is the theme that gives none: then the shape painted asks the theme too.
    assert_eq!(params(&json!({"shadow": null})), json!({"on": false}).as_object().cloned().unwrap_or_default());
    assert_eq!(params(&json!({"shadow": null, "shadow_theme": link})), json!({"theme": link}).as_object().cloned().unwrap_or_default());
    let colour_only = json!({"cells": ["ShdwForegnd"], "quick": {}});
    assert_eq!(params(&json!({"shadow": null, "shadow_theme": colour_only})), json!({"on": false}).as_object().cloned().unwrap_or_default());
}

/// Each effect's theme link goes with its command, drawn or not; the 3-D rotation has no theme cell.
#[test]
fn each_effect_that_follows_the_theme_is_sent_with_its_link() {
    let link = |cell: &str| json!({"cells": [cell], "quick": {"QuickStyleEffectsMatrix": 1}});
    let look = json!({
        "glow": {"colour": "#336699", "size": 8.0, "transparency": 25.0},
        "bevel": {"top": null, "top_type": 8, "bottom": "none", "bottom_type": 0},
        "effects_theme": {
            "glow": link("GlowSize"), "reflection": link("ReflectionSize"), "soft_edges": link("SoftEdgesSize"), "bevel": link("BevelTopType"),
        },
    });
    let sent = effects_from(&look);
    let params = |name: &str| sent.iter().find(|(c, _)| *c == name).map(|(_, p)| p);
    assert_eq!(params("shape.glow").and_then(|p| p.get("theme")), Some(&link("GlowSize")), "drawn");
    assert_eq!(params("shape.glow").and_then(|p| p.get("size")), Some(&json!(8.0)));
    assert_eq!(params("shape.reflection").and_then(|p| p.get("theme")), Some(&link("ReflectionSize")), "not drawn");
    assert_eq!(params("shape.soft_edges").and_then(|p| p.get("theme")), Some(&link("SoftEdgesSize")));
    // A profile with no word that the theme answers needs none: the call is written.
    assert_eq!(params("shape.bevel").and_then(|p| p.get("theme")), Some(&link("BevelTopType")), "{sent:?}");
    assert!(params("shape.bevel").is_some_and(|p| !p.contains_key("top")), "{sent:?}");
    assert!(params("shape.rotation_3d").is_some_and(|p| !p.contains_key("theme")), "{sent:?}");
}

#[test]
fn the_five_effects_map_to_their_commands_and_an_unknown_bevel_profile_is_left_alone() {
    let look = json!({
        "reflection": {"transparency": 30.0, "size": 40.0, "blur": 4.0, "distance": 4.0},
        "glow": {"colour": "#336699", "size": 8.0, "transparency": 25.0},
        "soft_edges": {"size": 5.0},
        "bevel": {
            "top": "round", "top_type": 1, "top_width": 6.0, "top_height": 6.0,
            "bottom": "none", "bottom_type": 0, "bottom_width": 0.0, "bottom_height": 0.0,
            "depth_colour": "#ffffff", "depth_size": 0.0, "contour_colour": "#000000", "contour_size": 0.0,
            "material": null, "lighting": null, "lighting_angle": 0.0,
        },
        "rotation_3d": {"type": 2, "x": 20.0, "y": 10.0, "z": 90.0, "perspective": 30.0, "keep_text_flat": true, "distance_from_ground": 36.0},
    });
    let extra = extras_from(&look);
    let params = |name: &str| extra.iter().find(|(c, _)| *c == name).map(|(_, p)| p);
    assert_eq!(params("shape.reflection").and_then(|p| p.get("size")), Some(&json!(40.0)));
    assert_eq!(params("shape.glow").and_then(|p| p.get("colour")), Some(&json!("#336699")));
    assert_eq!(params("shape.soft_edges").and_then(|p| p.get("size")), Some(&json!(5.0)));
    let bevel = params("shape.bevel").unwrap_or_else(|| panic!("a bevel"));
    assert_eq!((bevel.get("top"), bevel.get("top_width")), (Some(&json!("round")), Some(&json!(6.0))));
    assert_eq!(bevel.get("bottom"), Some(&json!("none")));
    assert!(!bevel.contains_key("top_type") && !bevel.contains_key("material"), "the words are sent, not the numbers: {bevel:?}");
    let rotation = params("shape.rotation_3d").unwrap_or_else(|| panic!("a rotation"));
    assert_eq!(rotation.get("perspective"), Some(&json!(30.0)));
    assert!(!rotation.contains_key("type"), "the command takes no type: {rotation:?}");
    // A profile the command has no word for (8 and 12): the target's bevel is left as it is.
    let unknown = json!({"bevel": {"top": null, "top_type": 8, "bottom": "none", "bottom_type": 0}});
    assert!(!effects_from(&unknown).iter().any(|(c, _)| *c == "shape.bevel"));
}

#[test]
fn the_two_kinds_of_line_are_carried_and_a_plain_source_takes_both_away() {
    let look = json!({"underline": false, "double_underline": false, "strike": false, "double_strike": false});
    let (_, text) = held_from(&look);
    for key in ["underline", "double_underline", "strike", "double_strike"] {
        assert_eq!(text.get(key), Some(&json!(false)), "{key}: a plain source takes the line of a target away");
    }
    let look = json!({"underline": false, "double_underline": true, "strike": false, "double_strike": true});
    let (_, text) = held_from(&look);
    assert_eq!((text.get("double_underline"), text.get("double_strike")), (Some(&json!(true)), Some(&json!(true))));
    assert_eq!((text.get("underline"), text.get("strike")), (Some(&json!(false)), Some(&json!(false))));
}

#[test]
fn a_pattern_master_of_the_drawing_is_held_with_the_document_stencil_and_a_design_is_not() {
    let look = json!({
        "fill_pattern": 254, "fill_pattern_master": "Dots",
        "pattern": 254, "line_pattern_master": "Beads",
        "begin_arrow": 254, "begin_marker": "diamond", "begin_arrow_master": "Diamond",
        "end_arrow": 254, "end_arrow_master": "Knob",
    });
    let (shape, _) = held_from(&look);
    assert_eq!(shape.get("pattern_stencil"), Some(&json!("document")), "the masters are the drawing's");
    for (key, value) in [("fill_pattern_master", "Dots"), ("line_pattern_master", "Beads"), ("end_arrow_master", "Knob")] {
        assert_eq!(shape.get(key), Some(&json!(value)), "{key}");
    }
    assert_eq!(shape.get("begin_marker"), Some(&json!("diamond")), "a line end of DiaCraft's own is held by its design");
    for key in ["fill_pattern", "pattern", "begin_arrow", "end_arrow", "begin_arrow_master"] {
        assert!(!shape.contains_key(key), "{key} is not sent beside its design or master: {shape:?}");
    }
}
