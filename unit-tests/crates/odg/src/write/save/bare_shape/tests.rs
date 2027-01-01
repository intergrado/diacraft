use diacraft_doc::{Document, ShapeType};

use super::*;
use crate::Limits;

const BOX: &str = concat!(
    r#"<draw:rect draw:name="a box" svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="4cm"><text:p>words</text:p>"#,
    r#"<draw:glue-point draw:id="5" svg:x="1cm" svg:y="0cm"/></draw:rect>"#
);

/// A flat drawing with `page` on its page.
fn read(page: &str) -> Document {
    let file = format!(
        concat!(
            r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" "#,
            r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" "#,
            r#"xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
            r#"<office:body><office:drawing><draw:page draw:name="Page1">{}</draw:page></office:drawing></office:body></office:document>"#
        ),
        page
    );
    crate::read(file.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("not read: {e}")).0
}

/// The one shape of `page`.
fn only(page: &str) -> Arc<Shape> {
    let doc = read(page);
    let shapes = &doc.pages.get(0).unwrap().shapes;
    assert_eq!(shapes.len(), 1);
    Arc::clone(shapes.get(0).unwrap())
}

/// A shape keeps what it is, where it stands and its glue points, and nothing of its text, its look and its other sections.
#[test]
fn a_shape_keeps_what_it_is_where_it_stands_and_its_glue_points() {
    let whole = only(BOX);
    let left = bare(&whole, true);
    assert_eq!((left.id, &left.name, &left.kind), (whole.id, &whole.name, &whole.kind));
    for name in PLACE {
        assert_eq!(left.sheet.cell(name), whole.sheet.cell(name), "{name}");
    }
    assert!(whole.text.is_some() && left.text.is_none());
    assert!(left.sheet.cells.len() <= PLACE.len());
    let sections = |shape: &Shape, name: &str| {
        shape.sheet.sections.iter().filter(|section| (section.name.as_str() == "Connection") == (name == "points")).count()
    };
    assert_eq!((sections(&left, "others"), sections(&left, "points")), (0, sections(&whole, "points")));
    assert!(left.sheet.sections.iter().flat_map(|section| section.rows.iter()).all(|row| row.cells.is_empty()));
    let glue = |shape: &Shape| {
        let kept = shape.ext.get().map(|data| data.odf.kept.kept.iter().cloned().collect::<Vec<_>>()).unwrap_or_default();
        kept.into_iter().filter(|placed| matches!(&placed.node, RawNode::Element(e) if local_name(&e.name) == "glue-point")).count()
    };
    assert_eq!((glue(&whole), glue(&left)), (1, 1));
    assert_eq!(bare(&left, true), left, "what is left has no more to lose");
}

/// A group is measured in the units of its first member, which the element's sides were written in where its cells do not say them.
#[test]
fn a_shape_keeps_the_units_of_its_sides_and_no_others() {
    let whole = only(r#"<draw:rect svg:x="10px" svg:y="20px" svg:width="30px" svg:height="40px"/>"#);
    let left = bare(&whole, true);
    let units = |shape: &Shape| {
        let data = shape.ext.get().map(|data| data.odf.units.clone()).unwrap_or_default();
        data.iter().map(|(name, unit)| (name.to_owned(), unit.to_owned())).collect::<Vec<_>>()
    };
    assert!(units(&whole).iter().any(|(name, _)| name == "svg:x"), "{:?}", units(&whole));
    let sides = |list: Vec<(String, String)>| list.into_iter().filter(|(name, _)| SIDES.contains(&name.as_str())).collect::<Vec<_>>();
    assert_eq!(sides(units(&whole)).len(), 2);
    assert_eq!(units(&left), sides(units(&whole)));
    assert_eq!(bare(&left, true), left);
}

/// A shape whose element says no outline is still one that was read, as a form control with a look of its own is.
#[test]
fn a_shape_that_was_read_stays_one_that_was_read() {
    let mut whole = Shape::clone(&only(BOX));
    let attrs = RawAttrs::from_pairs([("draw:fill", "bitmap"), ("draw:fill-image-name", "Bricks")]);
    whole.ext.make_mut().odf.held = vec![Held { group: HeldGroup::Fill, stamp: None, attrs, kept: Passthrough::new() }];
    let held = |shape: &Shape| shape.ext.get().map_or(0, |data| data.odf.held.len());
    let left = bare(&whole, true);
    assert_eq!(held(&left), 1);
    assert!(left.ext.get().unwrap().odf.held.iter().all(|held| held.attrs.is_empty() && held.kept.is_empty()));
    assert_eq!(bare(&left, true), left);
}

/// The layer that an element names stays where the session knows nothing of it. That of every shape does not, and neither does one that the shape's cell says.
#[test]
fn the_layer_that_no_cell_says_stays() {
    let layer = |shape: &Shape| {
        let held = shape.ext.get().map(|data| data.odf.held.clone()).unwrap_or_default();
        held.iter().find_map(|held| held.attrs.get("draw:layer").map(str::to_owned))
    };
    let on = |name: &str| Shape::clone(&only(&format!(r#"<draw:line draw:layer="{name}" svg:x1="1cm" svg:y1="2cm" svg:x2="3cm" svg:y2="4cm"/>"#)));
    for (name, stays) in [("controls", true), ("measurelines", true), ("layout", false)] {
        let whole = on(name);
        assert_eq!(layer(&whole).as_deref(), Some(name));
        let left = bare(&whole, false);
        assert_eq!(layer(&left).as_deref(), stays.then_some(name));
        assert_eq!(bare(&left, false), left);
        assert_eq!(AsRead::of(&left).unwrap().element, "line");
    }
    let mut moved = on("controls");
    Arc::make_mut(&mut moved.sheet).cells.insert(diacraft_doc::CellName::new("LayerMember"), Cell::with_formula("0", None));
    assert_eq!(layer(&bare(&moved, false)), None);
}

/// A formula that names a shape stays, wherever it is, with the key of its row: a group that one names says its `ID` in its entry. No other formula does.
#[test]
fn the_formulas_that_name_a_shape_stay() {
    let mut whole = Shape::clone(&only(BOX));
    let sheet = Arc::make_mut(&mut whole.sheet);
    let formula = |text: &str| Cell::with_formula(text, None);
    let row = |name: &str, text: &str| {
        let cells = [(diacraft_doc::CellName::new("Value"), formula(text))].into_iter().collect();
        Arc::new(Row { name: Some(Arc::from(name)), cells, ..Row::default() })
    };
    sheet.cells.insert(diacraft_doc::CellName::new("TxtWidth"), formula("GUARD(sheet.7!Width)"));
    sheet.cells.insert(diacraft_doc::CellName::new("TxtHeight"), formula("Height*1"));
    let rows = [row("Other", "Width*2"), row("Span", "Sheet.7!Width")].into_iter().collect();
    sheet.insert_section(sheet.sections.len(), Arc::new(Section { rows, ..Section::new("User", None) }));
    let left = bare(&whole, true);
    assert_eq!(left.sheet.cell("TxtWidth"), whole.sheet.cell("TxtWidth"));
    assert!(left.sheet.cell("TxtHeight").is_none());
    let user = left.sheet.sections.iter().find(|section| section.name.as_str() == "User").unwrap();
    assert_eq!(user.rows.iter().map(|row| row.name.as_deref()).collect::<Vec<_>>(), [Some("Span")]);
    assert_eq!(user.rows.iter().next().unwrap().cells.get("Value"), Some(&formula("Sheet.7!Width")));
    assert_eq!(bare(&left, true), left);
}

/// The writer's own read of the element, which says what element a shape is, is the same.
#[test]
fn the_element_a_shape_was_read_from_is_told_as_before() {
    for page in [
        BOX,
        r#"<draw:ellipse svg:x="1cm" svg:y="2cm" svg:width="3cm" svg:height="4cm"/>"#,
        r#"<draw:line svg:x1="1cm" svg:y1="2cm" svg:x2="3cm" svg:y2="4cm"/>"#,
        r#"<draw:polygon svg:x="1cm" svg:y="1cm" svg:width="2cm" svg:height="2cm" svg:viewBox="0 0 10 10" draw:points="0,0 10,0 5,10"/>"#,
    ] {
        let whole = only(page);
        let element = |shape: &Shape| AsRead::of(shape).ok().map(|read| read.element);
        assert_eq!(element(&bare(&whole, true)), element(&whole), "{page}");
    }
}

/// A group keeps all that is its own, since DiaCraft's document file is planned by what the markup gives it, and its members keep little.
#[test]
fn a_group_keeps_its_own_and_its_members_are_bare() {
    let whole = only(&format!(r#"<draw:g draw:name="outer"><draw:g draw:name="inner">{BOX}</draw:g>{BOX}</draw:g>"#));
    let left = bare(&whole, true);
    let own = |group: &Shape| Shape { children: ShapeList::default(), ..group.clone() };
    assert_eq!(own(&left), own(&whole));
    assert_eq!(left.children.len(), 2);
    let inner = |shape: &Shape| shape.children.iter().find(|member| is_group(member)).cloned().unwrap();
    assert_eq!(own(&inner(&left)), own(&inner(&whole)));
    assert_eq!(**inner(&left).children.get(0).unwrap(), bare(inner(&whole).children.get(0).unwrap(), true));
}

/// A deleted-member marker is put back as it is.
#[test]
fn a_deleted_member_marker_stays_whole() {
    let marker = Shape { del: true, ..Shape::clone(&only(BOX)) };
    assert_eq!(bare(&marker, true), marker);
}

/// A picture stays one, and none of its bytes stays.
#[test]
fn a_picture_stays_a_picture_with_no_bytes() {
    let picture = Media { part: Arc::from("Pictures/a.png"), content_type: Arc::from("image/png"), bytes: Arc::from(vec![7u8; 500]) };
    let shown = ForeignData { picture: Some(Arc::new(picture)), ..ForeignData::default() };
    let whole = Shape { id: 3, kind: ShapeType::Foreign, foreign: Some(Arc::new(shown)), ..Shape::default() };
    let left = bare(&whole, true);
    assert!(is_new_picture(&left));
    assert_eq!(left.foreign.as_ref().and_then(|f| f.picture.as_ref()).map(|p| p.bytes.len()), Some(0));
}

/// The weight of a page is that of its shapes when they are bare, which is less than what they weigh whole, and more with each shape.
#[test]
fn the_weight_of_a_page_is_that_of_its_bare_shapes() {
    let weigh = |boxes: usize| {
        let doc = read(&BOX.repeat(boxes));
        let page = doc.pages.get(0).unwrap();
        (weight(page, true), growth(&figures::of_shapes(page.shapes.iter()), &Figures::default()))
    };
    let ((none, _), (one, whole), (three, _)) = (weigh(0), weigh(1), weigh(3));
    assert_eq!((none, three), (0, 3 * one));
    assert!(one > 0 && one < whole, "{one} of {whole}");
}

/// Where nothing asks where a shape stands, it keeps no cell and no unit, and is of the element that it was read from all the same.
#[test]
fn a_shape_whose_place_nothing_asks_for_keeps_no_cell() {
    for page in [BOX, r#"<draw:line svg:x1="10px" svg:y1="2cm" svg:x2="3cm" svg:y2="4cm"/>"#] {
        let whole = only(page);
        let left = bare(&whole, false);
        assert!(left.sheet.cells.is_empty() && !whole.sheet.cells.is_empty(), "{page}");
        assert!(left.ext.get().unwrap().odf.units.is_empty(), "{page}");
        let element = |shape: &Shape| AsRead::of(shape).ok().map(|read| read.element);
        assert_eq!(element(&left), element(&whole), "{page}");
        assert_eq!(bare(&bare(&whole, true), false), left, "{page}");
        assert_eq!((left.id, &left.name, &left.kind), (whole.id, &whole.name, &whole.kind));
    }
}

/// A formula that names a shape stays without the places too, and asks for them.
#[test]
fn a_page_asks_for_places_when_something_on_it_is_tied_to_a_shape() {
    let asks = |doc: &Document| asks_for_places(doc.pages.get(0).unwrap());
    let plain = read(&BOX.repeat(3));
    assert!(!asks(&plain));
    assert!(asks(&read(&format!("{BOX}<draw:g>{BOX}</draw:g>"))), "a group");
    let naming = || (diacraft_doc::CellName::new("Ref"), Cell::with_formula("Sheet.1!Width", None));
    let with = |change: &dyn Fn(&mut Page)| {
        let mut doc = plain.clone();
        change(Arc::make_mut(doc.pages.get_mut(0).unwrap()));
        doc
    };
    let on_a_shape = |change: &dyn Fn(&mut Sheet)| with(&|page| change(Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(1).unwrap()).sheet)));
    let by_a_cell = on_a_shape(&|sheet| sheet.cells.extend([naming()]));
    let by_a_row = on_a_shape(&|sheet| {
        let row = Row { name: Some(Arc::from("Span")), cells: [naming()].into_iter().collect(), ..Row::default() };
        let rows = [Arc::new(row)].into_iter().collect();
        sheet.insert_section(sheet.sections.len(), Arc::new(Section { rows, ..Section::new("User", None) }));
    });
    let by_the_page = with(&|page| Arc::make_mut(&mut page.sheet).cells.extend([naming()]));
    let glued = with(&|page| page.connects.push(diacraft_doc::Connect::default()));
    for (what, doc) in [("a cell", &by_a_cell), ("a row", &by_a_row), ("the page", &by_the_page), ("a connection", &glued)] {
        assert!(asks(doc), "{what}");
    }
    let named = by_a_cell.pages.get(0).unwrap().shapes.get(1).unwrap();
    assert_eq!(bare(named, false).sheet.cells.keys().map(diacraft_doc::CellName::as_str).collect::<Vec<_>>(), ["Ref"]);
}

/// A shape with no cell makes no node of cells, and is not priced for one, a member of a group no more than a shape of the page.
#[test]
fn a_shape_with_no_cell_is_priced_without_a_node_of_cells() {
    let doc = read(BOX);
    let page = doc.pages.get(0).unwrap();
    assert!(weight(page, false) * 2 < weight(page, true), "{} of {}", weight(page, false), weight(page, true));
    let node = SECTION_CELLS as u64 * ITEM_BYTES;
    let plain = |shape: &Shape| growth(&figures::of_shapes([&Arc::new(shape.clone())]), &Figures::default());
    let left = bare(page.shapes.get(0).unwrap(), false);
    assert_eq!(price([&Arc::new(left.clone())]), plain(&left) - node);
    let group = Shape { children: [Arc::new(left.clone()), Arc::new(left)].into_iter().collect(), ..Shape::default() };
    assert_eq!(price([&Arc::new(group.clone())]), plain(&group) - 3 * node);
}

/// A group is measured in the units its first member was written in, so a save finds the same units of a group whose members are bare.
#[test]
fn a_bare_member_keeps_the_units_its_group_is_measured_in() {
    let member = r#"<draw:rect svg:x="10px" svg:y="20px" svg:width="30px" svg:height="40px" draw:corner-radius="2px"/>"#;
    let doc = read(&format!(r#"<draw:g draw:name="one">{member}</draw:g>"#));
    let page = doc.pages.get(0).unwrap();
    let whole = page.shapes.get(0).unwrap();
    let left = bare(whole, true);
    let names = |group: &Shape| {
        let member = group.children.iter().next().unwrap();
        member.ext.get().map(|data| data.odf.units.iter().map(|(name, _)| name.to_owned()).collect::<Vec<_>>()).unwrap_or_default()
    };
    assert_eq!(names(&left), ["svg:width", "svg:height"], "of {:?}", names(whole));
    let units = |group: &Shape| crate::ext::units::groups::of_group(group, &Sheet::default(), page, &Default::default(), false).text();
    assert_eq!(units(&left), units(whole));
}
