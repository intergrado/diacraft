//! The Flowchart Rule Set, with the reference's `NameU`, category and target of each of its 11 rules and DiaCraft's own descriptions and expressions.
//!
//! What each kind of shape is:
//!
//! * A *flowchart shape* is one on the layer "Flowchart" or with the category "Flowchart", a connector among them.
//! * A *Start/End shape* has the category "Start/End" or a universal master name that begins "Start/End" or "Terminator".
//! * A *Decision shape* has the category "Decision" or a universal master name that begins "Decision".
//! * A *connector* is a shape with ends, and a *swimlane* one with the category "Swimlane".
//! * A shape's *text* is its text as shown, fields included: it is empty when that is the empty text.
//!
//! A rule about Start/End or Decision shapes asks about every one, on the layer or not. **A master name is the universal one, compared with its letter case kept**, with `STRSAME`: the language's
//! `=` turns two texts into numbers first, so any two texts with no digits are equal (a probe on the drawing found `"Process"="Decision"` TRUE).

use std::sync::Arc;

use diacraft_doc::RuleSet;

use super::{FLOWCHART_SET, on_page, quoted, rule};

/// The Flowchart Rule Set: 11 rules, active.
#[must_use]
#[expect(clippy::too_many_lines, reason = "rule table: one arm or row per rule")]
pub fn flowchart() -> RuleSet {
    let (fc, se, dec) = (flowchart_shape(), start_end(), decision());
    let rules = vec![
        rule(
            "UngluedConnector",
            "Connectivity",
            "A connector is not glued to a shape at each end",
            0,
            "ROLE()=1".to_owned(),
            "AND(AGGCOUNT(GLUEDSHAPES(4))=1,AGGCOUNT(GLUEDSHAPES(5))=1)".to_owned(),
        ),
        rule(
            "StartWithoutTerminator",
            "Start / End",
            "A flowchart shape that is not a start or end shape has no incoming connector",
            0,
            format!("AND({fc},NOT({se}))"),
            "AGGCOUNT(GLUEDSHAPES(1))>0".to_owned(),
        ),
        rule(
            "EndWithoutTerminator",
            "Start / End",
            "A flowchart shape that is not a start or end shape has no outgoing connector",
            0,
            format!("AND({fc},NOT({se}))"),
            "AGGCOUNT(GLUEDSHAPES(2))>0".to_owned(),
        ),
        rule(
            "NoStartTerminator",
            "Start / End",
            "The page has flowchart shapes and no start shape with an outgoing connection",
            1,
            format!("AGGCOUNT({})>0", on_page(&fc)),
            format!("AGGCOUNT({})>0", on_page(&format!("AND({se},AGGCOUNT(CONNECTEDSHAPES(2))>0)"))),
        ),
        rule(
            "NoEndTerminator",
            "Start / End",
            "The page has flowchart shapes and no end shape with an incoming connection",
            1,
            format!("AGGCOUNT({})>0", on_page(&fc)),
            format!("AGGCOUNT({})>0", on_page(&format!("AND({se},AGGCOUNT(CONNECTEDSHAPES(1))>0)"))),
        ),
        rule(
            "UnconnectedShape",
            "Connectivity",
            "A flowchart shape is connected to no other shape",
            0,
            fc.clone(),
            "AGGCOUNT(CONNECTEDSHAPES(0))>0".to_owned(),
        ),
        rule(
            "TerminatorInMiddle",
            "Connectivity",
            "A start or end shape has both incoming and outgoing connections",
            0,
            se,
            "NOT(AND(AGGCOUNT(CONNECTEDSHAPES(1))>0,AGGCOUNT(CONNECTEDSHAPES(2))>0))".to_owned(),
        ),
        rule(
            "TooFewOutConns",
            "Connectivity",
            "A decision shape has fewer than two outgoing connectors",
            0,
            dec,
            "AGGCOUNT(GLUEDSHAPES(2))>=2".to_owned(),
        ),
        rule(
            "NonFlowchartShape",
            "Connectivity",
            "A connector is glued to a shape that is not a flowchart shape",
            0,
            format!("NOT({fc})"),
            "AGGCOUNT(GLUEDSHAPES(0))=0".to_owned(),
        ),
        rule("NoShapeText", "Text", "A flowchart shape has no text", 0, fc.clone(), "NOT(STRSAME(SHAPETEXT(TheText),\"\"))".to_owned()),
        rule(
            "OutsideCFF",
            "Cross - Functional",
            "A flowchart shape is in no swimlane of the page",
            1,
            format!("AGGCOUNT({})>0", on_page("HASCATEGORY(\"Swimlane\")")),
            format!(
                "AGGCOUNT({})=0",
                on_page(&format!("AND({fc},AGGCOUNT(FILTERSET(PARENTCONTAINERS(),{}))=0)", quoted("HASCATEGORY(\"Swimlane\")")))
            ),
        ),
    ];
    RuleSet {
        name_u: Arc::from(FLOWCHART_SET),
        description: Arc::from("Checks that a flowchart starts and ends, and that its shapes are joined by connectors."),
        enabled: true,
        hidden: Some(false),
        rules,
        ..RuleSet::default()
    }
}

/// A shape on the layer "Flowchart" or with the category "Flowchart".
fn flowchart_shape() -> String {
    "OR(ONLAYER(\"Flowchart\"),HASCATEGORY(\"Flowchart\"))".to_owned()
}

/// A Start/End shape: the category, or a universal master name (750) that begins "Start/End" or "Terminator".
fn start_end() -> String {
    "OR(HASCATEGORY(\"Start/End\"),STRSAME(LEFT(MASTERNAME(750),9),\"Start/End\"),STRSAME(LEFT(MASTERNAME(750),10),\"Terminator\"))".to_owned()
}

/// A Decision shape: the category, or a universal master name (750) that begins "Decision".
fn decision() -> String {
    "OR(HASCATEGORY(\"Decision\"),STRSAME(LEFT(MASTERNAME(750),8),\"Decision\"))".to_owned()
}
