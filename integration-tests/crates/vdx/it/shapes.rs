//! Shapes, their masters, and the connections between them.

use diacraft_doc::{CellAddr, FormulaSlot, Owner, Resolver, ShapeType, Sheet, SheetRef};

use crate::support::{Opened, document, open, shape, shapes, value, with_shapes};

/// The cells a shape with no size gets.
const SIZE_CELLS: [&str; 4] = ["Width", "Height", "LocPinX", "LocPinY"];

/// What a shape with no size gets: one inch square with its pin at its lower left corner.
const ONE_INCH: [(&str, &str); 4] = [("Width", "1"), ("Height", "1"), ("LocPinX", "0"), ("LocPinY", "0")];

const BOX: &str = "<Masters><Master ID='2' NameU='Box' Name='Box' Prompt='p' IconSize='1' BaseID='{b}' PatternFlags='0'><Shapes><Shape ID='5' Type='Shape'/></Shapes></Master></Masters>";

const GROUP: &str = "<Masters><Master ID='0' NameU='G'><Shapes><Shape ID='5' Type='Group'><Shapes><Shape ID='6' Type='Shape'/><Shape ID='7' Type='Shape'/></Shapes></Shape></Shapes></Master></Masters>";

const LINE: &str = "<Shape ID='1' Type='Shape' NameU='Box'/><Shape ID='3' Type='Shape' NameU='Wire'><XForm1D><BeginX>1</BeginX><BeginY>1</BeginY><EndX>2</EndX><EndY>1</EndY></XForm1D></Shape>";

/// A type the format does not have is read by what the shape holds.
#[test]
fn a_shape_s_type_is_its_word_or_what_it_holds() {
    let opened = shapes(
        "<Shape ID='1' Type='Rectangle'/><Shape ID='2' Name='L' NameU='U' UniqueID='{1}'><Shapes><Shape ID='3'/></Shapes></Shape><Shape ID='4' Type='Guide'/>",
    );
    assert_eq!(opened.top(1).kind, ShapeType::Shape);
    let group = opened.top(2);
    assert_eq!((&group.kind, group.name.as_deref(), group.name_u.as_deref()), (&ShapeType::Group, Some("L"), Some("U")));
    assert_eq!(group.raw.get("UniqueID"), Some("{1}"));
    assert_eq!(group.children.get(0).unwrap().id, 3);
    assert_eq!(opened.top(4).kind, ShapeType::Guide);
    opened.counted(&[("vdx_value_invalid", 1, &["Type=Rectangle"])]);
}

/// An instance names its master, and one that names none is a plain shape.
#[test]
fn an_instance_has_its_master_and_a_missing_one_is_told_once() {
    let opened =
        open(&with_shapes(BOX, "<Shape ID='1' Master='2'/><Shape ID='4' Master='9'><Shapes><Shape ID='6' MasterShape='5'/></Shapes></Shape>"));
    assert_eq!((opened.top(1).master, opened.top(1).master_shape), (Some(2), None));
    let plain = opened.top(4);
    assert_eq!((plain.master, plain.children.get(0).unwrap().master_shape), (None, None));
    opened.counted(&[("vdx_master_missing", 1, &["9"])]);
    let master = opened.doc.master(2).unwrap();
    assert_eq!((master.name_u.as_deref(), master.raw.get("Prompt"), master.raw.get("BaseID")), (Some("Box"), Some("p"), Some("{b}")));
    assert_eq!((master.raw.get("IconSize"), master.pattern_flags), (Some("1"), Some(0)));
}

/// The control characters of the old format are read in the prompt of a master.
#[test]
fn control_characters_of_the_old_format_are_read_in_the_prompt_of_a_master() {
    let masters = "<Masters><Master ID='2' NameU='Box' Prompt='a&#xE00A;b&#xE009;c&#xE00D;d&#xE000;e'/></Masters>";
    let opened = open(&document(&format!("{masters}<Pages><Page ID='0'/></Pages>")));
    let master = opened.doc.master(2).unwrap();
    assert_eq!(master.raw.get("Prompt"), Some("a\nb\tc\rde"));
    opened.counted(&[]);
}

/// An instance that lists fewer members than its master has is counted, and one that lists them all is not.
#[test]
fn a_sparse_instance_is_told_by_its_master_s_name() {
    let opened = open(&with_shapes(GROUP, "<Shape ID='1' Master='0'/><Shape ID='4' Master='0'/>"));
    assert_eq!(opened.page().shapes.len(), 2);
    opened.counted(&[("vdx_instance_sparse", 2, &["G"])]);
    let whole =
        "<Shape ID='1' Master='0' Type='Group'><Shapes><Shape ID='2' MasterShape='6'/><Shape ID='3' MasterShape='7' Del='1'/></Shapes></Shape>";
    let opened = open(&with_shapes(GROUP, whole));
    let members = &opened.top(1).children;
    assert_eq!(members.len(), 1, "a deleted member is no shape of the new drawing");
    assert_eq!(members.get(0).unwrap().master_shape, Some(6));
    opened.counted(&[]);
    let opened = open(&with_shapes(GROUP, &whole.replace("MasterShape='6'", "MasterShape='8'")));
    assert_eq!(opened.top(1).children.get(0).unwrap().master_shape, None);
    opened.counted(&[("vdx_master_missing", 1, &["8"])]);
}

/// A master with two shapes at the top has instances that are groups made for it.
#[test]
fn an_instance_of_a_master_of_several_shapes_is_a_group() {
    let masters = "<Masters><Master ID='0' NameU='Two'><Shapes><Shape ID='5' Type='Shape'/><Shape ID='6' Type='Shape'/></Shapes></Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='0'/>"));
    assert_eq!(opened.top(1).kind, ShapeType::Group);
    opened.counted(&[("vdx_instance_sparse", 1, &["Two"])]);
}

/// Shapes that share a number are both kept, and two lists of shapes are one.
#[test]
fn no_shape_is_lost_to_a_repeated_number_or_a_second_list() {
    let opened = open(&document(
        "<Pages><Page ID='0'><Shapes><Shape ID='1' Type='Shape' NameU='a'/><Shape ID='1' Type='Shape' NameU='b'/></Shapes>\
         <Shapes><Shape ID='2' Type='Group'><Shapes><Shape ID='3' Type='Shape'/></Shapes><Shapes><Shape ID='4' Type='Shape'/></Shapes></Shape></Shapes></Page></Pages>",
    ));
    let ids: Vec<u32> = opened.page().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, [1, 1, 2]);
    assert_eq!(opened.top(2).children.len(), 2);
    opened.counted(&[]);
}

/// The three texts about a shape are told when they hold something.
#[test]
fn the_texts_about_a_shape_are_told_when_they_are_not_empty() {
    let opened = shapes("<Shape ID='1' Type='Shape'><Data1>x</Data1><Data2/><Data3></Data3></Shape>");
    opened.counted(&[("vdx_element_unknown", 1, &["Data1"])]);
}

fn connected(line: &str, connects: &str) -> crate::support::Opened {
    open(&document(&format!("<Pages><Page ID='0'><Connects>{connects}</Connects><Shapes>{line}</Shapes></Page></Pages>")))
}

/// A connection of two shapes of the page is kept, one that names no shape is told, and so is an end no formula glues.
#[test]
fn a_connection_is_kept_between_shapes_there_are() {
    let opened = connected(
        LINE,
        "<Connect FromSheet='3' FromCell='BeginX' FromPart='9' ToSheet='1' ToCell='PinX' ToPart='3'/><Connect FromSheet='3' FromCell='EndX' FromPart='12' ToSheet='99' ToPart='3'/>",
    );
    assert_eq!(opened.page().connects.len(), 1);
    let held = opened.page().connects.get(0).unwrap();
    assert_eq!((held.from_sheet, held.from_part, held.to_sheet, held.to_part), (3, Some(9), 1, Some(3)));
    assert_eq!((held.from_cell.as_deref(), held.to_cell.as_deref()), (Some("BeginX"), Some("PinX")));
    opened.counted(&[("vdx_connect_invalid", 1, &["FromSheet=3 ToSheet=99"]), ("vdx_glue_unset", 1, &["Wire"])]);
}

/// A formula that glues the end says nothing is unset, and one end is told once.
#[test]
fn an_end_is_told_once_and_not_when_a_formula_glues_it() {
    let two = "<Connect FromSheet='3' FromCell='BeginX' ToSheet='1'/><Connect FromSheet='3' FromPart='8' ToSheet='1'/>";
    connected(LINE, two).counted(&[("vdx_glue_unset", 1, &["Wire"])]);
    let glued = LINE.replace("<BeginX>", "<BeginX F='_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)'>");
    let opened = connected(&glued, two);
    opened.counted(&[]);
    assert_eq!(value(opened.top(3).sheet.cell("BeginX")), Some("1"));
    connected(LINE, "<Connect FromSheet='3' FromCell='PinX' ToSheet='1'/>").counted(&[]);
}

/// Holds `sheet` to these cells, as numbers in inches with no formula.
#[track_caller]
fn assert_sized(sheet: &Sheet, wanted: &[(&str, &str)]) {
    for (name, number) in wanted {
        let cell = sheet.cell(name);
        assert!(cell.is_some(), "no {name}");
        assert_eq!(value(cell), Some(*number), "{name}");
        assert_eq!(cell.and_then(|cell| cell.unit.as_deref()), Some("IN"), "{name}");
        assert_eq!(cell.map(|cell| &cell.formula), Some(&FormulaSlot::Absent), "{name}");
    }
}

#[track_caller]
fn assert_absent(sheet: &Sheet, names: &[&str]) {
    for name in names {
        assert!(sheet.cell(name).is_none(), "{name} is stated");
    }
}

/// The number the shape 1 of the first page reads in the cell called `name`, with what it inherits.
fn read_cell(opened: &Opened, name: &str) -> Option<f64> {
    let at = opened.doc.find_shape(Owner::Page(0), 1).unwrap();
    let found = Resolver::new(&opened.doc).resolve(&SheetRef::Shape(at), &CellAddr::direct(name))?;
    found.value.cell?.value.as_ref()?.number()
}

/// The size and the pin that shape 1 reads.
fn read_size(opened: &Opened) -> [Option<f64>; 4] {
    SIZE_CELLS.map(|name| read_cell(opened, name))
}

/// A 2-D shape that states neither side gets one inch square with its pin at its lower left corner, and its place stays.
#[test]
fn a_shape_with_no_size_is_one_inch_square_with_the_pin_at_its_corner() {
    let opened = shape("<XForm><PinX>3</PinX><PinY>4</PinY></XForm><Text>Walls</Text>");
    assert_sized(opened.sheet(), &ONE_INCH);
    assert_eq!((value(opened.sheet().cell("PinX")), value(opened.sheet().cell("PinY"))), (Some("3"), Some("4")));
    opened.counted(&[]);
}

/// A cell with no value and no formula of its own states nothing, so the shape gets the four cells as one that has none.
#[test]
fn a_side_that_is_only_inherited_with_no_master_states_nothing() {
    for inside in ["<XForm><Width F='Inh'/></XForm>", "<XForm><Width/><Height/><LocPinX F='Inh'/></XForm>"] {
        let opened = shape(inside);
        assert_sized(opened.sheet(), &ONE_INCH);
        opened.counted(&[]);
    }
}

/// The size is one inch of the drawing on a page with a scale too.
#[test]
fn the_size_is_one_inch_on_a_scaled_page_too() {
    let opened = open(&document(
        "<Pages><Page ID='0'><PageSheet><PageProps><PageScale>1</PageScale><DrawingScale>120</DrawingScale></PageProps></PageSheet>\
         <Shapes><Shape ID='1' Type='Shape'><XForm><PinX>1</PinX></XForm><Text>x</Text></Shape></Shapes></Page></Pages>",
    ));
    assert_sized(opened.sheet(), &ONE_INCH);
    opened.counted(&[]);
}

/// A shape that states one side keeps everything as it is, and one that states a pin location alone keeps it and gets the other three cells.
#[test]
fn one_stated_side_keeps_the_shape_and_one_stated_pin_keeps_only_that_cell() {
    for (inside, stated) in [("<XForm><Width>2</Width></XForm>", "Width"), ("<XForm><Height F='1+1'>2</Height></XForm>", "Height")] {
        let opened = shape(inside);
        assert_eq!(value(opened.sheet().cell(stated)), Some("2"));
        assert_absent(opened.sheet(), &SIZE_CELLS.iter().copied().filter(|name| *name != stated).collect::<Vec<_>>());
        opened.counted(&[]);
    }
    let opened = shape("<XForm><LocPinX>0.5</LocPinX></XForm>");
    assert_eq!(value(opened.sheet().cell("LocPinX")), Some("0.5"));
    assert_sized(opened.sheet(), &[("Width", "1"), ("Height", "1"), ("LocPinY", "0")]);
    opened.counted(&[]);
}

/// The sides of the master's shape that a shape stands for are its own, so it gets nothing and reads them.
#[test]
fn a_shape_whose_master_shape_states_its_size_gets_nothing() {
    let masters = "<Masters><Master ID='2' NameU='M'><Shapes><Shape ID='5' Type='Shape'><XForm><Width>2</Width><Height>1</Height></XForm>\
                   </Shape></Shapes></Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='2' Type='Shape'><XForm><PinX>1</PinX></XForm><Text>t</Text></Shape>"));
    assert_absent(opened.sheet(), &SIZE_CELLS);
    assert_eq!(read_size(&opened), [Some(2.0), Some(1.0), None, None]);
    opened.counted(&[]);
}

/// A master's shape with no size is filled itself, so its instance gets nothing and reads the master's inch square.
#[test]
fn a_master_shape_with_no_size_is_filled_and_its_instance_reads_one_inch_square() {
    let masters = "<Masters><Master ID='2' NameU='B'><Shapes><Shape ID='5' Type='Shape'/></Shapes></Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='2' Type='Shape'><XForm><PinX>3</PinX></XForm><Text>t</Text></Shape>"));
    assert_sized(&opened.doc.master(2).unwrap().shapes.get(0).unwrap().sheet, &ONE_INCH);
    assert_absent(opened.sheet(), &SIZE_CELLS);
    assert_eq!(read_size(&opened), [Some(1.0), Some(1.0), Some(0.0), Some(0.0)]);
    opened.counted(&[]);
}

/// A side stated by a style that the shape or its master's shape takes, or one that such a style is based on, leaves the shape as it is.
#[test]
fn a_shape_whose_style_states_a_side_gets_nothing() {
    let styles = "<StyleSheets><StyleSheet ID='3' NameU='Sized'><XForm><Height>1</Height></XForm></StyleSheet>\
                  <StyleSheet ID='4' NameU='Based' LineStyle='3'/><StyleSheet ID='5' NameU='Twice' TextStyle='4'/><StyleSheet ID='6' NameU='Bare'/></StyleSheets>";
    for linkage in ["LineStyle='3'", "FillStyle='3'", "TextStyle='3'", "FillStyle='4'", "LineStyle='5'"] {
        let opened = open(&with_shapes(styles, &format!("<Shape ID='1' Type='Shape' {linkage}><Text>t</Text></Shape>")));
        assert_absent(opened.sheet(), &SIZE_CELLS);
        opened.counted(&[]);
    }
    let masters = format!("{styles}<Masters><Master ID='2' NameU='M'><Shapes><Shape ID='5' Type='Shape' LineStyle='3'/></Shapes></Master></Masters>");
    // The master's style counts beside the shape's own of the same family.
    for linkage in ["", "LineStyle='6'"] {
        let opened = open(&with_shapes(&masters, &format!("<Shape ID='1' Master='2' Type='Shape' {linkage}/>")));
        assert_absent(&opened.doc.master(2).unwrap().shapes.get(0).unwrap().sheet, &SIZE_CELLS);
        assert_absent(opened.sheet(), &SIZE_CELLS);
        opened.counted(&[]);
    }
}

/// Styles that state no side leave the shape without one, and a pin location that a style states is left to the style.
#[test]
fn a_style_that_states_only_a_pin_leaves_that_cell_out() {
    let styles = "<StyleSheets><StyleSheet ID='3' NameU='Pinned'><XForm><LocPinX>0.5</LocPinX></XForm></StyleSheet>\
                  <StyleSheet ID='6' NameU='Bare'/></StyleSheets>";
    let opened = open(&with_shapes(styles, "<Shape ID='1' Type='Shape' FillStyle='3' LineStyle='6' TextStyle='0'><Text>t</Text></Shape>"));
    assert_absent(opened.sheet(), &["LocPinX"]);
    assert_sized(opened.sheet(), &[("Width", "1"), ("Height", "1"), ("LocPinY", "0")]);
    opened.counted(&[]);
}

/// A 1-D shape, by its own cells or its master's, a guide and a deleted shape get nothing.
#[test]
fn a_line_a_guide_and_a_deleted_shape_get_nothing() {
    for inside in ["<XForm1D><BeginX>1</BeginX><EndX>2</EndX></XForm1D>", "<XForm1D><EndX>2</EndX></XForm1D>"] {
        let line = shape(inside);
        assert_absent(line.sheet(), &SIZE_CELLS);
        line.counted(&[]);
    }
    let guide = shapes("<Shape ID='1' Type='Guide'><XForm><PinX>1</PinX></XForm></Shape>");
    assert_absent(guide.sheet(), &SIZE_CELLS);
    guide.counted(&[]);
    let deleted = shapes("<Shape ID='1' Type='Shape' Del='1'/>");
    assert!(deleted.page().shapes.is_empty());
    deleted.counted(&[]);
    let masters = "<Masters><Master ID='2' NameU='L'><Shapes><Shape ID='5' Type='Shape'><XForm1D><BeginX>0</BeginX></XForm1D></Shape></Shapes>\
                   </Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='2' Type='Shape'/>"));
    assert_absent(&opened.doc.master(2).unwrap().shapes.get(0).unwrap().sheet, &SIZE_CELLS);
    assert_absent(opened.sheet(), &SIZE_CELLS);
    opened.counted(&[]);
}

/// A group and its members get the cells as any other 2-D shape.
#[test]
fn a_group_and_its_member_get_the_size() {
    let opened =
        shapes("<Shape ID='1' Type='Group'><Shapes><Shape ID='2' Type='Shape'><XForm><PinX>1</PinX></XForm><Text>x</Text></Shape></Shapes></Shape>");
    assert_sized(opened.sheet(), &ONE_INCH);
    assert_sized(&opened.top(1).children.get(0).unwrap().sheet, &ONE_INCH);
    opened.counted(&[]);
}

/// Styles that are based on each other, by one link or by two different ones, end the read, and a side of one of them counts for both.
#[test]
fn styles_based_on_each_other_end_the_read() {
    let same = "<StyleSheets><StyleSheet ID='3' NameU='A' LineStyle='4'/><StyleSheet ID='4' NameU='B' LineStyle='3'/></StyleSheets>";
    let opened = open(&with_shapes(same, "<Shape ID='1' Type='Shape' LineStyle='3'/>"));
    assert_sized(opened.sheet(), &ONE_INCH);
    opened.counted(&[("vdx_style_link_invalid", 1, &["LineStyle=3"])]);

    let around = "<StyleSheets><StyleSheet ID='3' NameU='A' LineStyle='4'/><StyleSheet ID='4' NameU='B' FillStyle='3'/></StyleSheets>";
    let opened = open(&with_shapes(around, "<Shape ID='1' Type='Shape' LineStyle='3'/>"));
    assert_sized(opened.sheet(), &ONE_INCH);
    opened.counted(&[]);

    let sized = around.replace("FillStyle='3'/>", "FillStyle='3'><XForm><Width>2</Width></XForm></StyleSheet>");
    for linkage in ["LineStyle='3'", "LineStyle='4'"] {
        let opened = open(&with_shapes(&sized, &format!("<Shape ID='1' Type='Shape' {linkage}/>")));
        assert_absent(opened.sheet(), &SIZE_CELLS);
        opened.counted(&[]);
    }
}
