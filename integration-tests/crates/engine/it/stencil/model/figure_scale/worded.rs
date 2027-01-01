//! The lengths of a master that follow its words, which keep their size on paper, and those of a route: the sweeps hold every other one.

use diacraft_engine::stencil::find_master;

/// Whether `id` is a connector that a route is laid for. Its bends stand by the page's distances, which are lengths on paper, and which leg comes first goes by how far apart its ends are on
/// paper: within the range of eight, where a drop keeps its size in drawing units, its path is another one on a page of another scale.
pub(super) fn is_routed(id: &str) -> bool {
    find_master(id).is_some_and(|spec| spec.is_connector() && !spec.is_fixed_1d())
}

/// Whether the cell `name` is of the path of such a connector, or of the place of its text, which stands half way along it.
pub(super) fn of_the_path(name: &str) -> bool {
    name.starts_with("Geometry") || matches!(name, "TxtPinX" | "TxtPinY")
}

/// Whether the cell `name` of `id` is of a text block that is as wide as its words: words keep their size on paper, so within the range they take more of the drawing's
/// units, and a measure's label is another number on a page of another scale. The sweeps hold every other length of these masters.
pub(super) fn follows_its_words(id: &str, name: &str) -> bool {
    const WORDED: [&str; 9] = [
        "drawing-tools.horizontal-measure",
        "drawing-tools.vertical-measure",
        "ee-telecom.switching-stage",
        "ee-transmission-paths-classic.3-line-bus-elbow",
        // The block of a straight line bus is never narrower than a length on paper, while the width of the bus stays in the drawing.
        "ee-transmission-paths.2-line-bus",
        "ee-transmission-paths.3-line-bus",
        "ee-transmission-paths.4-line-bus",
        // An actor's name hangs under the figure as wide as its words (M6, M6).
        "uml-communication.actor",
        "uml-usecase.actor",
    ];
    matches!(name, "TxtWidth" | "TxtLocPinX") && WORDED.contains(&id)
        || of_a_routed_block(id, name)
        || of_written_words(id, name)
        || of_a_size_label(id, name)
        || in_a_block_of_words(id, name)
        || of_words_past_a_line(id, name)
        || of_an_unlabelled_group(id, name)
        || of_a_number_of_a_set(id, name)
        || of_the_number_of_a_dimension(id, name)
        || of_a_word_block(id, name)
}

/// Whether the cell `name` of `id` is of the block of a label of Transmission Paths, of UML Activity's separator, of the website Form or of the FIFO lane: their width and height are those
/// of their words, their local pin its middle, and their pin the handle that follows the height; the labels' height too.
fn of_a_word_block(id: &str, name: &str) -> bool {
    match id {
        "ee-transmission-paths.label" | "ee-transmission-paths-classic.label" => {
            matches!(name, "TxtWidth" | "TxtHeight" | "TxtLocPinX" | "TxtLocPinY")
        }
        "uml-activity.separator" => matches!(name, "TxtWidth" | "TxtLocPinX"),
        "conceptual-web-site.form" | "value-stream.fifo-lane" => {
            name.ends_with("TxtWidth")
                || name.ends_with("TxtHeight")
                || name.ends_with("TxtPinY")
                || name.ends_with("TxtLocPinX")
                || name.ends_with("TxtLocPinY")
        }
        _ => false,
    }
}

/// Whether the cell `name` of `id` is of the block of a routed connector's words, which is as large as they are.
fn of_a_routed_block(id: &str, name: &str) -> bool {
    matches!(name, "TxtWidth" | "TxtHeight" | "TxtLocPinX" | "TxtLocPinY") && is_routed(id)
}

/// Whether the cell `name` of `id` is of the number of a dimension: its block is as wide as its digits, and that of an outside one ends 12 pt before the begin or beside the second leg, so its middle follows them too.
fn of_the_number_of_a_dimension(id: &str, name: &str) -> bool {
    const OUTSIDE: [&str; 5] = ["angle-outside", "aligned-out-even", "aligned-out-uneven", "horizontal-outside", "vertical-outside"];
    let Some(short) = ["dimensioning-architectural.", "dimensioning-engineering."].iter().find_map(|stencil| id.strip_prefix(stencil)) else {
        return false;
    };
    let is_a_box = matches!(short, "room-measure" | "centerline" | "special-characters");
    !is_a_box && matches!(name, "TxtWidth" | "TxtLocPinX") || OUTSIDE.contains(&short) && name == "TxtPinX"
}

/// Whether the cell `name` of `id` is of a number of a set of dimensions: its block is as large as its digits, and that of a set of ordinates starts just past its leader, so its middle follows
/// them too. The numbers of the further lines are the members, and their boxes are those blocks. Where each stands across its line is held, and so is every other length of the sets.
fn of_a_number_of_a_set(id: &str, name: &str) -> bool {
    const BLOCK: [&str; 5] = ["TxtPinX", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY"];
    let of_a_member = || {
        let sized = ["PinX", "Width", "Height", "LocPinX", "LocPinY"].iter().any(|cell| name.ends_with(cell));
        name.starts_with('m') && (sized || name.contains("Geometry"))
    };
    let is_a_set = id.starts_with("dimensioning-") && (id.ends_with("-baseline") || id.contains(".ordinate-multi-"));
    is_a_set && (BLOCK.contains(&name) || of_a_member())
}

/// Whether the cell `name` of `id` is of the pin of a callout's words, which stand past the end of its line: the edge of the letters that faces the line lands on that end, so where the pin sits in
/// the block follows the height of the letters too.
fn of_words_past_a_line(id: &str, name: &str) -> bool {
    matches!(id, "crime-scene-indoor.callout" | "crime-scene-outdoor.callout") && name == "TxtLocPinY"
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
    const WRITTEN: [&str; 31] = [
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
