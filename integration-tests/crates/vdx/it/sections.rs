//! The sections of a sheet, their rows and the extensions beside them.

use diacraft_doc::{RowKey, SectionKey};

use crate::support::{V14_EARLY, document, formula, open, row, shape, shapes, value};

/// White space is a string's and no number's, and an empty element is the empty string in a string cell.
#[test]
fn white_space_and_empty_values_are_read_by_the_kind_of_the_cell() {
    let opened = shape(
        "<Scratch IX='0'><X> 3 </X><A Unit='STR'> a </A></Scratch><User NameU='u2'><Value/><Prompt F='No Formula'/></User>\
         <User NameU='u3'><Prompt> 3 </Prompt></User><User NameU='u4'><Prompt V='null'/></User>",
    );
    let sheet = opened.sheet();
    let scratch = row(sheet, "Scratch", &RowKey::Ix(0));
    assert_eq!((value(scratch.cells.get("X")), value(scratch.cells.get("A"))), (Some("3"), Some(" a ")));
    let user = |name: &str| row(sheet, "User", &RowKey::name(name));
    assert_eq!((value(user("u2").cells.get("Value")), value(user("u2").cells.get("Prompt"))), (None, Some("")));
    assert_eq!(value(user("u3").cells.get("Prompt")), Some(" 3 "));
    assert_eq!(value(user("u4").cells.get("Prompt")), None);
    opened.counted(&[]);
}

/// The control characters of the old format are read in string cells.
#[test]
fn control_characters_of_the_old_format_are_read_in_string_cells() {
    let opened = shape(
        "<Prop NameU='a'><Value Unit='STR'>a&#xE00A;b</Value></Prop>\
         <Prop NameU='b'><Value Unit='STR'>&#xE000;</Value></Prop>\
         <Misc><Comment>x&#xE009;y</Comment></Misc>",
    );
    let sheet = opened.sheet();
    let prop = |name: &str| row(sheet, "Property", &RowKey::name(name));
    assert_eq!(value(prop("a").cells.get("Value")), Some("a\nb"));
    assert_eq!(value(prop("b").cells.get("Value")), Some(""));
    assert_eq!(value(sheet.cell("Comment")), Some("x\ty"));
    opened.counted(&[]);
}

/// A cell whose whole text is U+E000 alone holds the empty text, and a `Prop` row's `Value` with no unit takes the `STR` unit so that a formula reads it as text.
#[test]
fn a_property_value_of_a_lone_empty_control_character_is_the_empty_text() {
    let opened = shape(
        "<Prop NameU='p'><Value>&#xE000;</Value></Prop>\
         <Prop NameU='n'><Value Unit='NUM'>&#xE000;</Value></Prop>",
    );
    let sheet = opened.sheet();
    let prop = |name: &str| row(sheet, "Property", &RowKey::name(name));
    let held = prop("p").cells.get("Value").expect("the cell is there");
    assert_eq!((value(Some(held)), held.unit.as_deref()), (Some(""), Some("STR")));
    let stated = prop("n").cells.get("Value").expect("the cell is there");
    assert_eq!((value(Some(stated)), stated.unit.as_deref()), (Some(""), Some("NUM")));
    opened.counted(&[]);
}

/// The earlier spelling of the 2010 edition's extension namespace is that extension.
#[test]
fn the_early_spelling_of_the_2010_extension_is_read_as_it() {
    let opened = shape(&format!("<e:Layout xmlns:e='{V14_EARLY}'><e:DisplayLevel>25000</e:DisplayLevel></e:Layout>"));
    assert_eq!(value(opened.sheet().cell("DisplayLevel")), Some("25000"));
    opened.counted(&[]);
}

/// An extension's cell gives its formula to the core cell of the same value, and is a cell of its own where there is none.
#[test]
fn an_extension_s_cell_counts_where_it_says_what_the_core_cell_says() {
    let opened = shape(
        "<Line><LineColor>2</LineColor><LineWeight>0.01</LineWeight></Line>\
         <vx:Line><vx:LineColor F='Width*0+2'>2</vx:LineColor><vx:LineWeight F='Width*0.01'>0.02</vx:LineWeight></vx:Line>\
         <v14:Layout><v14:DisplayLevel>25000</v14:DisplayLevel></v14:Layout>",
    );
    let sheet = opened.sheet();
    assert_eq!((value(sheet.cell("LineColor")), formula(sheet.cell("LineColor"))), (Some("2"), Some("Width*0+2")));
    assert_eq!((value(sheet.cell("LineWeight")), formula(sheet.cell("LineWeight"))), (Some("0.01"), None));
    assert_eq!(value(sheet.cell("DisplayLevel")), Some("25000"));
    opened.counted(&[]);
}

/// The order of the two does not matter, and an extension's row adds to the core row of the same key.
#[test]
fn an_extension_s_row_is_the_core_row_of_the_same_key() {
    let opened = shape(
        "<v14:Geom IX='0'><v14:NoQuickDrag>1</v14:NoQuickDrag><v14:LineTo IX='2'><v14:X F='Width'>1</v14:X></v14:LineTo></v14:Geom>\
         <Geom IX='0'><NoFill>0</NoFill><MoveTo IX='1'><X>0</X></MoveTo><LineTo IX='2'><X>1</X></LineTo></Geom>\
         <vx:Char IX='0'><vx:Color F='THEMEVAL()'>3</vx:Color></vx:Char><Char IX='0'><Color>3</Color></Char>\
         <vx:Nonsense><vx:A>1</vx:A></vx:Nonsense><vx:Fill/>",
    );
    let sheet = opened.sheet();
    assert_eq!(sheet.sections.len(), 2);
    let geometry = sheet.section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert_eq!((value(geometry.cells.get("NoFill")), value(geometry.cells.get("NoQuickDrag"))), (Some("0"), Some("1")));
    assert_eq!(geometry.rows.len(), 2);
    assert_eq!(formula(geometry.row(&RowKey::Ix(2)).unwrap().cells.get("X")), Some("Width"));
    assert_eq!(formula(row(sheet, "Character", &RowKey::Ix(0)).cells.get("Color")), Some("THEMEVAL()"));
    opened.counted(&[("vdx_element_unknown", 2, &["Nonsense", "Fill"])]);
}

/// Another program's element, and one the format has no place for, are counted with all they hold.
#[test]
fn unknown_elements_are_counted_and_left_out() {
    let opened = shapes(
        "<Shape ID='1' Type='Shape' xmlns:x='urn:example:x'><x:Property>q</x:Property></Shape>\
         <Shape ID='2' Type='Shape'><Cell N='PinX' V='1'/></Shape>",
    );
    assert_eq!(opened.page().shapes.len(), 2);
    assert!(opened.top(2).sheet.cell("PinX").is_none());
    opened.counted(&[("vdx_element_unknown", 2, &["Property", "Cell"])]);
}

/// A row keeps the index it has, none is made up, and a second one of a key is left out.
#[test]
fn rows_keep_their_indices_and_no_row_fills_a_gap() {
    let opened = shape("<Scratch IX='3'><X>3</X></Scratch><Scratch><X>4</X></Scratch><Scratch IX='1'><X>1</X></Scratch>");
    let section = opened.sheet().section(&SectionKey::new("Scratch", None)).unwrap();
    let rows: Vec<(Option<u32>, Option<&str>)> = section.rows.iter().map(|row| (row.ix, value(row.cells.get("X")))).collect();
    assert_eq!(rows, [(Some(3), Some("3")), (Some(1), Some("4"))]);
    opened.counted(&[("vdx_row_repeated", 1, &["Scratch"])]);
}

/// A named row, its local name, and the name a number gives.
#[test]
fn a_named_row_has_its_universal_name_or_one_made_of_its_number() {
    let opened = shape("<Prop NameU='Cost' Name='Kosten'><Value Unit='NUM'>5</Value></Prop><Prop ID='7'><Value>1</Value></Prop>");
    let cost = row(opened.sheet(), "Property", &RowKey::name("Cost"));
    assert_eq!((cost.local_name.as_deref(), value(cost.cells.get("Value"))), (Some("Kosten"), Some("5")));
    assert_eq!(value(row(opened.sheet(), "Property", &RowKey::name("Row_7")).cells.get("Value")), Some("1"));
    opened.counted(&[]);
}

/// A deleted section holds nothing, whatever stands in it.
#[test]
fn a_deleted_section_or_row_is_a_mark_with_nothing_in_it() {
    let opened = shape(
        "<Geom IX='0' Del='1'><LineTo IX='2'><X>9</X></LineTo></Geom><Geom IX='1'><LineTo IX='2' Del='1'><X>9</X></LineTo></Geom>\
         <User NameU='u' Del='1'><Value>9</Value></User>",
    );
    let sheet = opened.sheet();
    let geometry = |ix: u32| sheet.section(&SectionKey::new("Geometry", Some(ix))).unwrap();
    assert!(geometry(0).del && geometry(0).rows.is_empty());
    let line = geometry(1).row(&RowKey::Ix(2)).unwrap();
    assert!(!geometry(1).del && line.del && line.cells.is_empty());
    let user = row(sheet, "User", &RowKey::name("u"));
    assert!(user.del && user.cells.is_empty());
    opened.counted(&[]);
}

/// The sections of one row give the sheet's own cells, and a cell the index does not list is named.
#[test]
fn single_row_sections_give_cells_by_their_names_and_unlisted_ones_are_named() {
    let opened = shape(
        "<Help><HelpTopic>t</HelpTopic></Help><Fill><ShdwBkgnd>1</ShdwBkgnd></Fill>\
         <Char IX='0'><Highlight>0</Highlight><RTLText>0</RTLText><Size Unit='PT'>0.1666666666666667</Size></Char>",
    );
    let sheet = opened.sheet();
    assert_eq!((value(sheet.cell("HelpTopic")), value(sheet.cell("ShdwBkgnd"))), (Some("t"), Some("1")));
    let size = row(sheet, "Character", &RowKey::Ix(0)).cells.get("Size").unwrap();
    assert_eq!((value(Some(size)), size.unit.as_deref()), (Some("0.1666666666666667"), Some("PT")));
    opened.counted(&[]);
    // A legacy cell of a `Char` row that holds anything but 0 or nothing is told, whatever its formula says.
    let opened = shape(
        "<Char IX='0'><RTLText>1</RTLText><Highlight F='Width'>0</Highlight><UseVertical F='1'>0</UseVertical><Locale>  </Locale><LocalizeFont>2</LocalizeFont></Char>",
    );
    opened.counted(&[("vdx_cell_left_out", 2, &["RTLText", "LocalizeFont"])]);
    // A cell stands in its own section: in another it is none of it. The second of a name is not read.
    let opened = shape("<Fill><PinX>1</PinX></Fill><XForm><PinY>1</PinY><PinY>2</PinY></XForm>");
    assert!(opened.sheet().cell("PinX").is_none());
    assert_eq!(value(opened.sheet().cell("PinY")), Some("1"));
    opened.counted(&[("vdx_cell_left_out", 2, &["PinX", "PinY"])]);
}

/// Every element of the table gives its cells.
#[test]
fn every_single_row_section_reaches_the_sheet() {
    let sections = [
        ("XForm", "Angle"),
        ("XForm1D", "BeginX"),
        ("Align", "AlignTop"),
        ("Line", "LineCap"),
        ("Fill", "FillPattern"),
        ("TextBlock", "VerticalAlign"),
        ("TextXForm", "TxtAngle"),
        ("Event", "EventDblClick"),
        ("Protection", "LockWidth"),
        ("LayerMem", "LayerMember"),
        ("StyleProp", "EnableLineProps"),
        ("Misc", "ObjType"),
        ("Misc", "GlueType"),
        ("Help", "Copyright"),
        ("Group", "SelectMode"),
        ("Layout", "ShapeSplit"),
        ("Foreign", "ImgWidth"),
        ("Image", "Gamma"),
        ("PageProps", "PageScale"),
        ("RulerGrid", "XGridSpacing"),
        ("PrintProps", "PaperKind"),
        ("PageLayout", "RouteStyle"),
        ("DocProps", "AddMarkup"),
    ];
    let body: String = sections.iter().map(|(element, cell)| format!("<{element}><{cell}>1</{cell}></{element}>")).collect();
    let opened = shape(&body);
    for (element, cell) in sections {
        assert_eq!(value(opened.sheet().cell(cell)), Some("1"), "{element} {cell}");
    }
    opened.counted(&[]);
}

/// Connection points by index and by name, and the row that names its cells by letters.
#[test]
fn connection_points_are_keyed_by_index_or_name_and_letters_are_the_model_s_names() {
    let opened = shape(
        "<Connection IX='0'><X>0</X><Y>0.5</Y><DirX>-1</DirX></Connection><Connection NameU='top'><X>0.5</X><Y>1</Y></Connection>\
         <ConnectionABCD IX='1'><X>1</X><Y>0</Y><A>1</A><D>0</D></ConnectionABCD>",
    );
    let point = |key: RowKey| row(opened.sheet(), "Connection", &key);
    assert_eq!(value(point(RowKey::Ix(0)).cells.get("DirX")), Some("-1"));
    assert_eq!(value(point(RowKey::name("top")).cells.get("Y")), Some("1"));
    let lettered = point(RowKey::Ix(1));
    assert_eq!((value(lettered.cells.get("DirX")), value(lettered.cells.get("AutoGen"))), (Some("1"), Some("0")));
    opened.counted(&[]);
}

/// The sections of rows, each under the model's name for it.
#[test]
fn every_section_of_rows_has_the_model_s_name() {
    for (element, section, cell, key) in [
        ("Para", "Paragraph", "HorzAlign", RowKey::Ix(0)),
        ("Field", "Field", "Format", RowKey::Ix(0)),
        ("Control", "Control", "XCon", RowKey::name("r")),
        ("Act", "Actions", "Menu", RowKey::name("r")),
        ("Layer", "Layer", "Visible", RowKey::Ix(0)),
        ("Hyperlink", "Hyperlink", "Address", RowKey::name("r")),
        ("Reviewer", "Reviewer", "Initials", RowKey::Ix(0)),
        ("SmartTagDef", "ActionTag", "TagName", RowKey::name("r")),
    ] {
        let opened = shape(&format!("<{element} NameU='r' IX='0'><{cell}>1</{cell}></{element}>"));
        assert_eq!(value(row(opened.sheet(), section, &key).cells.get(cell)), Some("1"), "{element}");
        opened.counted(&[]);
    }
    let opened = shape("<Annotation IX='0'><X>1</X></Annotation><Annotation IX='1'><X>1</X></Annotation>");
    assert!(opened.sheet().sections.is_empty());
    opened.counted(&[("vdx_section_left_out", 2, &["Annotation"])]);
}

/// A geometry's own cells, its rows with their types, and the most a shape has.
#[test]
fn geometry_keeps_its_cells_its_rows_and_its_types() {
    let opened = shape(
        "<Geom IX='0'><NoFill>1</NoFill><MoveTo IX='1'><X>0</X><Y>0</Y></MoveTo><LineTo IX='2'><X F='Width*1'>1</X><Y>0</Y></LineTo><RelLineTo IX='3'/></Geom>",
    );
    let geometry = opened.sheet().section(&SectionKey::new("Geometry", Some(0))).unwrap();
    assert_eq!(value(geometry.cells.get("NoFill")), Some("1"));
    let rows: Vec<(Option<u32>, Option<&str>)> = geometry.rows.iter().map(|row| (row.ix, row.row_type.as_deref())).collect();
    assert_eq!(rows, [(Some(1), Some("MoveTo")), (Some(2), Some("LineTo"))]);
    assert_eq!(formula(geometry.rows[1].cells.get("X")), Some("Width*1"));
    opened.counted(&[("vdx_cell_left_out", 1, &["RelLineTo"])]);

    let many: String = (0..231).map(|ix| format!("<Geom IX='{ix}'/>")).collect();
    let opened = shape(&many);
    assert_eq!(opened.sheet().sections.len(), 230);
    opened.counted(&[("vdx_section_left_out", 1, &["Geom"])]);
    // With no index a section and a row take the next one.
    let opened = shape("<Geom><MoveTo/><LineTo/></Geom><Geom><MoveTo/></Geom>");
    let second = opened.sheet().section(&SectionKey::new("Geometry", Some(1))).unwrap();
    assert_eq!(second.rows[0].ix, Some(1));
}

/// Tab stops are cells numbered by the stop.
#[test]
fn tab_stops_are_the_numbered_cells_of_their_row() {
    let opened = shape(
        "<Tabs IX='0'><Tab IX='0'><Position>0.5</Position><Alignment>0</Alignment></Tab><Tab IX='1'><Position>1</Position><Leader>2</Leader></Tab></Tabs>",
    );
    let tabs = row(opened.sheet(), "Tabs", &RowKey::Ix(0));
    let cells: Vec<Option<&str>> = ["Position0", "Alignment0", "Position1"].into_iter().map(|name| value(tabs.cells.get(name))).collect();
    assert_eq!(cells, [Some("0.5"), Some("0"), Some("1")]);
    opened.counted(&[("vdx_cell_left_out", 1, &["Leader"])]);
}

/// An add-on's XML in a cell is counted, and the cell read without it.
#[test]
fn an_add_on_s_xml_in_a_cell_is_counted_and_the_cell_is_read() {
    let opened =
        shape("<User NameU='u'><Value Unit='STR'>a<SolutionXML Name='s'><q xmlns='urn:q'/></SolutionXML></Value><Prompt><Other/></Prompt></User>");
    let user = row(opened.sheet(), "User", &RowKey::name("u"));
    assert_eq!(value(user.cells.get("Value")), Some("a"));
    assert!(user.cells.get("Prompt").is_none(), "an element that holds an element is no cell");
    opened.counted(&[("vdx_element_unknown", 2, &["SolutionXML", "Prompt"])]);
}

/// An index that is no number is told, and the row takes the next one.
#[test]
fn an_index_that_is_no_number_is_told() {
    let opened = open(&document("<Pages><Page ID='0'><PageSheet><Layer IX='one'><Name>L</Name></Layer></PageSheet></Page></Pages>"));
    assert_eq!(value(row(&opened.page().sheet, "Layer", &RowKey::Ix(0)).cells.get("Name")), Some("L"));
    opened.counted(&[("vdx_value_invalid", 1, &["IX=one"])]);
}

/// A layer stated by its name alone holds the seven cells a file needs, each a plain value with no formula.
#[test]
fn a_layer_stated_by_its_name_alone_holds_the_seven_cells() {
    let opened = open(&document("<Pages><Page ID='0'><PageSheet><Layer IX='0'><Name>Walls</Name></Layer></PageSheet></Page></Pages>"));
    let layer = row(&opened.page().sheet, "Layer", &RowKey::Ix(0));
    assert_eq!(value(layer.cells.get("Name")), Some("Walls"));
    for (name, want) in [("Visible", "1"), ("Print", "1"), ("Snap", "1"), ("Glue", "1"), ("Active", "0"), ("Lock", "0"), ("ColorTrans", "0")] {
        assert_eq!(value(layer.cells.get(name)), Some(want), "{name}");
        assert_eq!(formula(layer.cells.get(name)), None, "{name}");
    }
    assert_eq!(layer.cells.len(), 8, "the name and the seven cells: {:?}", layer.cells.keys().collect::<Vec<_>>());
    opened.counted(&[]);
}

/// A layer keeps every cell it states, including 0 and a formula, and gets the others; a deleted row gets none.
#[test]
fn a_layer_keeps_what_it_states_and_gets_what_it_lacks() {
    let opened = open(&document(
        "<Pages><Page ID='0'><PageSheet>\
         <Layer IX='0'><Name>Hidden</Name><Visible>0</Visible></Layer>\
         <Layer IX='1'><Name>Inherited</Name><Print F='Inh'/></Layer>\
         <Layer IX='2'><Name>Locked</Name><Lock F='Width*2'>5</Lock><Visible/></Layer>\
         <Layer IX='3' Del='1'><Name>Gone</Name></Layer>\
         </PageSheet></Page></Pages>",
    ));
    let sheet = &opened.page().sheet;
    let hidden = row(sheet, "Layer", &RowKey::Ix(0));
    assert_eq!((value(hidden.cells.get("Visible")), formula(hidden.cells.get("Visible"))), (Some("0"), None));
    for (name, want) in [("Print", "1"), ("Snap", "1"), ("Glue", "1"), ("Active", "0"), ("Lock", "0"), ("ColorTrans", "0")] {
        assert_eq!(value(hidden.cells.get(name)), Some(want), "{name}");
        assert_eq!(formula(hidden.cells.get(name)), None, "{name}");
    }
    let inherited = row(sheet, "Layer", &RowKey::Ix(1));
    assert_eq!((value(inherited.cells.get("Print")), formula(inherited.cells.get("Print"))), (Some("1"), None));
    assert_eq!(value(inherited.cells.get("Visible")), Some("1"));
    let locked = row(sheet, "Layer", &RowKey::Ix(2));
    assert_eq!((value(locked.cells.get("Lock")), formula(locked.cells.get("Lock"))), (Some("5"), Some("Width*2")));
    assert_eq!((value(locked.cells.get("Visible")), formula(locked.cells.get("Visible"))), (Some("1"), None));
    let gone = row(sheet, "Layer", &RowKey::Ix(3));
    assert!(gone.del && gone.cells.is_empty(), "a deleted row gets no cell: {:?}", gone.cells.keys().collect::<Vec<_>>());
    opened.counted(&[]);
}

/// A layer of a master's page sheet gets the same seven cells.
#[test]
fn a_layer_of_a_master_s_page_sheet_holds_the_seven_cells() {
    let opened =
        open(&document("<Masters><Master ID='1' NameU='M'><PageSheet><Layer IX='0'><Name>Base</Name></Layer></PageSheet></Master></Masters>"));
    let layer = row(&opened.doc.master(1).unwrap().sheet, "Layer", &RowKey::Ix(0));
    assert_eq!(value(layer.cells.get("Name")), Some("Base"));
    for (name, want) in [("Visible", "1"), ("Print", "1"), ("Snap", "1"), ("Glue", "1"), ("Active", "0"), ("Lock", "0"), ("ColorTrans", "0")] {
        assert_eq!(value(layer.cells.get(name)), Some(want), "{name}");
        assert_eq!(formula(layer.cells.get(name)), None, "{name}");
    }
    assert_eq!(layer.cells.len(), 8, "the name and the seven cells: {:?}", layer.cells.keys().collect::<Vec<_>>());
    opened.counted(&[]);
}
