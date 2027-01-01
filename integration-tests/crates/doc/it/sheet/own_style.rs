//! A shape's own style goes before its master: the four places a cell of a family is looked for on, and what leaves the order as it is.

use diacraft_doc::{CellAddr, CellClass, Document, Family, Owner, Resolved, Resolver, RowKey, SectionKey, ShapeRef, SheetRef, Source, Warnings};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};

/// A cell of each family that sits directly under a sheet, with the links that name `id` for that family alone.
const FAMILIES: [(Family, &str); 3] = [(Family::Line, "LineWeight"), (Family::Fill, "FillPattern"), (Family::Text, "LeftMargin")];

/// The root, style 1 of the master's shape and style 2 of the instance, each with or without the cell, for one family.
struct Places {
    family: Family,
    cell: &'static str,
    own: bool,
    own_style: bool,
    master: bool,
    masters_style: bool,
}

fn linked(family: Family, id: u32) -> [Option<u32>; 3] {
    [(Family::Line), (Family::Fill), (Family::Text)].map(|at| (at == family).then_some(id))
}

fn on_page(path: &[u32]) -> SheetRef {
    SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: path.to_vec() })
}

fn of_master(path: &[u32]) -> Source {
    Source::Master(ShapeRef { owner: Owner::Master(1), path: path.to_vec() })
}

fn of_style(family: Family, id: u32) -> Source {
    Source::Style { id, family: Some(family) }
}

/// Where the formula of `addr` was found, and the value read.
fn found(doc: &Document, path: &[u32], addr: &CellAddr) -> (Source, Option<String>) {
    let read: Resolved<'_> = Resolver::new(doc).resolve(&on_page(path), addr).unwrap();
    (read.formula.source.clone(), read.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()))
}

fn direct(doc: &Document, cell: &str) -> (Source, Option<String>) {
    found(doc, &[0], &CellAddr::direct(cell))
}

fn said(source: Source, value: &str) -> (Source, Option<String>) {
    (source, Some(value.to_owned()))
}

fn places(at: &Places) -> Document {
    let style = |id: u32, holds: bool, value: &str| {
        let style = StyleBuilder::new();
        (id, if holds { style.cell(at.cell, value) } else { style })
    };
    let holds = |shape: ShapeBuilder, holds: bool, value: &str| if holds { shape.cell(at.cell, value) } else { shape };
    let [line, fill, text] = linked(at.family, 1);
    let master = holds(ShapeBuilder::new(5).links(line, fill, text), at.master, "3");
    let [line, fill, text] = linked(at.family, 2);
    let shape = holds(ShapeBuilder::new(10).master(1).links(line, fill, text), at.own, "1");
    let (one, theirs) = style(1, at.masters_style, "4");
    let (two, own) = style(2, at.own_style, "2");
    DocBuilder::new()
        .style(one, theirs)
        .style(two, own)
        .master(1, MasterBuilder::new().shape(master))
        .page(1, PageBuilder::new().shape(shape))
        .build()
}

#[test]
fn a_cell_of_each_family_is_looked_for_on_the_shape_its_style_the_master_and_the_masters_style() {
    for (family, cell) in FAMILIES {
        let all = Places { family, cell, own: true, own_style: true, master: true, masters_style: true };
        assert_eq!(direct(&places(&all), cell), said(Source::Local, "1"), "{cell}: the shape's own cell");
        let all = Places { own: false, ..all };
        assert_eq!(direct(&places(&all), cell), said(of_style(family, 2), "2"), "{cell}: its own style, before the master's cell");
        let all = Places { own_style: false, ..all };
        assert_eq!(direct(&places(&all), cell), said(of_master(&[0]), "3"), "{cell}: the master, where no style of the shape's own says it");
        let all = Places { master: false, ..all };
        assert_eq!(direct(&places(&all), cell), said(of_style(family, 1), "4"), "{cell}: the style of the master's shape");
        let none = Places { masters_style: false, ..all };
        assert_eq!(direct(&places(&none), cell).0, Source::Default, "{cell}: nowhere");
    }
}

/// A master's shape on style 1 that holds a line of 0.02 with an end of 4, and an instance on `link`. Style 2 is based on style 3, and that one on the root.
fn on_styles(link: Option<u32>, two: StyleBuilder, three: StyleBuilder) -> Document {
    let master = ShapeBuilder::new(5).links(Some(1), Some(1), Some(1)).cell("LineWeight", "0.02").cell("EndArrow", "4").cell("LineCap", "2");
    DocBuilder::new()
        .root(|root| root.cell("LineWeight", "0.01").cell("EndArrow", "0"))
        .style(1, StyleBuilder::new().links(Some(0), Some(0), Some(0)).cell("LineWeight", "0.03"))
        .style(2, two.links(Some(3), Some(3), Some(3)))
        .style(3, three.links(Some(0), Some(0), Some(0)))
        .master(1, MasterBuilder::new().shape(master))
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(link, None, None)))
        .build()
}

#[test]
fn a_style_that_the_shapes_own_style_is_based_on_goes_before_the_master_and_so_does_the_root() {
    let line = |id| of_style(Family::Line, id);
    let by_parent = on_styles(Some(2), StyleBuilder::new(), StyleBuilder::new().cell("LineWeight", "0.05"));
    assert_eq!(direct(&by_parent, "LineWeight"), said(line(3), "0.05"));
    assert_eq!(direct(&by_parent, "EndArrow"), said(line(0), "0"), "the root holds what the two styles do not");
    let by_root = on_styles(Some(2), StyleBuilder::new(), StyleBuilder::new());
    assert_eq!(direct(&by_root, "LineWeight"), said(line(0), "0.01"));
    // A link to the root itself is one like any other.
    let on_root = on_styles(Some(0), StyleBuilder::new(), StyleBuilder::new());
    assert_eq!(direct(&on_root, "EndArrow"), said(line(0), "0"));
    assert_eq!(direct(&on_root, "LineCap"), said(of_master(&[0]), "2"), "no style holds it, the root among them");
}

/// The link is what counts, and not the style that it names.
#[test]
fn a_link_that_says_the_masters_style_again_goes_before_the_master_too() {
    let plain = StyleBuilder::new;
    let none = on_styles(None, plain(), plain());
    assert_eq!((direct(&none, "LineWeight"), direct(&none, "EndArrow")), (said(of_master(&[0]), "0.02"), said(of_master(&[0]), "4")));
    let again = on_styles(Some(1), plain(), plain());
    let line = |id| of_style(Family::Line, id);
    assert_eq!((direct(&again, "LineWeight"), direct(&again, "EndArrow")), (said(line(1), "0.03"), said(line(0), "0")));
    // A master's shape with no link, and an instance on the root.
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).cell("EndArrow", "4"));
    let page = PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(Some(0), None, None));
    let doc = DocBuilder::new().root(|root| root.cell("EndArrow", "0")).master(1, master).page(1, page).build();
    assert_eq!(direct(&doc, "EndArrow"), said(line(0), "0"));
}

#[test]
fn a_link_of_one_family_does_nothing_to_the_others() {
    let held = |sheet: StyleBuilder, value: &str| sheet.cell("LineWeight", value).cell("FillPattern", value).cell("LeftMargin", value);
    let master = ShapeBuilder::new(5).links(Some(1), Some(1), Some(1)).cell("LineWeight", "3").cell("FillPattern", "3").cell("LeftMargin", "3");
    for (family, cell) in FAMILIES {
        let [line, fill, text] = linked(family, 2);
        let doc = DocBuilder::new()
            .style(1, held(StyleBuilder::new(), "4"))
            .style(2, held(StyleBuilder::new(), "2"))
            .master(1, MasterBuilder::new().shape(master.clone()))
            .page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(line, fill, text)))
            .build();
        for (other, name) in FAMILIES {
            let wanted = if other == family { said(of_style(family, 2), "2") } else { said(of_master(&[0]), "3") };
            assert_eq!(direct(&doc, name), wanted, "a link for {cell} alone, read at {name}");
        }
    }
}

#[test]
fn a_member_of_an_instance_goes_by_its_own_link_and_the_shape_it_stands_for() {
    let member = |id: u32, weight: &str| ShapeBuilder::new(id).links(Some(1), None, None).cell("LineWeight", weight);
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).group().child(member(6, "0.02")).child(member(7, "0.04")));
    let group = ShapeBuilder::new(10)
        .master(1)
        .group()
        .links(Some(2), None, None)
        .child(ShapeBuilder::new(11).master_shape(6))
        .child(ShapeBuilder::new(12).master_shape(7).links(Some(2), None, None));
    let doc = DocBuilder::new()
        .style(1, StyleBuilder::new().cell("LineWeight", "0.03"))
        .style(2, StyleBuilder::new().cell("LineWeight", "0.05"))
        .master(1, master)
        .page(1, PageBuilder::new().shape(group))
        .build();
    let weight = CellAddr::direct("LineWeight");
    assert_eq!(found(&doc, &[0, 0], &weight), said(of_master(&[0, 0]), "0.02"), "the link of the group is not the member's");
    assert_eq!(found(&doc, &[0, 1], &weight), said(of_style(Family::Line, 2), "0.05"));
}

#[test]
fn a_style_that_leaves_the_family_out_is_no_link() {
    let left_out = || StyleBuilder::new().cell("EnableLineProps", "0").cell("LineWeight", "0.05");
    let doc = on_styles(Some(2), left_out(), StyleBuilder::new().cell("LineWeight", "0.06"));
    assert_eq!(direct(&doc, "LineWeight"), said(of_master(&[0]), "0.02"));
    assert_eq!(direct(&doc, "EndArrow"), said(of_master(&[0]), "4"));
    // The style of the master's shape answers what that shape does not hold, as for a shape with no link.
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).links(Some(1), None, None));
    let doc = DocBuilder::new()
        .style(1, StyleBuilder::new().cell("LineWeight", "0.03"))
        .style(2, left_out())
        .master(1, master)
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(Some(2), None, None)))
        .build();
    assert_eq!(direct(&doc, "LineWeight"), said(of_style(Family::Line, 1), "0.03"));
}

#[test]
fn a_link_to_a_style_that_is_not_there_leaves_the_master_and_warns() {
    let doc = on_styles(Some(77), StyleBuilder::new(), StyleBuilder::new());
    assert_eq!(direct(&doc, "LineWeight"), said(of_master(&[0]), "0.02"));
    let resolver = Resolver::new(&doc);
    // `LinePattern` is nowhere, so the walk goes to its end.
    let nowhere = resolver.resolve(&on_page(&[0]), &CellAddr::direct("LinePattern")).unwrap();
    assert!(nowhere.warnings.contains(Warnings::DANGLING_STYLE), "{:?}", nowhere.warnings);
}

#[test]
fn a_row_takes_the_cells_of_the_style_and_a_row_that_no_style_has_is_the_masters() {
    let letters = |ix: u32, cell: &str| CellAddr::in_row("Character", None, RowKey::Ix(ix), cell);
    let row = |sheet: ShapeBuilder, ix: u32, cell: &str, value: &str| sheet.row_cell("Character", None, RowKey::Ix(ix), cell, value);
    let master = row(row(row(ShapeBuilder::new(5).links(None, None, Some(1)), 0, "Size", "10"), 0, "Style", "1"), 1, "Size", "8");
    let big = StyleBuilder::new().row_cell("Character", None, RowKey::Ix(0), "Size", "24").row_cell("Character", None, RowKey::Ix(0), "Case", "2");
    let doc = DocBuilder::new()
        .style(1, StyleBuilder::new().row_cell("Character", None, RowKey::Ix(0), "Size", "12"))
        .style(2, big)
        .master(1, MasterBuilder::new().shape(master))
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(None, None, Some(2))))
        .build();
    let text = |id| of_style(Family::Text, id);
    assert_eq!(found(&doc, &[0], &letters(0, "Size")), said(text(2), "24"));
    assert_eq!(found(&doc, &[0], &letters(0, "Style")), said(of_master(&[0]), "1"), "the style does not say it");
    assert_eq!(found(&doc, &[0], &letters(1, "Size")), said(of_master(&[0]), "8"), "the second run of the master's text");
    let rows = Resolver::new(&doc).effective_rows(&on_page(&[0]), &SectionKey::new("Character", None)).unwrap();
    let names = |ix: usize| rows[ix].cells.iter().map(|(name, _)| name.as_str().to_owned()).collect::<Vec<_>>();
    assert_eq!((rows.len(), names(0), names(1)), (2, vec!["Case".to_owned(), "Size".into(), "Style".into()], vec!["Size".to_owned()]));
}

#[test]
fn a_formula_of_the_own_style_is_worked_out_on_the_shape_and_names_no_shape_of_the_master() {
    let two = StyleBuilder::new().formula("LineWeight", "Height*0.1", "0.05");
    let doc = on_styles(Some(2), two, StyleBuilder::new());
    let resolver = Resolver::new(&doc);
    let read = resolver.resolve(&on_page(&[0]), &CellAddr::direct("LineWeight")).unwrap();
    assert_eq!(read.formula.cell.and_then(|cell| cell.formula.text()), Some("Height*0.1"));
    assert_eq!((read.on.clone(), read.rebind.clone()), (on_page(&[0]), None));
}

#[test]
fn places_sizes_and_outlines_go_by_the_master_alone() {
    let style = StyleBuilder::new().cell("Width", "9").row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "9");
    let master = ShapeBuilder::new(5).links(Some(1), Some(1), Some(1)).cell("Width", "2").row_cell("Geometry", Some(0), RowKey::Ix(1), "X", "1");
    let doc = DocBuilder::new()
        .style(1, StyleBuilder::new())
        .style(2, style)
        .master(1, MasterBuilder::new().shape(master))
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1).links(Some(2), Some(2), Some(2))))
        .build();
    assert_eq!(direct(&doc, "Width"), said(of_master(&[0]), "2"));
    assert_eq!(found(&doc, &[0], &CellAddr::in_row("Geometry", Some(0), RowKey::Ix(1), "X")), said(of_master(&[0]), "1"));
}

#[test]
fn the_sheets_of_a_cell_are_listed_in_the_order_they_are_asked() {
    let line = |id| of_style(Family::Line, id);
    let places = |link: Option<u32>| {
        let doc = on_styles(link, StyleBuilder::new(), StyleBuilder::new());
        let resolver = Resolver::new(&doc);
        let layers = resolver.lookup_layers(&on_page(&[0]), CellClass::LineFamily).unwrap();
        layers.into_iter().map(|(place, _)| place).collect::<Vec<_>>()
    };
    assert_eq!(places(Some(2)), vec![Source::Local, line(2), line(3), line(0), of_master(&[0]), line(1), line(0)]);
    assert_eq!(places(None), vec![Source::Local, of_master(&[0]), line(1), line(0)]);
}

/// What a read costs a shape with no link of its own: the sheets it was looked for on before, and no walk of a style more.
#[test]
fn a_shape_with_no_link_of_its_own_is_read_on_no_more_sheets() {
    let doc = on_styles(None, StyleBuilder::new(), StyleBuilder::new());
    let resolver = Resolver::new(&doc);
    let walked = |cell: &str| {
        let before = resolver.sheets_walked();
        assert!(resolver.resolve(&on_page(&[0]), &CellAddr::direct(cell)).is_some());
        resolver.sheets_walked() - before
    };
    assert_eq!((walked("LineWeight"), walked("LinePattern")), (1, 3), "the master's shape, and that, its style and the root");
}
