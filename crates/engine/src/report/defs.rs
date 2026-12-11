//! DiaCraft's built-in report definitions: a name, the shapes a report reads and its columns.
//!
//! **Every definition is DiaCraft's own.** The class-based reports are provisional. No source gives the columns of the reference's report definitions or their order
//! What its Move report reports, or the format its definitions are held in. The
//! columns are the shape's text and the shown Shape Data rows of the class the report reads, in the order the stencil specifications give them
//! (the D rows and each master's M10), and a hidden row is left out unless a column says otherwise ([`Column::even_hidden`]).
//!
//! * **The Maps reports** read the class rows the floor-plan masters carry in Shape Data: a door's `Prop.ShapeType`
//!   is `Door`, a window's `Window`, a space's `Space`, and an asset is a shape whose `Prop.ShapeClass` is `Asset` (the furniture and equipment)
//!   or whose `Prop.ShapeType` is `Asset`, `Computer` or `Printer` (the resource labels). The door rows
//!   are and the doors' own rows, the window rows and the windows' own, the space rows
//!   and the spaces' own, the asset rows and the resource labels' M10.
//! * **The Move report** lists the assets with the space each belongs to (`Prop.BelongsTo`), which the masters hold hidden: its column reads
//!   the row even so. What the reference's Move report shows is not known.
//! * **The process lists** read `User.ShapeClass`: `Equipment` (the equipment specifications), `Pipelines`
//!   `Valve` and `Instrument`. Their columns are the text, the
//!   component tag (`User.PEComponentTag`, a column of ours: an instrument has no Shape Data) and the class's data set.

/// Where a column reads its value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// The text the shape shows: its own, or its master's while it holds none, its fields' results in place.
    Text,
    /// The shown value of the Shape Data row of this name (`Prop.<row>`), matched in any letter case.
    Prop(&'static str),
    /// The value of the `User` row of this name.
    User(&'static str),
    /// The name of a master in an inventory grouped by its ID.
    MasterName,
    /// The number of instances in that inventory group.
    Quantity,
}

/// One column of a report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Column {
    /// The key a program reads the column by.
    pub key: &'static str,
    /// The words of its heading.
    pub label: &'static str,
    pub source: Source,
    /// Whether a Shape Data row the shape holds hidden is read all the same: only the Move report's Belongs to.
    pub even_hidden: bool,
}

/// What a report reads its class from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    /// `Prop.<row>`: Shape Data.
    Prop,
    /// `User.<row>`.
    User,
}

/// One test a shape passes to be reported: the value of a row is one of `values`, compared without the blanks at either end and in any letter case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Match {
    pub section: Section,
    pub row: &'static str,
    pub values: &'static [&'static str],
}

/// A report definition.
#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    /// The id a program names it by.
    pub id: &'static str,
    /// The name a person sees, and its heading on the page.
    pub name: &'static str,
    /// What it lists, in words.
    pub description: &'static str,
    /// The shapes it reads: a shape that passes any one test.
    pub filter: &'static [Match],
    pub columns: &'static [Column],
    /// Whether the definition is DiaCraft's provisional target, which no source confirms.
    pub provisional: bool,
}

const fn text() -> Column {
    Column { key: "text", label: "Text", source: Source::Text, even_hidden: false }
}

const fn prop(key: &'static str, row: &'static str, label: &'static str) -> Column {
    Column { key, label, source: Source::Prop(row), even_hidden: false }
}

const fn tag() -> Column {
    Column { key: "tag", label: "Tag", source: Source::User("PEComponentTag"), even_hidden: false }
}

const fn class_is(row: &'static str, values: &'static [&'static str]) -> Match {
    Match { section: Section::Prop, row, values }
}

const fn user_class(values: &'static [&'static str]) -> Match {
    Match { section: Section::User, row: "ShapeClass", values }
}

static DOOR_FILTER: [Match; 1] = [class_is("ShapeType", &["Door"])];
static DOOR_COLUMNS: [Column; 7] = [
    text(),
    prop("door_height", "VisDoorHeight", "Door height"),
    prop("door_width", "SubType", "Door width"),
    prop("door_open_percentage", "VisDoorOpenPercent", "Door open percentage"),
    prop("fire_rating", "FireRating", "Fire rating"),
    prop("door_number", "DoorNumber", "Door number"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The doors of the page.
pub static DOOR_SCHEDULE: Report = Report {
    id: "door-schedule",
    name: "Door schedule",
    description: "The doors of the page, one row each: height, width, how far open, fire rating, number and base elevation.",
    filter: &DOOR_FILTER,
    columns: &DOOR_COLUMNS,
    provisional: true,
};

static WINDOW_FILTER: [Match; 1] = [class_is("ShapeType", &["Window"])];
static WINDOW_COLUMNS: [Column; 7] = [
    text(),
    prop("window_height", "visWndwHeight", "Window height"),
    prop("window_width", "SubType", "Window width"),
    prop("window_header_height", "VisWndwHeaderHeight", "Window header height"),
    prop("window_within_wall_offset", "VisJustification", "Window within wall offset"),
    prop("fire_rating", "FireRating", "Fire rating"),
    prop("window_number", "WndwNumber", "Window number"),
];

/// The windows of the page.
pub static WINDOW_SCHEDULE: Report = Report {
    id: "window-schedule",
    name: "Window schedule",
    description: "The windows of the page, one row each: height, width, header height, place in the wall, fire rating and number.",
    filter: &WINDOW_FILTER,
    columns: &WINDOW_COLUMNS,
    provisional: true,
};

static SPACE_FILTER: [Match; 1] = [class_is("ShapeType", &["Space"])];
static SPACE_COLUMNS: [Column; 12] = [
    text(),
    prop("name", "Name", "Name"),
    prop("space_id", "LocationID", "Space ID"),
    prop("department", "Department", "Department"),
    prop("space_use", "Use", "Space use"),
    prop("phone_number", "PhoneNumber", "Phone number"),
    prop("occupancy", "OccupantCount", "Occupancy"),
    prop("capacity", "OccupantCapacity", "Capacity"),
    prop("space_height", "SpaceHeight", "Space height"),
    prop("zones", "Zones", "Zones"),
    prop("calculated_area", "visArea", "Calculated area"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The spaces of the page.
pub static SPACE_REPORT: Report = Report {
    id: "space-report",
    name: "Space report",
    description: "The spaces of the page, one row each: name, space ID, department, use, phone, occupancy, capacity, height, zones, area and base elevation.",
    filter: &SPACE_FILTER,
    columns: &SPACE_COLUMNS,
    provisional: true,
};

static ASSET_FILTER: [Match; 2] = [class_is("ShapeClass", &["Asset"]), class_is("ShapeType", &["Asset", "Computer", "Printer"])];
static ASSET_COLUMNS: [Column; 10] = [
    text(),
    prop("name", "Name", "Name"),
    prop("department", "Department", "Department"),
    prop("asset_number", "AssetNumber", "Asset number"),
    prop("serial_number", "SerialNumber", "Serial number"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("product_number", "ProductNumber", "Product number"),
    prop("product_description", "ProductDescription", "Product description"),
    prop("purchase_date", "PurchaseDate", "Purchase date"),
    prop("base_elevation", "BaseElevation", "Base elevation"),
];

/// The furniture, equipment and resource labels of the page.
pub static ASSET_REPORT: Report = Report {
    id: "asset-report",
    name: "Asset report",
    description: "The assets of the page (furniture, equipment, computers and printers), one row each: name, department, asset and serial numbers, maker, product and purchase date.",
    filter: &ASSET_FILTER,
    columns: &ASSET_COLUMNS,
    provisional: true,
};

static MOVE_COLUMNS: [Column; 5] = [
    text(),
    prop("name", "Name", "Name"),
    prop("department", "Department", "Department"),
    Column { key: "belongs_to", label: "Belongs to", source: Source::Prop("BelongsTo"), even_hidden: true },
    prop("asset_number", "AssetNumber", "Asset number"),
];

/// The assets of the page with the space each belongs to.
pub static MOVE_REPORT: Report = Report {
    id: "move-report",
    name: "Move report",
    description: "The assets of the page with the space each belongs to, for planning a move.",
    filter: &ASSET_FILTER,
    columns: &MOVE_COLUMNS,
    provisional: true,
};

static EQUIPMENT_FILTER: [Match; 1] = [user_class(&["Equipment"])];
static EQUIPMENT_COLUMNS: [Column; 6] = [
    text(),
    tag(),
    prop("description", "Description", "Description"),
    prop("material", "Material", "Material"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("model", "Model", "Model"),
];

/// The process equipment of the page.
pub static EQUIPMENT_LIST: Report = Report {
    id: "equipment-list",
    name: "Equipment list",
    description: "The process equipment of the page (vessels, pumps, heat exchangers and the like), one row each: tag, description, material, maker and model.",
    filter: &EQUIPMENT_FILTER,
    columns: &EQUIPMENT_COLUMNS,
    provisional: true,
};

static PIPELINE_FILTER: [Match; 1] = [user_class(&["Pipelines"])];
static PIPELINE_COLUMNS: [Column; 8] = [
    text(),
    tag(),
    prop("description", "Description", "Description"),
    prop("line_size", "LineSize", "Line size"),
    prop("schedule", "Schedule", "Schedule"),
    prop("material", "Material", "Material"),
    prop("design_pressure", "DesignPressure", "Design pressure"),
    prop("design_temperature", "DesignTemperature", "Design temperature"),
];

/// The pipelines of the page.
pub static PIPELINE_LIST: Report = Report {
    id: "pipeline-list",
    name: "Pipeline list",
    description: "The pipelines of the page, one row each: tag, description, line size, schedule, material, design pressure and temperature.",
    filter: &PIPELINE_FILTER,
    columns: &PIPELINE_COLUMNS,
    provisional: true,
};

static VALVE_FILTER: [Match; 1] = [user_class(&["Valve"])];
static VALVE_COLUMNS: [Column; 8] = [
    text(),
    tag(),
    prop("valve_type", "SubType", "Valve type"),
    prop("description", "Description", "Description"),
    prop("line_size", "LineSize", "Line size"),
    prop("valve_class", "ValveClass", "Valve class"),
    prop("manufacturer", "Manufacturer", "Manufacturer"),
    prop("model", "Model", "Model"),
];

/// The valves of the page.
pub static VALVE_LIST: Report = Report {
    id: "valve-list",
    name: "Valve list",
    description: "The valves of the page, one row each: tag, valve type, description, line size, valve class, maker and model.",
    filter: &VALVE_FILTER,
    columns: &VALVE_COLUMNS,
    provisional: true,
};

static INSTRUMENT_FILTER: [Match; 1] = [user_class(&["Instrument"])];
static INSTRUMENT_COLUMNS: [Column; 2] = [text(), tag()];

/// The instruments of the page.
pub static INSTRUMENT_LIST: Report = Report {
    id: "instrument-list",
    name: "Instrument list",
    description: "The instruments of the page, one row each: the text and the tag.",
    filter: &INSTRUMENT_FILTER,
    columns: &INSTRUMENT_COLUMNS,
    provisional: true,
};

pub(super) static BILL_OF_MATERIALS: Report = Report {
    id: "bill-of-materials",
    name: "Bill of materials",
    description: "Counts installed shapes by their master on the current page. Freehand shapes and report tables are not counted.",
    filter: &[],
    columns: &[
        Column { key: "part", label: "Part", source: Source::MasterName, even_hidden: false },
        Column { key: "quantity", label: "Quantity", source: Source::Quantity, even_hidden: false },
    ],
    provisional: false,
};

/// The definitions in the order the Reports dialog lists them.
pub static REPORTS: [&Report; 10] = [
    &DOOR_SCHEDULE,
    &WINDOW_SCHEDULE,
    &SPACE_REPORT,
    &ASSET_REPORT,
    &MOVE_REPORT,
    &EQUIPMENT_LIST,
    &PIPELINE_LIST,
    &VALVE_LIST,
    &INSTRUMENT_LIST,
    &BILL_OF_MATERIALS,
];

/// The definition a program or a person names: by its id, or by its name in any letter case.
pub fn find(key: &str) -> Option<&'static Report> {
    let key = key.trim();
    REPORTS.iter().copied().find(|r| r.id == key || r.name.eq_ignore_ascii_case(key))
}
