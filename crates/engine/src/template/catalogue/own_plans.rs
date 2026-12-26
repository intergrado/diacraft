//! DiaCraft's own templates of Maps and Floor Plans: no reference file, no import key and no seed. The table of the category holds each in its place.

use diacraft_i18n::nc_;

use super::{METRIC_PAGE, PageSpec, TemplateSpec, US_PAGE, foot, inch, metric, mm, us};

// DiaCraft's own: no reference file, a page at 1 inch to 1 foot (US) or 1 to 10 (metric) that an 8 ft by 4 ft bed and the key fit.
pub(super) const RAISED_BED_GARDEN: TemplateSpec = TemplateSpec {
    id: "raised_bed_garden",
    name: nc_!("template", "Raised Bed Garden"),
    category: nc_!("template", "Maps and Floor Plans"),
    description: nc_!(
        "template",
        "A scaled plan of raised beds and the crops in them, with the spacing you give each crop, a planting key and the expected germination dates."
    ),
    first: metric(
        "",
        &["garden-planning", "crops-vegetables", "crops-flowers"],
        PageSpec { extent: (mm(2970.0), mm(2100.0)), scale: (mm(1.0), mm(10.0)), size_type: 5, scale_type: 4, resize_type: 2, ..METRIC_PAGE },
    ),
    second: Some(us(
        "",
        &["garden-planning", "crops-vegetables", "crops-flowers"],
        PageSpec {
            extent: (foot(11.0), foot(8.5)),
            scale: (inch(1.0), foot(1.0)),
            avenue: (inch(4.5), inch(4.5)),
            size_type: 2,
            scale_type: 1,
            resize_type: 2,
            ..US_PAGE
        },
    )),
    seed: None,
};

// DiaCraft's own: a page at 1 inch to 1 foot (US) or 1 to 20 (metric), with the drain, waste and vent parts drawn to their nominal size.
pub(super) const DRAIN_WASTE_VENT_PLAN: TemplateSpec = TemplateSpec {
    id: "drain_waste_vent_plan",
    name: nc_!("template", "Drain, Waste and Vent Plan"),
    category: nc_!("template", "Maps and Floor Plans"),
    description: nc_!("template", "A scaled plan of drain, waste and vent pipes with fittings drawn to their nominal size."),
    first: metric(
        "",
        &["dwv-fittings", "annotations"],
        PageSpec {
            size: "a3",
            extent: (mm(8400.0), mm(5940.0)),
            scale: (mm(1.0), mm(20.0)),
            size_type: 5,
            scale_type: 4,
            resize_type: 2,
            ..METRIC_PAGE
        },
    ),
    second: Some(us(
        "",
        &["dwv-fittings", "annotations"],
        PageSpec {
            extent: (foot(11.0), foot(8.5)),
            scale: (inch(1.0), foot(1.0)),
            avenue: (inch(4.5), inch(4.5)),
            size_type: 2,
            scale_type: 1,
            resize_type: 2,
            ..US_PAGE
        },
    )),
    seed: None,
};
