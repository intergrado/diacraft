//! The DiaCraft Rule Set, of two rules.
//!
//! Its `OverlappingShapes` has empty expressions: it is served by code (`draw::overlap`), keyed by its set's and its own `NameU`.

use std::sync::Arc;

use diacraft_doc::RuleSet;

use super::{DIACRAFT_SET, OVERLAP_RULE, rule};

/// The name of the DiaCraft Rule Set. The Flowchart Rule Set has none, as the reference's template sets have none.
const DIACRAFT_NAME: &str = "DiaCraft Rule Set";

/// The DiaCraft Rule Set: `LooseConnector` and `OverlappingShapes`. Not active until it is imported by Import Rules From or by a check of a drawing with no active set.
#[must_use]
pub fn diacraft() -> RuleSet {
    let rules = vec![
        rule(
            "LooseConnector",
            "Connectivity",
            "Loose connector",
            0,
            "ROLE()=1".to_owned(),
            "AND(AGGCOUNT(GLUEDSHAPES(4))>0,AGGCOUNT(GLUEDSHAPES(5))>0)".to_owned(),
        ),
        rule(OVERLAP_RULE, "Layout", "Overlapping shapes", 0, String::new(), String::new()),
    ];
    RuleSet {
        name: Arc::from(DIACRAFT_NAME),
        name_u: Arc::from(DIACRAFT_SET),
        description: Arc::from("Finds connectors that are not glued at both ends, and shapes that overlap."),
        enabled: true,
        hidden: Some(false),
        rules,
        ..RuleSet::default()
    }
}
