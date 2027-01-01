use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Owner, Page, Resolver, Row, Section, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Style};

use crate::write::paragraphs::runs::tests::{number, row, words};
use crate::write::paragraphs::runs::{names_no_face, says_no_face_where_none_was_read, says_none_over_another, says_none_over_row};

/// The rows of one section, each by its number and its cells.
type SectionRows<'a> = &'a [(u32, &'a [(&'a str, Cell)])];

/// A sheet with a section `name` of `rows` for each of `sections`.
fn sheet(sections: &[(&str, SectionRows<'_>)]) -> Sheet {
    let mut made = Sheet::default();
    for (name, rows) in sections {
        let mut section = Section::new(name, None);
        for (ix, cells) in *rows {
            let mut row = Row { ix: Some(*ix), ..Row::default() };
            for (cell, value) in *cells {
                row.cells.insert(CellName::new(cell), value.clone());
            }
            section.rows.push(Arc::new(row));
        }
        made.sections.push(Arc::new(section));
    }
    made
}

fn font(value: Cell) -> [(&'static str, Cell); 1] {
    [("Font", value)]
}

/// A drawing of one shape whose sheet is `own`, with the root `root`, the style sheet 1 `text` that the shape names for its text, or its master shape where it has one, and the master shape `master`.
fn drawing(own: &Sheet, root: Sheet, text: Option<Sheet>, master: Option<Sheet>) -> Document {
    let mut doc = Document::empty();
    doc.styles.push(Arc::new(Style { id: 0, sheet: Arc::new(root), ..Style::default() }));
    let mut shape = Shape::new(1);
    let mut own = own.clone();
    if let Some(mut sheet) = text {
        sheet.links.text = Some(0);
        doc.styles.push(Arc::new(Style { id: 1, sheet: Arc::new(sheet), ..Style::default() }));
        own.links.text = Some(1);
    }
    if let Some(mut sheet) = master {
        sheet.links.text = own.links.text.take();
        let mut top = Shape::new(1);
        top.sheet = Arc::new(sheet);
        doc.masters.push(Arc::new(Master { id: 7, shapes: ShapeList::from_vec(vec![Arc::new(top)]), ..Master::default() }));
        shape.master = Some(7);
    }
    shape.sheet = Arc::new(own);
    let mut page = Page::new(0, "p");
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc.pages.push(Arc::new(page));
    doc
}

fn asked(doc: &Document, own: &Sheet, read: Option<&Sheet>, steps: &mut u64) -> bool {
    says_none_over_another((&Resolver::new(doc), &SheetRef::Shape(ShapeRef::top(Owner::Page(0), 0))), own, read, steps)
}

/// Whether the text of a shape with the sheet `own` says a "none" over what the root, a style sheet or a master shape gives.
fn over(own: &Sheet, root: Sheet, text: Option<Sheet>, master: Option<Sheet>) -> bool {
    asked(&drawing(own, root, text, master), own, None, &mut 0)
}

#[test]
fn a_none_over_nothing_says_nothing() {
    let own = sheet(&[
        ("Character", &[(0, &[("Font", number(0.0)), ("AsianFont", number(0.0)), ("ComplexScriptFont", number(0.0))]), (1, &font(number(0.0)))]),
        ("Paragraph", &[(0, &[("Bullet", number(0.0))])]),
    ]);
    assert!(!over(&own, Sheet::default(), None, None));
    assert!(!over(&own, own.clone(), Some(own.clone()), Some(own.clone())), "the same none above");
    assert!(!over(&own, sheet(&[("Character", &[(0, &font(words("")))])]), None, None), "an empty name is none");
    let sizes = sheet(&[("Character", &[(0, &[("Size", number(0.25))])])]);
    assert!(!over(&own, sizes.clone(), Some(sizes.clone()), Some(sizes)), "other cells above");
}

/// Each of the four cells is asked for by itself, wherever the other value stands.
#[test]
fn a_none_over_a_value_that_is_given_above_says_something() {
    for (section, cell) in [("Character", "Font"), ("Character", "AsianFont"), ("Character", "ComplexScriptFont"), ("Paragraph", "Bullet")] {
        let of = |value: Cell| sheet(&[(section, &[(0, &[(cell, value)])])]);
        let (none, given) = (of(number(0.0)), of(if cell == "Bullet" { number(1.0) } else { words("Arial") }));
        assert!(over(&none, given.clone(), None, None), "{cell} of the root");
        assert!(over(&none, Sheet::default(), Some(given.clone()), None), "{cell} of a style sheet");
        assert!(over(&none, Sheet::default(), None, Some(given.clone())), "{cell} of a master");
        assert!(!over(&given, given.clone(), Some(given.clone()), Some(given.clone())), "{cell}: a text that says a value");
        assert!(!over(&Sheet::default(), given.clone(), Some(given.clone()), Some(given)), "{cell}: a text that says nothing takes what is above");
    }
}

/// The word that stands for the theme's face is a face, and a formula with no value may come to one.
#[test]
fn a_face_of_the_theme_and_a_formula_count_as_faces() {
    let none = sheet(&[("Character", &[(0, &font(number(0.0)))])]);
    let unworked = Cell::with_formula("THEMEVAL()", None);
    for (above, what) in [(words("Themed"), "the theme's"), (number(4.0), "a place in the table"), (unworked, "a formula")] {
        assert!(over(&none, Sheet::default(), Some(sheet(&[("Character", &[(0, &font(above))])])), None), "{what}");
    }
    let valueless = sheet(&[("Character", &[(0, &font(Cell::default()))])]);
    assert!(!over(&none, Sheet::default(), Some(valueless.clone()), None), "a cell with nothing in it");
    let arial = sheet(&[("Character", &[(0, &font(words("Arial")))])]);
    assert!(over(&none, arial, Some(valueless), None), "and what stands above that is looked at");
}

/// The nearest value is the one a row takes. A row that is not the first is read with what the style sheets give all rows, so the master's own "none" does not hide theirs.
#[test]
fn the_nearest_value_decides_and_a_later_row_is_asked_past_the_master() {
    let (none, arial) = (font(number(0.0)), font(words("Arial")));
    let of = |ix: u32, cells: &[(&str, Cell)]| sheet(&[("Character", &[(ix, cells)])]);
    assert!(!over(&of(0, &none), Sheet::default(), Some(of(0, &arial)), Some(of(0, &none))), "the master says none");
    assert!(over(&of(2, &none), Sheet::default(), Some(of(0, &arial)), Some(of(0, &none))), "a later row");
    assert!(over(&of(2, &none), Sheet::default(), None, Some(of(2, &arial))), "the master's row of the same number");
    assert!(over(&of(2, &none), Sheet::default(), None, Some(of(0, &arial))), "the master's first row");
    assert!(!over(&of(2, &none), Sheet::default(), None, Some(of(3, &arial))), "a row of the master that the text has none of");
}

/// A style of the shape's own is nearer than its master.
#[test]
fn a_none_of_the_master_does_not_hide_the_style_of_the_shape_itself() {
    let (none, arial) = (font(number(0.0)), font(words("Arial")));
    let of = |cells: &[(&str, Cell)]| sheet(&[("Character", &[(0, cells)])]);
    let own = of(&none);
    let mut doc = drawing(&own, Sheet::default(), Some(of(&arial)), Some(of(&none)));
    assert!(!asked(&doc, &own, None, &mut 0), "the master's style is asked after the master");
    let shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).links.text = Some(1);
    assert!(asked(&doc, &own, None, &mut 0));
}

/// In a save into a file the rows its text was read with count: a style of the text gave them.
#[test]
fn a_none_over_a_value_the_file_s_text_had_says_something() {
    let of = |ix: u32, section: &str, cell: &str, value: Cell| sheet(&[(section, &[(ix, &[(cell, value)])])]);
    let own = of(0, "Character", "Font", number(0.0));
    let doc = drawing(&own, Sheet::default(), None, None);
    let asked = |read: &Sheet| asked(&doc, &own, Some(read), &mut 0);
    assert!(asked(&of(0, "Character", "Font", words("Arial"))) && asked(&of(5, "Character", "Font", words("Arial"))), "on any row");
    assert!(!asked(&of(0, "Character", "AsianFont", words("Arial"))), "another cell");
    assert!(!asked(&own) && !asked(&Sheet::default()));
}

/// A text that says no "none" costs a step for each of its rows. One that says some costs one more for each sheet above it, for each row that says it.
#[test]
fn the_look_above_costs_a_step_for_each_sheet() {
    let steps = |rows: u32, value: f64| {
        let cells = [("Font", number(value))];
        let rows: Vec<(u32, &[(&str, Cell)])> = (0..rows).map(|ix| (ix, &cells[..])).collect();
        let own = sheet(&[("Character", &rows)]);
        let mut steps = 0;
        assert!(!asked(&drawing(&own, Sheet::default(), Some(Sheet::default()), None), &own, None, &mut steps));
        steps
    };
    assert_eq!([steps(1, 4.0), steps(100, 4.0)], [1, 100]);
    assert!(steps(1, 0.0) <= 1 + 4, "{}", steps(1, 0.0));
    assert!(steps(100, 0.0) <= 100 * 5, "{}", steps(100, 0.0));
}

#[test]
fn a_row_says_none_over_the_values_of_another_row_alone() {
    let named = row(&[("Font", words("Arial")), ("Bullet", number(2.0))]);
    assert!(says_none_over_row(&row(&font(number(0.0))), &named) && says_none_over_row(&row(&[("Bullet", number(0.0))]), &named));
    assert!(!says_none_over_row(&row(&[("AsianFont", number(0.0))]), &named) && !says_none_over_row(&named, &named));
    assert!(!says_none_over_row(&row(&[]), &named) && !says_none_over_row(&row(&font(number(0.0))), &row(&[])));
    assert!(names_no_face(&row(&[("ComplexScriptFont", words("0"))])) && !names_no_face(&named) && !names_no_face(&row(&[("Bullet", number(0.0))])));
}

/// No row says the face that the style of a paragraph with no character gives, so the styles of the file are asked: the paragraph's own, and those above it.
#[test]
fn a_row_of_no_face_is_told_over_the_style_of_an_empty_paragraph() {
    let faced = r#"<style:text-properties fo:font-family="Arial"/>"#;
    let style = |name: &str, parent: &str, inner: &str| {
        let parent = if parent.is_empty() { String::new() } else { format!(r#" style:parent-style-name="{parent}""#) };
        format!(r#"<style:style style:name="{name}" style:family="paragraph"{parent}>{inner}</style:style>"#)
    };
    let common = style("Above", "", faced) + &style("Under", "Above", "") + &style("Plain", "", "");
    let sized = style("P5", "", r#"<style:text-properties fo:font-size="9pt"/>"#);
    let automatic = style("P1", "", faced) + &style("P2", "Under", "") + &style("P3", "Plain", "") + &sized;
    let paragraphs = |words: &str| ["P1", "P2", "P3", "P4", "P5"].map(|name| format!(r#"<text:p text:style-name="{name}">{words}</text:p>"#));
    let read = |paragraph: &str| {
        let file = format!(
            concat!(
                r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
                r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
                r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" "#,
                r#"office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles>{}</office:styles>"#,
                r#"<office:automatic-styles>{}</office:automatic-styles><office:body><office:drawing><draw:page>"#,
                r#"<draw:rect svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="4cm"><text:p>a</text:p>{}</draw:rect>"#,
                r#"</draw:page></office:drawing></office:body></office:document>"#
            ),
            common, automatic, paragraph
        );
        crate::read(file.as_bytes(), &crate::Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
    };
    let none = sheet(&[("Character", &[(0, &font(words("Arial"))), (1, &font(number(0.0)))])]);
    let named = sheet(&[("Character", &[(0, &font(words("Arial")))])]);
    let asked = |doc: &Document, own: &Sheet| {
        let text = doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.clone().unwrap();
        says_no_face_where_none_was_read(doc, own, Some(&text), &mut 0)
    };
    for (paragraph, gives) in paragraphs("").iter().zip([true, true, false, false, false]) {
        let doc = read(paragraph);
        assert_eq!(asked(&doc, &none), gives, "{paragraph}");
        assert!(!asked(&doc, &named), "every row names a face: {paragraph}");
        assert!(!says_no_face_where_none_was_read(&doc, &none, None, &mut 0), "no text was read");
    }
    for paragraph in paragraphs("one") {
        assert!(!asked(&read(&paragraph), &none), "its letters are on a row: {paragraph}");
    }
}
