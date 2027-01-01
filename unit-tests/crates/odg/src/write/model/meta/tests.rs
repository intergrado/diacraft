use super::*;

/// A VSDX property type is the nearest ODF one: strings are strings, numbers floats, truth values booleans, any other a string (which holds its text exactly), in any case.
#[test]
fn a_vsdx_type_is_the_nearest_odf_type() {
    for (vsdx, odf) in [
        ("lpwstr", "string"),
        ("LPSTR", "string"),
        ("i4", "float"),
        ("R8", "float"),
        ("decimal", "float"),
        ("bool", "boolean"),
        ("Boolean", "boolean"),
        ("filetime", "date"),
        ("", "string"),
        ("anything else", "string"),
    ] {
        assert_eq!(odf_type(vsdx), odf, "{vsdx}");
    }
}

/// An ODF property is as it is; a VSDX one is an ODF one with its name and value, the nearest type and none of VSDX's attributes; and the properties after it are the same but for
/// the user-defined ones.
#[test]
fn a_property_a_read_gives_back_is_what_was_written() {
    let vsdx = CustomProp {
        format: Format::Vsdx,
        name: Arc::from("Count"),
        value_type: Arc::from("i4"),
        value: Arc::from("7"),
        raw: diacraft_doc::RawAttrs::from_pairs([("fmtid", "{x}"), ("pid", "2")]),
    };
    let odf = CustomProp { format: Format::Odf, ..vsdx.clone() };
    assert_eq!(odf_custom(&odf), odf, "an ODF property is as it is");
    let back = odf_custom(&vsdx);
    assert_eq!((back.format, &*back.name, &*back.value_type, &*back.value, back.raw.is_empty()), (Format::Odf, "Count", "float", "7", true));
    let props = DocProps { subject: Some(Arc::from("s")), custom: vec![vsdx, odf.clone()], ..DocProps::default() };
    let after = odf_props(&props);
    assert_eq!(after.subject, props.subject);
    assert_eq!(after.custom, [back, odf]);
    assert_eq!(odf_props(&after), after, "what a read gives back is a fixed point");
}

/// A VSDX property is written with the type its text is one of, as ODF writes it: trimmed, `1` and `0` as `true` and `false`; any other text is a string that holds it
/// exactly (a date ODF takes is a date or a date and time of XML Schema, with a year of four digits that is not 0000).
#[test]
fn a_vsdx_value_that_is_not_one_of_its_type_is_written_as_a_string() {
    let written = |kind: &str, value: &str| {
        let prop = CustomProp {
            format: Format::Vsdx,
            name: Arc::from("n"),
            value_type: Arc::from(kind),
            value: Arc::from(value),
            raw: diacraft_doc::RawAttrs::new(),
        };
        let out = odf_custom(&prop);
        (out.value_type.to_string(), out.value.to_string())
    };
    for (kind, value, odf, text) in [
        ("filetime", "2026-12-23T10:00:00Z", "date", "2026-12-23T10:00:00Z"),
        ("filetime", "2026-12-23T10:00:00.25+14:00", "date", "2026-12-23T10:00:00.25+14:00"),
        ("filetime", "2026-12-23", "date", "2026-12-23"),
        ("filetime", " 2026-12-23\n", "date", "2026-12-23"),
        ("filetime", "yesterday", "string", "yesterday"),
        ("filetime", "", "string", ""),
        ("filetime", "0000-01-01T00:00:00Z", "string", "0000-01-01T00:00:00Z"),
        ("filetime", "2026-02-30", "string", "2026-02-30"),
        ("filetime", "2026-12-23 10:00:00", "string", "2026-12-23 10:00:00"),
        ("filetime", "2026-12-23T10:00", "string", "2026-12-23T10:00"),
        ("filetime", "2026-12-23T10:00:00+14:30", "string", "2026-12-23T10:00:00+14:30"),
        ("filetime", "2026-12-23T10:00:00-99:00", "string", "2026-12-23T10:00:00-99:00"),
        ("r8", "1.5", "float", "1.5"),
        ("r8", " 2e3 ", "float", "2e3"),
        ("r8", "x", "string", "x"),
        ("r8", "NaN", "string", "NaN"),
        ("r8", "inf", "string", "inf"),
        ("r8", "1e999", "string", "1e999"),
        ("i4", "", "string", ""),
        ("bool", "1", "boolean", "true"),
        ("bool", "0", "boolean", "false"),
        ("bool", " false ", "boolean", "false"),
        ("bool", "TRUE", "string", "TRUE"),
        ("lpwstr", " spaced ", "string", " spaced "),
    ] {
        assert_eq!(written(kind, value), (odf.to_owned(), text.to_owned()), "{kind} {value:?}");
    }
}

/// The generator is found by the prefix the root binds to the meta namespace, and by it alone.
#[test]
fn a_generator_is_told_by_the_prefix_the_root_binds() {
    let element =
        |name: &str| RawNode::Element(diacraft_doc::RawElement { name: Arc::from(name), attrs: diacraft_doc::RawAttrs::new(), children: Vec::new() });
    let generator = element("m:generator");
    assert!(is_generator(&generator, &["m"]));
    assert!(!is_generator(&generator, &["meta"]), "another prefix");
    assert!(!is_generator(&RawNode::Text(Arc::from("m:generator")), &["m"]), "a text is no element");
    assert!(!is_generator(&element("m:title"), &["m"]));
    assert!(!is_generator(&element("generator"), &["m"]), "no prefix is no namespace");
}

/// A property a program writes for itself in another format does not go into the file, so its size is nothing the file is refused for.
#[test]
fn a_property_that_is_not_written_does_not_count_against_the_size_of_the_part() {
    let mut doc = Document::new_blank();
    // A node the file held keeps the check of what is kept: the fields are taken from what is left for it.
    let element = diacraft_doc::RawElement { name: "meta:editing-cycles".into(), attrs: diacraft_doc::RawAttrs::new(), children: Vec::new() };
    let kept = RawNode::Element(element);
    doc.ext.make_mut().odf.meta.push(0, kept);
    Arc::make_mut(&mut doc.props).custom.push(CustomProp {
        format: Format::Vsdx,
        name: Arc::from("BuildNumberEdited"),
        value_type: Arc::from("lpwstr"),
        value: Arc::from("x".repeat(5 << 20)),
        raw: diacraft_doc::RawAttrs::new(),
    });
    let written = crate::write::write_with(&doc, None, &crate::write::WriteOptions::default());
    assert!(written.is_ok(), "{:?}", written.err());
}
