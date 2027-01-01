//! The sentences of the notes that Save As draw.io writes: the classes of M-OUT-WARN's table and the ones that the mapping counts.

use std::path::Path;

use diacraft_engine::drawiofile::written::CLASSES;
use diacraft_testkit::sources::module_sources;

/// Every class of M-OUT-WARN's table, in the table's order, has its sentence for one and for many, and every class the mapping counts is one of them.
#[test]
fn every_class_the_mapping_counts_has_its_sentence() {
    let table = [
        "drawio_write_outline_as_box",
        "drawio_write_holes_unsettled",
        "drawio_write_route_cut",
        "drawio_write_points_dropped",
        "drawio_write_picture_dropped",
        "drawio_write_object_as_picture",
        "drawio_write_fill_pattern",
        "drawio_write_gradient_approximated",
        "drawio_write_shadow_approximated",
        "drawio_write_effect_dropped",
        "drawio_write_text_moved",
        "drawio_write_text_format_dropped",
        "drawio_write_field_as_text",
        "drawio_write_data_as_text",
        "drawio_write_link_dropped",
        "drawio_write_page_link_dropped",
        "drawio_write_glue_dropped",
        "drawio_write_line_end_approximated",
        "drawio_write_jump_dropped",
        "drawio_write_layer_merged",
        "drawio_write_layer_settings",
        "drawio_write_order_changed",
        "drawio_write_lock_dropped",
        "drawio_write_container_flattened",
        "drawio_write_group_as_line",
        "drawio_write_runs_joined",
        "drawio_write_behaviour_dropped",
        "drawio_write_params_dropped",
        "drawio_write_group_figure_hidden",
        "drawio_write_comment_dropped",
        "drawio_write_scale_dropped",
        "drawio_write_page_grown",
        "drawio_write_macros_left_out",
    ];
    assert_eq!(CLASSES.iter().map(|(class, _, _)| *class).collect::<Vec<_>>(), table);
    for (class, one, many) in CLASSES {
        assert!(!one.is_empty() && !many.is_empty(), "{class}");
        assert!(!one.contains("draw.io") && !many.contains("draw.io"), "{class}: no sentence names the format");
    }
    let mut found = 0;
    for (path, source) in module_sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src/draw/copy/diagram_copy"), 15) {
        for (at, _) in source.match_indices("\"drawio_write_") {
            let word = source[at + 1..].split('"').next().unwrap();
            assert!(table.contains(&word), "{}: {word} has no sentence", path.display());
            found += 1;
        }
    }
    assert!(found > 10, "the sources are read: {found}");
}
