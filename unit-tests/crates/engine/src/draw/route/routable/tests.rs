use super::*;

#[test]
fn a_connector_that_reads_no_placement_is_given_the_routable_flag_and_dynamic_glue() {
    assert_eq!(lack(0.0, false, 0.0, false), Some(Lack { obj_type: 2, glue_type: true }));
    // A group's flag is kept (the flags add up).
    assert_eq!(lack(8.0, false, 0.0, false), Some(Lack { obj_type: 10, glue_type: true }));
    // What is not a byte reads 0 (`flags_of`), so it is given 2.
    for odd in [f64::NAN, -1.0, 300.0, f64::INFINITY] {
        assert_eq!(lack(odd, false, 0.0, false), Some(Lack { obj_type: 2, glue_type: true }), "{odd}");
    }
}

#[test]
fn a_placement_said_already_or_a_formula_of_its_own_is_kept() {
    // 1 placeable, 2 routable, 4 neither, and their sums: a choice made already.
    for held in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 9.0, 10.0, 12.0, 14.0] {
        assert_eq!(lack(held, false, 0.0, false), None, "ObjType {held}");
    }
    assert_eq!(lack(0.0, true, 0.0, false), None, "a formula of its own in ObjType");
}

#[test]
fn glue_type_is_written_only_where_it_reads_zero_and_holds_no_formula() {
    assert_eq!(lack(0.0, false, 4.0, false), Some(Lack { obj_type: 2, glue_type: false }), "4 forbids dynamic glue: a choice kept");
    assert_eq!(lack(0.0, false, 2.0, false), Some(Lack { obj_type: 2, glue_type: false }), "2 already");
    assert_eq!(lack(0.0, false, 0.0, true), Some(Lack { obj_type: 2, glue_type: false }), "a formula of its own");
}

#[test]
fn a_new_connector_holds_two_plain_cells_of_two() {
    let cells = new_cells();
    assert_eq!(cells.iter().map(|(name, _)| *name).collect::<Vec<_>>(), ["ObjType", "GlueType"]);
    for (name, cell) in cells {
        assert!(matches!(cell.formula, FormulaSlot::Absent), "{name}");
        assert_eq!((cell.value.as_ref().and_then(Value::number), cell.unit.as_deref()), (Some(2.0), None), "{name}");
    }
}

#[test]
fn the_dress_gives_what_is_lacked_and_nothing_else() {
    let shape = Shape::new(4);
    let dressed = dressed(&shape, Lack { obj_type: 10, glue_type: false }).unwrap();
    assert_eq!(dressed.sheet.cell("ObjType").and_then(|c| c.value.as_ref()).and_then(Value::number), Some(10.0));
    assert!(dressed.sheet.cell("GlueType").is_none());
}

/// The flag 8 of `GlueType`, alone or with others, keeps every end off the whole of a shape. A number that is no byte holds no flag.
#[test]
fn glue_type_8_and_nothing_else_keeps_an_end_off_the_whole_of_a_shape() {
    for held in [8.0, 9.0, 10.0, 12.0, 15.0] {
        assert!(is_points_only(held), "{held}");
    }
    for free in [0.0, 1.0, 2.0, 3.0, 4.0, 7.0, 16.0, 300.0, -8.0, f64::NAN, f64::INFINITY] {
        assert!(!is_points_only(free), "{free}");
    }
}
