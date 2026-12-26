//! What the expressions of the shipped rules ask of the shapes they are worked out on (`check-diagram.md`): the Shape Data rows they name and
//! the shapes of the page.
//!
//! An expression that names a Shape Data row the shape lacks is not true as a whole, whatever stands before the row. So where one names such a row, it may be written only so that it could not be
//! true of the shape in any case. An expression worked out on one shape is a rule's filter, its test, or the text inside a `FILTERSET`.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_calc::{Budget, Evaluation, Expression, Value as Calc};
use diacraft_doc::{Owner, Resolver, RowKey, Rule, SectionKey, SheetRef};
use diacraft_engine::stencil;
use diacraft_engine::validate::rule_sets::shipped;
use diacraft_formula::{BinaryOp, Call, Expr, Qualifier};
use serde_json::json;

use crate::blank_session;

/// The stencils whose shapes a rule may meet: those of a BPMN drawing, the flowchart shapes, and connectors of no kind.
const STENCILS: [&str; 4] = ["bpmn", "flowchart", "cross-functional", "connectors"];

const YES: Can = Can { yes: true, no: false, error: false };
const NO: Can = Can { yes: false, no: true, error: false };
const EITHER: Can = Can { yes: true, no: true, error: false };
const ERROR: Can = Can { yes: false, no: false, error: true };

/// A kind of shape: one that has these Shape Data rows and is of these categories.
struct Kind {
    /// A master that makes one, or the page.
    name: String,
    rows: BTreeSet<String>,
    categories: BTreeSet<String>,
}

/// An expression that is worked out on one shape, or on a page.
struct Level {
    /// The set, the rule and the part of the rule it stands in.
    place: String,
    on_page: bool,
    expression: Expr,
}

/// What a condition can come to on a kind of shape, whatever its rows hold and whatever it is joined to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Can {
    yes: bool,
    no: bool,
    error: bool,
}

impl Can {
    fn or(self, other: Can) -> Can {
        Can { yes: self.yes || other.yes, no: self.no || other.no, error: self.error || other.error }
    }

    /// Nothing but an error.
    fn fails(self) -> bool {
        self == ERROR
    }
}

// ---- the expressions --------------------------------------------------------------------------------------------------------------------

/// The expressions right inside `expr`, in their order.
fn inside(expr: &Expr) -> Vec<&Expr> {
    match expr {
        Expr::Call(call) => {
            let of_qualifiers = call.qualifiers.iter().filter_map(|q| if let Qualifier::Call { args, .. } = q { Some(args) } else { None });
            of_qualifiers.chain([&call.args]).flatten().flatten().collect()
        }
        Expr::Unary(_, x) | Expr::Percent(x) => vec![x],
        Expr::Binary(_, a, b) => vec![a, b],
        _ => Vec::new(),
    }
}

/// `expr` and every expression inside it. A text it holds in quotes is one string.
fn all_in(expr: &Expr) -> Vec<&Expr> {
    let mut met = vec![expr];
    let mut at = 0;
    while let Some(next) = met.get(at).copied() {
        met.extend(inside(next));
        at += 1;
    }
    met
}

/// The calls of the function `name` in `expr`.
fn calls<'e>(expr: &'e Expr, name: &str) -> Vec<&'e Call> {
    all_in(expr).into_iter().filter_map(|e| if let Expr::Call(call) = e { Some(&**call) } else { None }).filter(|call| call.is(name)).collect()
}

/// The text that `expr` makes: a string, or several joined to numbers, for each of which a 0 stands here.
fn text_of(expr: &Expr) -> String {
    match expr {
        Expr::Str(text) => text.to_string(),
        Expr::Binary(BinaryOp::Cat, a, b) => text_of(a) + &text_of(b),
        _ => "0".to_owned(),
    }
}

fn parsed(text: &str) -> Expr {
    diacraft_formula::parse(text).ast.unwrap_or_else(|e| panic!("{text} does not parse: {e:?}"))
}

/// The expression and those in the texts of its `FILTERSET`s, each of which is worked out on a shape of its own.
fn levels_of(place: &str, on_page: bool, expression: Expr) -> Vec<Level> {
    let texts: Vec<String> = calls(&expression, "FILTERSET").iter().map(|call| text_of(call.args[1].as_ref().unwrap())).collect();
    let mut levels = vec![Level { place: place.to_owned(), on_page, expression }];
    levels.extend(texts.iter().flat_map(|text| levels_of(&format!("{place}, in a set"), false, parsed(text))));
    levels
}

/// The filter and the test of a rule, each with the expressions in it. A rule that code serves has none.
fn parts(set: &str, rule: &Rule) -> Option<[Vec<Level>; 2]> {
    let of = |part: &str, text: &str| levels_of(&format!("{set}, {}, {part}", rule.name_u), rule.target == 1, parsed(text));
    (!rule.test.is_empty()).then(|| [of("filter", if rule.filter.is_empty() { "TRUE" } else { &rule.filter }), of("test", &rule.test)])
}

/// [`parts`] of every rule of every shipped set.
fn rules() -> Vec<[Vec<Level>; 2]> {
    shipped().iter().flat_map(|set| (set.make)().rules.iter().filter_map(|rule| parts(set.name_u, rule)).collect::<Vec<_>>()).collect()
}

/// The Shape Data rows of its own shape that an expression names.
fn rows_named(expression: &Expr) -> BTreeSet<String> {
    let row = |e: &Expr| match e {
        Expr::Ref(cell) if cell.qualifiers.is_empty() && cell.path[0].name.eq_ignore_ascii_case("Prop") => Some(cell.path[1].name.to_string()),
        _ => None,
    };
    all_in(expression).into_iter().filter_map(row).collect()
}

// ---- the kinds of shape -----------------------------------------------------------------------------------------------------------------

/// The page, and each kind of shape that the masters of [`STENCILS`] make at the top level of a page, told apart by `categories`.
fn kinds(categories: &BTreeSet<String>) -> Vec<Kind> {
    let mut found = BTreeMap::from([((BTreeSet::new(), BTreeSet::new()), "the page".to_owned())]);
    for id in STENCILS {
        let stencil = stencil::stencils().iter().find(|stencil| stencil.id == id).unwrap();
        for master in stencil.listed().filter(|master| !master.is_hidden()) {
            let mut s = blank_session();
            // A master that is dropped only on a shape of another is made with that one, as a phase is with a pool.
            if s.execute("shape.drop", &json!({"page": 1, "stencil": id, "master": master.id, "x": 5.0, "y": 4.0})).is_err() {
                continue;
            }
            let drawing = s.document().unwrap();
            for shape in &drawing.page(1).unwrap().shapes {
                let sheet = SheetRef::Shape(drawing.find_shape(Owner::Page(1), shape.id).unwrap());
                let rows = Resolver::new(drawing).effective_rows(&sheet, &SectionKey::new("Property", None)).unwrap();
                let rows = rows.iter().filter_map(|row| if let RowKey::Name(name) = &row.key { Some(name.to_string()) } else { None }).collect();
                let mut run = Evaluation::new(drawing, Budget::default());
                let mut is_a = |category: &str| run.evaluate(&sheet, &Expression::parse(&format!("HASCATEGORY(\"{category}\")"))) == Calc::Bool(true);
                let of = categories.iter().filter(|category| is_a(category)).cloned().collect();
                found.entry((rows, of)).or_insert_with(|| master.id.to_owned());
            }
        }
    }
    found.into_iter().map(|((rows, categories), name)| Kind { name, rows, categories }).collect()
}

/// The categories that the expressions name.
fn categories_named<'l>(levels: impl Iterator<Item = &'l Level>) -> BTreeSet<String> {
    levels.flat_map(|level| calls(&level.expression, "HASCATEGORY")).map(|call| text_of(call.args[0].as_ref().unwrap())).collect()
}

// ---- what a condition can come to -------------------------------------------------------------------------------------------------------

/// What `expr` can come to on a shape of the kind, a row that the shape lacks being an error where the expression reaches it and nothing more.
fn can_be(expr: &Expr, kind: &Kind) -> Can {
    let read = |e: &Expr| can_be(e, kind);
    match expr {
        Expr::Bool(yes) => {
            if *yes {
                YES
            } else {
                NO
            }
        }
        Expr::Ref(_) => {
            if rows_named(expr).is_subset(&kind.rows) {
                EITHER
            } else {
                ERROR
            }
        }
        Expr::Call(call) => call_can_be(call, kind),
        _ => {
            let parts: Vec<Can> = inside(expr).into_iter().map(read).collect();
            if parts.iter().any(|part| part.fails()) { ERROR } else { EITHER }
        }
    }
}

fn call_can_be(call: &Call, kind: &Kind) -> Can {
    let args: Vec<Can> = call.args.iter().flatten().map(|arg| can_be(arg, kind)).collect();
    let fails = args.iter().any(|arg| arg.fails());
    let error = args.iter().any(|arg| arg.error);
    match &*call.name.to_ascii_uppercase() {
        "HASCATEGORY" => {
            if kind.categories.contains(&text_of(call.args[0].as_ref().unwrap())) {
                YES
            } else {
                NO
            }
        }
        // An error is no word.
        "STRSAME" => {
            if fails {
                NO
            } else {
                EITHER
            }
        }
        "ISERROR" => Can { yes: args[0].error, no: args[0].yes || args[0].no, error: false },
        "IF" => {
            let [asked, then, other] = args[..] else { panic!("IF takes three: {call:?}") };
            let ways = [(asked.yes, then), (asked.no, other), (asked.error, ERROR)];
            ways.into_iter().filter(|(taken, _)| *taken).map(|(_, comes_to)| comes_to).reduce(Can::or).unwrap()
        }
        _ if fails => ERROR,
        "NOT" => Can { yes: args[0].no, no: args[0].yes, error },
        "AND" => Can { yes: args.iter().all(|arg| arg.yes), no: args.iter().any(|arg| arg.no), error },
        "OR" => Can { yes: args.iter().any(|arg| arg.yes), no: args.iter().all(|arg| arg.no), error },
        _ => EITHER,
    }
}

// ---- the tests --------------------------------------------------------------------------------------------------------------------------

/// The reading of conditions that the next test stands on.
#[test]
fn a_condition_is_read_for_what_it_can_come_to_on_a_kind_of_shape() {
    let text = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect::<BTreeSet<_>>();
    let task = Kind { name: "a task".to_owned(), rows: text(&["Type"]), categories: text(&["Task"]) };
    let same = |row: &str| format!("STRSAME(Prop.{row},\"x\",TRUE)");
    let (has, lacks) = (same("Type"), same("Trigger"));
    for (condition, want) in [
        ("HASCATEGORY(\"Task\")".to_owned(), YES),
        ("HASCATEGORY(\"Event\")".to_owned(), NO),
        (has.clone(), EITHER),
        (lacks.clone(), NO),
        (format!("NOT({lacks})"), YES),
        (format!("OR({has},{lacks})"), EITHER),
        (format!("AND({has},{lacks})"), NO),
        ("Prop.Trigger".to_owned(), ERROR),
        ("Prop.Trigger>0".to_owned(), ERROR),
        ("NOT(Prop.Trigger)".to_owned(), ERROR),
        ("OR(HASCATEGORY(\"Task\"),Prop.Trigger)".to_owned(), ERROR),
        ("IF(ISERROR(Prop.Trigger),FALSE,TRUE)".to_owned(), NO),
        ("IF(HASCATEGORY(\"Event\"),Prop.Trigger,TRUE)".to_owned(), YES),
        ("IF(HASCATEGORY(\"Task\"),Prop.Trigger,TRUE)".to_owned(), ERROR),
        ("AGGCOUNT(FILTERSET(GLUEDSHAPES(1),\"Prop.Trigger\"))>0".to_owned(), EITHER),
    ] {
        assert_eq!(can_be(&parsed(&condition), &task), want, "{condition}");
    }
    let joined = "AGGCOUNT(FILTERSET(CALLOUTS(),\"AND(Prop.Type,AGGCOUNT(PARENTCONTAINERS())=\"&(AGGCOUNT(CALLOUTS())-1)&\")\"))";
    let levels = levels_of("a rule", false, parsed(joined));
    assert_eq!(levels.iter().map(|level| rows_named(&level.expression)).collect::<Vec<_>>(), [text(&[]), text(&["Type"])]);
}

#[test]
fn no_expression_of_a_rule_can_be_true_of_a_shape_that_lacks_a_row_it_names() {
    let rules = rules();
    let kinds = kinds(&categories_named(rules.iter().flatten().flatten()));
    let (mut wrong, mut without) = (BTreeSet::new(), 0);
    for [filter, test] in &rules {
        for (level, is_the_test) in filter.iter().map(|level| (level, false)).chain(test.iter().zip(0..).map(|(level, at)| (level, at == 0))) {
            let named = rows_named(&level.expression);
            for kind in kinds.iter().filter(|kind| !named.is_subset(&kind.rows)) {
                // A rule tests only what its filter keeps.
                if is_the_test && !can_be(&filter[0].expression, kind).yes {
                    continue;
                }
                without += 1;
                if can_be(&level.expression, kind).yes {
                    wrong.insert(format!("{}: could be true of {}, which lacks a row of {named:?}", level.place, kind.name));
                }
            }
        }
    }
    println!("{} rules, {} kinds of shape, {without} expressions held to one that lacks a row", rules.len(), kinds.len());
    assert!(rules.len() > 90 && kinds.len() > 12 && without > 500, "{} rules, {} kinds, {without} expressions", rules.len(), kinds.len());
    assert!(wrong.is_empty(), "{}", wrong.into_iter().collect::<Vec<_>>().join("\n"));
}

/// A row that no shape has would make its expression not true of every shape.
#[test]
fn every_row_that_a_rule_names_is_a_row_of_a_bpmn_shape() {
    let rules = rules();
    let named: BTreeSet<String> = rules.iter().flatten().flatten().flat_map(|level| rows_named(&level.expression)).collect();
    let held: BTreeSet<String> = kinds(&BTreeSet::new()).into_iter().flat_map(|kind| kind.rows).collect();
    assert!(named.len() > 8, "{named:?}");
    assert_eq!(named.difference(&held).collect::<Vec<_>>(), Vec::<&String>::new());
}

/// Asked of a shape, `SHAPESONPAGE()` finds nothing: the page is named before it.
#[test]
fn an_expression_worked_out_on_a_shape_names_the_page_whose_shapes_it_asks_for() {
    let mut asked = [0, 0];
    let mut wrong = BTreeSet::new();
    for level in rules().iter().flatten().flatten() {
        for call in calls(&level.expression, "SHAPESONPAGE") {
            asked[usize::from(level.on_page)] += 1;
            if !level.on_page && call.qualifiers.is_empty() {
                wrong.insert(level.place.clone());
            }
        }
    }
    assert!(asked.iter().all(|times| *times >= 6), "asked of a shape and of a page: {asked:?}");
    assert!(wrong.is_empty(), "{wrong:#?}");
}
