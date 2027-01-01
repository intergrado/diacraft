use super::*;

#[test]
fn the_list_is_in_the_order_of_the_ids_so_that_the_search_finds_every_one() {
    assert!(RENEWED.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    // A master of [`RENEWED`] that [`CONNECTOR_WORDS`], [`FIGURES`], [`FILLED`], [`DIRECTIONS`], [`ON_PAPER`] or [`RESIZED`] lists too writes the later ordinal.
    let later = |id: &str| {
        CONNECTOR_WORDS
            .iter()
            .chain(FIGURES.iter())
            .chain(FILLED)
            .chain(FILLED_SYMBOLS)
            .chain(DIRECTIONS.iter())
            .chain(ON_PAPER.iter())
            .chain(RESIZED.iter())
            .chain(RESIZED_SITES.iter())
            .find(|(held, _)| *held == id)
            .map(|(_, later)| *later)
    };
    assert!(RENEWED.iter().all(|(id, ordinal)| ordinal_of(id) == Some(later(id).unwrap_or(*ordinal))));
    assert_eq!(ordinal_of("no such master"), None);
}

#[test]
fn a_resized_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    let resized = [&RESIZED[..], &RESIZED_SITES[..]].concat();
    assert!(resized.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    let all: Vec<_> = crate::stencil::all_masters().collect();
    for (id, ordinal) in resized {
        // A master drawn anew writes the later ordinal of [`DRAWN`] or [`REDRAWN`], one that draws something else again that of [`FIGURES`], one whose body is filled that of [`FILLED`] or
        // [`FILLED_SYMBOLS`], and one whose points face another way that of [`DIRECTIONS`]; one whose words take a block of their own size writes that of [`CONNECTOR_WORDS`].
        let written = CONNECTOR_WORDS
            .iter()
            .chain(DRAWN.iter())
            .chain(FIGURES.iter())
            .chain(REDRAWN.iter())
            .chain(FILLED.iter())
            .chain(FILLED_SYMBOLS.iter())
            .chain(DIRECTIONS.iter())
            .find(|(held, _)| *held == id)
            .map_or(ordinal, |(_, later)| *later);
        assert_eq!(ordinal_of(id), Some(written), "{id}");
        let master = crate::stencil::find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let series = master.identity.0;
        for other in all.iter().filter(|other| other.identity.0 == series) {
            assert!(other.identity.1 != ordinal, "{id}: {} declares ordinal {ordinal} of series {series}", other.id);
            assert!(other.id == id || other.written_identity().1 != ordinal, "{id}: {} writes ordinal {ordinal} of series {series}", other.id);
        }
        assert!(RENEWED.iter().all(|(held, at)| *held != id || *at != ordinal), "{id}: the same ordinal as gave it");
    }
}

/// Each master of `list`, which is in the order of the ids, writes its ordinal, or the one `later` gives it, and no other master of its series declares or writes the ordinal of `list`.
fn writes_free_ordinals(list: &[(&str, u16)], later: &[(&str, u16)]) {
    assert!(list.windows(2).all(|pair| pair[0].0 < pair[1].0), "sorted, no id twice");
    let all: Vec<_> = crate::stencil::all_masters().collect();
    for &(id, ordinal) in list {
        // A master of [`CONNECTOR_WORDS`] writes its ordinal there, the latest change of all.
        let written = CONNECTOR_WORDS.iter().chain(later).find(|(held, _)| *held == id).map_or(ordinal, |(_, later)| *later);
        assert_eq!(ordinal_of(id), Some(written), "{id}");
        let master = crate::stencil::find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let series = master.identity.0;
        for other in all.iter().filter(|other| other.identity.0 == series) {
            assert!(other.identity.1 != ordinal, "{id}: {} declares ordinal {ordinal} of series {series}", other.id);
            assert!(other.id == id || other.written_identity().1 != ordinal, "{id}: {} writes ordinal {ordinal} of series {series}", other.id);
        }
    }
}

#[test]
fn a_master_whose_words_take_a_block_as_large_as_they_are_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&CONNECTOR_WORDS, &[]);
}

#[test]
fn a_restyled_or_keyed_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&RESTYLED, &[]);
    writes_free_ordinals(&BPMN, &[]);
}

#[test]
fn a_timeline_shape_with_clear_words_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&TIMELINES, &[]);
}

#[test]
fn a_redrawn_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&REDRAWN, &[]);
}

#[test]
fn an_older_plan_master_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&OLDER, &[]);
}

#[test]
fn a_master_whose_points_face_another_way_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&DIRECTIONS, &[]);
}

/// A master whose body is filled writes a new identity, the timeline bars among them: their series held the ordinals 1 to 48 before.
#[test]
fn a_master_whose_solid_bar_is_filled_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    // 2D Multi-Line writes the ordinal of [`MENUS`], which came after its band was filled.
    writes_free_ordinals(FILLED, &MENUS);
    writes_free_ordinals(FILLED_SYMBOLS, &[]);
    let bars: Vec<_> = FILLED.iter().filter(|(id, _)| id.starts_with("timeline.")).collect();
    assert_eq!(bars.len(), 5);
    assert!(bars.iter().all(|(_, ordinal)| *ordinal > 48));
}

/// Their series held 1 to 60, 1 to 38, 1 to 32, 1 to 48 and 1 to 31 before.
#[test]
fn a_symbol_as_large_on_paper_on_every_page_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&ON_PAPER, &[]);
    let after = |stencil: &str, most: u16| ON_PAPER.iter().filter(|(id, _)| id.starts_with(stencil)).all(|(_, ordinal)| *ordinal > most);
    assert!(after("me-gdt.", 60) && after("me-welding-symbols.", 38));
    assert!(after("title-blocks.", 32) && after("ee-analog-digital-logic.", 48) && after("ee-transmission-paths.", 31));
}

#[test]
fn a_poly_line_of_arrow_shapes_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&MENUS, &[]);
}

#[test]
fn a_master_with_new_word_blocks_tails_heading_or_tag_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(&FIGURES, &[]);
}

#[test]
fn a_master_with_a_drawing_of_its_own_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    writes_free_ordinals(DRAWN, &[]);
}

/// The signal lines of Instruments and their line pattern masters draw marks, so each writes a new identity: its series held 1 to 88 before.
#[test]
fn a_master_whose_words_stand_elsewhere_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    // The camera of the evidence scenes is resized since, so it writes the ordinal of [`RESIZED`].
    writes_free_ordinals(&WORDS, &RESIZED);
}

#[test]
fn the_instrument_signal_lines_and_their_line_patterns_write_new_identities() {
    let lines = [
        "capillary-tube",
        "data",
        "electric",
        "electric-2",
        "electric-3",
        "electric-binary",
        "electric-binary-2",
        "electromagnetic",
        "electromagnetic-2",
        "heat-trace",
        "heated-cooled",
        "hydraulic",
        "hydraulic-2",
        "mechanical",
        "mechanical-2",
        "pneumatic",
        "pneumatic-2",
        "pneumatic-binary",
        "signal",
    ];
    for line in lines {
        let pattern = match line {
            "electric-3" => "electrical-3",
            "electric-binary-2" => "electrical-binary-2",
            other => other,
        };
        for id in [format!("pe-instruments.{line}"), format!("pe-instruments.pid-{pattern}")] {
            assert!(ordinal_of(&id).is_some_and(|ordinal| ordinal > 88), "{id} writes {:?}", ordinal_of(&id));
        }
    }
}

/// The furniture, appliance, bathroom and wall cabinet shapes that drew like a neighbor draw anew, their namesakes with them, so each writes a new identity.
#[test]
fn the_home_shapes_drawn_anew_write_new_identities() {
    const CABINETS: [&str; 11] = [
        "peninsula-end-shelf",
        "wall-1",
        "wall-2",
        "wall-angle-cabinet",
        "wall-blind-corner-1",
        "wall-blind-corner-2",
        "wall-blind-peninsula",
        "wall-corner",
        "wall-end-shelf",
        "wall-peninsula-1",
        "wall-peninsula-2",
    ];
    let drawn: [(&str, &[&str]); 9] = [
        ("furniture", &["chair", "desk", "love-seat", "mini-bar", "night-stand", "recliner", "tv-unit"]),
        ("furniture-classic", &["chair", "desk", "night-stand", "recliner"]),
        ("crime-scene-indoor", &["chair", "desk", "love-seat", "night-stand", "pedestal-sink-1", "recliner", "tv-unit"]),
        ("appliances", &["refrigerator"]),
        ("appliances-classic", &["refrg-1", "refrg-2", "refrg-3"]),
        ("bath-kitchen", &["pedestal-sink-1", "wall-hung-sink-1", "wall-hung-sink-2"]),
        ("bath-kitchen-classic", &["pedestal-sink-1"]),
        ("cabinets", &CABINETS),
        ("cabinets-classic", &CABINETS),
    ];
    for (stencil, masters) in drawn {
        for master in masters {
            let id = format!("{stencil}.{master}");
            assert!(ordinal_of(&id).is_some(), "{id} writes the identity it first had");
        }
    }
}

/// The appliance, cabinet and coat bar shapes that drew like a neighbor draw anew, the Media player and the classic Dishwasher with them, so each writes a new identity.
#[test]
fn the_appliances_cabinets_and_coat_bar_drawn_anew_write_new_identities() {
    let drawn: [(&str, &[&str]); 5] = [
        (
            "appliances",
            &["built-in-oven", "built-in-refrg", "dishwasher", "food-cooler", "media-player", "tower-speaker", "trash-compactor", "vending-machine"],
        ),
        (
            "appliances-classic",
            &["built-in-refrg", "dishwasher", "food-cooler", "refuse-compactor", "stacked-w-d", "tumble-dryer", "vending-machine", "wall-oven"],
        ),
        ("cabinets", &["track-end-bevel"]),
        ("cabinets-classic", &["track-end-bevel", "utility-cabinet-1"]),
        ("cubicles-classic", &["susp-coat-bar-shelf"]),
    ];
    for (stencil, masters) in drawn {
        for master in masters {
            let id = format!("{stencil}.{master}");
            assert!(ordinal_of(&id).is_some(), "{id} writes the identity it first had");
        }
    }
}

/// The shop floor machines and the access control symbols that drew like a neighbor draw anew, the Card reader with keypad with them, so each writes a new identity.
#[test]
fn the_shop_floor_machines_and_access_control_symbols_drawn_anew_write_new_identities() {
    const MACHINES: [&str; 7] = [
        "drilling-machine",
        "hand-roller-press",
        "shearing-machine",
        "tig-welder",
        "turret-milling-machine",
        "vert-band-saw",
        "vert-milling-machine",
    ];
    const ACCESS: [&str; 5] = ["camera-with-card-reader", "camera-with-intercom", "camera-with-keypad", "card-reader-with-keypad", "keypad-device"];
    for (stencil, masters) in [("shop-floor-machines", &MACHINES[..]), ("alarm-access-control", &ACCESS[..])] {
        for master in masters {
            let id = format!("{stencil}.{master}");
            assert!(ordinal_of(&id).is_some(), "{id} writes the identity it first had");
        }
    }
}

/// The crime scene's vehicles, fences and potted plant, the classic office equipment and accessories and the classic washroom shapes that drew like a neighbor draw anew.
#[test]
fn the_scene_and_classic_shapes_drawn_anew_write_new_identities() {
    let drawn: [(&str, &[&str]); 4] = [
        (
            "crime-scene-outdoor",
            &[
                "mid-size-2-dr-car",
                "mini-pickup",
                "mini-van",
                "mini-van-top",
                "police-car",
                "sport-utility-vehicle",
                "sport-utility-vehicle-top",
                "chain-link-fence",
                "wood-fence",
                "potted-plant",
            ],
        ),
        ("office-equipment-classic", &["pc-monitor", "typewriter", "duplicator", "desktop-copier"]),
        ("office-accessories-classic", &["small-plant", "plant", "large-plant", "paper-tray"]),
        ("building-core-classic", &["toilet-stall", "urinal"]),
    ];
    for (stencil, masters) in drawn {
        for master in masters {
            let id = format!("{stencil}.{master}");
            assert!(ordinal_of(&id).is_some(), "{id} writes the identity it first had");
        }
    }
}

/// The classic office furniture that drew as a plain rectangle draws anew.
#[test]
fn the_classic_office_furniture_drawn_anew_writes_new_identities() {
    const MASTERS: [&str; 17] = [
        "desk",
        "file",
        "lateral-file",
        "bookshelf",
        "flat-file",
        "swivel-tilt-chair",
        "2-seat-sofa",
        "high-stool",
        "side-chair-w-o-arms",
        "side-chair-with-arms",
        "seat-module",
        "1-arm-seat-module",
        "2-arm-seat-module",
        "90-deg-table",
        "45-deg-table",
        "seat-30-deg-in-module",
        "seat-30-deg-out-module",
    ];
    for master in MASTERS {
        let id = format!("office-furniture-classic.{master}");
        assert!(ordinal_of(&id).is_some(), "{id} writes the identity it first had");
    }
}

/// Item 1 changed every two-dimensional master of Basic Shapes but Center Drag Circle, which held no `ObjType` before either: each writes a new identity.
#[test]
fn a_basic_shape_that_holds_no_objtype_writes_an_ordinal_of_its_series_that_no_other_master_declares_or_writes() {
    // The Cube, whose faces changed since, writes the later ordinal of [`FIGURES`], and nothing writes the one it has here.
    let (later, now): (Vec<_>, Vec<_>) = NO_OBJTYPE.iter().partition(|(id, _)| FIGURES.iter().any(|(held, _)| held == id));
    writes_free_ordinals(&now, &DIRECTIONS);
    assert_eq!(later, [("cube", 93)]);
    assert!(crate::stencil::all_masters().all(|m| m.written_identity() != (crate::stencil::find_master("cube").unwrap().identity.0, 93)));
    let listed: std::collections::BTreeSet<&str> = NO_OBJTYPE.iter().map(|(id, _)| *id).collect();
    let basic: std::collections::BTreeSet<&str> =
        crate::stencil::basic::MASTERS.iter().map(|m| m.id).filter(|id| *id != "center_drag_circle").collect();
    assert_eq!(listed, basic);
}

#[test]
fn the_bulleted_lists_of_the_wireframe_text_stencils_write_new_identities() {
    assert_eq!(ordinal_of("wireframe-web-text-and-annotations.bullet-list"), Some(19));
    assert_eq!(ordinal_of("wireframe-mobile-text-and-annotations.bullet-list"), Some(20));
}

/// Five masters whose drop looks another way than 0.3.0's write the identities that gives them.
#[test]
fn the_masters_whose_drop_looks_another_way_write_the_identities_of_the_spec() {
    let wanted = [
        ("charting.column-header", 63),
        ("crime-scene-indoor.callout", 85),
        ("crime-scene-outdoor.callout", 54),
        ("planting.plant-callout", 28),
        ("title-blocks.si-symbol", 31),
    ];
    for (id, ordinal) in wanted {
        assert_eq!(crate::stencil::find_master(id).map(|master| master.written_identity().1), Some(ordinal), "{id}");
    }
}
