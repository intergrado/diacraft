//! A theme colour picked, held by name in the reference's `visDGColorItem` row: `THEMEVAL("AccentColor")` and the other
//! seven names, read and written again, and the shape that follows the theme.

use super::*;

/// The names `THEMEVAL` gives a theme colour by and the words the commands use for them: the six accents, the first dark and the first light.
const NAMES: [(&str, &str); 8] = [
    ("AccentColor", "theme:accent1"),
    ("AccentColor2", "theme:accent2"),
    ("AccentColor3", "theme:accent3"),
    ("AccentColor4", "theme:accent4"),
    ("AccentColor5", "theme:accent5"),
    ("AccentColor6", "theme:accent6"),
    ("Dark", "theme:dark"),
    ("Light", "theme:light"),
];

/// The text of item 2 on `{Status}` whose rows Off and On hold the colour `name` as fill and as text colour.
fn named_text(name: &str) -> String {
    format!("2'{{Status}}'AD0('Off','THEMEVAL(\"{name}\")',u)('On',u,'THEMEVAL(\"{name}\")')R0")
}

#[test]
fn each_of_the_eight_theme_colours_is_read_by_name_and_written_again_byte_for_byte() {
    for (name, word) in NAMES {
        let mut s = session_with_master(&named_text(name));
        let item = first_item(&mut s);
        let rows = item["assignments"].as_array().unwrap_or_else(|| panic!("{name}: no rows in {item}"));
        assert_eq!(rows.len(), 2, "{name}: {item}");
        assert_eq!((rows[0]["fill"].as_str(), rows[1]["text_color"].as_str()), (Some(word), Some(word)), "{name}");
        // Another setting changed writes the row again, in the same text.
        run(&mut s, "data_graphic.edit", json!({"name": "Colours", "hides_text": true}));
        assert_eq!(colour_rows(named(doc(&s), "Colours")), [("visDGColorItem1F9".to_owned(), named_text(name))], "{name}");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_name_that_is_no_theme_colour_is_not_read_whole() {
    for name in ["AccentColor1", "AccentColor7", "BackgroundColor", "VariantColor1", "accent1", "Nope", ""] {
        let text = named_text(name);
        let mut s = session_with_master(&text);
        let item = first_item(&mut s);
        assert_eq!(item["field"], "{Status}", "{name:?}: listed with its field");
        assert!(item["assignments"].as_array().unwrap().is_empty(), "{name:?}: no assignments");
        run(&mut s, "data_graphic.edit", json!({"name": "Colours", "hides_text": true}));
        assert_eq!(colour_rows(named(doc(&s), "Colours")), [("visDGColorItem1F9".to_owned(), text)], "{name:?}: kept as read");
    }
}

/// The four ranges offered for 21, 42 and 63, the first row in Accent 1 and the third in the standard Orange with Blue text.
#[test]
fn a_theme_colour_picked_is_written_by_name_and_the_shape_follows_the_theme() {
    let mut s = blank_session();
    let host = progress_host(&mut s);
    let probe = drop_shape(&mut s, "rectangle", 7.0, 5.0);
    set_formula(&mut s, probe, "FillBkgnd", "THEMEVAL(\"AccentColor\")");
    let mut rows: Vec<Json> = OFFERED.iter().map(|(from, to)| json!({"from": from, "to": to})).collect();
    rows[0]["fill"] = json!("theme:accent1");
    rows[2]["fill"] = json!("#ffc000");
    rows[2]["text_color"] = json!("#0070c0");
    let item = json!({"type": "color_by_value", "field": "{Progress}", "coloring_method": "range", "assignments": rows});
    run(&mut s, "data_graphic.define", json!({"name": "Ranges", "items": [item]}));
    let text = "1'{Progress}'0R0('52.5','70','THEMEVAL(\"AccentColor\")',u)('35','52.5',u,u)('17.5','35','RGB(255,192,0)','RGB(0,112,192)')('0','17.5',u,u)D0";
    let master = named(doc(&s), "Ranges");
    assert_eq!(colour_rows(master).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), [text]);
    assert!(user_rows(&top(master).sheet).iter().all(|n| !n.starts_with("DiaCraft")), "none of DiaCraft's own rows");

    run(&mut s, "data_graphic.apply", json!({"graphic": "Ranges", "ids": [host]}));
    assert_eq!(user_of(&shape(&s, host), "visDGCBVFill").as_deref(), Some("#ffc000"), "Progress 21 is in the third row");
    assert_eq!(colour_of(&s, host, "FillForegnd"), "#ffc000");
    assert_eq!(character_colour(&s, host), "#0070c0");

    // The row in Accent 1 gives the theme's Accent 1, and a change of theme changes it.
    run(&mut s, "shapedata.set", json!({"id": host, "row": "Progress", "value": "63"}));
    let accent = colour_of(&s, probe, "FillBkgnd");
    assert_eq!(colour_of(&s, host, "FillForegnd"), accent);
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let other = colour_of(&s, probe, "FillBkgnd");
    assert_ne!(other, accent, "the new theme has another Accent 1");
    assert_eq!(colour_of(&s, host, "FillForegnd"), other);

    // Read again: the theme colour, not its RGB.
    assert_eq!(first_item(&mut s)["assignments"][0]["fill"], "theme:accent1");
    let mut opened = saved_and_opened(&mut s, "theme.vsdx");
    assert_eq!(first_item(&mut opened)["assignments"][0]["fill"], "theme:accent1");
    assert_eq!(colour_rows(named(doc(&opened), "Ranges")).iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), [text]);
    check_session(&s).unwrap();
}
