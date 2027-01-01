use super::*;

const INK: Rgb = Rgb(89, 89, 89);

fn text(cell: &Cell) -> (Option<&str>, &str) {
    (cell.formula.text(), cell.value.as_ref().unwrap().text())
}

#[test]
fn a_call_holds_the_property_of_its_cell_and_the_own_colour_as_its_default_and_value() {
    for (asks, formula) in [
        (Asks::Line, "THEMEVAL(\"LineColor\",RGB(89,89,89))"),
        (Asks::Fill, "THEMEVAL(\"FillColor\",RGB(89,89,89))"),
        (Asks::Words, "THEMEVAL(\"TextColor\",RGB(89,89,89))"),
        (Asks::Grey, "BLEND(THEMEVAL(\"Dark\",RGB(89,89,89)),THEMEVAL(\"Light\",RGB(89,89,89)),0.5)"),
        (Asks::PaleGrey, "BLEND(THEMEVAL(\"Dark\",RGB(89,89,89)),THEMEVAL(\"Light\",RGB(89,89,89)),0.8)"),
    ] {
        let cell = call(asks, INK);
        assert_eq!(text(&cell), (Some(formula), "#595959"));
        assert_eq!(own_colour(&cell), Some(INK));
    }
}

/// A theme changes the value of a call, and the colour that it has with no theme is the one its formula names.
#[test]
fn the_own_colour_of_a_call_is_read_from_its_formula() {
    for value in [Some(Value::from_text("#102030")), None] {
        assert_eq!(own_colour(&Cell::with_formula("THEMEVAL(\"LineColor\",RGB(89,89,89))", value)), Some(INK));
    }
}

#[test]
fn a_cell_that_is_no_call_of_this_kind_has_no_own_colour() {
    let value = |text: &str| Some(Value::from_text(text));
    for cell in [
        Cell::constant(Value::from_text("#595959")),
        Cell::with_formula("RGB(89,89,89)", value("#595959")),
        Cell::with_formula("THEMEVAL()", value("Themed")),
        Cell::with_formula("THEMEVAL(\"AccentColor\",RGB(89,89,89))", value("#595959")),
        Cell::with_formula("THEMEVAL(\"LineColor\",RGB(89,89))", value("#595959")),
        Cell::with_formula("THEMEVAL(\"LineColor\",RGB(89,89,889))", None),
        Cell::with_formula("THEMEVAL(\"LineColor\",RGB(89,89,89))+0", None),
        Cell::with_formula("BLEND(THEMEVAL(\"Dark\",RGB(89,89,89)),THEMEVAL(\"Light\",RGB(89,89,90)),0.5)", None),
    ] {
        assert_eq!(own_colour(&cell), None, "{cell:?}");
    }
}

#[test]
fn a_colour_alone_is_told_from_a_call_another_colour_and_any_other_formula() {
    let value = |text: &str| Some(Value::from_text(text));
    for cell in [
        Cell::constant(Value::from_text("#595959")),
        Cell::with_formula("RGB(89,89,89)", value("#595959")),
        Cell::with_formula(" rgb( 89, 89,89 ) ", None),
    ] {
        assert!(holds_only(&cell, INK), "{cell:?}");
    }
    for cell in [
        Cell::constant(Value::from_text("#59595a")),
        Cell::constant(Value::from_text("8")),
        Cell::with_formula("GUARD(RGB(89,89,89))", value("#595959")),
        Cell::with_formula("RGB(89,89,90)", value("#595959")),
        Cell { formula: FormulaSlot::Inherit, ..Cell::constant(Value::from_text("#595959")) },
        call(Asks::Line, INK),
    ] {
        assert!(!holds_only(&cell, INK), "{cell:?}");
    }
}

#[test]
fn the_numbers_of_the_words_are_there_only_where_the_words_stand_on_a_colour_of_the_theme() {
    let names = |quick: Quick| quick.cells().map(|(name, cell)| (name, cell.value.unwrap().text().to_owned())).collect::<Vec<_>>();
    let open = names(Quick { colour: 102, matrix: 1, words: false });
    let own = |pairs: &[(&'static str, &str)]| pairs.iter().map(|(name, number)| (*name, (*number).to_owned())).collect::<Vec<_>>();
    assert_eq!(
        open,
        own(&[
            ("QuickStyleLineColor", "102"),
            ("QuickStyleFillColor", "102"),
            ("QuickStyleLineMatrix", "1"),
            ("QuickStyleFillMatrix", "1"),
            ("QuickStyleEffectsMatrix", "1"),
        ])
    );
    let filled = names(Quick { colour: 102, matrix: 102, words: true });
    assert_eq!(filled[5..], own(&[("QuickStyleFontColor", "102"), ("QuickStyleFontMatrix", "102")]));
    assert!(filled.iter().chain(&open).all(|(name, _)| is_number(name)) && is_number("ColorSchemeIndex") && !is_number("LineColor"));
}

/// A part whose fill asks the theme is open with none, and its body with one. A colour that a person chose fills both.
#[test]
fn the_body_of_a_part_is_filled_by_a_colour_of_its_own_alone() {
    let white = Rgb(255, 255, 255);
    let asks = "FillForegnd=THEMEVAL(\"FillColor\",RGB(255,255,255))";
    assert_eq!(text(&open_body(white)), (Some(asks), "1"));
    let theme = "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(0,0,0)),1,0)";
    let filled = format!("IF({asks},{theme},1)");
    for (for_words, pattern) in [(false, filled.clone()), (true, format!("IF(LEN(SHAPETEXT(TheText))=0,0,{filled})"))] {
        assert_eq!(text(&pattern_of_the_theme(white, for_words)), (Some(pattern.as_str()), "0"));
    }
    // The two defaults differ whatever the part's own colour is, or it would be filled with no theme.
    let black = pattern_of_the_theme(Rgb(0, 0, 0), false);
    let other = "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(0,0,0)),IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(255,255,255)),1,0),1)";
    assert_eq!(text(&black), (Some(other), "0"));
    let red = Cell::with_formula("RGB(255,0,0)", Some(Value::from_text("#ff0000")));
    for (fill, no_fill, want) in
        [(call(Asks::Fill, white), open_body(white), "1"), (red.clone(), open_body(white), "0"), (red, Cell::constant(Value::from_text("1")), "1")]
    {
        let mut section = Section::new("Geometry", Some(1));
        section.cells.put("NoFill", no_fill.clone());
        fill_the_body(&mut section, &fill);
        let held = section.cells.get("NoFill").unwrap();
        assert_eq!((held.value.as_ref().unwrap().text(), &held.formula), (want, &no_fill.formula));
    }
}

/// The pattern of a heading that asks the words first is known, and so is the form that an earlier version wrote with the colour comparison outermost.
#[test]
fn the_pattern_of_a_heading_is_known_in_both_forms() {
    let white = Rgb(255, 255, 255);
    let asks = "FillForegnd=THEMEVAL(\"FillColor\",RGB(255,255,255))";
    let theme = "IF(FillForegnd=THEMEVAL(\"FillColor\",RGB(0,0,0)),1,0)";
    let older = format!("IF({asks},IF(LEN(SHAPETEXT(TheText))=0,0,{theme}),1)");
    let current = text(&pattern_of_the_theme(white, true)).0.unwrap().to_owned();
    assert_ne!(older, current);
    for formula in [older.as_str(), current.as_str()] {
        let held = Cell::with_formula(formula, Some(Value::from_text("0")));
        assert!(is_pattern_of_the_theme(&held), "{formula}");
    }
    let other = Cell::with_formula("IF(FillPattern=THEMEVAL(\"FillColor\",RGB(255,255,255)),1,1)", Some(Value::from_text("1")));
    assert!(!is_pattern_of_the_theme(&other));
}

/// The words of a member on its group's band are the group's: the cell names the group, and holds the colour it has with no theme.
#[test]
fn the_words_of_a_member_name_the_group_whose_band_they_stand_on() {
    let cell = words_of_the_group(5, INK);
    assert_eq!(text(&cell), (Some("Sheet.5!Char.Color"), "#595959"));
    assert_eq!((colour_of_the_group(&cell), own_colour(&cell)), (Some(INK), None));
    let value = |text: &str| Some(Value::from_text(text));
    for other in [
        call(Asks::Words, INK),
        Cell::with_formula("Sheet.!Char.Color", value("#595959")),
        Cell::with_formula("Sheet.5!FillForegnd", value("#595959")),
        Cell::with_formula("Sheet.5!Char.Color", value("8")),
        Cell::with_formula("Sheet.5!Char.Color", None),
    ] {
        assert_eq!(colour_of_the_group(&other), None, "{other:?}");
    }
}
