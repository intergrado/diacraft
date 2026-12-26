use diacraft_doc::alt_text::{DESCRIPTION_ROW, TITLE_ROW, standard_row};
use diacraft_doc::{Master, Page, Section, Shape, ShapeList, Text, TextPart};

use super::*;
use crate::index::{GivenAlt, MasterLink, PageShapes, PageSource, ReadCost};
use crate::limits::Limits;

const INSTANCE: MasterLink = (Some(5), None);

/// The characters and markers of the text of a shape, or none.
type Parts = Option<Vec<TextPart>>;

/// A shape with a `User` section of the rows `(name, text)`.
fn shape(id: u32, rows: &[(&str, &str)]) -> Shape {
    let mut shape = Shape::new(id);
    let mut user = Section::new(SECTION, None);
    for (name, text) in rows {
        user.rows.push(Arc::new(standard_row(name, text)));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(user));
    shape
}

fn list(shapes: Vec<Shape>) -> ShapeList {
    ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect())
}

/// A drawing whose one page holds `shapes`, with the master 5 of `master`.
fn drawing(shapes: Vec<Shape>, master: Vec<Shape>) -> Document {
    let mut page = Page::new(0, "p");
    page.shapes = list(shapes);
    let mut doc = Document::empty();
    doc.pages = diacraft_doc::SharedVec::from_vec(vec![Arc::new(page)]);
    doc.masters = diacraft_doc::SharedVec::from_vec(vec![Arc::new(Master { id: 5, shapes: list(master), ..Master::default() })]);
    doc
}

/// The names of the rows the shape at `path` holds after the pass, when the read gave the shape 1 with `link` the rows `given`.
fn left(mut doc: Document, link: MasterLink, given: &[&'static str], path: &[usize]) -> Vec<String> {
    let mut entry = PageShapes::new(PageSource::Page(0));
    entry.note_given_alt(GivenAlt { id: 1, link, rows: given.to_vec(), words: false });
    let mut index = ShapeIndex::from_pages(vec![entry], ReadCost::default());
    let limits = Limits::default();
    leave_to_master(&mut Reader::new(&limits), &mut doc, &mut index).unwrap();
    assert!(index.take_given_alt(0).is_empty(), "the index holds none of them after the read");
    let mut shapes = &doc.pages.get(0).unwrap().shapes;
    let (last, above) = path.split_last().unwrap();
    for at in above {
        shapes = &shapes.get(*at).unwrap().children;
    }
    let section = shapes.get(*last).unwrap().sheet.sections.first().unwrap().clone();
    section.rows.iter().filter_map(|row| row.name.as_deref().map(str::to_owned)).collect()
}

/// The title and the description that are the master's are left to it, and the rows of the shape's own data stay.
#[test]
fn a_text_that_is_the_masters_is_left_to_the_master() {
    let rows = [("Cost", "3"), (TITLE_ROW, "Pump"), (DESCRIPTION_ROW, "A pump")];
    let master = || vec![shape(9, &rows[1..])];
    let both = left(drawing(vec![shape(1, &rows)], master()), INSTANCE, &[TITLE_ROW, DESCRIPTION_ROW], &[0]);
    assert_eq!(both, ["Cost"]);
    // Only a row the read gave is taken out: the shape's own title says the same as the master's here.
    let one = left(drawing(vec![shape(1, &rows)], master()), INSTANCE, &[DESCRIPTION_ROW], &[0]);
    assert_eq!(one, ["Cost", TITLE_ROW]);
}

/// A text another program changed, one the master does not have, and one of a master that is not in the file stay the shape's.
#[test]
fn a_text_that_is_not_the_masters_stays() {
    let given = || vec![shape(1, &[(TITLE_ROW, "Valve")])];
    let title = [TITLE_ROW];
    assert_eq!(left(drawing(given(), vec![shape(9, &[(TITLE_ROW, "Pump")])]), INSTANCE, &title, &[0]), title);
    assert_eq!(left(drawing(given(), vec![shape(9, &[])]), INSTANCE, &title, &[0]), title);
    assert_eq!(left(drawing(given(), vec![shape(9, &[(TITLE_ROW, "Valve")])]), (Some(6), None), &title, &[0]), title);
}

/// A member of an instance has the text of the shape of the master that it stands for.
#[test]
fn a_member_has_the_text_of_its_own_shape_of_the_master() {
    let instance = |text: &str| {
        let mut group = shape(2, &[]);
        group.master = Some(5);
        group.children = list(vec![shape(1, &[(TITLE_ROW, text)])]);
        group
    };
    let master = || {
        let mut top = shape(9, &[(TITLE_ROW, "Top")]);
        top.children = list(vec![shape(10, &[(TITLE_ROW, "Inner")])]);
        vec![top]
    };
    let member = (None, Some(10));
    assert!(left(drawing(vec![instance("Inner")], master()), member, &[TITLE_ROW], &[0, 0]).is_empty());
    assert_eq!(left(drawing(vec![instance("Top")], master()), member, &[TITLE_ROW], &[0, 0]), [TITLE_ROW]);
}

/// Whether the group 1, whose words DiaCraft's data calls its master's (`said`), has a text of its own after the pass. `own` is the text it was read with, and `of_master` its master's.
fn keeps_words(own: Text, of_master: Parts, said: bool) -> bool {
    let mut group = Shape { text: Some(Arc::new(own)), ..shape(1, &[]) };
    group.master = Some(5);
    let mut doc = drawing(vec![group], vec![Shape { text: of_master.map(|parts| Arc::new(text(parts))), ..shape(9, &[]) }]);
    let mut entry = PageShapes::new(PageSource::Page(0));
    entry.note_given_alt(GivenAlt { id: 1, link: INSTANCE, rows: Vec::new(), words: said });
    let mut index = ShapeIndex::from_pages(vec![entry], ReadCost::default());
    let limits = Limits::default();
    leave_to_master(&mut Reader::new(&limits), &mut doc, &mut index).unwrap();
    doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.is_some()
}

fn text(parts: Vec<TextPart>) -> Text {
    Text { parts, ..Text::default() }
}

fn chars(words: &str) -> TextPart {
    TextPart::Chars(Arc::from(words))
}

fn field(ix: u32, shown: &str) -> TextPart {
    TextPart::Fld { ix, text: Arc::from(shown) }
}

/// The words that are the master's are left to it when DiaCraft's data calls them so, a field of them whatever it shows. Those that say another thing than the master's stay the group's.
#[test]
fn the_words_that_the_data_calls_the_masters_are_left_to_the_master_that_has_them() {
    let words = || vec![TextPart::Cp(0), chars("Step "), field(0, "3")];
    assert!(!keeps_words(text(words()), Some(words()), true));
    assert!(!keeps_words(text(words()), Some(vec![TextPart::Cp(0), chars("Step "), field(0, "8")]), true), "the field shows the group's own number");
    assert!(keeps_words(text(words()), Some(words()), false), "the data does not call them the master's");
    for (what, of_master) in [
        ("no words", None),
        ("fewer", Some(vec![TextPart::Cp(0), chars("Step ")])),
        ("others", Some(vec![TextPart::Cp(0), chars("Stage "), field(0, "3")])),
        ("another field", Some(vec![TextPart::Cp(0), chars("Step "), field(1, "3")])),
    ] {
        assert!(keeps_words(text(words()), of_master, true), "the master has {what}");
    }
}
