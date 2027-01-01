//! What a drawing of moved shapes is as a file, beside what [`moved_shapes`] says the moves add.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellName, Connect, Document, ForeignData, FormulaSlot, Master, Media, Page, RawAttrs, Row, Section, Shape, ShapeList, ShapeType, Style,
    Text, TextPart, Value,
};

use super::{Moved, PLACE, moved_shapes};
use crate::write::{ContentSize, content_sizes};

/// How many drawings the sweeps look at.
const DRAWINGS: usize = 200;

/// Numbers by a fixed rule, so that a failure comes again.
struct Numbers(u64);

/// An edit of a drawing.
type Edit = fn(&mut Document);

impl Numbers {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        usize::try_from(self.0 % n as u64).unwrap()
    }

    /// A number as a cell may say it: short, long, below zero or with an exponent.
    fn text(&mut self) -> String {
        let n = f64::from(u32::try_from(self.below(1_000_000)).unwrap());
        match self.below(6) {
            0 => format!("{}", n % 10.0),
            1 => format!("{}", n / 7.0),
            2 => format!("-{}", n / 3.0),
            3 => format!("{n}E-6"),
            4 => "0".to_owned(),
            _ => format!("{:.9}", n / 1000.0),
        }
    }
}

fn set(shape: &mut Shape, name: &str, cell: Cell) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell);
}

fn length(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("IN")
}

/// An open line, or a closed triangle, that says nothing of whether it is filled.
fn path(open: bool) -> Arc<Section> {
    let mut path = Section::new("Geometry", Some(0));
    let points: &[(&str, &str)] = if open { &[("0", "0"), ("1", "1")] } else { &[("0", "0"), ("1", "0"), ("1", "1"), ("0", "0")] };
    for (at, (x, y)) in points.iter().enumerate() {
        let kind = if at == 0 { "MoveTo" } else { "LineTo" };
        path.append_row(Row::indexed(u32::try_from(at).unwrap() + 1, Some(kind), vec![("X", length(x)), ("Y", length(y))]));
    }
    Arc::new(path)
}

fn picture() -> Arc<ForeignData> {
    let media = Media { part: Arc::from("image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"\x89PNG\r\n\x1a\n"[..]) };
    Arc::new(ForeignData { attrs: RawAttrs::from_pairs([("ForeignType", "Bitmap")]), picture: Some(Arc::new(media)), ..ForeignData::default() })
}

/// A shape that some of the writer's passes give something to: a part of a text block, an open path, a picture with no box, a text with a mark, an instance of the master.
fn a_shape(r: &mut Numbers, id: &mut u32, depth: usize) -> Arc<Shape> {
    *id += 1;
    let mut shape = Shape::new(*id);
    for name in PLACE.into_iter().chain(["Width", "Height", "TxtWidth", "TxtPinY", "FillPattern"]) {
        if r.below(3) > 0 {
            let text = r.text();
            set(&mut shape, name, length(&text));
        }
    }
    if r.below(3) == 0 {
        set(&mut shape, "PinX", Cell::with_formula("Width*0.5", Some(Value::from_text("4"))));
    }
    for _ in 0..r.below(3) {
        let open = r.below(2) == 0;
        Arc::make_mut(&mut shape.sheet).sections.push(path(open));
    }
    match r.below(5) {
        0 => shape.master = Some(1),
        1 => {
            shape.kind = ShapeType::Foreign;
            shape.foreign = Some(picture());
        }
        2 => shape.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(1), TextPart::Chars(Arc::from("words"))], ..Text::default() })),
        3 if depth < 3 => {
            shape.kind = ShapeType::Group;
            shape.children = (0..=r.below(3)).map(|_| a_shape(r, id, depth + 1)).collect();
        }
        _ => {}
    }
    Arc::new(shape)
}

/// A master of a group whose member has a pin, a path and a part of a text block.
fn a_master() -> Master {
    let mut member = Shape::new(6);
    for (name, text) in [("PinX", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.25"), ("Width", "1"), ("Height", "0.5"), ("TxtHeight", "0.2")] {
        set(&mut member, name, length(text));
    }
    Arc::make_mut(&mut member.sheet).sections.push(path(true));
    let mut group = Shape::new(5);
    group.kind = ShapeType::Group;
    group.children = std::iter::once(Arc::new(member)).collect();
    Master { id: 1, shapes: std::iter::once(Arc::new(group)).collect(), ..Master::default() }
}

fn a_drawing(r: &mut Numbers) -> Document {
    let mut doc = Document::new_blank();
    let mut id = 0;
    doc.pages = (1..=2)
        .map(|page| Arc::new(Page { shapes: (0..=r.below(5)).map(|_| a_shape(r, &mut id, 0)).collect(), ..Page::new(page, &format!("Page-{page}")) }))
        .collect();
    doc.masters = std::iter::once(Arc::new(a_master())).collect();
    doc
}

/// Gives cells of the places of some of `shapes` another number, and changes more of a few of them when the edit is a `mixed` one.
fn edit_some(r: &mut Numbers, shapes: &mut ShapeList, mixed: bool) {
    for at in 0..shapes.len() {
        if r.below(3) == 0 {
            continue;
        }
        let shape = Arc::make_mut(shapes.get_mut(at).unwrap());
        for name in PLACE {
            if let Some(cell) = shape.sheet.cells.get(name).cloned() {
                let value = Some(Value::from_text(&r.text()));
                set(shape, name, Cell { value, ..cell });
            }
        }
        match r.below(12) {
            0 if mixed => {
                shape.text = Some(Arc::new(Text { parts: vec![TextPart::Pp(2), TextPart::Chars(Arc::from("other words"))], ..Text::default() }))
            }
            1 if mixed => Arc::make_mut(&mut shape.sheet).sections.push(path(true)),
            2 if mixed => set(shape, "Height", length("0.125")),
            3 if mixed => shape.master = None,
            _ => {}
        }
        edit_some(r, &mut shape.children, mixed);
    }
}

fn edited(r: &mut Numbers, doc: &Document, mixed: bool) -> Document {
    let mut next = doc.clone();
    for at in 0..next.pages.len() {
        edit_some(r, &mut Arc::make_mut(next.pages.get_mut(at).unwrap()).shapes, mixed);
    }
    next
}

fn first_shape(doc: &mut Document) -> &mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    Arc::make_mut(page.shapes.get_mut(0).unwrap())
}

/// The writer gives a moved shape what it gave it before: the parts have the same items, in a file made whole and in one saved into, and no more bytes than is said. Whatever else the edit did.
#[test]
fn a_drawing_whose_shapes_were_moved_is_as_large_a_file_as_it_was_but_for_the_longer_numbers() {
    let mut r = Numbers(0x9e37_79b9_7f4a_7c15);
    let (mut looked, mut given) = (0, 0);
    for n in 0..DRAWINGS {
        let before = a_drawing(&mut r);
        let next = edited(&mut r, &before, n % 2 == 1);
        let Some(Moved { unmoved, items, bytes }) = moved_shapes(&before, &next) else { continue };
        looked += 1;
        given += items;
        for whole in [None, Some(false)] {
            let sizes = |doc: &Document| -> Vec<ContentSize> { content_sizes(doc, whole).unwrap() };
            for (was, now) in sizes(&unmoved).iter().zip(sizes(&next)) {
                assert_eq!(now.items, was.items);
                assert!(now.bytes <= was.bytes + bytes, "{} bytes and {bytes} more said, and {} of the file", was.bytes, now.bytes);
            }
        }
    }
    assert!(
        looked > DRAWINGS / 2 && given > 0,
        "{looked} drawings, and an open path and a picture with no box are given cells when their shape was edited"
    );
}

/// A save into a file gives a shape that was edited the cells for other programs, which [`content_sizes`] counts for a file made whole alone.
#[test]
fn what_a_save_gives_a_shape_because_it_was_edited_is_said_with_its_move() {
    let mut line = Shape::new(1);
    set(&mut line, "PinX", length("1"));
    Arc::make_mut(&mut line.sheet).sections.push(path(true));
    let mut before = Document::new_blank();
    before.pages = std::iter::once(Arc::new(Page { shapes: std::iter::once(Arc::new(line)).collect(), ..Page::new(1, "Page") })).collect();
    let mut next = before.clone();
    set(first_shape(&mut next), "PinX", length("2.5"));
    let items = |whole| content_sizes(&next, whole).unwrap()[0].items;
    let said = moved_shapes(&before, &next).unwrap();
    let given = items(Some(false)) - items(None);
    assert!(given > 0 && said.items >= given, "{} said, and {given} given", said.items);
    assert!(said.bytes >= 2 + said.items, "the two digits and the text of the cell: {}", said.bytes);
}

/// A drawing whose first shape, a group, has a place, a width, a path and a member with a place, beside a shape that has a place.
fn a_group_and_a_box() -> Document {
    let mut group = Shape::new(1);
    group.kind = ShapeType::Group;
    for (name, text) in [("PinX", "1"), ("PinY", "2"), ("Width", "3")] {
        set(&mut group, name, length(text));
    }
    Arc::make_mut(&mut group.sheet).sections.push(path(true));
    let [mut member, mut other] = [2, 3].map(Shape::new);
    set(&mut member, "PinX", length("1"));
    set(&mut other, "PinX", length("5"));
    group.children = std::iter::once(Arc::new(member)).collect();
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(Page { shapes: [group, other].into_iter().map(Arc::new).collect(), ..Page::new(1, "Page") })).collect();
    doc.masters = std::iter::once(Arc::new(a_master())).collect();
    doc
}

fn shapes_of_the_page(doc: &mut Document) -> &mut ShapeList {
    &mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes
}

#[test]
fn a_shape_that_an_edit_did_more_to_than_move_it_is_not_a_moved_one() {
    let before = a_group_and_a_box();
    let mut moved = before.clone();
    set(first_shape(&mut moved), "PinX", length("10"));
    let said = moved_shapes(&before, &moved).expect("a move");
    assert_eq!((said.unmoved, said.bytes > 0), (before.clone(), true));
    assert!(moved_shapes(&before, &before).is_none(), "no edit");
    let edits: [(&str, Edit); 14] = [
        ("the width", |doc| set(first_shape(doc), "Width", length("4"))),
        ("a cell more", |doc| set(first_shape(doc), "LineWeight", length("1"))),
        ("a cell less", |doc| drop(Arc::make_mut(&mut first_shape(doc).sheet).cells.remove("PinY"))),
        ("a place that is no number", |doc| set(first_shape(doc), "PinY", length("Themed"))),
        ("a place with no value", |doc| set(first_shape(doc), "PinY", Cell { value: None, ..length("2") })),
        ("the formula of a place", |doc| set(first_shape(doc), "PinY", Cell::with_formula("Height*2", Some(Value::from_text("2"))).with_unit("IN"))),
        ("an inherited place", |doc| set(first_shape(doc), "PinY", Cell { formula: FormulaSlot::Inherit, ..length("2") })),
        ("the unit of a place", |doc| set(first_shape(doc), "PinY", length("2").with_unit("MM"))),
        ("a section", |doc| Arc::make_mut(&mut first_shape(doc).sheet).sections.push(path(false))),
        ("a row", |doc| {
            let sheet = Arc::make_mut(&mut first_shape(doc).sheet);
            Arc::make_mut(sheet.sections.last_mut().unwrap()).append_row(Row::indexed(9, Some("LineTo"), vec![("X", length("7"))]));
        }),
        ("a style", |doc| Arc::make_mut(&mut first_shape(doc).sheet).links.line = Some(3)),
        ("a text", |doc| first_shape(doc).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("new"))], ..Text::default() }))),
        ("a name", |doc| first_shape(doc).name = Some(Arc::from("Box"))),
        ("a member", |doc| first_shape(doc).children.push(Arc::new(Shape::new(99)))),
    ];
    for (what, edit) in edits {
        for start in [&before, &moved] {
            let mut next = start.clone();
            edit(&mut next);
            assert!(moved_shapes(&before, &next).is_none(), "{what}");
        }
    }
}

/// What an edit did beside its moves is still an edit of the drawing before, as it is without them.
#[test]
fn the_rest_of_an_edit_that_moved_shapes_is_left_as_it_is() {
    let before = a_group_and_a_box();
    let edits: [(&str, Edit); 8] = [
        ("another shape", |doc| set(Arc::make_mut(shapes_of_the_page(doc).get_mut(1).unwrap()), "Width", length("4"))),
        ("a shape more", |doc| shapes_of_the_page(doc).push(Arc::new(Shape::new(98)))),
        ("a shape less", |doc| drop(shapes_of_the_page(doc).remove(1))),
        ("a connection", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).unwrap()).connects.push(Connect { from_sheet: 1, to_sheet: 2, ..Connect::default() });
        }),
        ("a page", |doc| doc.pages.push(Arc::new(Page::new(9, "New")))),
        ("the name of the page", |doc| Arc::make_mut(doc.pages.get_mut(0).unwrap()).name = Arc::from("Other")),
        ("a master", |doc| Arc::make_mut(doc.masters.get_mut(0).unwrap()).shapes = ShapeList::new()),
        ("a style of the drawing", |doc| doc.styles.push(Arc::new(Style { id: 70, ..Style::default() }))),
    ];
    for (what, edit) in edits {
        let mut rest = before.clone();
        edit(&mut rest);
        assert!(moved_shapes(&before, &rest).is_none(), "{what}, and nothing moved");
        let mut next = rest.clone();
        set(first_shape(&mut next), "PinX", length("10"));
        let said = moved_shapes(&before, &next).unwrap_or_else(|| panic!("{what}, and a move"));
        assert_eq!(said.unmoved, rest, "{what}");
        let kept = said.unmoved.pages.get(0).unwrap().shapes.get(0).unwrap();
        assert!(Arc::ptr_eq(kept, before.pages.get(0).unwrap().shapes.get(0).unwrap()), "{what}: the shape is the very one of the drawing before");
    }
}

/// A member is found where its group is, whether or not the edit did more to the group.
#[test]
fn a_member_that_was_moved_is_taken_back_and_what_was_done_to_its_group_is_left() {
    let before = a_group_and_a_box();
    let mut rest = before.clone();
    set(first_shape(&mut rest), "Width", length("4"));
    for start in [&before, &rest] {
        let mut next = start.clone();
        set(Arc::make_mut(first_shape(&mut next).children.get_mut(0).unwrap()), "PinX", length("1.25"));
        assert_eq!(moved_shapes(&before, &next).expect("a member was moved").unmoved, *start);
    }
}

/// A walk of what an edit copied counts no shape of the drawing before that stands elsewhere on its page. So the old shape is not put back beside itself: one of the two would be counted by nobody.
#[test]
fn a_shape_whose_old_self_the_edit_put_elsewhere_is_not_a_moved_one() {
    let before = a_group_and_a_box();
    let old = Arc::clone(before.pages.get(0).unwrap().shapes.get(0).unwrap());
    let mut moved = before.clone();
    set(first_shape(&mut moved), "PinX", length("10"));
    let mut beside = moved.clone();
    shapes_of_the_page(&mut beside).push(Arc::clone(&old));
    let mut inside = moved.clone();
    Arc::make_mut(shapes_of_the_page(&mut inside).get_mut(1).unwrap()).children.push(old);
    for next in [beside, inside] {
        assert!(moved_shapes(&before, &next).is_none());
    }
}
