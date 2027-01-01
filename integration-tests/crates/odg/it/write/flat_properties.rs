//! The title and the properties of a flat drawing are written into its `office:meta`: the element is written as a package's `meta.xml` is, and
//! everything outside it keeps its bytes.

use std::sync::Arc;

use diacraft_doc::{CustomProp, Document, Format, RawAttrs};
use diacraft_odg::{OriginalPackage, WriteError, WriteOptions, Written, write_with};

use crate::package::flat::Flat;
use crate::package::flat_write::{generator, save, second_save_is_no_edit, text_of, three};
use crate::support::drawing::{Drawing, NS, meta_with};
use crate::write::plan::write_core::{Open, custom, move_by, open_bytes, part};

const META: &str = "urn:oasis:names:tc:opendocument:xmlns:meta:1.0";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const WHEN: &str = "2031-04-05T06:07:08Z";

/// A flat drawing of one shape whose `office:meta` holds `fields` after a generator.
fn with_fields(fields: &str) -> Flat {
    let mut drawing = Drawing::a4().page(&custom("s1", "1cm"));
    drawing.meta = Some(meta_with("Other/1.0", fields));
    Flat::of(&drawing)
}

/// The save of the drawing with the time of the save, as a session gives it.
fn save_at(o: &Open, when: &str) -> Written {
    let options = WriteOptions { modified: Some(Arc::from(when)), ..WriteOptions::default() };
    write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options).unwrap_or_else(|e| panic!("{e}"))
}

/// The text before `office:meta`, the element, and the text after it.
fn around_meta(text: &str) -> (&str, &str, &str) {
    let from = text.find("<office:meta").expect("an office:meta");
    let to = text.find("</office:meta>").expect("its end tag") + "</office:meta>".len();
    (&text[..from], &text[from..to], &text[to..])
}

fn set_every_property(doc: &mut Document) {
    doc.title = Arc::from("Road plan");
    let props = Arc::make_mut(&mut doc.props);
    let texts = [
        (&mut props.subject, "Roads"),
        (&mut props.creator, "A. Planner"),
        (&mut props.manager, "M. Lead"),
        (&mut props.company, "Local Works"),
        (&mut props.category, "Plans"),
        (&mut props.keywords, "road, plan"),
        (&mut props.description, "Two\nlines"),
    ];
    for (slot, text) in texts {
        *slot = Some(Arc::from(text));
    }
    for (name, kind, value) in [("Client", "vt:lpwstr", "Ann"), ("Sheets", "vt:r8", "3"), ("Checked", "vt:bool", "true")] {
        let (name, value_type, value) = (Arc::from(name), Arc::from(kind), Arc::from(value));
        props.custom.push(CustomProp { format: Format::Vsdx, name, value_type, value, raw: RawAttrs::default() });
    }
}

/// The title alone.
#[test]
fn a_new_title_is_written_in_office_meta_and_every_other_byte_is_the_files() {
    let mut o = open_bytes(three().bytes());
    o.doc.title = Arc::from("Another title");
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(saved.edited);
    let (before, after) = (text_of(&o.bytes), text_of(&saved.bytes));
    let ((head, _, tail), (new_head, meta, new_tail)) = (around_meta(&before), around_meta(&after));
    assert_eq!((new_head, new_tail), (head, tail), "every byte outside office:meta");
    assert!(meta.contains("<dc:title>Another title</dc:title>") && !meta.contains("A title"), "{meta}");
    assert!(meta.contains("<meta:creation-date>2024-05-06T07:08:09</meta:creation-date>"), "{meta}");
    assert!(generator(&after).starts_with("DiaCraft/"), "{meta}");
    assert_eq!(&*open_bytes(saved.bytes.clone()).doc.title, "Another title");
    second_save_is_no_edit(&o.doc, &saved);
}

/// Every property a person can type, with the time of the save.
#[test]
fn every_property_is_written_and_read_back_and_a_second_save_is_no_edit() {
    let mut o = open_bytes(with_fields("<dc:title>Old</dc:title><dc:date>2020-01-02T03:04:05</dc:date>").bytes());
    set_every_property(&mut o.doc);
    let saved = save_at(&o, WHEN);
    assert!(saved.notes.is_empty(), "nothing is left out: {:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone()).doc;
    assert_eq!(back.title, o.doc.title);
    assert_eq!(back.props.modified.as_deref(), Some(WHEN), "the time of the save, and not the file's");
    let read = |doc: &Document| {
        let p = &doc.props;
        [&p.subject, &p.creator, &p.manager, &p.company, &p.category, &p.keywords, &p.description].map(|text| text.as_deref().map(str::to_owned))
    };
    assert_eq!(read(&back), read(&o.doc));
    let custom: Vec<(&str, &str, &str)> = back.props.custom.iter().map(|c| (&*c.name, &*c.value_type, &*c.value)).collect();
    assert_eq!(
        custom,
        [("Client", "vt:lpwstr", "Ann"), ("Sheets", "vt:r8", "3"), ("Checked", "vt:bool", "true")],
        "DiaCraft's element holds their own types"
    );
    let meta = around_meta(&text_of(&saved.bytes)).1.to_owned();
    for (kind, value) in [("string", "Ann"), ("float", "3"), ("boolean", "true")] {
        assert!(meta.contains(&format!("meta:value-type=\"{kind}\">{value}</meta:user-defined>")), "and office:meta the nearest: {meta}");
    }
    second_save_is_no_edit(&o.doc, &saved);
}

/// The fields a flat drawing and a package are given for one drawing are the same.
#[test]
fn office_meta_holds_what_the_meta_part_of_the_package_twin_holds() {
    let mut drawing = Drawing::a4().page(&custom("s1", "1cm"));
    drawing.meta = Some(meta_with("Other/1.0", "<dc:title>Old</dc:title><!-- kept --><meta:editing-cycles>7</meta:editing-cycles>"));
    let (mut flat, mut package) = (open_bytes(Flat::of(&drawing).bytes()), open_bytes(drawing.bytes()));
    let mut fields = Vec::new();
    for o in [&mut flat, &mut package] {
        o.doc.title = Arc::from("Road plan");
        Arc::make_mut(&mut o.doc.props).subject = Some(Arc::from("Roads"));
        let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
        let text = if saved.bytes.starts_with(b"PK") { part(&saved.bytes, "meta.xml") } else { text_of(&saved.bytes) };
        fields.push(around_meta(&text).1.to_owned());
    }
    assert_eq!(fields[0], fields[1]);
}

#[test]
fn a_field_diacraft_does_not_read_and_a_comment_stay_in_their_places() {
    let of_another = r#"<meta:user-defined meta:name="Owner" meta:value-type="string">Zoe</meta:user-defined>"#;
    let fields = [
        "<dc:title>Old</dc:title>",
        "<!-- a note -->",
        r#"<x:stamp xmlns:x="urn:other" x:n="1"><x:in>deep</x:in></x:stamp>"#,
        "<meta:creation-date>2024-05-06T07:08:09</meta:creation-date>",
        r#"<meta:document-statistic meta:object-count="1"/>"#,
        of_another,
    ];
    let mut o = open_bytes(with_fields(&fields.concat()).bytes());
    o.doc.title = Arc::from("New");
    Arc::make_mut(&mut o.doc.props).company = Some(Arc::from("Local Works"));
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let after = text_of(&saved.bytes);
    let meta = around_meta(&after).1;
    let places: Vec<usize> = ["<dc:title>New</dc:title>", fields[1], fields[2], fields[3], fields[4], of_another]
        .iter()
        .map(|field| meta.find(field).unwrap_or_else(|| panic!("{field} is not in {meta}")))
        .collect();
    assert!(places.is_sorted(), "each where it stood: {places:?} in {meta}");
    assert!(!meta.contains("Other/1.0"), "the generator of the program that wrote the file: {meta}");
    second_save_is_no_edit(&o.doc, &saved);
}

/// A file with no `office:meta` is given one as the root's first child, and with an empty one it is filled.
#[test]
fn a_missing_and_an_empty_office_meta_are_given_the_title() {
    for (what, held) in [("missing", ""), ("empty", "<office:meta/>")] {
        let mut flat = with_fields("");
        flat.meta = held.to_owned();
        let mut o = open_bytes(flat.bytes());
        o.doc.title = Arc::from("Road plan");
        let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        let after = text_of(&saved.bytes);
        let made = format!("<office:meta><meta:generator>{}</meta:generator><dc:title>Road plan</dc:title></office:meta>", generator(&after));
        let before = text_of(&o.bytes);
        let expected =
            if held.is_empty() { before.replacen(&flat.root, &format!("{}{made}", flat.root), 1) } else { before.replacen(held, &made, 1) };
        assert_eq!(after, expected, "{what}");
        second_save_is_no_edit(&o.doc, &saved);
    }
}

/// A prefix the names need and the root lacks goes on the root, for the reader reads the fields of an `office:meta` that has no attribute.
#[test]
fn a_prefix_the_root_lacks_is_declared_on_the_root() {
    let mut flat = with_fields("");
    flat.meta = String::new();
    for uri in [META, DC, "urn:app.diacraft:extension"] {
        let (from, _) = NS.match_indices("xmlns:").find(|(at, _)| NS[*at..].split('"').nth(1) == Some(uri)).expect("a declaration");
        let declaration = NS[from..].split_inclusive('"').take(2).collect::<String>();
        flat.root = flat.root.replacen(&format!(" {declaration}"), "", 1);
    }
    let mut o = open_bytes(flat.bytes());
    o.doc.title = Arc::from("Road plan");
    Arc::make_mut(&mut o.doc.props).manager = Some(Arc::from("M. Lead"));
    let saved = save_at(&o, WHEN);
    let after = text_of(&saved.bytes);
    let root = &after[..after.find("<office:meta>").expect("an office:meta with no attribute")];
    for (prefix, uri) in [("meta", META), ("dc", DC), ("dia", "urn:app.diacraft:extension")] {
        assert_eq!(root.matches(&format!(r#"xmlns:{prefix}="{uri}""#)).count(), 1, "{root}");
    }
    let back = open_bytes(saved.bytes.clone()).doc;
    assert_eq!((&*back.title, back.props.manager.as_deref(), back.props.modified.as_deref()), ("Road plan", Some("M. Lead"), Some(WHEN)));
    second_save_is_no_edit(&o.doc, &saved);
}

/// DiaCraft's extension and a summary field may need the same new prefix in one save: the root declares it once.
#[test]
fn a_property_and_diacrafts_own_data_changed_in_one_save_declare_each_prefix_once() {
    let mut flat = with_fields("");
    flat.root = flat.root.replacen(r#" xmlns:diacraft="urn:app.diacraft:extension""#, "", 1);
    let mut o = open_bytes(flat.bytes());
    Arc::make_mut(&mut o.doc.props).manager = Some(Arc::from("M. Lead"));
    o.doc.diacraft = Some(Arc::new(diacraft_doc::RawElement {
        name: Arc::from("dia:Data"),
        attrs: RawAttrs::from_pairs([("dia:version", "1")]),
        children: Vec::new(),
    }));
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let after = text_of(&saved.bytes);
    assert_eq!(after.matches(r#"xmlns:dia="urn:app.diacraft:extension""#).count(), 1, "{after}");
    let back = open_bytes(saved.bytes.clone()).doc;
    assert_eq!((back.props.manager.as_deref(), &back.diacraft), (Some("M. Lead"), &o.doc.diacraft));
}

#[test]
fn an_edit_of_a_shape_and_of_the_title_go_in_one_save() {
    let mut o = open_bytes(three().bytes());
    move_by(&mut o.doc, 0, 2, 1.0, 0.0);
    o.doc.title = Arc::from("Moved");
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    let (before, after) = (text_of(&o.bytes), text_of(&saved.bytes));
    let ((head, _, tail), (new_head, _, new_tail)) = (around_meta(&before), around_meta(&after));
    assert_eq!(new_head, head);
    assert_eq!(new_tail, tail.replacen("draw:name=\"s2\" svg:x=\"2cm\"", "draw:name=\"s2\" svg:x=\"3cm\"", 1));
    assert_eq!(&*open_bytes(saved.bytes.clone()).doc.title, "Moved");
    second_save_is_no_edit(&o.doc, &saved);
}

/// What is no XML is refused, and what XML can say is written so that it reads back: in a flat drawing as in a package.
#[test]
fn a_hostile_title_is_written_or_refused_as_in_a_package() {
    let drawing = Drawing::a4().page(&custom("s1", "1cm"));
    let titles = ["</dc:title><x>&amp;", "a ]]> b", "\"'<!-- -->", "one\r\ntwo", "\u{1}", "a\u{0}b", "\u{FFFE}"];
    for title in titles {
        let words = [Flat::of(&drawing).bytes(), drawing.bytes()].map(|bytes| {
            let mut o = open_bytes(bytes);
            o.doc.title = Arc::from(title);
            match save(&o.doc, &o.bytes, &o.index) {
                Ok(saved) => {
                    assert_eq!(&*open_bytes(saved.bytes.clone()).doc.title, title, "{title:?} reads back");
                    second_save_is_no_edit(&o.doc, &saved);
                    None
                }
                Err(WriteError::Unsupported(words)) => Some(words),
                Err(other) => panic!("{title:?}: another refusal than the writer's words: {other}"),
            }
        });
        assert_eq!(words[0], words[1], "{title:?}");
        assert_eq!(words[0].is_some(), title.contains(['\u{1}', '\u{0}', '\u{FFFE}']), "{title:?}: {words:?}");
    }
}

/// The reader reads no field of an `office:meta` that has an attribute, so the drawing does not hold what the element says: a title is refused and nothing is lost.
#[test]
fn a_title_is_refused_where_office_meta_has_an_attribute_and_a_shape_is_saved() {
    let mut flat = with_fields("<dc:title>Unread</dc:title>");
    flat.meta = flat.meta.replacen("<office:meta>", "<office:meta xml:id=\"m\">", 1);
    let mut o = open_bytes(flat.bytes());
    o.doc.title = Arc::from("New");
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert!(words.contains("the title or the properties") && words.contains("office:meta"), "{words}"),
        other => panic!("not refused in words: {:?}", other.map(|saved| text_of(&saved.bytes))),
    }
    let mut o = open_bytes(flat.bytes());
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(text_of(&saved.bytes).contains("<dc:title>Unread</dc:title>"));
}

/// The language of the drawing is a property too, and the cell that shows it is what `dc:language` gives back.
#[test]
fn the_language_of_a_flat_drawing_is_written_as_dc_language() {
    let mut o = open_bytes(three().bytes());
    Arc::make_mut(&mut o.doc.props).language = Some(Arc::from("pt-BR"));
    let cell = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("pt-BR"));
    Arc::make_mut(&mut o.doc.sheet).cells.insert(diacraft_doc::CellName::new("DocLangID"), cell);
    let saved = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(text_of(&saved.bytes).contains("<dc:language>pt-BR</dc:language>"));
    let back = open_bytes(saved.bytes.clone()).doc;
    assert_eq!(back.sheet.cell("DocLangID"), o.doc.sheet.cell("DocLangID"));
    second_save_is_no_edit(&o.doc, &saved);
}
