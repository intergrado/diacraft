use super::*;

/// The glue of the connectors to test is read in **one pass over the page's `Connect` rows**, whatever their number (a routing reads each end by a pass
/// of its own), the first row on either cell of an end is the one that counts, as for the routing, and the shapes the rows name are found in one walk of the page.
#[test]
fn the_glue_of_the_connectors_tested_is_one_pass_over_the_connect_rows_and_one_walk_of_the_page() {
    use std::sync::Arc;

    use diacraft_doc::{Connect, Connects};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let wires = 500_u32;
    let mut page = PageBuilder::new();
    for id in 1..=wires {
        page = page
            .shape(ShapeBuilder::new(id).cell_u("BeginX", "0", "IN").cell_u("BeginY", "0", "IN").cell_u("EndX", "1", "IN").cell_u("EndY", "1", "IN"));
    }
    let mut doc = DocBuilder::new().page(1, page.shape(ShapeBuilder::new(9_001)).shape(ShapeBuilder::new(9_002))).build();
    let glue = |from: u32, cell: &str, to: u32, part: u32| Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        to_sheet: to,
        to_part: Some(part),
        ..Connect::default()
    };
    let mut rows = Vec::new();
    for id in 1..=wires {
        rows.push(glue(id, "BeginX", 9_001, 100));
        // A second row on the same end: the first one counts.
        rows.push(glue(id, "BeginY", 9_002, 101));
        rows.push(glue(id, "EndY", 9_002, 3));
    }
    crate::draw::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    let tested: HashSet<u32> = (1..=wires / 2).collect();
    crate::tally::draw::reset();
    let mut located = Located::default();
    let crossings = EndIndex::new(&doc, 1, &tested, &mut located).unwrap();
    assert_eq!(crate::tally::draw::route_connect_rows_read(), 3 * wires as usize, "one pass over the rows");
    assert_eq!(crate::tally::draw::nodes_walked(), wires as usize + 2, "one walk of the page");
    assert_eq!(crossings.ends.len(), tested.len());
    for id in &tested {
        let [begin, end] = crossings.ends.get(id).copied().unwrap();
        assert_eq!(begin.map(|g| (g.to, g.part)), Some((9_001, Some(100))), "connector {id}");
        assert_eq!(end.map(|g| (g.to, g.part)), Some((9_002, Some(3))), "connector {id}");
    }
    assert!(located.get(&9_001).is_some() && located.get(&9_002).is_some());
    // Nothing to test: no pass at all.
    crate::tally::draw::reset();
    let none = EndIndex::new(&doc, 1, &HashSet::new(), &mut Located::default()).unwrap();
    assert!(none.ends.is_empty());
    assert_eq!(crate::tally::draw::route_connect_rows_read(), 0);
}

/// A connector in a group turned by a quarter turn leaves the shapes it is glued to on the sides the page shows, told in the group's frame, where its ends are: by a
/// connection point and by the whole of a shape alike.
#[test]
fn the_ways_out_of_a_connector_in_a_turned_group_are_told_in_the_groups_frame() {
    use std::sync::Arc;

    use diacraft_doc::{Connect, Connects, RowKey};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let box_at = |id: u32, pin: (&str, &str), way: &str| {
        let row = RowKey::Ix(0);
        ShapeBuilder::new(id)
            .cell("PinX", pin.0)
            .cell("PinY", pin.1)
            .cell("Width", "2")
            .cell("Height", "1")
            .cell("LocPinX", "1")
            .cell("LocPinY", "0.5")
            .row_cell("Connection", None, row.clone(), "X", if way == "1" { "2" } else { "0" })
            .row_cell("Connection", None, row.clone(), "Y", "0.5")
            .row_cell("Connection", None, row, "DirX", way)
    };
    // The boxes, the first's point on its right side and the second's on its left, and two connectors between those places: one glued by points and one to the wholes.
    let group = ShapeBuilder::new(1)
        .group()
        .cell("PinX", "5")
        .cell("PinY", "5")
        .cell("Width", "10")
        .cell("Height", "10")
        .cell("LocPinX", "5")
        .cell("LocPinY", "5")
        .cell("Angle", "1.5707963267948966")
        .child(box_at(2, ("2", "2"), "1"))
        .child(box_at(3, ("8", "5"), "-1"))
        .child(ShapeBuilder::new(4))
        .child(ShapeBuilder::new(5));
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let glue = |from: u32, cell: &str, to: u32, part: u32| Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        to_sheet: to,
        to_part: Some(part),
        ..Connect::default()
    };
    let rows = vec![glue(4, "BeginX", 2, 100), glue(4, "EndX", 3, 100), glue(5, "BeginX", 2, 3), glue(5, "EndX", 3, 3)];
    crate::draw::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    let mut located = Located::default();
    let mut index = EndIndex::new(&doc, 1, &[4, 5].into_iter().collect(), &mut located).unwrap();
    let reader = Reader::new(&doc);
    let (begin, end) = ((3.0, 2.0), (7.0, 5.0));
    for id in [4_u32, 5] {
        let connector = doc.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
        let (from, to) = index.end_facts(&reader, &located, &connector, id, begin, end);
        assert_eq!((from.dir, to.dir), (Some(crate::draw::route::Dir::Right), Some(crate::draw::route::Dir::Left)), "connector {id}");
        // The boxes are square to the group's frame, where the route is made.
        let quad = from.quad.unwrap();
        let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).abs() < 1.0e-9 && (p.1 - q.1).abs() < 1.0e-9;
        assert!([(1.0, 1.5), (3.0, 1.5), (3.0, 2.5), (1.0, 2.5)].into_iter().zip(quad).all(|(a, b)| near(a, b)), "connector {id}: {quad:?}");
    }
}
