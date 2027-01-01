//! The tiles of the galleries of 3-D Format: the bevels, the materials and the lights, each by group, with the words the command takes and the names the pane shows.

use diacraft_engine::formatting::{bevel_type, lighting_type, material_type};
use diacraft_i18n::{n_, nc_};

use super::{Art, Gallery};

/// No Bevel and the ten bevels whose numbers are known, in the order of their numbers.
pub(super) const BEVELS: Gallery = Gallery {
    art: Art::Bevel,
    context: "ribbon",
    groups: &[(
        "",
        &[
            ("none", nc_!("ribbon", "No Bevel")),
            // i18n: A kind of bevel: the profile of the edge of a shape drawn in three dimensions. The same holds for the nine names after it.
            ("round", n_!("Round")),
            ("relaxed_inset", n_!("Relaxed Inset")),
            ("cross", n_!("Cross")),
            ("slant", n_!("Slant")),
            ("angle", n_!("Angle")),
            ("soft_round", n_!("Soft Round")),
            ("convex", n_!("Convex")),
            // i18n: A kind of bevel: an edge with a small hollow in it.
            ("divot", n_!("Divot")),
            // i18n: A kind of bevel: an edge with a ridge along it.
            ("riblet", n_!("Riblet")),
            ("hard_edge", n_!("Hard Edge")),
        ],
    )],
    number: bevel_type,
    zero: nc_!("ribbon", "No Bevel"),
};

/// The materials by group, and none.
pub(super) const MATERIALS: Gallery = Gallery {
    art: Art::Material,
    context: "format.material",
    groups: &[
        (
            // i18n: A group of the materials of a shape drawn in three dimensions.
            n_!("Standard"),
            &[
                // i18n: A material of a shape drawn in three dimensions: a surface that does not shine.
                ("matte", n_!("Matte")),
                ("warm_matte", n_!("Warm Matte")),
                ("plastic", n_!("Plastic")),
                ("metal", n_!("Metal")),
            ],
        ),
        (
            // i18n: A group of the materials of a shape drawn in three dimensions.
            n_!("Special Effect"),
            &[
                // i18n: A material of a shape drawn in three dimensions. The same holds for the three names after it.
                ("dark_edge", n_!("Dark Edge")),
                ("flat", n_!("Flat")),
                ("soft_edge", n_!("Soft Edge")),
                ("wireframe", n_!("Wireframe")),
            ],
        ),
        (
            // i18n: A group of the materials of a shape drawn in three dimensions: those that let light through.
            n_!("Translucent"),
            &[
                // i18n: A material of a shape drawn in three dimensions.
                ("powder", n_!("Powder")),
                ("translucent_powder", n_!("Translucent Powder")),
                // i18n: A material that is see-through (an adjective), not the act of clearing something.
                ("clear", nc_!("format.material", "Clear")),
            ],
        ),
    ],
    number: material_type,
    zero: nc_!("ribbon", "None"),
};

/// The lights by group, and none.
pub(super) const LIGHTS: Gallery = Gallery {
    art: Art::Light,
    context: "ribbon",
    groups: &[
        (
            // i18n: A group of the lights on a shape drawn in three dimensions.
            n_!("Neutral"),
            &[
                // i18n: A kind of light on a shape drawn in three dimensions. The same holds for the five names after it.
                ("three_point", n_!("Three Point")),
                ("balance", n_!("Balance")),
                ("soft", n_!("Soft")),
                ("harsh", n_!("Harsh")),
                ("flood", n_!("Flood")),
                ("contrasting", n_!("Contrasting")),
            ],
        ),
        (
            // i18n: A group of the lights: those of a warm colour.
            n_!("Warm"),
            &[
                // i18n: A kind of light on a shape drawn in three dimensions. The same holds for the two names after it.
                ("morning", n_!("Morning")),
                ("sunrise", n_!("Sunrise")),
                ("sunset", n_!("Sunset")),
            ],
        ),
        (
            // i18n: A group of the lights: those of a cool colour.
            n_!("Cool"),
            &[
                // i18n: A kind of light on a shape drawn in three dimensions.
                ("chilly", n_!("Chilly")),
                ("freezing", n_!("Freezing")),
            ],
        ),
        (
            // i18n: A group of the lights.
            n_!("Special"),
            &[
                // i18n: A kind of light on a shape drawn in three dimensions.
                ("flat", n_!("Flat")),
                ("two_point", n_!("Two Point")),
                ("glow", nc_!("ribbon", "Glow")),
                ("bright_room", n_!("Bright Room")),
            ],
        ),
    ],
    number: lighting_type,
    zero: nc_!("ribbon", "None"),
};
