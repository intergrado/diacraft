//! A fill colour that is fixed under a theme with gradients (`docs/commands/themes.md`): a theme of DiaCraft's says that the fill is no gradient, whether the colour is the shape's, its
//! master's or a style's. A colour is fixed when nothing in it asks the theme, however many cells it comes through. Any other gets the gradient, and a theme of another program paints it over every colour.
//! Everything is composed in code.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Value, changes_between, commit_changed};
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, RowKey, ShapeRef, SheetRef, Value as Held, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder, StyleBuilder};
use diacraft_testkit::theme::{ThemeXml, font_props, gradient, scheme_clr, solid};

const SCHEMES: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The GUID of a theme of another program, and one of the pattern of DiaCraft's own.
const ANOTHER: &str = "{11111111-2222-4333-8444-555555555555}";
const OURS: &str = "{D1AC4AF7-0000-4000-8000-000000000028}";

const COLOUR: &str = "FillForegnd";
const SWITCH: &str = "FillGradientEnabled";

/// The cells of a fill that the style `Theme` leaves to the theme.
const FILL: [&str; 4] = ["FillPattern", COLOUR, "FillForegndTrans", SWITCH];

/// A theme whose first fill is a colour and whose second is a gradient that is dark all over, for shapes and for connectors.
fn theme() -> ThemeXml {
    let dark = |mods: &[(&str, i32)]| scheme_clr("dk1", mods);
    let mut x = ThemeXml::default();
    x.colours[0] = "203040";
    x.colours[1] = "ffffff";
    x.fonts = vec![font_props(0, &scheme_clr("lt1", &[])); 3];
    x.fills = vec![solid(&scheme_clr("phClr", &[])), gradient(&[(0, dark(&[])), (100_000, dark(&[("shade", 80000)]))], 5_400_000)];
    x.connector_fills = x.fills.clone();
    x.fill_props = vec!["<vt:fillProps pattern=\"1\"/>".to_owned(); 2];
    x
}

/// The style that follows the theme, as every shape of a drawing with one does.
fn follows() -> StyleBuilder {
    FILL.iter().fold(StyleBuilder::new().name("Theme").links(Some(0), Some(0), Some(0)), |style, cell| style.formula(cell, "THEMEVAL()", "Themed"))
}

/// A shape on the theme whose Quick Style picks the fill numbered `fill`.
fn shape(id: u32, fill: &str) -> ShapeBuilder {
    let on = SCHEMES.iter().fold(ShapeBuilder::new(id), |shape, cell| shape.cell(cell, "40"));
    on.cell("Width", "2").cell("Height", "1").cell("QuickStyleFillColor", "2").cell("QuickStyleFillMatrix", fill).cell("QuickStyleFontMatrix", "1")
}

/// A shape that links the style `Theme`.
fn styled(id: u32) -> ShapeBuilder {
    shape(id, "2").links(Some(6), Some(6), Some(6))
}

/// A master whose figure is a member that takes the fixed colour of its group.
fn group() -> MasterBuilder {
    let follows = |id: u32| ShapeBuilder::new(id).links(Some(6), Some(6), Some(6));
    let member = follows(6).formula(COLOUR, "Sheet.5!FillForegnd", "#a01020");
    MasterBuilder::new().shape(follows(5).group().cell(COLOUR, "#a01020").child(member))
}

fn drawing(shapes: impl IntoIterator<Item = ShapeBuilder>, guid: &str) -> Document {
    let page = shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape);
    let master = |colour: &str| {
        let made = ShapeBuilder::new(5).links(Some(6), Some(6), Some(6));
        MasterBuilder::new().shape(if colour.starts_with('#') { made.cell(COLOUR, colour) } else { made.formula(COLOUR, colour, "#a01020") })
    };
    let own = |colour: &str| StyleBuilder::new().name("Mine").links(Some(6), Some(6), Some(6)).formula(COLOUR, colour, "#a01020");
    let mut doc = DocBuilder::new()
        .root(|root| root.cell(COLOUR, "#ffffff").cell("FillPattern", "1").cell(SWITCH, "0"))
        .style(6, follows())
        .style(7, own("RGB(160,16,32)"))
        .style(8, own("THEMEVAL(\"AccentColor2\")"))
        .master(1, master("#a01020"))
        .master(2, master("THEMEVAL(\"AccentColor2\")"))
        .master(3, group())
        .page(1, page)
        .build();
    doc.themes.push(theme().part_with_guid(guid));
    doc
}

fn sheet(at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), u32::try_from(at).unwrap()))
}

fn context(operands: OperandMode) -> EvalCtx {
    EvalCtx::new(EvalOptions { operands, ..EvalOptions::default() }, Budget::default())
}

fn number(value: &Value) -> f64 {
    value.quantity().map_or(f64::NAN, |q| q.stored)
}

/// Whether the shape numbered `at` shows a gradient: as a picture reads the cell and as a recalculation works it out, alone and kept by the look, which must all be one.
fn gradient_at(doc: &Document, at: usize) -> bool {
    let asked = CellAddress::new(sheet(at), CellAddr::direct(SWITCH));
    let mut found = Vec::new();
    for operands in [OperandMode::Cached, OperandMode::Live] {
        found.push(number(&Evaluator::new(doc, &mut context(operands)).evaluate(&asked)));
        found.push(number(&Evaluator::new(doc, &mut context(operands)).theme_answer(&asked).expect("the call alone")));
    }
    assert!(found.iter().all(|flag| *flag == found[0]) && (found[0] == 0.0 || found[0] == 1.0), "{found:?}");
    found[0] == 1.0
}

/// Whether `shape` shows a gradient under a theme of DiaCraft's and under one of another program.
fn shown(shape: &dyn Fn() -> ShapeBuilder) -> (bool, bool) {
    (gradient_at(&drawing([shape()], OURS), 0), gradient_at(&drawing([shape()], ANOTHER), 0))
}

#[test]
fn a_fixed_colour_of_the_shape_is_painted_over_by_the_theme_of_another_program_alone() {
    for formula in ["RGB(160,16,32)", "HSL(0,200,90)", "THEMEGUARD(RGB(160,16,32))", "GUARD(RGB(160,16,32))", "TINT(RGB(160,16,32),20)"] {
        assert_eq!(shown(&|| styled(1).formula(COLOUR, formula, "#a01020")), (false, true), "{formula}");
    }
    for value in ["#a01020", "2"] {
        assert_eq!(shown(&|| styled(1).cell(COLOUR, value)), (false, true), "{value}");
    }
    // The marker of the theme may stay beside a formula that a person types over the theme's call.
    assert_eq!(shown(&|| styled(1).formula(COLOUR, "RGB(160,16,32)", "Themed")), (false, true));
    assert_eq!(shown(&|| styled(1).cell(COLOUR, "Themed")), (true, true), "the marker alone");
}

#[test]
fn a_colour_that_something_else_gives_gets_the_gradient() {
    assert_eq!(shown(&|| styled(1)), (true, true), "the theme's own colour");
    let asking = ["THEMEVAL()", "THEMEVAL(\"AccentColor2\")", "THEMEVAL(\"FillColor\",RGB(1,2,3))", "TINT(THEMEVAL(\"AccentColor2\"),20)"];
    let others = ["IF(THEMEPROP(\"Embellishment\")=1,RGB(1,2,3),RGB(4,5,6))", "THEME(\"AccentColor\")", "IF(ISTHEMED(),RGB(1,2,3),RGB(4,5,6))"];
    for formula in asking.into_iter().chain(others) {
        assert_eq!(shown(&|| styled(1).formula(COLOUR, formula, "#a01020")), (true, true), "{formula}");
    }
    assert_eq!(shown(&|| styled(1).inh(COLOUR, Some("#a01020"))), (true, true), "a value that the shape inherits");
    // The switch is the shape's and the colour the root style's.
    assert_eq!(shown(&|| shape(1, "2").formula(SWITCH, "THEMEVAL()", "Themed")), (true, true), "no colour at all");
}

/// The shape on the page beside another, numbered 9, that `other` is given to.
fn beside(formula: &str, other: impl Fn(ShapeBuilder) -> ShapeBuilder) -> bool {
    gradient_at(&drawing([styled(1).formula(COLOUR, formula, "#a01020"), other(shape(9, "2"))], OURS), 0)
}

fn user(shape: ShapeBuilder, row: &str, formula: &str) -> ShapeBuilder {
    shape.row_formula("User", None, RowKey::name(row), "Value", formula, "1")
}

/// A colour goes by what the cells that it names hold, one after another.
#[test]
fn a_colour_that_comes_through_other_cells_goes_by_what_is_at_their_end() {
    let red = |shape: ShapeBuilder| shape.cell(COLOUR, "#a01020");
    let of_the_theme = |shape: ShapeBuilder| shape.formula(COLOUR, "THEMEVAL()", "Themed");
    assert!(!beside("Sheet.9!FillForegnd", red), "the fixed colour of another shape");
    assert!(beside("Sheet.9!FillForegnd", of_the_theme), "the theme's on another shape");
    assert!(!beside("Sheet.9!LineColor", |shape| shape.cell("LineColor", "2")), "a number of a colour");
    // A choice by the data, and one that a person set to a colour of the theme.
    let signal = "IF(Sheet.9!User.State=1,RGB(0,153,68),Sheet.9!User.Else)";
    let sign = |other: &'static str| {
        move |shape: ShapeBuilder| {
            user(user(shape, "State", "Sheet.9!User.Next"), "Else", other).row_cell("User", None, RowKey::name("Next"), "Value", "2")
        }
    };
    assert!(!beside(signal, sign("RGB(204,32,39)")));
    assert!(beside(signal, sign("THEMEVAL(\"AccentColor2\")")));
    assert!(beside(signal, sign("Sheet.9!User.Gone")), "a cell that is not there");
    assert!(beside("Sheet.77!FillForegnd", red), "a shape that is not there");
    assert!(beside("LISTSHEETREF()!FillForegnd", red), "a shape that is found as the formula runs");
}

/// Shapes that name each other in a ring, and a row of cells of `length` with a fixed colour at its end.
#[test]
fn a_ring_and_a_way_that_is_too_long_ask_the_theme() {
    let named = |id: u32, other: u32| styled(id).formula(COLOUR, &format!("Sheet.{other}!FillForegnd"), "#a01020");
    let ring = drawing([named(1, 2), named(2, 3), named(3, 1), named(4, 4)], OURS);
    for at in 0..4 {
        assert_eq!(answer(&ring, at), 1.0, "shape {at} of a ring");
    }
    let row = |length: u32| {
        let last = |shape: ShapeBuilder| shape.row_cell("User", None, RowKey::name(&format!("C{length}")), "Value", "#a01020");
        let steps = (1..length).fold(styled(1), |shape, n| user(shape, &format!("C{n}"), &format!("User.C{}", n + 1)));
        answer(&drawing([last(steps).formula(COLOUR, "User.C1", "#a01020")], OURS), 0)
    };
    assert_eq!((row(1), row(30), row(200)), (0.0, 0.0, 1.0));
}

/// What the switch of the shape numbered `at` reads as in a picture.
fn answer(doc: &Document, at: usize) -> f64 {
    let asked = CellAddress::new(sheet(at), CellAddr::direct(SWITCH));
    number(&Evaluator::new(doc, &mut context(OperandMode::Cached)).theme_answer(&asked).unwrap())
}

/// A great many shapes that name each other cost a few steps each.
#[test]
fn a_page_of_shapes_that_name_each_other_costs_a_few_steps_a_shape() {
    const COUNT: u32 = 3_000;
    let pair = |id: u32| if id % 2 == 1 { id + 1 } else { id - 1 };
    let named = (1..=COUNT).map(|id| styled(id).formula(COLOUR, &format!("Sheet.{}!FillForegnd", pair(id)), "#a01020"));
    let doc = drawing(named, OURS);
    let mut ctx = context(OperandMode::Cached);
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    let before = evaluator.steps_left();
    for at in 0..COUNT as usize {
        let asked = CellAddress::new(sheet(at), CellAddr::direct(SWITCH));
        assert_eq!(evaluator.theme_answer(&asked).as_ref().map(number), Some(1.0));
    }
    let steps = (before - evaluator.steps_left()) / u64::from(COUNT);
    assert!(steps < 80, "{steps} steps a shape");
}

/// The instances of a master with a long formula: each name in it is a step for each of them, so a budget ends the work.
#[test]
fn a_long_formula_that_many_shapes_have_from_one_master_is_paid_for_by_its_names() {
    const NAMES: u64 = 2_000;
    const HUNDREDS: usize = 20;
    // (A sum of all the names would be a tree too deep to read.)
    let hundred = format!("MAX({})", vec!["User.A"; 100].join(","));
    let long = format!("IF({}=0,RGB(1,2,3),RGB(4,5,6))", vec![hundred.as_str(); HUNDREDS].join("+"));
    let made = user(ShapeBuilder::new(5).links(Some(6), Some(6), Some(6)), "A", "0").formula(COLOUR, &long, "#010203");
    let mut doc = drawing((1..=20).map(|id| shape(id, "2").master(4)), OURS);
    let long_one = DocBuilder::new().master(4, MasterBuilder::new().shape(made)).build();
    doc.masters.push(std::sync::Arc::clone(long_one.master(4).unwrap()));
    let asked = |at: usize| CellAddress::new(sheet(at), CellAddr::direct(SWITCH));
    let mut ctx = context(OperandMode::Cached);
    let mut evaluator = Evaluator::new(&doc, &mut ctx);
    let before = evaluator.steps_left();
    for at in 0..20 {
        assert_eq!(evaluator.theme_answer(&asked(at)).as_ref().map(number), Some(0.0));
    }
    let steps = before - evaluator.steps_left();
    assert!(steps >= 20 * NAMES, "{steps} steps for 20 shapes with {NAMES} names each");
    let mut small = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(10 * NAMES));
    let mut evaluator = Evaluator::new(&doc, &mut small);
    let spent = (0..20).any(|at| matches!(evaluator.theme_answer(&asked(at)), Some(Value::Error(_))));
    assert!(spent && evaluator.exhausted(), "the budget ends the work");
}

/// A member of an instance takes the colour of the instance's group, and not that of the master's.
#[test]
fn a_member_goes_by_the_colour_that_its_own_group_holds() {
    let instance = |colour: Option<&str>| {
        let top = shape(1, "2").group().master(3).child(shape(2, "2").master_shape(6));
        let top = match colour {
            Some(value) if value.starts_with('#') => top.cell(COLOUR, value),
            Some(formula) => top.formula(COLOUR, formula, "Themed"),
            None => top,
        };
        let doc = drawing([top], OURS);
        let member = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0, 0] });
        let asked = CellAddress::new(member, CellAddr::direct(SWITCH));
        number(&Evaluator::new(&doc, &mut context(OperandMode::Cached)).theme_answer(&asked).unwrap())
    };
    assert_eq!((instance(None), instance(Some("#204060")), instance(Some("THEMEVAL()"))), (0.0, 0.0, 1.0));
}

#[test]
fn a_fixed_colour_of_the_master_or_of_a_style_counts_as_the_shapes() {
    assert_eq!(shown(&|| shape(1, "2").master(1)), (false, true), "the master's");
    assert_eq!(shown(&|| shape(1, "2").master(2)), (true, true), "a formula of the master's");
    assert_eq!(shown(&|| shape(1, "2").master(1).formula(COLOUR, "THEMEVAL()", "Themed")), (true, true), "the theme's over the master's");
    assert_eq!(shown(&|| shape(1, "2").master(2).cell(COLOUR, "#a01020")), (false, true), "the shape's over the master's");
    assert_eq!(shown(&|| shape(1, "2").links(Some(7), Some(7), Some(7))), (false, true), "a style's");
    assert_eq!(shown(&|| shape(1, "2").links(Some(8), Some(8), Some(8))), (true, true), "a formula of a style's");
}

#[test]
fn a_variant_of_plain_fills_and_a_switch_of_the_shapes_own_say_what_they_said() {
    assert_eq!(shown(&|| shape(1, "1").links(Some(6), Some(6), Some(6))), (false, false), "a fill of one colour");
    for (own, says) in [("0", 0.0), ("1", 1.0)] {
        let doc = drawing([styled(1).cell(COLOUR, "#a01020").cell(SWITCH, own)], OURS);
        let asked = CellAddress::new(sheet(0), CellAddr::direct(SWITCH));
        let mut ctx = context(OperandMode::Cached);
        let mut evaluator = Evaluator::new(&doc, &mut ctx);
        assert_eq!(evaluator.theme_answer(&asked), None, "the shape's own {own} asks no theme");
        assert_eq!(number(&evaluator.evaluate(&asked)), says);
    }
}

/// A connector goes by the lists for connectors.
#[test]
fn a_line_with_a_fixed_fill_goes_by_the_same_rule() {
    let line = || ["BeginX", "BeginY", "EndX", "EndY"].iter().fold(styled(1), |shape, cell| shape.cell(cell, "1"));
    assert_eq!(shown(&|| line()), (true, true), "the theme's own colour");
    assert_eq!(shown(&|| line().cell(COLOUR, "#a01020")), (false, true));
}

/// Shapes of one look are told apart by their colours, whichever is asked first.
#[test]
fn an_answer_kept_for_a_look_is_never_that_of_a_shape_with_another_kind_of_colour() {
    let shapes = || vec![styled(1), styled(2).cell(COLOUR, "#a01020"), styled(3).formula(COLOUR, "THEMEVAL()", "Themed"), shape(4, "2").master(1)];
    for (guid, want) in [(OURS, [1.0, 0.0, 1.0, 0.0]), (ANOTHER, [1.0; 4])] {
        let doc = drawing(shapes(), guid);
        for order in [[0, 1, 2, 3], [3, 2, 1, 0]] {
            let mut ctx = context(OperandMode::Cached);
            let mut keeper = Evaluator::new(&doc, &mut ctx);
            for at in order.into_iter().chain(order) {
                let asked = CellAddress::new(sheet(at), CellAddr::direct(SWITCH));
                assert_eq!(keeper.theme_answer(&asked).as_ref().map(number), Some(want[at]), "{guid}: {at} of {order:?}");
            }
        }
    }
}

/// The words stand on the colour that shows: they are dark on a pale one, and the light colour of the theme on its dark gradient.
#[test]
fn the_words_stand_on_the_fixed_colour_and_not_on_the_gradient() {
    let words = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let colour = |shape: ShapeBuilder| {
        let doc = drawing([shape.row_formula("Character", None, RowKey::Ix(0), "Color", "THEMEVAL()", "Themed")], OURS);
        let asked = CellAddress::new(sheet(0), words.clone());
        let read = Evaluator::new(&doc, &mut context(OperandMode::Cached)).theme_answer(&asked).unwrap();
        let worked_out = Evaluator::new(&doc, &mut context(OperandMode::Live)).evaluate(&asked);
        assert_eq!(read, worked_out);
        let Value::Color(c) = read else { panic!("{read:?}") };
        (c.r, c.g, c.b)
    };
    let (white, dark) = ((0xff, 0xff, 0xff), (0x20, 0x30, 0x40));
    assert_eq!(colour(styled(1)), white, "on the gradient");
    assert_eq!(colour(styled(1).cell(COLOUR, "#f0e0a0")), dark, "on a pale colour of the shape's own");
    assert_eq!(colour(styled(1).cell(COLOUR, "#102030")), white, "on a dark one");
    assert_eq!(
        colour(styled(1).cell(COLOUR, "#f0e0a0").cell(SWITCH, "1").cell("FillBkgnd", "#000000")),
        white,
        "on a gradient that the shape turns on itself"
    );
}

/// A value saved beside a call that asks for the switch is worked out again when the colour changes.
#[test]
fn an_edit_of_the_colour_works_out_what_was_saved_beside_the_question() {
    let row = |name: &str| CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let asks = |call: &str| styled(1).row_formula("User", None, RowKey::name("Shown"), "Value", call, "1");
    let edited = |doc: &Document, value: &str| {
        let mut after = doc.clone();
        let write = CellWrite { addr: CellAddr::direct(COLOUR), edit: CellEdit::Value(Held::from_text(value)), origin: WriteOrigin::Automation };
        after.write_batch(vec![(sheet(0), write)]).unwrap();
        let changes = changes_between(doc, &after, 1);
        let report = commit_changed(&mut after, &Budget::default(), EvalOptions::default(), 1, &changes);
        assert!(!report.budget_exhausted, "{report:?}");
        let resolver = diacraft_doc::Resolver::new(&after);
        resolver.resolve(&sheet(0), &row("Shown")).unwrap().value.cell.unwrap().value.as_ref().unwrap().text().to_owned()
    };
    let call = "THEMEVAL(\"FillGradientEnabled\")";
    assert_eq!(edited(&drawing([asks(call)], OURS), "#a01020"), "0");
    assert_eq!(edited(&drawing([asks(call)], ANOTHER), "#a01020"), "1");
}

#[test]
fn a_budget_that_runs_out_on_the_way_gives_an_error_and_no_gradient() {
    let doc = drawing([styled(1).cell(COLOUR, "#a01020")], OURS);
    let asked = CellAddress::new(sheet(0), CellAddr::direct(SWITCH));
    let mut answered = false;
    for steps in 0..200 {
        for kept in [false, true] {
            let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(steps));
            let mut evaluator = Evaluator::new(&doc, &mut ctx);
            let got = if kept { evaluator.theme_answer(&asked).unwrap() } else { evaluator.evaluate(&asked) };
            assert!(number(&got) == 0.0 || matches!(got, Value::Error(_)), "{steps} steps, kept {kept}: {got:?}");
            answered |= number(&got) == 0.0;
        }
    }
    assert!(answered, "200 steps are enough for one answer");
}
