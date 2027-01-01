//! The rule sets DiaCraft makes, one to a file, the table of those it ships ([`shipped`]) and what their rules are written with.
//!
//! **The expressions are written from the words of the specification, not copied from anywhere.** They use the validation functions of `diacraft_calc` (`ROLE`, `ONLAYER`,
//! `GLUEDSHAPES`, `CONNECTEDSHAPES`, `FILTERSET`, `SHAPESONPAGE`, `AGGCOUNT`, `PARENTCONTAINERS`) and the ordinary `HASCATEGORY`, `MASTERNAME`, `LEFT`, `STRSAME` and `SHAPETEXT`.
//!
//! **Connected shapes** (`CONNECTEDSHAPES`) are those at the far end of the connectors glued to a shape, so a connector with a loose end connects nothing; **glued connectors** (`GLUEDSHAPES`) count
//! whatever their far end. Directions 1 and 2 of both are incoming and outgoing, and 4 and 5 of `GLUEDSHAPES` the shapes at the begin and at the end of a connector.
//!
//! `OverlappingShapes` of the DiaCraft Rule Set and the two rules of the DiaCraft BPMN Rule Set about sub-process pages have empty expressions: code serves them ([`Served`]), each keyed by its
//! set's and its own `NameU`.

pub mod bpmn;

mod diacraft;
mod diacraft_bpmn;
mod flowchart;
mod served;

pub use self::diacraft_bpmn::diacraft_bpmn;
pub use diacraft::diacraft;
pub use flowchart::flowchart;
pub use served::Served;

pub use crate::validate::process_rules::ProcessRule;

use std::sync::Arc;

use diacraft_doc::{Rule, RuleSet};
use diacraft_i18n::nc_;

/// The `NameU` of the DiaCraft Rule Set.
pub(crate) const DIACRAFT_SET: &str = "DiaCraft";
/// The `NameU` of the rule of the DiaCraft Rule Set that code serves.
pub(crate) const OVERLAP_RULE: &str = "OverlappingShapes";
/// The `NameU` of the Flowchart Rule Set.
pub(crate) const FLOWCHART_SET: &str = "Flowchart";
/// The `NameU` of the set of BPMN rules, the reference's and DiaCraft's.
pub(crate) const BPMN_SET: &str = "BPMN 2.0";
/// The `NameU` of the DiaCraft BPMN Rule Set.
pub(crate) const DIACRAFT_BPMN_SET: &str = "DiaCraftBPMN";
/// The `NameU`s of the rules of the DiaCraft BPMN Rule Set about sub-process pages.
const ELEMENT_NOT_ALLOWED_RULE: &str = "ElementNotAllowedHere";
pub(crate) const WITHOUT_PAGE_RULE: &str = "SubProcessWithoutPage";

/// The sets that DiaCraft ships, in the order Import Rules From lists them.
static SHIPPED: [Shipped; 4] = [
    Shipped { name_u: FLOWCHART_SET, shown: nc_!("ribbon", "Flowchart Rule Set"), word: "flowchart", make: flowchart },
    Shipped { name_u: DIACRAFT_SET, shown: nc_!("ribbon", "DiaCraft Rule Set"), word: "diacraft", make: diacraft },
    Shipped { name_u: BPMN_SET, shown: nc_!("ribbon", "BPMN 2.0 Rule Set"), word: "bpmn", make: bpmn::bpmn },
    Shipped { name_u: DIACRAFT_BPMN_SET, shown: nc_!("ribbon", "DiaCraft BPMN Rule Set"), word: "diacraft_bpmn", make: diacraft_bpmn },
];

/// A rule set that DiaCraft ships.
#[derive(Debug)]
pub struct Shipped {
    /// Its `NameU`.
    pub name_u: &'static str,
    /// The English name Import Rules From lists it under. The window translates it.
    pub shown: &'static str,
    /// The word that `process.import_rules` takes for it.
    pub word: &'static str,
    /// Makes the set.
    pub make: fn() -> RuleSet,
}

/// The sets that DiaCraft ships.
#[must_use]
pub fn shipped() -> &'static [Shipped] {
    &SHIPPED
}

fn rule(name_u: &str, category: &str, description: &str, target: u32, filter: String, test: String) -> Rule {
    Rule {
        name_u: Arc::from(name_u),
        category: Arc::from(category),
        description: Arc::from(description),
        target,
        filter: Arc::from(filter.as_str()),
        test: Arc::from(test.as_str()),
        ..Rule::default()
    }
}

/// The page's top-level shapes that satisfy `inner` (an expression about one shape), as a set expression for a rule whose target is a page.
#[must_use]
pub fn on_page(inner: &str) -> String {
    format!("FILTERSET(SHAPESONPAGE(),{})", quoted(inner))
}

/// [`on_page`] for a rule whose target is a shape. Asked of a shape, `SHAPESONPAGE()` finds nothing, so the shape's page is named before it.
#[must_use]
pub fn on_its_page(inner: &str) -> String {
    format!("FILTERSET(ThePage!SHAPESONPAGE(),{})", quoted(inner))
}

/// A text as an expression's string argument: in quotes, a quote in it doubled.
fn quoted(text: &str) -> String {
    format!("\"{}\"", text.replace('"', "\"\""))
}
