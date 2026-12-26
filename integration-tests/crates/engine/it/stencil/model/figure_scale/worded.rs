//! The lengths of a master that follow its words, which keep their size on paper: the sweeps hold every other one.

/// Whether the cell `name` of `id` is of a text block that is as wide as its words: words keep their size on paper, so within the range they take more of the drawing's
/// units, and a measure's label is another number on a page of another scale. The sweeps hold every other length of these masters.
pub(super) fn follows_its_words(id: &str, name: &str) -> bool {
    const WORDED: [&str; 8] = [
        "dimensioning-engineering.aligned-uneven",
        "dimensioning-engineering.aligned-out-uneven",
        "drawing-tools.horizontal-measure",
        "drawing-tools.vertical-measure",
        "ee-telecom.switching-stage",
        "ee-transmission-paths-classic.3-line-bus-elbow",
        // An actor's name hangs under the figure as wide as its words (M6, M6).
        "uml-communication.actor",
        "uml-usecase.actor",
    ];
    matches!(name, "TxtWidth" | "TxtLocPinX") && WORDED.contains(&id)
        || of_written_words(id, name)
        || of_a_size_label(id, name)
        || in_a_block_of_words(id, name)
        || of_an_unlabelled_group(id, name)
        || of_a_leader_under_words(id, name)
}

/// Whether the cell `name` of `id` is of the top of a leader of the level ordinate set, which stops under the values where they stand over it: the values keep their size on paper, so on
/// a page of another scale they stand over more or fewer of the leaders. The vertical set's values stand beside its leaders, and every other length of both sets is held.
fn of_a_leader_under_words(id: &str, name: &str) -> bool {
    id == "dimensioning-engineering.ordinate-multi-horizontal" && name.starts_with("Geometry") && name.ends_with("#2.Y")
}

/// Whether the cell `name` of `id` is of the text block of a drawn car, which is as large as its words: a car drops with none, and as the instance of a group it holds the block of its master
/// until a label is typed on it. `same_look/drawn_files.rs` holds the block of a label at each scale.
fn of_an_unlabelled_group(id: &str, name: &str) -> bool {
    const CARS: [&str; 5] = ["mid-size-2-dr-car", "mini-pickup", "mini-van", "police-car", "sport-utility-vehicle"];
    id.strip_prefix("crime-scene-outdoor.").is_some_and(|car| CARS.contains(&car))
        && matches!(name, "TxtWidth" | "TxtLocPinX" | "TxtHeight" | "TxtLocPinY")
}

/// Whether the cell `name` of `id` is of a block whose words state the master's own size: a duct's width by its depth, a parking strip's size and count of stalls. They are other
/// words on a page of another scale, where the drop keeps the size on paper, and the block is as large as they are. A duct's label above its box stands half its height over the upper edge,
/// so its middle follows the words too. Every other length of these masters is held.
fn of_a_size_label(id: &str, name: &str) -> bool {
    shows_its_size(id) && matches!(name, "TxtWidth" | "TxtHeight" | "TxtLocPinX" | "TxtLocPinY")
        || id == "hvac-ductwork.vertical-duct" && name == "TxtPinY"
}

/// Whether the words of `id` state its size, so that they are not the same at two drawing scales.
pub(super) fn shows_its_size(id: &str) -> bool {
    [
        "hvac-ductwork.3-way-junction",
        "hvac-ductwork.branch-duct",
        "hvac-ductwork.miter-bend",
        "hvac-ductwork.straight-duct",
        "hvac-ductwork.vertical-duct",
        "parking-roads-classic.parking-strip-1",
    ]
    .contains(&id)
}

/// Whether the cell `name` of `id` is of a block that words a person writes widen (the built-in masters' places of words): an axis and its label,
/// a title and a signature block, a COM object and an object model, a sign, a label of a map or of a chart, a callout, a measure of a drawn
/// figure, a range label (as wide as its words alone). The block is as long as
/// the master's own words on paper or as the words are, whichever is more, so it is as long as the words are on this page's scale. The frame of the
/// figure is held, and so is every other cell of the block. A member's cells are named after the member.
fn of_written_words(id: &str, name: &str) -> bool {
    const WRITTEN: [&str; 33] = [
        "annotations.ceiling",
        "annotations.level",
        "annotations.reference-callout-1",
        "banners.signature-block",
        "charting.column-header",
        "charting.graph-scale",
        "charting.horizontal-text-3-d-bar",
        "charting.x-axis",
        "charting.x-axis-label",
        "charting.x-y-z-axis",
        "charting.y-axis",
        "charting.y-axis-label",
        "charting.z-axis",
        "charting.z-axis-label",
        "com-ole.com-object",
        "com-ole.object-model",
        "crime-scene-indoor.callout",
        "crime-scene-indoor.title-block",
        "crime-scene-outdoor.callout",
        "crime-scene-outdoor.title-block",
        "dimensioning-engineering.ordinate-multi-horizontal",
        "dimensioning-engineering.ordinate-multi-vertical",
        "drawing-tools.right-triangle-angle-hypotenuse",
        "drawing-tools.sector-numeric",
        "marketing.position-map",
        "memory-objects.range-label",
        "metro-shapes.stop-callout",
        "planting-classic.plant-callout",
        "planting.plant-callout",
        "transportation-shapes.one-way",
        "warehouse-shipping.container-ramp",
        "wireframe-web-navigation.pagination-2",
        "wireframe-web-text-and-annotations.tag-cloud",
    ];
    (name.ends_with("TxtWidth") || name.ends_with("TxtLocPinX")) && WRITTEN.contains(&id)
}

/// Whether the cell `name` of `id` is of the date or the description of a milestone or an interval, its two last members, or of the rows of the group that say how large the two blocks are and where
/// they stand: each is as large as its words. The marker, the stem, the bar, the handles and the frame are held.
fn in_a_block_of_words(id: &str, name: &str) -> bool {
    id.starts_with("timeline.")
        && (id.ends_with("-milestone") || id.contains("-interval"))
        && ["m2.", "m3.", "UserNone#"].iter().any(|of| name.starts_with(of))
}
