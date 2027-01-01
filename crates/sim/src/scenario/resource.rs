//! Who or what does the work.

/// A resource: so many people or machines of one kind.
#[derive(Clone, Debug, PartialEq)]
pub struct Resource {
    pub name: String,
    /// How many units of it there are.
    pub quantity: u32,
    /// What one unit costs each time it is taken.
    pub fixed_cost: f64,
    /// What one unit costs for each [`Scenario::unit`](crate::Scenario::unit) of use.
    pub unit_cost: f64,
}
