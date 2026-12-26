//! The names of BPSim's elements in the order its schema puts them in.

/// The children of a `Scenario` that DiaCraft writes before and after the entries.
pub(crate) const SCENARIO_PARAMETERS: &str = "ScenarioParameters";
pub(crate) const ENTRY: &str = "ElementParameters";
pub(crate) const CALENDAR: &str = "Calendar";
pub(crate) const EXTENSION: &str = "VendorExtension";

/// The groups of an entry.
pub(crate) const TIMES: &str = "TimeParameters";
pub(crate) const CONTROL: &str = "ControlParameters";
pub(crate) const RESOURCES: &str = "ResourceParameters";
pub(crate) const PRIORITIES: &str = "PriorityParameters";
pub(crate) const COSTS: &str = "CostParameters";
pub(crate) const PROPERTIES: &str = "PropertyParameters";

/// What a parameter holds beside its values.
pub(crate) const REQUEST: &str = "ResultRequest";

/// The constants and the two other kinds of a value.
pub(crate) const NUMERIC: &str = "NumericParameter";
pub(crate) const FLOATING: &str = "FloatingParameter";
pub(crate) const DURATION: &str = "DurationParameter";
pub(crate) const DATE_TIME: &str = "DateTimeParameter";
pub(crate) const BOOLEAN: &str = "BooleanParameter";
pub(crate) const STRING: &str = "StringParameter";
pub(crate) const EXPRESSION: &str = "ExpressionParameter";
pub(crate) const ENUMERATION: &str = "EnumParameter";

/// The distribution of points, and a point of it.
pub(crate) const USER_DISTRIBUTION: &str = "UserDistribution";
pub(crate) const POINT: &str = "UserDistributionDataPoint";

/// The elements BPSim has for a value of a parameter: the constants, the thirteen distributions, the list and the expression. Another element of a parameter is none,
/// whatever its namespace, so no edit takes it for the value.
pub(crate) const VALUES: &[&str] = &[
    NUMERIC,
    FLOATING,
    DURATION,
    DATE_TIME,
    BOOLEAN,
    STRING,
    ENUMERATION,
    EXPRESSION,
    "BetaDistribution",
    "BinomialDistribution",
    "ErlangDistribution",
    "GammaDistribution",
    "LogNormalDistribution",
    "NegativeExponentialDistribution",
    "NormalDistribution",
    "PoissonDistribution",
    "TriangularDistribution",
    "TruncatedNormalDistribution",
    "UniformDistribution",
    USER_DISTRIBUTION,
    "WeibullDistribution",
];

/// The children of an entry, in order.
pub(crate) const ENTRY_ORDER: &[&str] = &[TIMES, CONTROL, RESOURCES, PRIORITIES, COSTS, PROPERTIES, EXTENSION];

/// The children of `ScenarioParameters`, in order.
pub(crate) const SCENARIO_ORDER: &[&str] = &["Start", "Duration", "Warmup", PROPERTIES];

/// The parameters of the group `group`, in order.
pub(crate) fn order_of(group: &str) -> &'static [&'static str] {
    match group {
        TIMES => &[
            "TransferTime",
            "QueueTime",
            "WaitTime",
            "SetUpTime",
            "ProcessingTime",
            "ValidationTime",
            "ReworkTime",
            "LagTime",
            "Duration",
            "ElapsedTime",
        ],
        CONTROL => &["Probability", "Condition", "InterTriggerTimer", "TriggerCount"],
        RESOURCES => &["Selection", "Availability", "Quantity", "Role"],
        PRIORITIES => &["Interruptible", "Priority"],
        COSTS => &["FixedCost", "UnitCost"],
        PROPERTIES => &["Property", "QueueLength"],
        SCENARIO_PARAMETERS => SCENARIO_ORDER,
        _ => &[],
    }
}
