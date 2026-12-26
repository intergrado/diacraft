//! Whether a scenario belongs to its model.

use super::{Refusal, RefusalKind};
use crate::ids::Position as _;
use crate::level::Level;
use crate::limits::{MAX_NEEDS, MAX_RESOURCES};
use crate::model::Model;
use crate::scenario::Scenario;
use crate::tally;
use crate::words::count;

/// The lists of `scenario` are as long as those of `model`. At the level of resources, there are not too many of them nor too many needs, and each
/// need names one that is there.
pub(super) fn fits(model: &Model, scenario: &Scenario, level: Level) -> Result<(), Refusal> {
    as_long(scenario.nodes.len(), "elements", model.nodes.len())?;
    as_long(scenario.flows.len(), "sequence flows", model.flows.len())?;
    if level < Level::Resources {
        return Ok(());
    }
    Refusal::over(RefusalKind::Resources, scenario.resources.len(), "resources", MAX_RESOURCES)?;
    for resource in &scenario.resources {
        Refusal::long_name(&resource.name)?;
    }
    let needs = || scenario.nodes.iter().filter_map(|data| data.needs.as_ref());
    let sum = needs().fold(0_usize, |sum, needs| {
        tally::step();
        sum.saturating_add(needs.of.len())
    });
    Refusal::over(RefusalKind::Needs, sum, "needs of resources", MAX_NEEDS)?;
    let named = |at: usize| at < scenario.resources.len();
    if needs().flat_map(|needs| &needs.of).any(|need| !named(need.resource.at())) {
        return Err(Refusal::broken(RefusalKind::Missing, "an activity needs a resource that is not there"));
    }
    Ok(())
}

/// Refuses a list of the scenario that is not as long as the model's.
fn as_long(entries: usize, what: &str, wanted: usize) -> Result<(), Refusal> {
    if entries == wanted {
        return Ok(());
    }
    let what = format!("its scenario has values for {} {what}, and it has {}", count(entries), count(wanted));
    Err(Refusal::broken(RefusalKind::Lists, &what))
}
