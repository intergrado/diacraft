use super::*;

/// A geometry the reader stops at before its glue points (a fontwork, `true` exactly; a view box with no width or height) is told by the values of three attributes
/// (the writer counts the points a geometry lists that are rows of the model by it).
#[test]
fn a_geometry_the_reader_stops_at_before_its_glue_points_is_told_by_three_attributes() {
    assert!(reads_no_glue_points(Some("true"), None, None));
    assert!(reads_no_glue_points(None, Some("0 0 0 21600"), None));
    assert!(reads_no_glue_points(None, Some("0,0,21600,0"), None));
    assert!(reads_no_glue_points(Some("false"), Some("0 0 -5 21600"), None));
    assert!(!reads_no_glue_points(None, None, None));
    assert!(!reads_no_glue_points(Some("false"), Some("0 0 21600 21600"), None));
    assert!(!reads_no_glue_points(Some("TRUE"), Some("0 0 21600 21600"), None), "`true` and `false` are the only booleans the reader reads");
    assert!(!reads_no_glue_points(Some("1"), Some("0 0 21600 21600"), None), "`true` and `false` are the only booleans the reader reads");
    assert!(!reads_no_glue_points(None, Some("0 0 21600"), None), "a view box of three numbers is unreadable and read as the default");
    assert!(!reads_no_glue_points(None, Some(""), None));
    // A box of no size counts in the frame for a shape that came from DrawingML, and for no other.
    assert!(!reads_no_glue_points(None, Some("0 0 0 0"), Some("ooxml-can")));
    assert!(reads_no_glue_points(None, Some("0 0 0 0"), Some("non-primitive")));
    assert!(reads_no_glue_points(None, Some("0 0 -5 21600"), Some("ooxml-can")));
}

#[test]
fn a_plain_number_is_a_token_that_starts_like_one_and_is_finite() {
    for (token, want) in [("5", Some(5.0)), ("-5", Some(-5.0)), ("+5", Some(5.0)), (".5", Some(0.5)), ("0", Some(0.0)), ("1e2", Some(100.0))] {
        assert_eq!(plain_number(token), want, "{token}");
    }
    for token in ["", "abc", "?f0", "$0", "inf", "nan", "-inf", "+", "-", ".", "left", "1e999", "5x", " 5"] {
        assert_eq!(plain_number(token), None, "{token:?}");
    }
}

#[test]
fn a_formula_cell_that_would_nest_past_the_limit_holds_its_value_alone() {
    let mut forms = cells::Forms::default();
    let nested = |depth: usize| format!("{}5{}", "(".repeat(depth), ")".repeat(depth));
    let at_limit = formula_cell(&mut forms, &nested(equations::MOST_NESTING), 5.0, Some("IN"));
    assert_eq!(at_limit.formula.text().map(str::len), Some(2 * equations::MOST_NESTING + 1));
    let past = formula_cell(&mut forms, &nested(equations::MOST_NESTING + 1), 5.0, Some("IN"));
    assert!(past.formula.text().is_none());
    assert_eq!((past.value.as_ref().and_then(diacraft_doc::Value::number), past.unit.as_deref()), (Some(5.0), Some("IN")));
    assert_eq!(past.value, at_limit.value);
}

#[test]
fn a_single_term_has_no_operator_bracket_or_space() {
    for text in ["User.ODFEq0", "User.ODFMod12", "5", "Width", "a_b", "Sheet.3!X"] {
        assert!(single_term(text), "{text}");
    }
    for text in ["", "a+b", "(a)", "a b", "-a", "a*b", "a,b", "f(x)"] {
        assert!(!single_term(text), "{text:?}");
    }
    assert_eq!(paren("User.ODFEq0"), "User.ODFEq0");
    assert_eq!(paren("a+b"), "(a+b)");
    assert_eq!(paren("(a+b)"), "(a+b)");
    assert_eq!(paren("(a)+(b)"), "((a)+(b))", "the first bracket closes before the end");
    assert_eq!(paren("(a)*(b)+1"), "((a)*(b)+1)");
}

#[test]
fn a_whole_bracket_is_closed_by_the_last_character() {
    for text in ["(a)", "(a+(b))", "((a)+(b))", "()"] {
        assert!(whole_bracket(text), "{text}");
    }
    for text in ["", "a", "(a", "a)", "(a)(b)", "(a)+(b)", "((a)", ")("] {
        assert!(!whole_bracket(text), "{text:?}");
    }
}

#[test]
fn quantities_carry_their_expression_only_when_a_part_has_one() {
    let (a, b) = (Q::num(2.0), Q { v: 3.0, e: Some("User.ODFEq0".to_owned()), err: None });
    assert_eq!(a.add(&Q::num(1.0)).e, None);
    assert_eq!(a.add(&b).e.as_deref(), Some("(2+User.ODFEq0)"));
    assert_eq!(b.sub(&a).e.as_deref(), Some("(User.ODFEq0-2)"));
    assert_eq!(a.mul(&b).e.as_deref(), Some("(2*User.ODFEq0)"));
    assert_eq!(b.sin().e.as_deref(), Some("SIN(User.ODFEq0)"));
    assert_eq!(b.cos().e.as_deref(), Some("COS(User.ODFEq0)"));
    assert_eq!(b.atan2(&a).e.as_deref(), Some("ATAN2(User.ODFEq0,2)"));
    assert_eq!(b.to_radians().e.as_deref(), Some("(User.ODFEq0*PI()/180)"));
    assert_eq!(b.neg().e.as_deref(), Some("(-User.ODFEq0)"));
    assert_eq!(b.scaled(2.0).v, 6.0);
    assert_eq!(b.clone_abs().e.as_deref(), Some("User.ODFEq0"));
    let negative = Q { v: -3.0, e: Some("User.ODFEq0".to_owned()), err: None };
    assert_eq!((negative.clone_abs().v, negative.clone_abs().e.as_deref()), (3.0, Some("ABS(User.ODFEq0)")));
    // An error is carried, and its expression is let go of; a result that is not a number is an error.
    let bad = Q { v: 0.0, e: None, err: Some("#REF!") };
    assert_eq!(a.add(&bad).err, Some("#REF!"));
    assert_eq!(Q::num(f64::NAN).v, 0.0);
    assert_eq!(Q::num(1e308).mul(&Q::num(10.0)).err, Some("#NUM!"));
    // An expression past the limit is let go of and the value stands: no expression is longer than the limit, however long the chain.
    let mut long = b.clone();
    for step in 0..200 {
        long = long.add(&b);
        assert!(long.e.as_ref().is_none_or(|e| e.len() <= MOST_FORMULA), "step {step}");
        assert_eq!(long.v, 3.0 * (step as f64 + 2.0));
    }
}

#[test]
fn the_space_maps_view_box_values_to_shares_and_expressions() {
    let vb = ViewBox { left: 100.0, top: 200.0, width: 1000.0, height: 500.0 };
    let space = Space { w: 4.0, h: 2.0, u: Units { width: None, height: None }, vb };
    assert_eq!(space.share(Axis::X, 600.0), 0.5);
    assert_eq!(space.share(Axis::Y, 450.0), 0.5);
    assert_eq!(space.share(Axis::Y, 200.0), 1.0, "y flips");
    assert_eq!(space.share_text(Axis::X, "User.ODFEq0"), "(User.ODFEq0-100)/1000");
    assert_eq!(space.share_text(Axis::Y, "User.ODFEq0"), "1-(User.ODFEq0-200)/500");
    let origin = Space { vb: ViewBox { left: 0.0, top: 0.0, width: 21600.0, height: 21600.0 }, ..space };
    assert_eq!(origin.share_text(Axis::X, "User.ODFEq0"), "User.ODFEq0/21600");
    assert_eq!(origin.share_text(Axis::Y, "a+b"), "1-(a+b)/21600");
    assert_eq!((origin.size(Axis::X), origin.size(Axis::Y)), (4.0, 2.0));
    assert_eq!((Space::word(Axis::X), Space::word(Axis::Y)), ("Width", "Height"));
}

#[test]
fn a_path_is_split_into_commands_and_parameters() {
    let shown = |path: &str| -> String {
        tokens(path)
            .iter()
            .map(|t| match t {
                Tok::Cmd(c) => format!("[{c}]"),
                Tok::Param(p) => (*p).to_owned(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(shown("M 0 0 L 1,2 Z N"), "[M] 0 0 [L] 1 2 [Z] [N]");
    // A command may stand against the number before it, and the name of an equation holds capital letters of its own.
    assert_eq!(shown("M0 0L1 2Z"), "[M] 0 0 [L] 1 2 [Z]");
    assert_eq!(shown("M0 ?f1L 2"), "[M] 0 ?f1L 2");
    assert_eq!(shown("M ?f0 $1 left"), "[M] ?f0 $1 left");
    assert_eq!(shown(""), "");
    for (c, n) in [
        ('M', 2),
        ('L', 2),
        ('X', 2),
        ('Y', 2),
        ('Q', 4),
        ('G', 4),
        ('C', 6),
        ('T', 6),
        ('U', 6),
        ('A', 8),
        ('B', 8),
        ('V', 8),
        ('W', 8),
        ('Z', 0),
        ('N', 0),
        ('F', 0),
        ('S', 0),
        ('H', 0),
        ('I', 0),
        ('J', 0),
        ('K', 0),
    ] {
        assert_eq!(arity(c), Some(n), "{c}");
    }
    assert_eq!(arity('m'), None);
    assert_eq!(arity('D'), None);
}

#[test]
fn components_of_a_handle_position() {
    let vb = ViewBox { left: 10.0, top: 20.0, width: 100.0, height: 200.0 };
    assert!(matches!(component("$3", &vb), Comp::Modifier(3)));
    assert!(matches!(component(" $0 ", &vb), Comp::Modifier(0)));
    for (word, want) in
        [("left", 10.0), ("top", 20.0), ("right", 110.0), ("bottom", 220.0), ("width", 100.0), ("height", 200.0), ("7", 7.0), ("-7.5", -7.5)]
    {
        assert!(matches!(component(word, &vb), Comp::Constant(v) if v == want), "{word}");
    }
    for text in ["?f0", "$x", "$-1", "1+1", "", "nope"] {
        assert!(matches!(component(text, &vb), Comp::Formula), "{text:?}");
    }
    assert_eq!(round15(0.123_456_789_012_345_67), 0.123_456_789_012_346);
    assert_eq!(round15(f64::NAN), 0.0);
}
