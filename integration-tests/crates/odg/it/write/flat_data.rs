//! A flat drawing's save and the data that only DiaCraft's document file and its entries carry in a package. The kinds that need no entry go into
//! DiaCraft's second element of the root, `document`, and the file opened again has them. The parts of other formats need one: the save leaves them out and says so, on each save while the drawing
//! holds them. The title and the properties have a place of their own (`flat_properties.rs`).

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, Key, NewDataSet};
use diacraft_doc::print_header_footer::HeaderFooterEdit;
use diacraft_doc::{CustomProp, DIACRAFT_URN, Document, Format, Issue, Kept, Part, PartRole, RawAttrs};
use diacraft_odg::{DataKind, Limits, OriginalPackage, ReadReport, SaveNote, WriteError, WriteOptions, Written, read, write_with};

use crate::package::flat_write::{generator, save, second_save_is_no_edit, text_of, three};
use crate::support::drawing::meta_with;
use crate::write::plan::write_core::{Open, drawing_of, move_by, num_of, open_bytes};

/// The kinds the file has a place for, but the data of a style sheet, whose change is refused.
const KEPT: [DataKind; 6] =
    [DataKind::ShapeDataSets, DataKind::LinkedData, DataKind::DiagramRules, DataKind::CustomProperties, DataKind::PageData, DataKind::DocumentData];

/// A thing that names a shape by its number, and how to make the drawing hold one.
type Naming = (&'static str, fn(&mut Document, u32, u32));

/// Gives the drawing data of `kind`, which no ODF markup says.
fn give(doc: &mut Document, kind: DataKind) {
    match kind {
        DataKind::ShapeDataSets => Arc::make_mut(&mut doc.shape_data_sets).version = Some(Arc::from("11.0")),
        DataKind::LinkedData => {
            let new = NewDataSet {
                name: "costs".to_owned(),
                source: None,
                columns: vec![Column::new("ID", "_VisDM_ID")],
                rows: vec![vec![Some(Box::from("1"))]],
                key: Key::RowOrder,
                time_refreshed: None,
            };
            Arc::make_mut(&mut doc.data_sets).add(new).expect("a data set");
        }
        DataKind::DiagramRules => Arc::make_mut(&mut doc.validation).properties_mut().show_ignored = Some(true),
        DataKind::CustomProperties => Arc::make_mut(&mut doc.props).custom.push(CustomProp {
            format: Format::Vsdx,
            name: Arc::from("Client"),
            value_type: Arc::from("vt:lpwstr"),
            value: Arc::from("Ann"),
            raw: RawAttrs::default(),
        }),
        DataKind::PageData => Arc::make_mut(doc.pages.get_mut(0).expect("a page")).part_name = Some(Arc::from("/pages/page1.xml")),
        DataKind::StyleData => Arc::make_mut(doc.styles.get_mut(0).expect("the root style")).raw.push("kept", "1"),
        DataKind::DocumentData => Arc::make_mut(&mut doc.props).hyperlink_base = Some(Arc::from("https://example.com/")),
        DataKind::KeptParts => doc.parts.push(Arc::new(Part {
            format: Format::Vsdx,
            name: Arc::from("/custom/item1.xml"),
            media_type: Arc::from("application/xml"),
            role: PartRole::CustomXml,
            manifest: RawAttrs::default(),
            rels: Arc::default(),
            bytes: Arc::from(b"<a/>".as_slice()),
        })),
    }
}

/// Whether two drawings hold the same of what the element keeps.
fn same_data(a: &Document, b: &Document) -> bool {
    let of = |doc: &Document| {
        let page = doc.pages.get(0).and_then(|page| page.part_name.clone());
        let props = (doc.props.custom.clone(), doc.props.hyperlink_base.clone());
        (Arc::clone(&doc.shape_data_sets), Arc::clone(&doc.data_sets), Arc::clone(&doc.validation), props, page, doc.print_header_footer())
    };
    of(a) == of(b)
}

fn print_a_header(doc: &mut Document, words: &str) {
    let mut edit = HeaderFooterEdit::default();
    edit.text[0][0] = Some(words.to_owned());
    assert!(doc.edit_print_header_footer(&edit));
}

fn reopened(bytes: &[u8]) -> (Document, ReadReport) {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the file does not open: {e}"))
}

fn lost(written: &Written) -> Vec<&SaveNote> {
    written.notes.iter().filter(|note| matches!(note, SaveNote::NotInAFlatFile(_))).collect()
}

fn saved(o: &Open, what: &str) -> Written {
    save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"))
}

/// The text without the line of DiaCraft's element that starts with `<name `.
fn without(text: &str, name: &str) -> String {
    let from = text.find(&format!(" <{name} ")).unwrap_or_else(|| panic!("no {name}: {text}"));
    let to = from + text[from..].find('\n').unwrap() + 1;
    format!("{}{}", &text[..from], &text[to..])
}

#[test]
fn each_kind_of_data_alone_is_in_the_file_and_the_next_save_is_no_edit() {
    for kind in KEPT {
        let mut o = open_bytes(three().bytes());
        give(&mut o.doc, kind);
        let first = saved(&o, kind.words());
        assert!(first.edited && lost(&first).is_empty(), "{}: {:?}", kind.words(), first.notes);
        let (back, report) = reopened(&first.bytes);
        assert!(same_data(&back, &o.doc), "{}", kind.words());
        assert_eq!((report.carry.kept, report.carry.left_out, report.carry.stale), (1, 0, 0), "{}", kind.words());
        second_save_is_no_edit(&o.doc, &first);
        let again = save(&back, &first.bytes, &report.index).unwrap_or_else(|e| panic!("{}: {e}", kind.words()));
        assert!(!again.edited && again.bytes == first.bytes, "{}: opened and saved with no edit", kind.words());
    }
}

/// A header, a shape data set, a data set and rules in one save. Without DiaCraft's two elements the file is what it was, so it is the valid OpenDocument that it was.
#[test]
fn a_header_sets_links_and_rules_are_kept_together_and_the_rest_of_the_file_is_as_it_was() {
    let mut o = open_bytes(three().bytes());
    print_a_header(&mut o.doc, "Sheet 1");
    for kind in [DataKind::ShapeDataSets, DataKind::LinkedData, DataKind::DiagramRules, DataKind::PageData] {
        give(&mut o.doc, kind);
    }
    assert!(o.doc.set_diacraft_child("snap", Some(&[("n", "1")])));
    let first = saved(&o, "all of them");
    assert!(first.notes.is_empty(), "nothing is left out: {:?}", first.notes);
    let (back, report) = reopened(&first.bytes);
    assert!(same_data(&back, &o.doc) && back.diacraft.is_some());
    assert_eq!(back.print_header_footer().text[0][0], "Sheet 1");
    assert_eq!(report.warned("extension_repeated"), 0, "the two elements are told apart");
    second_save_is_no_edit(&o.doc, &first);
    let text = text_of(&first.bytes);
    let data = &*o.doc.diacraft.as_ref().unwrap().name;
    let body_ends = text.find("</office:body>\n").unwrap() + "</office:body>\n".len();
    assert!(text[body_ends..].starts_with(&format!(" <{data} ")), "after the drawing's last child: {}", &text[body_ends..]);
    let (_, after_data) = text[body_ends..].split_once('\n').unwrap();
    assert!(after_data.starts_with(" <diacraft:document ") && after_data.ends_with("</diacraft:document>\n</office:document>\n"), "{after_data}");
    let plain = without(&without(&text, "diacraft:document"), data);
    let was = text_of(&three().bytes());
    assert_eq!(plain.replacen(generator(&plain), generator(&was), 1), was);
}

/// Each edit of the element is written in its place, and an element that has nothing left to hold is taken out.
#[test]
fn a_change_of_the_data_is_written_where_the_element_is_and_none_leaves_the_file_without_it() {
    let mut o = open_bytes(three().bytes());
    give(&mut o.doc, DataKind::LinkedData);
    let mut last = saved(&o, "a data set");
    for words in ["Sheet 1", "Sheet 2"] {
        print_a_header(&mut o.doc, words);
        last = save(&o.doc, &last.bytes, &last.index).unwrap_or_else(|e| panic!("{words}: {e}"));
        assert!(last.edited, "{words}");
        assert_eq!(text_of(&last.bytes).matches(" <diacraft:document ").count(), 1, "{words}");
        let (back, _) = reopened(&last.bytes);
        assert!(same_data(&back, &o.doc), "{words}");
    }
    let none = open_bytes(three().bytes()).doc;
    let bare = save(&none, &last.bytes, &last.index).unwrap_or_else(|e| panic!("nothing to hold: {e}"));
    let (text, was) = (text_of(&bare.bytes), text_of(&three().bytes()));
    assert_eq!(text.replacen(generator(&text), generator(&was), 1), was);
}

/// The document's item is stamped with the title and the properties. A title that changes in DiaCraft goes with a new stamp, and one that another program changed leaves the header out.
#[test]
fn a_new_title_keeps_the_header_and_another_programs_title_wins_over_it() {
    let mut o = open_bytes(three().bytes());
    print_a_header(&mut o.doc, "Sheet 1");
    let first = saved(&o, "a header");
    o.doc.title = Arc::from("Another title");
    let second = save(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("{e}"));
    let (back, report) = reopened(&second.bytes);
    assert_eq!((&*back.title, &*back.print_header_footer().text[0][0], report.carry.stale), ("Another title", "Sheet 1", 0));
    second_save_is_no_edit(&o.doc, &second);
    let edited = text_of(&second.bytes).replacen("<dc:title>Another title<", "<dc:title>Theirs<", 1);
    let (back, report) = reopened(edited.as_bytes());
    assert_eq!((&*back.title, &*back.print_header_footer().text[0][0], report.carry.stale), ("Theirs", "", 1));
}

/// The same for a package, whose document file holds the item.
#[test]
fn a_new_title_of_a_package_keeps_the_header_too() {
    let mut drawing = drawing_of(1);
    drawing.meta = Some(meta_with("Other/1.0", "<dc:title>Old</dc:title>"));
    let mut o = open_bytes(drawing.bytes());
    print_a_header(&mut o.doc, "Sheet 1");
    let first = saved(&o, "a header");
    o.doc.title = Arc::from("New");
    let second = save(&o.doc, &first.bytes, &first.index).unwrap_or_else(|e| panic!("{e}"));
    let (back, report) = reopened(&second.bytes);
    assert_eq!((&*back.title, &*back.print_header_footer().text[0][0], report.carry.stale), ("New", "Sheet 1", 0));
    second_save_is_no_edit(&o.doc, &second);
}

/// A shape is numbered by its place, and a link names its number: a save that moves the places gives the shape its number in the file.
#[test]
fn a_shape_that_a_data_link_or_an_issue_names_keeps_its_number_when_the_save_moves_its_place() {
    let named: [Naming; 2] = [
        ("a data link", |doc, page, shape| {
            give(doc, DataKind::LinkedData);
            let sets = Arc::make_mut(&mut doc.data_sets);
            let set = sets.iter().next().unwrap().id();
            sets.get_mut(set).unwrap().link(1, page, shape).unwrap();
        }),
        ("an issue", |doc, page, shape| {
            let issue = Issue { id: 1, ignored: false, page: Some(page), shape: Some(shape), rule_set: 1, rule: 1, kept: Kept::default() };
            Arc::make_mut(&mut doc.validation).issues.push(Arc::new(issue));
        }),
    ];
    for (what, name) in named {
        let mut o = open_bytes(three().bytes());
        let (page, last) = (o.doc.pages.get(0).unwrap().id, o.doc.pages.get(0).unwrap().shapes.get(2).unwrap().id);
        name(&mut o.doc, page, last);
        Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(0);
        let first = saved(&o, what);
        let (back, _) = reopened(&first.bytes);
        assert_eq!(back.pages.get(0).unwrap().shapes.get(1).map(|shape| (shape.id, shape.name_u.as_deref())), Some((last, Some("s3"))), "{what}");
        second_save_is_no_edit(&o.doc, &first);
    }
}

/// A flat drawing has no place for a group's number, so a link to a group whose number the file would read otherwise is refused, and never written to name another shape.
#[test]
fn a_link_to_a_group_is_kept_while_its_number_is_the_files_and_refused_when_it_would_move() {
    let square = |name: &str, x: u32| format!(r#"<draw:rect draw:name="{name}" svg:x="{x}cm" svg:y="2cm" svg:width="1cm" svg:height="1cm"/>"#);
    let group = format!(r#"<draw:g draw:name="G">{}{}</draw:g>"#, square("a", 1), square("b", 3));
    let mut flat = three();
    flat.body = flat.body.replacen("</draw:page>", &format!("{group}</draw:page>"), 1);
    let mut o = open_bytes(flat.bytes());
    let page = o.doc.pages.get(0).unwrap();
    let (page, group) = (page.id, page.shapes.get(3).unwrap().id);
    give(&mut o.doc, DataKind::LinkedData);
    let sets = Arc::make_mut(&mut o.doc.data_sets);
    let set = sets.iter().next().unwrap().id();
    sets.get_mut(set).unwrap().link(1, page, group).unwrap();
    let first = saved(&o, "a link to a group in its place");
    assert_eq!(reopened(&first.bytes).0.data_sets, o.doc.data_sets);
    Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.remove(0);
    let refused = save(&o.doc, &o.bytes, &o.index).map(|written| written.bytes.len()).expect_err("the group is another number in the file");
    assert!(refused.to_string().contains("a data link or an issue names a group of a flat drawing"), "{refused}");
}

/// A program that drops elements it does not know leaves a drawing that opens without the data and without a word of a fault.
#[test]
fn a_file_whose_elements_another_program_dropped_opens_without_the_data() {
    let mut o = open_bytes(three().bytes());
    for kind in KEPT {
        give(&mut o.doc, kind);
    }
    let first = saved(&o, "the kept kinds");
    let (back, report) = reopened(without(&text_of(&first.bytes), "diacraft:document").as_bytes());
    assert!(back.shape_data_sets.is_empty() && back.data_sets.is_unused() && back.validation.is_empty());
    assert_eq!((report.carry.items, &report.warnings), (0, &three().read().1.warnings));
}

/// A shape moves and the data changes in one save.
#[test]
fn an_edit_of_a_shape_and_one_of_the_data_go_in_one_save() {
    let mut o = open_bytes(three().bytes());
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    give(&mut o.doc, DataKind::ShapeDataSets);
    let first = saved(&o, "both");
    let (back, _) = reopened(&first.bytes);
    assert!(same_data(&back, &o.doc));
    let x = |doc: &Document| num_of(doc.pages.get(0).unwrap().shapes.get(0).unwrap(), "PinX");
    assert!((x(&back) - x(&o.doc)).abs() < 1e-6 && x(&back) > 0.0, "{} {}", x(&back), x(&o.doc));
    second_save_is_no_edit(&o.doc, &first);
}

/// The parts of another program's file need entries of a package: the file is as it was, and each save says so.
#[test]
fn the_parts_of_another_file_are_named_on_each_save_and_the_file_is_as_it_was() {
    let mut o = open_bytes(three().bytes());
    give(&mut o.doc, DataKind::KeptParts);
    let note = SaveNote::NotInAFlatFile(vec![DataKind::KeptParts]);
    let first = saved(&o, "a part");
    assert_eq!(lost(&first), [&note], "{:?}", first.notes);
    assert_eq!(first.bytes, o.bytes, "the file is its own bytes");
    let again = save(&o.doc, &first.bytes, &first.index).expect("the second save");
    assert_eq!(lost(&again), [&note], "said on each save while the drawing holds it");
    assert_eq!(note.to_string(), "the kept parts were not saved: a flat .fodg file has no place for them");
    // Beside data the file has a place for, which is written.
    give(&mut o.doc, DataKind::LinkedData);
    let both = saved(&o, "a part and a data set");
    assert_eq!(lost(&both), [&note], "{:?}", both.notes);
    let (back, _) = reopened(&both.bytes);
    assert!(back.data_sets == o.doc.data_sets && back.parts.is_empty());
}

/// An element of a version this build does not read is kept as it is: what the drawing would put there has no place, and the save says it.
#[test]
fn an_element_of_another_version_stays_and_the_save_says_what_it_could_not_write() {
    let theirs = format!(r#"<diacraft:document xmlns:diacraft="{DIACRAFT_URN}" version="99"><diacraft:later n="1"/></diacraft:document>"#);
    let mut flat = three();
    flat.tail.clone_from(&theirs);
    let mut o = open_bytes(flat.bytes());
    let clean = saved(&o, "unedited");
    assert!(!clean.edited && clean.bytes == o.bytes && clean.notes.is_empty());
    move_by(&mut o.doc, 0, 1, 1.0, 0.0);
    print_a_header(&mut o.doc, "Sheet 1");
    for kind in [DataKind::DiagramRules, DataKind::LinkedData, DataKind::ShapeDataSets] {
        give(&mut o.doc, kind);
    }
    let first = saved(&o, "with another version's element");
    let note = SaveNote::NotInAFlatFile(vec![DataKind::ShapeDataSets, DataKind::LinkedData, DataKind::DiagramRules, DataKind::DocumentData]);
    assert_eq!(lost(&first), [&note], "{:?}", first.notes);
    assert_eq!(
        note.to_string(),
        "the shape data sets, the linked data, the diagram rules and the document data were not saved: a flat .fodg file has no place for them"
    );
    let text = text_of(&first.bytes);
    assert!(text.contains(&theirs) && text.matches("diacraft:document ").count() == 1, "{text}");
}

/// A flat save compares a style sheet whole, with what it keeps of the other format, so its data is no loss to tell of: the save is refused.
#[test]
fn what_a_style_sheet_keeps_is_refused_by_name_and_not_left_out() {
    let mut o = open_bytes(three().bytes());
    give(&mut o.doc, DataKind::StyleData);
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert_eq!(words, "a change of the document's own fields (a style sheet)"),
        other => panic!("not refused in words: {:?}", other.map(|written| written.notes)),
    }
}

/// A flat drawing has no document file, so a change of its Snap & Glue settings is refused by name.
#[test]
fn a_change_of_the_snap_and_glue_settings_is_refused_by_name() {
    let mut o = open_bytes(three().bytes());
    let words = diacraft_doc::SnapWords { glue: Some(Arc::from("9")), ..o.doc.snap_words() };
    o.doc.set_snap_words(&words);
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert_eq!(words, "a change of the document's own fields (the Snap & Glue settings)"),
        other => panic!("not refused in words: {:?}", other.map(|written| written.notes)),
    }
}

/// A flat drawing whose Snap & Glue settings are the file's saves with no edit.
#[test]
fn the_snap_and_glue_settings_of_a_flat_drawing_unchanged_are_no_edit() {
    let o = open_bytes(three().bytes());
    let written = saved(&o, "unchanged");
    assert!(!written.edited && written.bytes == o.bytes);
}

/// When the Snap & Glue settings and the theme both change, the theme is named first.
#[test]
fn a_change_of_the_snap_and_glue_settings_beside_a_theme_names_the_theme() {
    let mut o = open_bytes(three().bytes());
    let words = diacraft_doc::SnapWords { glue: Some(Arc::from("9")), ..o.doc.snap_words() };
    o.doc.set_snap_words(&words);
    o.doc.themes.push(Arc::new(diacraft_doc::Theme {
        part: Arc::from("theme/theme1.xml"),
        bytes: Arc::from(b"<a:theme/>".to_vec()),
        ..diacraft_doc::Theme::default()
    }));
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert_eq!(words, "a change of the document's own fields (a theme)"),
        other => panic!("not refused in words: {:?}", other.map(|written| written.notes)),
    }
}

/// A custom property typed in DiaCraft is one of the other format: `office:meta` holds it by its name, its value and the nearest type, and the element with its own type.
#[test]
fn a_custom_property_comes_back_as_it_is_and_another_programs_change_of_it_wins() {
    let mut o = open_bytes(three().bytes());
    give(&mut o.doc, DataKind::CustomProperties);
    let first = saved(&o, "a custom property");
    let custom = |bytes: &[u8]| -> Vec<(String, String, String)> {
        let of = |c: &CustomProp| (c.name.to_string(), c.value.to_string(), c.value_type.to_string());
        reopened(bytes).0.props.custom.iter().map(of).collect()
    };
    let row = |value: &str, kind: &str| vec![("Client".to_owned(), value.to_owned(), kind.to_owned())];
    assert_eq!(custom(&first.bytes), row("Ann", "vt:lpwstr"));
    let edited = text_of(&first.bytes).replacen(">Ann</meta:user-defined>", ">Zoe</meta:user-defined>", 1);
    assert_eq!(custom(edited.as_bytes()), row("Zoe", "string"));
}

/// The save is held to its caps: data past the memory it may hold is refused in words, with nothing written.
#[test]
fn data_past_the_memory_of_a_save_is_refused_and_no_part_of_it_is_written() {
    let within = |o: &Open, max_write_memory: u64| {
        let options = WriteOptions { limits: Limits { max_write_memory, ..Limits::default() }, ..WriteOptions::default() };
        write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &options)
    };
    let mut o = open_bytes(three().bytes());
    let little = 16 << 20;
    print_a_header(&mut o.doc, "Sheet 1");
    assert!(within(&o, little).is_ok(), "a header alone");
    let new = NewDataSet {
        name: "costs".to_owned(),
        source: None,
        columns: vec![Column::new("ID", "_VisDM_ID")],
        rows: (0..16_000).map(|n| vec![Some(Box::from(format!("{n}").as_str()))]).collect(),
        key: Key::RowOrder,
        time_refreshed: None,
    };
    Arc::make_mut(&mut o.doc.data_sets).add(new).expect("a data set");
    assert!(within(&o, Limits::default().max_write_memory).is_ok());
    let refused = within(&o, little).map(|written| written.bytes.len()).expect_err("more than the save may hold");
    assert_eq!(refused.class(), "write_limit", "{refused}");
    assert!(refused.to_string().contains("bytes of memory a save holds"), "{refused}");
}

#[test]
fn a_flat_drawing_with_no_such_data_is_saved_with_no_note() {
    let o = open_bytes(three().bytes());
    let written = saved(&o, "unedited");
    assert!(lost(&written).is_empty(), "{:?}", written.notes);
}
