//! The third tag, the types of a newer build and the named rows of a stamp, what crafted inputs cost, and the timed yardstick.

use super::*;

// ---------------------------------------------------------------------------------------------------------------- the third tag, and the types

#[test]
fn a_part_a_newer_build_wrote_is_held_under_a_third_tag() {
    // Placement note 11 (Call 19): an unknown-role part of a newer `.diacraft` is held in `Document.parts` under `Native`.
    let tags = [Format::Vsdx, Format::Odf, Format::Native];
    for (i, a) in tags.iter().enumerate() {
        for (j, b) in tags.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
    let part = Part {
        format: Format::Native,
        name: text("extras/newer.bin"),
        media_type: text("application/vnd.example.newer"),
        role: PartRole::Other,
        manifest: RawAttrs::from_pairs([("role", "newer-role")]),
        rels: Arc::new(Vec::new()),
        bytes: Arc::from(&[0_u8, 1, 2][..]),
    };
    let mut doc = Document::new_blank();
    doc.parts.push(Arc::new(part.clone()));
    assert_eq!(doc.parts.get(0).map(|p| p.as_ref()), Some(&part));
    let _ = VsdxRest::default();
}

#[test]
fn the_roles_are_distinct_values() {
    let roles = [
        PartRole::Thumbnail,
        PartRole::MacroProject,
        PartRole::MacroSignature,
        PartRole::MacroData,
        PartRole::Embedding,
        PartRole::ObjectFile,
        PartRole::ObjectReplacement,
        PartRole::Signature,
        PartRole::CustomXml,
        PartRole::Font,
        PartRole::Other,
    ];
    for (i, a) in roles.iter().enumerate() {
        for (j, b) in roles.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
}

#[test]
fn fifty_thousand_parts_of_nothing_cost_the_check_no_walk_of_them() {
    // The cap is a length test: the parts are not walked, however many.
    let one = a_part("/a.bin");
    let mut doc = Document::new_blank();
    doc.parts = std::iter::repeat_n(Arc::clone(&one), MAX_PARTS).collect();
    work::reset();
    assert_eq!(doc.check_limits(), Ok(()));
    assert_eq!(work::limit_items(), 0, "no part and no definition is examined");
    // Many parts do not make a definition count cost anything either: nothing is held for the document's ODF data.
    assert!(doc.ext.get().is_none());
}

#[test]
fn six_families_at_the_cap_cost_one_pass_and_an_overflow_stops_at_the_first_item_past_it() {
    let element = an_element();
    let all: Vec<Definition> = FAMILIES.iter().flat_map(|(f, _)| (0..MAX_DEFINITIONS).map(|_| a_definition(*f, &element))).collect();
    let doc = doc_with_definitions(all);
    work::reset();
    assert_eq!(doc.check_limits(), Ok(()));
    assert_eq!(work::limit_items(), 6 * 65_536, "one pass, each definition looked at once");
    // A hostile list of ten times the cap in one family: the check ends at the item that breaks it, and the rest of the list is never read.
    let hostile: Vec<Definition> = (0..10 * MAX_DEFINITIONS).map(|_| a_definition(DefFamily::Marker, &element)).collect();
    let doc = doc_with_definitions(hostile);
    work::reset();
    assert_eq!(doc.check_limits(), Err(DocError::Limit { what: "marker definitions", max: 65_536 }));
    assert_eq!(work::limit_items(), 65_537, "stopped at the first item past the cap");
    // Interleaved families, the worst case for a count by family: a pass of at most 6 x the cap and one, whichever family is first to pass.
    let mut mixed: Vec<Definition> = Vec::new();
    for _ in 0..MAX_DEFINITIONS {
        for (f, _) in FAMILIES {
            mixed.push(a_definition(f, &element));
        }
    }
    mixed.push(a_definition(DefFamily::FillImage, &element));
    let doc = doc_with_definitions(mixed);
    work::reset();
    assert_eq!(doc.check_limits(), Err(DocError::Limit { what: "fill image definitions", max: 65_536 }));
    assert_eq!(work::limit_items(), 6 * 65_536 + 1);
}

#[test]
fn a_shape_holding_a_hundred_thousand_held_items_costs_the_check_nothing() {
    let attrs = RawAttrs::from_pairs([("draw:fill", "hatch")]);
    let held = Held { group: HeldGroup::Fill, stamp: Some(Stamp(7)), attrs, kept: Passthrough::new() };
    let mut shape = Shape::new(1);
    shape.ext.make_mut().odf.held = std::iter::repeat_n(held, 100_000).collect();
    let mut page = Page::new(1, "p");
    page.shapes.push(Arc::new(shape));
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    work::reset();
    assert_eq!(doc.check_limits(), Ok(()));
    assert_eq!(work::limit_items(), 0, "the check does not read held values");
    // An undo step is a clone: it shares the 100,000 items and copies a pointer.
    let step = doc.clone();
    let (a, b) = (doc.pages.get(0).unwrap().shapes.get(0).unwrap(), step.pages.get(0).unwrap().shapes.get(0).unwrap());
    assert!(Arc::ptr_eq(a, b));
    assert_eq!(doc, step);
}

#[test]
fn a_chain_of_nested_groups_each_holding_the_same_slot_shares_it() {
    // 200 levels, each holding the one slot of 10,000 held items. Cloning the chain and comparing it costs the levels, not the items.
    let mut slot: Ext<OdfShape> = Ext::default();
    slot.make_mut().odf.held =
        (0..10_000).map(|i| Held { group: HeldGroup::Line, stamp: Some(Stamp(i)), attrs: RawAttrs::new(), kept: Passthrough::new() }).collect();
    let mut inner = diacraft_doc::ShapeList::new();
    for level in (0..diacraft_doc::MAX_SHAPE_DEPTH - 1).rev() {
        let mut shape = Shape::new(u32::try_from(level).unwrap() + 1);
        shape.ext = slot.clone();
        shape.children = inner;
        inner = diacraft_doc::ShapeList::from_vec(vec![Arc::new(shape)]);
    }
    let mut page = Page::new(1, "p");
    page.shapes = inner;
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    work::reset();
    assert_eq!(doc.check_limits(), Ok(()));
    assert_eq!(work::limit_items(), 0);
    assert_eq!(doc, doc.clone());
}

#[test]
fn stamp_cells_over_a_hundred_thousand_cells_reads_the_cells_it_is_asked_for() {
    let mut sheet = Sheet::default();
    let names: Vec<String> = (0..100_000).map(|i| format!("C{i:06}")).collect();
    for name in &names {
        sheet.cells.insert(CellName::new(name), constant("1"));
    }
    // A handful of names costs a handful of cells, not a pass over the sheet.
    work::reset();
    let _ = stamp_cells(&sheet, &["C000001", "C050000", "NotThere"]);
    assert_eq!(work::stamp_items(), 3);
    // Every name costs every cell once: linear.
    let all: Vec<&str> = names.iter().map(String::as_str).collect();
    work::reset();
    let _ = stamp_cells(&sheet, &all);
    assert_eq!(work::stamp_items(), 100_000);
    // The names given in any order, and given twice, cost the same cells and give the same stamp: a name is looked at once.
    let mut doubled: Vec<&str> = all.iter().rev().copied().collect();
    doubled.extend(all.iter().copied());
    work::reset();
    let from_doubled = stamp_cells(&sheet, &doubled);
    assert_eq!(work::stamp_items(), 100_000);
    assert_eq!(from_doubled, stamp_cells(&sheet, &all));
}

#[test]
fn stamp_sections_reads_each_section_of_the_sheet_once_whatever_the_names() {
    let mut sheet = Sheet::default();
    for i in 0..10_000_u32 {
        sheet.sections.push(section_of(if i % 2 == 0 { "Geometry" } else { "Scratch" }, Some(i), &[]));
    }
    let names_many: Vec<String> = (0..1_000).map(|i| format!("Name{i}")).collect();
    let names: Vec<&str> = names_many.iter().map(String::as_str).chain(["Geometry"]).collect();
    work::reset();
    let _ = stamp_sections(&sheet, &names);
    // One look at each section (10,000): not 10,000 looks for each of the 1,001 names.
    assert_eq!(work::stamp_items(), 10_000);
    // A section that matches costs its rows and their cells, once each: 500 sections of 4 rows of 5 cells beside 500 that do not match.
    let mut row = Row::default();
    for name in ["A", "B", "C", "D", "E"] {
        row.cells.insert(CellName::new(name), constant("1"));
    }
    let mut sheet = Sheet::default();
    for i in 0..1_000_u32 {
        sheet.sections.push(section_of(
            if i % 2 == 0 { "Geometry" } else { "Scratch" },
            Some(i),
            &[row.clone(), row.clone(), row.clone(), row.clone()],
        ));
    }
    work::reset();
    let _ = stamp_sections(&sheet, &names);
    assert_eq!(work::stamp_items(), 1_000 + 500 * 4 + 500 * 4 * 5);
}

fn user_rows(rows: &[(&str, &str)]) -> Sheet {
    let mut user = Section::new("User", None);
    for (name, formula) in rows {
        let mut row = Row { name: Some(text(name)), ..Row::default() };
        row.cells.insert(CellName::new("Value"), Cell::with_formula(formula, Some(Value::from_text("0"))));
        user.rows.push(Arc::new(row));
    }
    sheet_of(vec![Arc::new(user)])
}

#[test]
fn stamp_rows_named_is_the_rows_of_that_name_in_that_section_and_nothing_beside_them() {
    let base = user_rows(&[("ODFEq0", "1"), ("ODFMod0", "2"), ("Mine", "3"), ("ODFEq1", "4")]);
    let stamp = stamp_rows_named(&base, "User", "ODFEq");
    // A row that does not start with the prefix is no part of it, whatever it holds, and nor is the order of the other rows.
    assert_eq!(stamp, stamp_rows_named(&user_rows(&[("ODFEq0", "1"), ("ODFMod0", "99"), ("Mine", "99"), ("ODFEq1", "4")]), "User", "ODFEq"));
    assert_eq!(stamp, stamp_rows_named(&user_rows(&[("Mine", "3"), ("ODFEq0", "1"), ("ODFEq1", "4"), ("ODFMod0", "2")]), "User", "ODFEq"));
    // A row that does, is: its formula, its key, and which rows there are, and their order.
    assert_ne!(stamp, stamp_rows_named(&user_rows(&[("ODFEq0", "1+1"), ("ODFMod0", "2"), ("Mine", "3"), ("ODFEq1", "4")]), "User", "ODFEq"));
    assert_ne!(stamp, stamp_rows_named(&user_rows(&[("ODFEq0", "1"), ("ODFMod0", "2"), ("Mine", "3")]), "User", "ODFEq"));
    assert_ne!(stamp, stamp_rows_named(&user_rows(&[("ODFEq1", "4"), ("ODFMod0", "2"), ("Mine", "3"), ("ODFEq0", "1")]), "User", "ODFEq"));
    assert_ne!(stamp, stamp_rows_named(&user_rows(&[("ODFEq0", "1"), ("ODFMod0", "2"), ("Mine", "3"), ("ODFEq2", "4")]), "User", "ODFEq"));
    // The match is by prefix, and by the row's `N`: a row with no name matches nothing, and the stamp of none is the stamp of a sheet with none.
    assert_ne!(stamp, stamp_rows_named(&base, "User", "ODFEq0"));
    assert_ne!(stamp, stamp_rows_named(&base, "User", "ODF"));
    let unnamed = sheet_of(vec![section_of("User", None, &[Row::default()])]);
    assert_eq!(stamp_rows_named(&unnamed, "User", "ODFEq"), stamp_rows_named(&Sheet::default(), "User", "ODFEq"));
    // Only the section of that name: the same rows in another section are not it, and the section and the prefix are part of the stamp.
    let mut elsewhere = user_rows(&[]);
    elsewhere.sections.push(Arc::new({
        let mut s = Section::new("Scratch", None);
        s.rows = base.sections[0].rows.clone();
        s
    }));
    assert_eq!(stamp_rows_named(&elsewhere, "User", "ODFEq"), stamp_rows_named(&user_rows(&[]), "User", "ODFEq"));
    assert_ne!(stamp_rows_named(&elsewhere, "Scratch", "ODFEq"), stamp_rows_named(&elsewhere, "User", "ODFEq"));
    assert_ne!(stamp_rows_named(&Sheet::default(), "User", "A"), stamp_rows_named(&Sheet::default(), "Use", "rA"));
    assert_ne!(stamp_rows_named(&Sheet::default(), "User", "A"), stamp_rows_named(&Sheet::default(), "User", "B"));
    // The number of the rows is part of it: one row, and two rows whose bytes begin the same way.
    assert_ne!(stamp_rows_named(&user_rows(&[("E1", "1")]), "User", "E"), stamp_rows_named(&user_rows(&[("E1", "1"), ("E1", "1")]), "User", "E"));
}

#[test]
fn stamp_rows_named_counts_every_row_it_looks_at() {
    // 100,000 rows of a `User` section, 3 of them equations: each row is looked at once and the cells of the three are fed; the other section is one look.
    let mut rows: Vec<Row> = Vec::new();
    for k in 0..100_000_u32 {
        let name = if k % 40_000 == 0 { format!("ODFEq{k}") } else { format!("Mine{k}") };
        let mut row = Row { name: Some(text(&name)), ..Row::default() };
        row.cells.insert(CellName::new("Value"), constant("1"));
        rows.push(row);
    }
    let mut sheet = sheet_of(vec![section_of("Scratch", None, &[]), section_of("User", None, &rows)]);
    work::reset();
    let _ = stamp_rows_named(&sheet, "User", "ODFEq");
    // Two sections, 100,000 rows looked at, and the one cell of each of the three rows fed.
    assert_eq!(work::stamp_items(), 2 + 100_000 + 3);
    // Rows that match nothing cost their look and no more.
    sheet.sections.remove(0);
    work::reset();
    let _ = stamp_rows_named(&sheet, "User", "Nothing");
    assert_eq!(work::stamp_items(), 1 + 100_000);
    // And a sheet with 10,000 sections of that name's neighbours costs one look at each.
    let many = sheet_of((0..10_000_u32).map(|i| section_of("Scratch", Some(i), &[])).collect());
    work::reset();
    let _ = stamp_rows_named(&many, "User", "ODFEq");
    assert_eq!(work::stamp_items(), 10_000);
}

// ---------------------------------------------------------------------------------------------------------------- the timed yardstick

/// The crafted cases, each checked in units of work beside the same check of a million plain shapes: none may do more work than it. Run alone:
/// `cargo test -p diacraft-doc --test it timed -- --ignored --nocapture --test-threads=1`.
#[test]
#[ignore = "timing: a million shapes; run alone with --test-threads=1"]
fn timed_crafted_inputs_cost_no_more_than_a_million_plain_shapes() {
    let sheet = Arc::new(Sheet::default());
    let plain = Arc::new(Shape { sheet: Arc::clone(&sheet), ..Shape::new(1) });
    let mut page = Page::new(1, "p");
    page.shapes = std::iter::repeat_n(Arc::clone(&plain), 1_000_000).collect();
    let mut yardstick = Document::new_blank();
    yardstick.pages = std::iter::once(Arc::new(page)).collect();
    work::reset();
    assert_eq!(yardstick.check_limits(), Ok(()));
    let yard = work::list_reads().saturating_add(work::limit_items());
    assert!(yard >= 1_000_000, "the yardstick reads each of its million shapes once: {yard}");

    let element = an_element();
    let mut cases: Vec<(&str, Document)> = Vec::new();
    let mut parts = Document::new_blank();
    parts.parts = std::iter::repeat_n(a_part("/a.bin"), MAX_PARTS).collect();
    cases.push(("50,000 parts of nothing", parts));
    let all: Vec<Definition> = FAMILIES.iter().flat_map(|(f, _)| (0..MAX_DEFINITIONS).map(|_| a_definition(*f, &element))).collect();
    cases.push(("65,536 definitions in each of six families", doc_with_definitions(all)));
    let hostile: Vec<Definition> = (0..10 * MAX_DEFINITIONS).map(|_| a_definition(DefFamily::Marker, &element)).collect();
    cases.push(("655,360 markers (refused at the 65,537th)", doc_with_definitions(hostile)));
    let held = Held { group: HeldGroup::Fill, stamp: Some(Stamp(7)), attrs: RawAttrs::new(), kept: Passthrough::new() };
    let mut shape = Shape::new(1);
    shape.ext.make_mut().odf.held = std::iter::repeat_n(held, 100_000).collect();
    let mut page = Page::new(1, "p");
    page.shapes.push(Arc::new(shape));
    let mut held_doc = Document::new_blank();
    held_doc.pages = std::iter::once(Arc::new(page)).collect();
    cases.push(("a shape of 100,000 held items", held_doc));
    for (what, doc) in &cases {
        work::reset();
        let _ = doc.check_limits();
        let done = work::list_reads().saturating_add(work::limit_items());
        assert!(done <= yard, "{what} did {done} units of work, the yardstick {yard}");
    }

    // The stamp has a yardstick of its own: 200,000 names, all of them cells, in order and each once (plain content of the same size). The crafted input is
    // 100,000 cells named in the reverse order and each twice, which a stamp that sorted and looked up badly would pay for.
    let cells_named = |n: usize| {
        let mut sheet = Sheet::default();
        let names: Vec<String> = (0..n).map(|i| format!("C{i:06}")).collect();
        for name in &names {
            sheet.cells.insert(CellName::new(name), constant("1"));
        }
        (sheet, names)
    };
    let (plain_sheet, plain_names) = cells_named(200_000);
    let plain: Vec<&str> = plain_names.iter().map(String::as_str).collect();
    work::reset();
    let _ = stamp_cells(&plain_sheet, &plain);
    let stamp_yard = work::stamp_items();
    assert_eq!(stamp_yard, 200_000, "the yardstick stamps each of its 200,000 names once");
    let (sheet, names) = cells_named(100_000);
    let mut crafted: Vec<&str> = names.iter().rev().map(String::as_str).collect();
    crafted.extend(names.iter().map(String::as_str));
    work::reset();
    let _ = stamp_cells(&sheet, &crafted);
    let done = work::stamp_items();
    // The same input size, so about the same work: the crafted stamp may do no more than the yardstick, and a pass over the sheet for each name would be
    // a thousand times it.
    assert!(done <= stamp_yard, "stamp_cells did {done} units of work, the yardstick {stamp_yard}");
}

#[test]
fn a_part_that_holds_a_blob_for_kept_content_says_its_number_and_no_other_part_does() {
    let bytes: Arc<[u8]> = Arc::from(&b"picture"[..]);
    let part = Part::of_kept_blob(7, "blobs/7.png", "image/png", Arc::clone(&bytes));
    assert_eq!((part.format, part.role), (Format::Native, PartRole::Other));
    assert_eq!(part.kept_blob(), Some(7));
    assert_eq!(part.manifest.get(diacraft_doc::KEPT_BLOB), Some("7"));
    assert!(Arc::ptr_eq(&part.bytes, &bytes));
    // It is the format and the attribute together: a part of another format that says the same, and a part of a role this version does not know, are not one.
    assert_eq!(Part { format: Format::Vsdx, ..part.clone() }.kept_blob(), None);
    assert_eq!(Part { manifest: RawAttrs::from_pairs([("role", "annotation")]), ..part.clone() }.kept_blob(), None);
    for said in ["", "x", "-1", "4294967296", "1.5"] {
        assert_eq!(Part { manifest: RawAttrs::from_pairs([(diacraft_doc::KEPT_BLOB, said)]), ..part.clone() }.kept_blob(), None, "{said:?}");
    }
    assert_eq!(Part::of_kept_blob(u32::MAX, "blobs/x.bin", "", Arc::clone(&bytes)).kept_blob(), Some(u32::MAX));
}
