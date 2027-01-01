//! The file, its parts, its tables and its styles.

use diacraft_doc::{Document, FormulaSlot, RawElement, RawNode, RowKey};

use crate::support::{CORE, OLD, ROOT, document, formula, open, open_bytes, refused, shape, value, with_shapes};

/// An empty document of any edition is one blank page, and nothing is told.
#[test]
fn an_empty_document_of_every_edition_opens_with_one_blank_page() {
    let blank = Document::new_blank();
    for xml in [
        format!("<{ROOT} xmlns='{CORE}'/>"),
        format!("<{ROOT} xmlns='{OLD}'/>"),
        format!("<{ROOT} xmlns='{}'/>", CORE.replace("2003", "2007")),
        format!("<{ROOT} xmlns='{}'/>", CORE.replace("http:", "https:")),
        format!("<{ROOT}/>"),
        format!(
            "<?integrity app='x' key='y'?><{ROOT} xmlns='{CORE}' key='abc' start='1' buildnum='1' version='11.0' metric='1' DocLangID='1033' xml:space='preserve'/>"
        ),
    ] {
        let opened = open(&xml);
        assert_eq!(opened.doc.pages.len(), 1, "{xml}");
        assert_eq!(opened.page().sheet, blank.pages.get(0).unwrap().sheet, "the page a new drawing has");
        assert_eq!(&*opened.doc.title, "", "no name is made up");
        opened.counted(&[]);
    }
    let other = format!("<{ROOT} xmlns='urn:example:other'/>");
    assert!(refused(&other).contains("not a legacy XML drawing"), "{}", refused(&other));
    assert!(refused("<svg/>").contains("not a legacy XML drawing"));
}

/// Names are matched by their namespaces and never by their prefixes.
#[test]
fn a_prefix_is_nothing_and_a_namespace_is_everything() {
    let opened = open(&format!("<v:{ROOT} xmlns:v='{CORE}'><v:Pages><v:Page ID='0' NameU='P' Name='P'/></v:Pages></v:{ROOT}>"));
    assert_eq!((opened.doc.pages.len(), &*opened.page().name), (1, "P"));
    opened.counted(&[]);
    let opened = open(&document("<Pages xmlns='urn:example:other'><Page ID='0'/></Pages>"));
    assert_eq!((opened.doc.pages.len(), &*opened.page().name), (1, "Page-1"));
    opened.counted(&[("vdx_element_unknown", 1, &["Pages"])]);
    // The default namespace may change below the root, and back.
    let opened = open(&format!("<a:{ROOT} xmlns:a='{CORE}'><Pages xmlns='{CORE}'><Page ID='0' NameU='P'/></Pages></a:{ROOT}>"));
    assert_eq!(&*opened.page().name, "P");
    opened.counted(&[]);
}

/// A prefix nothing binds, and a namespace that is no address, refuse nothing.
#[test]
fn namespaces_out_of_order_make_an_element_foreign_and_refuse_no_file() {
    for declared in ["", " xmlns:xs='{11111111-2222-3333-4444-555555555555}'"] {
        let opened = open(&document(&format!(
            "<Pages><Page ID='0' NameU='P' Name='P' y:mark='1'/></Pages><xs:schema{declared}><xs:element name='a'/></xs:schema>"
        )));
        assert_eq!(&*opened.page().name, "P");
        assert!(opened.page().raw.is_empty(), "a foreign attribute is ignored");
        opened.counted(&[("vdx_element_unknown", 1, &["schema"])]);
    }
}

/// UTF-8 and UTF-16, by their marks or their first bytes, and the older encodings as the other formats read them.
#[test]
fn the_encodings_of_xml_open_and_a_declared_encoding_must_be_the_one_there_is() {
    let xml = document("<Pages><Page ID='0' NameU='\u{e9}'/></Pages>");
    let utf16 = |text: &str, little: bool| -> Vec<u8> {
        text.encode_utf16().flat_map(|unit| if little { unit.to_le_bytes() } else { unit.to_be_bytes() }).collect()
    };
    for bytes in [
        [&[0xFF, 0xFE][..], &utf16(&xml, true)].concat(),
        [&[0xFE, 0xFF][..], &utf16(&xml, false)].concat(),
        utf16(&xml, true),
        utf16(&xml, false),
        [&[0xEF, 0xBB, 0xBF][..], xml.as_bytes()].concat(),
    ] {
        let opened = open_bytes(&bytes).unwrap();
        assert_eq!(&*opened.page().name, "\u{e9}", "{:02x?}", &bytes[..4]);
    }
    // Read as Windows-1252: each byte of the two that are one letter in UTF-8 is a letter of its own.
    let windows = open_bytes(format!("<?xml version='1.0' encoding='windows-1252'?>{xml}").as_bytes()).unwrap();
    assert_eq!(&*windows.page().name, "\u{c3}\u{a9}");
    let other = refused(&format!("<?xml version='1.0' encoding='UTF-7'?>{xml}"));
    assert!(other.contains("UTF-7"), "{other}");
    let lying = [&[0xFF, 0xFE][..], &utf16(&format!("<?xml version='1.0' encoding='utf-8'?>{xml}"), true)].concat();
    assert!(open_bytes(&lying).is_err());
    assert!(open_bytes(&[xml.as_bytes(), &[0xFF]].concat()).is_err(), "bytes that are no UTF-8");
}

/// A document type is refused before anything is expanded, and a damaged file says where.
#[test]
fn a_document_type_and_a_damaged_file_are_refused_in_words_with_the_place() {
    for doctype in ["[<!ENTITY a 'x'>]", "SYSTEM 'v.dtd'"] {
        let words = refused(&format!("<!DOCTYPE {ROOT} {doctype}><{ROOT}/>"));
        assert!(words.contains("a DTD") && words.contains("refused") && words.contains("line 1, column 1"), "{words}");
    }
    let words = refused(&format!("<{ROOT}>\n<Pages>"));
    assert!(words.contains("not well-formed at line 2, column 8"), "{words}");
    let words = refused(&document("\n  <Pages>&other;</Pages>"));
    assert!(words.contains("refused") && words.contains("line 2, column 10"), "{words}");
}

/// The parts are read in any order, and the first of a kind.
#[test]
fn the_parts_come_in_any_order_and_a_second_one_is_counted() {
    let opened = open(&document(
        "<Pages><Page ID='0'/></Pages><Colors><ColorEntry IX='24' RGB='#102030'/></Colors><Colors><ColorEntry IX='24' RGB='#405060'/></Colors>",
    ));
    assert_eq!(opened.doc.pages.len(), 1);
    assert_eq!(opened.doc.color(24), diacraft_color::Rgba::from_hex("#102030"));
    opened.counted(&[("vdx_parts_repeated", 1, &["Colors"])]);
}

/// A page, a master or a style whose number is taken is counted with all it holds, and no number is made up for one that has it.
#[test]
fn a_repeated_number_leaves_out_the_later_one_and_a_missing_one_gets_a_free_one() {
    let opened = open(&document(
        "<Pages><Page ID='1' NameU='A'/><Page ID='1' NameU='B'><Shapes><Shape ID='1' Type='Nonsense'/></Shapes></Page><Page NameU='C'/></Pages>\
         <Masters><Master ID='2' NameU='M'/><Master ID='2' NameU='N'/></Masters>\
         <StyleSheets><StyleSheet ID='3' NameU='S'/><StyleSheet ID='3' NameU='T'/></StyleSheets>",
    ));
    let pages: Vec<(u32, &str)> = opened.doc.pages.iter().map(|page| (page.id, &*page.name)).collect();
    assert_eq!(pages, [(1, "A"), (2, "C")]);
    assert_eq!(opened.doc.masters.len(), 1);
    assert_eq!(opened.doc.styles.len(), 2);
    opened.counted(&[("vdx_parts_repeated", 3, &["StyleSheet", "Master", "Page"]), ("vdx_value_invalid", 1, &["ID="])]);
}

/// The colour table, the entries below 24 that differ from the palette, and the cell that counts from 1.
#[test]
fn the_colour_table_is_the_drawing_s_and_changes_the_cells_that_name_a_changed_entry() {
    let opened = open(&with_shapes(
        "<Colors><ColorEntry IX='24' RGB='#00FF00'/><ColorEntry IX='25' RGB='green'/></Colors>",
        "<Shape ID='1' Type='Shape'><Line><LineColor>24</LineColor></Line></Shape>",
    ));
    assert_eq!(value(opened.sheet().cell("LineColor")), Some("24"), "a number of the drawing's own table stays one");
    assert_eq!(opened.doc.color(24), diacraft_color::Rgba::from_hex("#00FF00"));
    assert_eq!(opened.doc.color(25), diacraft_color::Rgba::from_hex("#000000"));
    opened.counted(&[("vdx_value_invalid", 1, &["RGB=green"])]);

    let opened = open(&with_shapes(
        "<Colors><ColorEntry IX='2' RGB='#123456'/><ColorEntry IX='3' RGB='#00FF00'/></Colors>",
        "<Shape ID='1' Type='Shape'><Fill><FillForegnd F='1+1'>2</FillForegnd><FillBkgnd>3</FillBkgnd></Fill>\
         <TextBlock><TextBkgnd>3</TextBkgnd></TextBlock><Char IX='0'><Color>2</Color><Style>2</Style></Char></Shape>",
    ));
    let sheet = opened.sheet();
    assert_eq!(value(sheet.cell("FillForegnd")), Some("#123456"));
    assert_eq!(crate::support::formula(sheet.cell("FillForegnd")), Some("1+1"), "the formula is as written");
    assert_eq!(value(sheet.cell("FillBkgnd")), Some("3"), "an entry that is the palette's changes nothing");
    assert_eq!(value(sheet.cell("TextBkgnd")), Some("#123456"), "its number less one is the index");
    let run = crate::support::row(sheet, "Character", &RowKey::Ix(0));
    assert_eq!(value(run.cells.get("Color")), Some("#123456"));
    assert_eq!(value(run.cells.get("Style")), Some("2"), "no colour cell");
    opened.counted(&[]);
}

/// A font cell holds a number here and a name in the drawing.
#[test]
fn a_font_number_becomes_the_font_s_name() {
    let faces = "<FaceNames><FaceName ID='4' Name='Sans' UnicodeRanges='1 2' CharSets='3' Panos='4' Flags='5'/></FaceNames>";
    let entries = "<Fonts><FontEntry ID='4' Name='Sans'/></Fonts>";
    let both = format!("{faces}<Fonts><FontEntry ID='4' Name='Mono'/><FontEntry ID='6' Name='Text'/></Fonts>");
    for (tables, font, want, unknown) in [
        (faces, "4", Some("Sans"), false),
        (faces, "9", Some("0"), true),
        (faces, "0", Some("0"), false),
        (faces, "Serif", Some("Serif"), false),
        (entries, "4", Some("Sans"), false),
        (both.as_str(), "4", Some("Sans"), false),
        (both.as_str(), "6", Some("Text"), false),
    ] {
        let opened = open(&with_shapes(tables, &format!("<Shape ID='1' Type='Shape'><Char IX='0'><Font>{font}</Font></Char></Shape>")));
        let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
        assert_eq!(value(run.cells.get("Font")), want, "{font}");
        if unknown {
            opened.counted(&[("vdx_font_unknown", 1, &["9"])])
        } else {
            opened.counted(&[])
        }
        let [font] = opened.doc.fonts.as_slice() else { panic!("one font in the drawing's table") };
        assert_eq!(&*font.name_u, "Sans");
        assert_eq!(font.raw.get("ID"), None, "a number of this format only");
    }
}

/// A document of one shape that holds `inside`, with `tables` before the pages.
fn with_tables(tables: &str, inside: &str) -> crate::support::Opened {
    open(&with_shapes(tables, &format!("<Shape ID='1' Type='Shape'>{inside}</Shape>")))
}

/// A 0 is entry 0 of the tables in `Font`, and no font in the other three font cells, whatever the tables hold.
#[test]
fn a_zero_is_entry_0_in_font_and_no_font_in_the_other_font_cells() {
    let faces = "<FaceNames><FaceName ID='0' Name='Mono'/><FaceName ID='4' Name='Sans'/></FaceNames>";
    let entries = "<Fonts><FontEntry ID='0' Name='Mono'/></Fonts>";
    for tables in [faces, entries] {
        let opened = with_tables(
            tables,
            "<Char IX='0'><Font>0</Font><AsianFont>0</AsianFont><ComplexScriptFont>0</ComplexScriptFont></Char><Para IX='0'><BulletFont>0</BulletFont></Para>",
        );
        let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
        let bullet = crate::support::row(opened.sheet(), "Paragraph", &RowKey::Ix(0));
        assert_eq!(value(run.cells.get("Font")), Some("Mono"), "{tables}");
        assert_eq!(value(run.cells.get("AsianFont")), Some("0"), "{tables}");
        assert_eq!(value(run.cells.get("ComplexScriptFont")), Some("0"), "{tables}");
        assert_eq!(value(bullet.cells.get("BulletFont")), Some("0"), "{tables}");
        opened.counted(&[]);
    }
    // Any other number is looked up in all four.
    let opened = with_tables(
        faces,
        "<Char IX='0'><AsianFont>4</AsianFont><ComplexScriptFont>4</ComplexScriptFont></Char><Para IX='0'><BulletFont>4</BulletFont></Para>",
    );
    let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
    let bullet = crate::support::row(opened.sheet(), "Paragraph", &RowKey::Ix(0));
    assert_eq!(
        (value(run.cells.get("AsianFont")), value(run.cells.get("ComplexScriptFont")), value(bullet.cells.get("BulletFont"))),
        (Some("Sans"), Some("Sans"), Some("Sans"))
    );
    opened.counted(&[]);
}

/// A 0 that stays is the value 0 beside a theme's formula, and an entry 0 is the value of the cell that is looked up.
#[test]
fn a_zero_that_stays_is_a_value_beside_a_theme_formula() {
    let faces = "<FaceNames><FaceName ID='0' Name='Mono'/><FaceName ID='4' Name='Sans'/></FaceNames>";
    let opened = with_tables(
        faces,
        "<TextXForm><TxtWidth F='TEXTWIDTH(TheText)'>9</TxtWidth></TextXForm>\
         <Char IX='0'><Font F='THEME(\"LatinFont\")'>4</Font><AsianFont F='THEME(\"AsianFont\")'>0</AsianFont></Char><Text>abc</Text>",
    );
    let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
    assert_eq!((value(run.cells.get("AsianFont")), crate::support::formula(run.cells.get("AsianFont"))), (Some("0"), Some("THEME(\"AsianFont\")")));
    assert_eq!((value(run.cells.get("Font")), crate::support::formula(run.cells.get("Font"))), (Some("Sans"), Some("THEME(\"LatinFont\")")));
    opened.counted(&[]);
    let opened = with_tables(faces, "<Char IX='0'><Font F='THEME(\"LatinFont\")'>0</Font></Char>");
    let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
    assert_eq!((value(run.cells.get("Font")), crate::support::formula(run.cells.get("Font"))), (Some("Mono"), Some("THEME(\"LatinFont\")")));
    // A table with no entry 0 leaves the 0 as the value of `Font` too.
    let opened = with_tables("<FaceNames><FaceName ID='4' Name='Sans'/></FaceNames>", "<Char IX='0'><Font F='THEME(\"LatinFont\")'>0</Font></Char>");
    let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
    assert_eq!(value(run.cells.get("Font")), Some("0"));
    opened.counted(&[]);
}

/// A formula that is only a number is the number looked up, and goes where the look-up changes the value.
#[test]
fn a_formula_that_is_only_a_number_goes_where_the_look_up_changes_the_value() {
    let faces = "<FaceNames><FaceName ID='0' Name='Mono'/><FaceName ID='4' Name='Sans'/></FaceNames>";
    let opened = with_tables(
        faces,
        "<Char IX='0'><Font F='4'>4</Font><AsianFont F='4'>9</AsianFont></Char><Para IX='0'><BulletFont F='0'>0</BulletFont></Para>",
    );
    let run = crate::support::row(opened.sheet(), "Character", &RowKey::Ix(0));
    let bullet = crate::support::row(opened.sheet(), "Paragraph", &RowKey::Ix(0));
    assert_eq!((value(run.cells.get("Font")), formula(run.cells.get("Font"))), (Some("Sans"), None));
    assert_eq!(
        (value(run.cells.get("AsianFont")), formula(run.cells.get("AsianFont"))),
        (Some("Sans"), None),
        "the formula's number is the one looked up"
    );
    assert_eq!((value(bullet.cells.get("BulletFont")), formula(bullet.cells.get("BulletFont"))), (Some("0"), Some("0")), "nothing changes");
    opened.counted(&[]);

    let opened = with_tables(
        "<Colors><ColorEntry IX='2' RGB='#123456'/></Colors>",
        "<Fill><FillForegnd F='2'>2</FillForegnd><FillBkgnd F='3'>3</FillBkgnd></Fill><TextBlock><TextBkgnd F='3'>3</TextBkgnd></TextBlock>",
    );
    let sheet = opened.sheet();
    assert_eq!((value(sheet.cell("FillForegnd")), formula(sheet.cell("FillForegnd"))), (Some("#123456"), None));
    assert_eq!((value(sheet.cell("FillBkgnd")), formula(sheet.cell("FillBkgnd"))), (Some("3"), Some("3")));
    assert_eq!((value(sheet.cell("TextBkgnd")), formula(sheet.cell("TextBkgnd"))), (Some("#123456"), None), "its number less one is the index");
    opened.counted(&[]);
}

/// The words of `PropType` are read in any letter case.
#[test]
fn the_property_types_are_read_in_any_letter_case() {
    let opened = open(&document(
        "<DocumentProperties><CustomProps><CustomProp Name='n' PropType='Number'>5</CustomProp><CustomProp Name='s' PropType='String'>5</CustomProp>\
         <CustomProp Name='b' PropType='BOOLEAN'>1</CustomProp><CustomProp Name='x' PropType='Money'>5</CustomProp></CustomProps></DocumentProperties>",
    ));
    let custom: Vec<(&str, &str, &str)> = opened.doc.props.custom.iter().map(|prop| (&*prop.name, &*prop.value_type, &*prop.value)).collect();
    assert_eq!(custom, [("n", "vt:r8", "5"), ("s", "vt:lpwstr", "5"), ("b", "vt:bool", "true"), ("x", "vt:lpwstr", "5")]);
    opened.counted(&[("vdx_value_invalid", 1, &["PropType=Money"])]);
}

/// Style 0 is the drawing's own, and a link that names nothing or closes a circle is reset.
#[test]
fn style_0_is_the_drawing_s_and_a_wrong_link_goes_to_it() {
    let opened = open(&with_shapes(
        "<StyleSheets><StyleSheet ID='0' NameU='No Style'><Line><LineWeight>0.5</LineWeight></Line></StyleSheet>\
         <StyleSheet ID='3' NameU='A' LineStyle='4'/><StyleSheet ID='4' NameU='B' LineStyle='3' FillStyle='0'/></StyleSheets>",
        "<Shape ID='1' Type='Shape' LineStyle='x' TextStyle='3'/>",
    ));
    let blank = Document::new_blank();
    assert_eq!(opened.doc.style(0), blank.style(0));
    assert_eq!(opened.doc.style(3).unwrap().sheet.links.line, Some(4));
    let b = &opened.doc.style(4).unwrap().sheet.links;
    assert_eq!((b.line, b.fill, b.text), (Some(0), Some(0), None));
    let links = &opened.sheet().links;
    assert_eq!((links.line, links.fill, links.text), (Some(0), None, Some(3)));
    opened.counted(&[("vdx_style_link_invalid", 2, &["LineStyle=3", "LineStyle=x"])]);
    for wrong in ["-1", "4294967295", "9"] {
        let opened = open(&with_shapes("", &format!("<Shape ID='1' Type='Shape' FillStyle='{wrong}'/>")));
        assert_eq!(opened.sheet().links.fill, Some(0), "{wrong}");
        assert_eq!(opened.report.count("vdx_style_link_invalid"), 1, "{wrong}");
    }
}

/// The pages, their backgrounds, and the attributes the model keeps as written.
#[test]
fn the_pages_come_in_the_order_of_the_file_with_their_backgrounds() {
    let opened = open(&document(
        "<Pages><Page ID='0' NameU='A' ViewScale='0.5'><PageSheet FillStyle='0' UniqueID='{1}'><PageProps><PageWidth>8</PageWidth></PageProps></PageSheet></Page>\
         <Page ID='1' NameU='B' Background='1'/><Page ID='2' NameU='C' Name='Z' BackPage='1'/></Pages>",
    ));
    let pages: Vec<(&str, bool, Option<u32>)> = opened.doc.pages.iter().map(|page| (&*page.name, page.background, page.back_page)).collect();
    assert_eq!(pages, [("A", false, None), ("B", true, None), ("Z", false, Some(1))]);
    let page = opened.page();
    assert_eq!(page.raw.get("ViewScale"), Some("0.5"));
    assert_eq!(value(page.sheet.cell("PageWidth")), Some("8"));
    assert_eq!((page.sheet.links.fill, page.sheet.raw.get("UniqueID")), (Some(0), Some("{1}")));
    assert!(opened.doc.page(1).unwrap().sheet.cell("PageWidth").is_some(), "a page with no sheet has a new page's size");
    opened.counted(&[]);
}

/// A page sheet in another namespace is counted and the page keeps a new page's sheet.
#[test]
fn a_page_sheet_from_another_namespace_leaves_the_page_with_a_new_page_s_sheet() {
    let opened = open(&document("<Pages><Page ID='0'><f:PageSheet xmlns:f='urn:foreign'/></Page><Page ID='1'/></Pages>"));
    assert_eq!(opened.doc.pages.get(0).unwrap().sheet, opened.doc.pages.get(1).unwrap().sheet);
    opened.counted(&[("vdx_element_unknown", 1, &["PageSheet"])]);
}

/// The sides of the page of a drawing whose one page sheet holds `properties`, each the text of its value.
fn sides(properties: &str) -> (Option<String>, Option<String>) {
    let opened = open(&document(&format!("<Pages><Page ID='0'><PageSheet><PageProps>{properties}</PageProps></PageSheet></Page></Pages>")));
    opened.counted(&[]);
    let side = |name: &str| opened.page().sheet.cell(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    (side("PageWidth"), side("PageHeight"))
}

fn both(width: &str, height: &str) -> (Option<String>, Option<String>) {
    (Some(width.to_owned()), Some(height.to_owned()))
}

/// A page sheet that leaves out a side gets the side of a new drawing's page and keeps the other, and a side that is written is
/// kept as it is. A master's sheet gets nothing.
#[test]
fn a_page_sheet_that_leaves_out_a_side_gets_a_new_page_s_side() {
    assert_eq!(sides("<PageWidth>17</PageWidth>"), both("17", "8.5"));
    assert_eq!(sides("<PageHeight>3</PageHeight>"), both("11", "3"));
    assert_eq!(sides("<PageScale>1</PageScale>"), both("11", "8.5"));
    assert_eq!(sides("<PageWidth>0</PageWidth>"), both("0", "8.5"), "a written 0 is kept");
    assert_eq!(sides("<PageHeight>-2</PageHeight>"), both("11", "-2"), "a written negative side is kept");
    let opened = open(&document(
        "<Masters><Master ID='1'><PageSheet><PageProps><PageScale>1</PageScale></PageProps></PageSheet><Shapes><Shape ID='5'/></Shapes></Master></Masters>",
    ));
    let sheet = &opened.doc.master(1).unwrap().sheet;
    assert!(sheet.cell("PageScale").is_some() && sheet.cell("PageWidth").is_none() && sheet.cell("PageHeight").is_none());
}

/// A missing side is as large as the drawing's scale over the page's makes it. A scale that is no number above 0 counts as 1.
#[test]
fn a_missing_side_is_as_large_as_the_drawing_s_scale_makes_it() {
    let scales = |page: &str, drawing: &str| sides(&format!("<PageScale>{page}</PageScale><DrawingScale>{drawing}</DrawingScale>"));
    assert_eq!(scales("1", "48"), both("528", "408"));
    assert_eq!(scales("0.5", "1"), both("22", "17"));
    assert_eq!(sides("<DrawingScale>48</DrawingScale>"), both("528", "408"), "an absent scale is 1");
    assert_eq!(sides("<PageWidth>17</PageWidth><DrawingScale>48</DrawingScale>"), both("17", "408"), "the written side is not scaled");
    for unusable in ["0", "-2", "NaN", "1e400", "one"] {
        assert_eq!(scales(unusable, "48"), both("528", "408"), "{unusable}");
        assert_eq!(scales("0.5", unusable), both("22", "17"), "{unusable}");
    }
}

/// An element with no value and no formula of its own gives no side, so the side is put in; one with a formula is kept.
#[test]
fn a_side_with_no_value_and_no_formula_is_missing() {
    assert_eq!(sides("<PageWidth/><PageHeight/>"), both("11", "8.5"));
    assert_eq!(sides("<PageWidth Unit='MM'/><PageHeight>  </PageHeight>"), both("11", "8.5"));
    assert_eq!(sides("<PageWidth F='No Formula'/><PageHeight F='Inh'/>"), both("11", "8.5"));
    assert_eq!(sides("<PageWidth/><PageScale>1</PageScale><DrawingScale>48</DrawingScale>"), both("528", "408"));
    let opened =
        open(&document("<Pages><Page ID='0'><PageSheet><PageProps><PageWidth F='4*3'/><PageHeight/></PageProps></PageSheet></Page></Pages>"));
    let sheet = &opened.page().sheet;
    assert_eq!(formula(sheet.cell("PageWidth")), Some("4*3"));
    assert_eq!(value(sheet.cell("PageHeight")), Some("8.5"));
    assert_eq!(sheet.cell("PageHeight").unwrap().unit.as_deref(), Some("IN"));
    opened.counted(&[]);
}

/// The preview and the window's path are dropped unread, and the macros are counted.
#[test]
fn macros_are_counted_and_a_path_is_never_kept() {
    let opened = open(&document(
        "<DocumentProperties><PreviewPicture Size='4'>AAAAAA==</PreviewPicture></DocumentProperties><VBProjectData>AAAA</VBProjectData>\
         <Windows><Window ID='0' WindowType='Drawing' Document='C:\\x\\y.vdx'><ShowGrid>0</ShowGrid></Window></Windows>",
    ));
    opened.counted(&[("vdx_macros_left_out", 1, &[])]);
    assert_eq!(opened.doc.window_flags().unwrap().grid, Some(false));
    assert!(!format!("{:?}", opened.doc).contains("y.vdx"));
}

/// The window settings are kept with plain names and no namespace of the file's own, however the file wrote them, so that a writer puts them in its own.
#[test]
fn the_kept_window_settings_take_no_prefix_and_no_namespace_from_the_file() {
    let window = "ID='0' WindowType='Drawing'";
    let prefixed = format!("<v:{ROOT} xmlns:v='{CORE}'><v:Windows><v:Window {window}><v:ShowGrid>0</v:ShowGrid></v:Window></v:Windows></v:{ROOT}>");
    let declaring = document(&format!("<Windows xmlns='{CORE}'><Window xmlns='{CORE}' {window}><ShowGrid>0</ShowGrid></Window></Windows>"));
    for xml in [prefixed, declaring] {
        let opened = open(&xml);
        assert_plain(opened.doc.vsdx.as_ref().and_then(|held| held.windows.as_deref()).expect("a kept windows part"));
        assert_eq!(opened.doc.window_flags().unwrap().grid, Some(false), "{xml}");
    }
}

/// No element from `el` down has a prefix in its name, and no attribute has one or declares a namespace.
fn assert_plain(el: &RawElement) {
    assert!(!el.name.contains(':'), "{}", el.name);
    assert!(el.attrs.iter().all(|(name, _)| !name.starts_with("xmlns") && !name.contains(':')), "{el:?}");
    for child in &el.children {
        if let RawNode::Element(inner) = child {
            assert_plain(inner);
        }
    }
}

/// What a new drawing has no place for is named.
#[test]
fn a_part_the_drawing_has_no_place_for_is_named() {
    let opened = open(&document(
        "<PrintSetup><PaperSize>1</PaperSize></PrintSetup><EventList><EventItem ID='1'/></EventList><EmailRoutingData>*</EmailRoutingData>\
         <SolutionXML Name='a'/><SolutionXML Name='b'/><DataRecordsets/><v14:Validation/><Nonsense/>\
         <DocumentSettings TopPage='7'><AttachedToolbars>*</AttachedToolbars><GlueSettings>9</GlueSettings></DocumentSettings>",
    ));
    opened.counted(&[
        ("vdx_element_unknown", 1, &["Nonsense"]),
        ("vdx_part_left_out", 8, &["PrintSetup", "EventList", "EmailRoutingData", "SolutionXML", "DataRecordSets"]),
    ]);
}

/// The properties, and the times that say what they say.
#[test]
fn the_properties_are_the_drawing_s() {
    let about = |times: &str| {
        open(&document(&format!(
            "<DocumentProperties><Title>T</Title><Subject>S</Subject><Creator>C</Creator><Manager>M</Manager><Company>O</Company><Category>G</Category>\
             <Keywords>K</Keywords><Desc>D</Desc><HyperlinkBase href='http://example.org/'/><Template>C:\\t.vst</Template>{times}\
             <CustomProps><CustomProp Name='n' PropType='number'>5</CustomProp><CustomProp Name='b' PropType='boolean'>1</CustomProp></CustomProps>\
             </DocumentProperties>"
        )))
    };
    let opened = about(
        "<TimeCreated>2003-01-02T03:04:05</TimeCreated><TimeSaved>2004-01-02T03:04:05</TimeSaved><TimePrinted>2003-01-02T03:04:05</TimePrinted>",
    );
    let (doc, props) = (&opened.doc, &opened.doc.props);
    assert_eq!(&*doc.title, "T");
    let texts =
        [&props.subject, &props.creator, &props.manager, &props.company, &props.category, &props.keywords, &props.description, &props.hyperlink_base];
    let texts: Vec<&str> = texts.into_iter().map(|text| text.as_deref().unwrap()).collect();
    assert_eq!(texts, ["S", "C", "M", "O", "G", "K", "D", "http://example.org/"]);
    assert_eq!((props.created.as_deref(), props.modified.as_deref()), (Some("2003-01-02T03:04:05"), Some("2004-01-02T03:04:05")));
    assert_eq!(props.last_printed, None, "never printed");
    let custom: Vec<(&str, &str, &str)> = props.custom.iter().map(|prop| (&*prop.name, &*prop.value_type, &*prop.value)).collect();
    assert_eq!(custom, [("n", "vt:r8", "5"), ("b", "vt:bool", "true")]);
    opened.counted(&[]);
    let opened = about("<TimeCreated>2003-01-02T03:04:05</TimeCreated><TimePrinted>2005-01-02T03:04:05</TimePrinted>");
    assert_eq!(opened.doc.props.last_printed.as_deref(), Some("2005-01-02T03:04:05"));
}

/// The control characters of the old format are read in the document's properties.
#[test]
fn control_characters_of_the_old_format_are_read_in_the_document_properties() {
    let opened = open(&document(
        "<DocumentProperties><Title>a&#xE00A;b</Title><Desc>c&#xE00D;d</Desc>\
         <CustomProps><CustomProp Name='n'>e&#xE009;f</CustomProp></CustomProps></DocumentProperties>",
    ));
    assert_eq!(&*opened.doc.title, "a\nb");
    assert_eq!(opened.doc.props.description.as_deref(), Some("c\rd"));
    assert_eq!(opened.doc.props.custom.first().map(|prop| &*prop.value), Some("e\tf"));
    opened.counted(&[]);
}

/// The settings and the header and footer stand in the drawing as its own format writes them.
#[test]
fn the_settings_and_the_header_are_kept_as_the_model_keeps_them() {
    let opened = open(&document(
        "<DocumentSettings TopPage='0' DefaultLineStyle='9' DefaultTextStyle='0'><GlueSettings>9</GlueSettings><SnapAngles><SnapAngle>0.5</SnapAngle><SnapAngle>1</SnapAngle></SnapAngles>\
         </DocumentSettings><HeaderFooter><HeaderLeft>&amp;p</HeaderLeft><HeaderMargin Unit='MM'>0.5</HeaderMargin></HeaderFooter><Pages><Page ID='0'/></Pages>",
    ));
    let held = format!("{:?}", opened.doc.passthrough);
    for part in ["DocumentSettings", "TopPage", "DefaultTextStyle", "GlueSettings", "SnapAngle", "HeaderFooter", "HeaderLeft", "&p", "MM"] {
        assert!(held.contains(part), "{part}: {held}");
    }
    assert!(!held.contains("DefaultLineStyle"), "it names a style the drawing does not have");
    opened.counted(&[]);
}

/// The document's own sheet.
#[test]
fn the_document_sheet_is_the_drawing_s() {
    let opened = open(&document(
        "<DocumentSheet NameU='TheDoc' LineStyle='0'><DocProps><OutputFormat>1</OutputFormat></DocProps><User NameU='u'><Value>2</Value></User></DocumentSheet>",
    ));
    assert_eq!(value(opened.doc.sheet.cell("OutputFormat")), Some("1"));
    assert_eq!(opened.doc.sheet.raw.get("NameU"), Some("TheDoc"));
    assert_eq!(value(crate::support::row(&opened.doc.sheet, "User", &RowKey::name("u")).cells.get("Value")), Some("2"));
    opened.counted(&[]);
}

/// The value, the formula, the unit and the error of a cell.
#[test]
fn a_cell_keeps_its_value_in_internal_units_with_its_formula_unit_and_error() {
    let opened = shape(
        "<XForm><PinX F='Width*0.5' Unit='MM'>0.5</PinX><Width>1</Width><Height F='Inh'>2</Height><Angle Unit='DEG'>0.5235987755982988</Angle></XForm>\
         <User NameU='u1'><Value F='1/0' Err='#DIV/0!'>3</Value><Prompt V='null'/></User>",
    );
    let sheet = opened.sheet();
    let pin = sheet.cell("PinX").unwrap();
    assert_eq!((value(Some(pin)), crate::support::formula(Some(pin)), pin.unit.as_deref()), (Some("0.5"), Some("Width*0.5"), Some("MM")));
    let width = sheet.cell("Width").unwrap();
    assert_eq!((value(Some(width)), &width.formula, width.unit.as_deref()), (Some("1"), &FormulaSlot::Absent, None));
    let height = sheet.cell("Height").unwrap();
    assert_eq!((value(Some(height)), &height.formula), (Some("2"), &FormulaSlot::Inherit));
    let angle = sheet.cell("Angle").unwrap();
    assert_eq!((value(Some(angle)), angle.unit.as_deref()), (Some("0.5235987755982988"), Some("DEG")));
    let user = crate::support::row(sheet, "User", &RowKey::name("u1"));
    let held = user.cells.get("Value").unwrap();
    assert_eq!((value(Some(held)), crate::support::formula(Some(held)), held.error.as_deref()), (Some("3"), Some("1/0"), Some("#DIV/0!")));
    assert_eq!(value(user.cells.get("Prompt")), None);
    opened.counted(&[]);
}
