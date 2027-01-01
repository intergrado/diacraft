use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;

const LONG: &str = "Internationalisation";

/// A box 0.6 in wide and high, its words centred at 1/6 in.
fn boxed(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("Width", "0.6")
        .cell("Height", "0.6")
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.166666667")
        .row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", "1")
}

fn row(shape: ShapeBuilder, value: &str) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("DiaCraftWrap"), "Value", value)
}

fn on_a_page(shapes: Vec<ShapeBuilder>) -> Document {
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    DocBuilder::new().page(1, page).build()
}

fn width_of(doc: &Document, path: &[u32]) -> Option<String> {
    let at = ShapeRef { owner: Owner::Page(1), path: path.to_vec() };
    doc.shape(&at).expect("the shape").sheet.cell("TxtWidth")?.formula.text().map(str::to_owned)
}

#[test]
fn a_drawing_with_no_such_label_is_written_as_it_is() {
    for doc in [
        on_a_page(vec![boxed(1).text(LONG)]),
        on_a_page(vec![row(boxed(1), "0").text(LONG)]),
        on_a_page(vec![row(boxed(1), "1").text("Data")]),
        on_a_page(vec![row(boxed(1), "1")]),
        on_a_page(vec![row(boxed(1), "1").cell("TextDirection", "1").text(LONG)]),
    ] {
        assert!(put_in(&doc, None).is_none());
        assert!(taken_out(&doc).is_none());
    }
}

/// A master's row counts, and it is the instance that gets the block: another instance of it may have other words.
#[test]
fn an_instance_gets_a_block_of_its_own() {
    let master = MasterBuilder::new().shape(row(boxed(5), "1"));
    let page = PageBuilder::new().shape(boxed(1).master(4).text(LONG)).shape(boxed(2).master(4).text("Data"));
    let doc = DocBuilder::new().master(4, master).page(1, page).build();
    let with = put_in(&doc, None).expect("a wider block");
    assert!(width_of(&with, &[0]).is_some_and(|text| text.contains(OF_THE_TEXT)));
    assert_eq!(width_of(&with, &[1]), None);
    assert_eq!(with.masters, doc.masters);
    assert_eq!(taken_out(&with).expect("a drawing without it").pages, doc.pages);
}

/// An instance takes the width and the pin of its block from its master. The wider block has the value of that pin at its own width, and once it is taken off the instance leaves both to its
/// master again.
#[test]
fn an_instance_takes_its_block_from_its_master_again() {
    let block =
        |shape: ShapeBuilder, width: &str, pin: &str| shape.formula("TxtWidth", "Width*0.5", width).formula("TxtLocPinX", "TxtWidth*0.5", pin);
    let master = MasterBuilder::new().shape(block(row(boxed(5), "1"), "0.3", "0.15"));
    // One as large as its master, and one twice as wide, which holds the values of its own size.
    let as_large = boxed(1).master(4).text(LONG);
    let wide = boxed(2).cell("Width", "1.2").inh("TxtWidth", Some("0.6")).inh("TxtLocPinX", Some("0.3")).master(4).text(LONG);
    let doc = DocBuilder::new().master(4, master).page(1, PageBuilder::new().shape(as_large).shape(wide)).build();
    let with = put_in(&doc, None).expect("a wider block");
    for at in 0..2 {
        let shape = with.pages.get(0).unwrap().shapes.get(at).unwrap();
        assert!(
            width_of(&with, &[u32::try_from(at).unwrap()]).is_some_and(|text| text.contains("MAX(Width*0.5,TEXTWIDTH(TheText)),Width*0.5)")),
            "shape {at}"
        );
        let number = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).expect("a number");
        let (width, pin) = (number("TxtWidth"), number("TxtLocPinX"));
        assert!((pin - width * 0.5).abs() < 1e-8, "shape {at}: the pin at {pin} of a block {width} wide");
        assert_eq!(shape.sheet.cell("TxtLocPinX").unwrap().formula, FormulaSlot::Inherit, "shape {at}");
    }
    let without = taken_out(&with).expect("a drawing without it");
    let cells = |doc: &Document, at: usize| {
        let shape = doc.pages.get(0).unwrap().shapes.get(at).unwrap().clone();
        ["TxtWidth", "TxtLocPinX"].map(|name| shape.sheet.cell(name).map(|cell| (cell.formula.clone(), cell.value.as_ref().and_then(Value::number))))
    };
    assert_eq!(cells(&without, 0), [None, None]);
    assert_eq!(cells(&without, 1), cells(&doc, 1));
}

/// A VSDX file holds every cell of a text block beside a width. The label of a drawing that had none has none again, and one with a turned block keeps what the file says of it.
#[test]
fn the_cells_that_a_file_holds_beside_a_width_go_with_it() {
    // What the writer of VSDX files adds to a shape 0.6 in wide and high.
    fn whole(file: &mut Document) {
        let page = std::sync::Arc::make_mut(file.pages.get_mut(0).unwrap());
        let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let half = shape.sheet.cell("TxtWidth").and_then(|cell| cell.value.as_ref()?.number()).unwrap() * 0.5;
        for (name, text, value) in [
            ("TxtHeight", "Height*1", 0.6),
            ("TxtPinX", "Width*0.5", 0.3),
            ("TxtPinY", "Height*0.5", 0.3),
            ("TxtLocPinX", "TxtWidth*0.5", half),
            ("TxtLocPinY", "TxtHeight*0.5", 0.3),
        ] {
            if shape.sheet.cell(name).is_none() {
                shape.counted_sheet().set_cell(&CellAddr::direct(name), Cell::with_formula(text, Some(Value::number9(value)))).unwrap();
            }
        }
        if shape.sheet.cell("TxtAngle").is_none() {
            shape.counted_sheet().set_cell(&CellAddr::direct("TxtAngle"), Cell::angle(0.0)).unwrap();
        }
    }
    for align in ["0", "1", "2"] {
        let label = row(boxed(1), "1").text("Data entry Applications").row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", align);
        let doc = on_a_page(vec![label.clone()]);
        let mut file = put_in(&doc, None).expect("a wider block");
        whole(&mut file);
        assert_eq!(taken_out(&file).expect("a drawing without it").pages, doc.pages, "HorzAlign {align}");
        // The next save finds the label as the file has it, and gives it the block of the file.
        let again = put_in(&doc, Some(&file)).expect("the file's");
        assert_eq!(width_of(&again, &[0]), width_of(&file, &[0]), "HorzAlign {align}");
        let turned = on_a_page(vec![label.formula("TxtWidth", "Height", "0.6").cell("TxtAngle", "1.570796327")]);
        let mut file = put_in(&turned, None).expect("a wider block");
        whole(&mut file);
        let without = taken_out(&file).expect("a drawing without it");
        assert_eq!(width_of(&without, &[0]).as_deref(), Some("Height"), "HorzAlign {align}");
        let shape = without.pages.get(0).unwrap().shapes.get(0).unwrap();
        let pin = shape.sheet.cell("TxtLocPinX").unwrap();
        assert_eq!((pin.formula.text(), pin.value.as_ref().and_then(Value::number)), (Some("TxtWidth*0.5"), Some(0.3)), "HorzAlign {align}");
        assert_eq!(shape.sheet.cell("TxtHeight").and_then(|cell| cell.formula.text()), Some("Height*1"), "HorzAlign {align}");
    }
}

/// A label of a session that wrote its file has not the cells that the writer added. It keeps the block of the file all the same.
#[test]
fn a_label_is_the_files_beside_the_cells_that_the_writer_added() {
    let label = row(boxed(1), "1").text("Data entry Applications").formula("TxtWidth", "Height", "0.6");
    let doc = on_a_page(vec![label.clone()]);
    let elsewhere = label.formula("TxtWidth", "MAX(Height,0.95 in)", "0.95").formula("TxtPinX", "Width*0.5", "0.3").formula(
        "TxtLocPinX",
        "TxtWidth*0.5",
        "0.475",
    );
    let file = on_a_page(vec![elsewhere.cell("TxtAngle", "0")]);
    let with = put_in(&doc, Some(&file)).expect("the file's");
    assert_eq!(width_of(&with, &[0]).as_deref(), Some("MAX(Height,0.95 in)"));
}

/// The members of a group have labels too.
#[test]
fn a_member_of_a_group_gets_its_block() {
    let doc = on_a_page(vec![boxed(1).group().child(row(boxed(2), "1").text(LONG))]);
    let with = put_in(&doc, None).expect("a wider block");
    assert!(width_of(&with, &[0, 0]).is_some());
    assert_eq!(width_of(&with, &[0]), None);
    assert_eq!(taken_out(&with).expect("a drawing without it").pages, doc.pages);
}

/// A label that was not edited keeps the block of the file, even one that this machine would measure to another width; one that was gets a new one.
#[test]
fn a_label_as_the_file_has_it_keeps_the_files_block() {
    let doc = on_a_page(vec![row(boxed(1), "1").text("Data entry Applications")]);
    let mut file = put_in(&doc, None).expect("a wider block");
    let elsewhere = Cell::with_formula("MAX(Width,0.95 in)", Some(Value::number9(0.95))).with_unit("IN");
    let page = std::sync::Arc::make_mut(file.pages.get_mut(0).unwrap());
    let shape = std::sync::Arc::make_mut(page.shapes.get_mut(0).unwrap());
    shape.counted_sheet().set_cell(&CellAddr::direct("TxtWidth"), elsewhere).unwrap();
    assert_eq!(put_in(&doc, Some(&file)).expect("the file's").pages, file.pages);
    let edited = on_a_page(vec![row(boxed(1), "1").text("Data entry Administration")]);
    let width = width_of(&put_in(&edited, Some(&file)).expect("a new one"), &[0]).unwrap();
    assert!(width.starts_with("MAX(Width,") && width != "MAX(Width,0.95 in)", "{width}");
    // A file that has the label in its own block, as the program that wrote it had room for it, keeps that too.
    assert!(put_in(&doc, Some(&doc)).is_none());
}

/// The side is that of the first paragraph, and the start of one that is read from right to left is at the right.
#[test]
fn the_side_is_that_of_the_first_paragraph() {
    for (align, flags, pins) in [
        ("0", "0", Some("TxtWidth*0")),
        ("1", "0", None),
        ("2", "0", Some("TxtWidth*1")),
        ("0", "1", Some("TxtWidth*1")),
        ("2", "1", Some("TxtWidth*0")),
        ("3", "0", Some("TxtWidth*0")),
    ] {
        let shape = row(boxed(1), "1").text(LONG).row_cell("Paragraph", None, RowKey::Ix(0), "HorzAlign", align).row_cell(
            "Paragraph",
            None,
            RowKey::Ix(0),
            "Flags",
            flags,
        );
        let with = put_in(&on_a_page(vec![shape]), None).expect("a wider block");
        let shape = with.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
        let pin = shape.sheet.cell("TxtLocPinX").and_then(|cell| cell.formula.text());
        assert_eq!(pin, pins, "HorzAlign {align}, Flags {flags}");
    }
}
