//! The keys that each command's `params_doc` names, command family by command family.

use super::*;

/// The types a params doc gives for an entry.
const PARAM_TYPES: [&str; 6] = ["true or false", "whole number", "number", "text", "array", "object"];

/// The description of parameter `key` in the params documentation of command `id`.
fn parameter_note(id: &str, key: &str) -> &'static str {
    find_command(id)
        .unwrap()
        .params
        .split(';')
        .filter_map(|entry| entry.trim().split_once(':'))
        .find_map(|(name, note)| (name.trim() == key).then(|| note.trim()))
        .unwrap()
}

/// The whole-number range the params documentation of command `id` gives for parameter `key`.
fn whole_number_range(id: &str, key: &str) -> &'static str {
    parameter_note(id, key).split_once("whole number from ").unwrap().1.split(',').next().unwrap()
}

/// `page.units` takes the units and the page.
#[test]
fn the_params_doc_names_the_keys_of_page_units() {
    assert_eq!(keys("page.units"), ["units", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_setup_commands() {
    // Page setup: a page is `page`, left out the first that is not a background; the page list commands name theirs `id`.
    assert_eq!(keys("page.size"), ["preset", "width", "height", "origin_x", "origin_y", "page"]);
    assert_eq!(keys("page.orientation"), ["orientation", "page"]);
    assert_eq!(keys("page.scale"), ["preset", "paper", "paper_unit", "drawing", "drawing_unit", "page"]);
    assert_eq!(keys("page.paper"), ["preset", "kind", "orientation", "page"]);
    assert_eq!(keys("page.auto_size"), ["on", "page"]);
    assert_eq!(keys("page.fit_to_drawing"), ["page"]);
    assert_eq!(keys("page.setup"), ["page"]);
    assert_eq!(keys("page.delete"), ["id"]);
    assert_eq!(keys("page.move"), ["id", "to", "renumber"]);
    assert!(keys("page.presets").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_page_file_and_batch_commands() {
    assert_eq!(keys("page.add"), ["name", "like", "after", "background"]);
    assert_eq!(keys("page.duplicate"), ["id"]);
    // A page's type and background: the page is `page`, as in the page setup commands.
    assert_eq!(keys("page.type"), ["type", "page"]);
    assert_eq!(keys("page.background"), ["background", "page"]);
    assert_eq!(keys("page.rename"), ["id", "name"]);
    assert_eq!(keys("command.batch"), ["commands", "label"]);
    assert_eq!(keys("document.sketch"), ["on", "amount", "line", "fill", "weight"]);
    assert_eq!(keys("drawing.compare"), ["other", "this_is", "pages", "kinds", "formulas", "limit", "scope", "results"]);
    assert_eq!(keys("file.open"), ["path", "edit_template", "as_copy"]);
    assert_eq!(keys("file.save_as"), ["path", "force", "drop_macros", "drop_objects", "compressed", "page", "pages", "simulation", "drop_unread"]);
    assert_eq!(keys("file.save"), ["force"]);
    assert_eq!(keys("file.check_compatibility"), ["path", "drop_macros", "drop_objects", "force", "drop_unread"]);
    params::assert_export_command_keys();
    assert_eq!(keys("report.export"), ["report", "path", "scope", "page", "separator"]);
    assert_eq!(keys("simulation.export"), ["path", "format", "table", "scenario", "page", "level", "events"]);
    assert_eq!(keys("file.print"), ["path", "page", "text", "color", "scope", "view", "shapes", "from", "to"]);
    assert_eq!(keys("file.print_preview"), ["page", "scope", "view", "shapes", "from", "to"]);
    assert!(keys("file.print_header_footer").is_empty());
    assert_eq!(
        keys("file.set_print_header_footer"),
        [
            "header_left",
            "header_center",
            "header_right",
            "footer_left",
            "footer_center",
            "footer_right",
            "header_margin",
            "footer_margin",
            "font_family",
            "font_points",
            "bold",
            "italic",
            "color"
        ]
    );
    assert_eq!(
        (keys("file.new"), keys("document.inspect")),
        (vec!["template", "units", "variant", "wizard", "sample", "language"], vec!["language"])
    );
    assert_eq!(keys("stencil.list"), ["page", "document"]);
    assert_eq!(keys("shape.actions"), ["id", "page", "all"]);
    assert_eq!(keys("shape.run_action"), ["id", "row", "page"]);
    assert_eq!(keys("shape.restore_default_size"), ["id", "page"]);
    for id in ["app.version", "file.status", "edit.history"] {
        assert!(keys(id).is_empty(), "{id}");
    }
}

#[test]
fn the_params_docs_name_the_keys_of_the_master_list_and_document_stencil_commands() {
    assert_eq!(keys("master.rename"), ["stencil", "master", "name"]);
    assert_eq!(keys("master.delete"), ["stencil", "masters", "by_key"]);
    assert_eq!(keys("master.uses"), ["stencil", "masters"]);
    assert_eq!(keys("document_stencil.set"), ["on"]);
    assert!(keys("document_stencil.settings").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_commands_that_put_masters_into_stencils() {
    assert_eq!(keys("master.new"), ["stencil", "name", "prompt", "keywords", "icon_size", "align_name", "match_by_name"]);
    assert_eq!(keys("master.from_shapes"), ["stencil", "page", "shapes", "name", "at", "take"]);
    assert_eq!(keys("master.copy_to"), ["from", "masters", "stencil", "at"]);
    assert_eq!(keys("master.cut"), ["stencil", "masters"]);
    assert_eq!(keys("master.paste"), ["stencil", "at"]);
    assert_eq!(keys("master.move"), ["stencil", "masters", "to"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_master_window_commands() {
    assert_eq!(keys("master.edit"), ["stencil", "master"]);
    assert_eq!(keys("master.close"), ["update", "document"]);
    assert_eq!(keys("master.properties"), ["stencil", "master", "name", "prompt", "keywords", "icon_size", "align_name", "match_by_name"]);
    assert!(keys("master.parts").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_pattern_commands() {
    assert_eq!(keys("pattern.new"), ["kind", "name", "mode", "scaled"]);
    assert_eq!(keys("pattern.properties"), ["pattern", "name", "kind", "mode", "scaled"]);
    assert_eq!(keys("pattern.duplicate"), ["pattern", "name"]);
    assert_eq!(keys("pattern.delete"), ["pattern"]);
    assert_eq!(keys("pattern.list"), ["stencil", "kind"]);
    assert_eq!(keys("pattern.uses"), ["pattern"]);
}

#[test]
fn master_new_and_master_properties_give_the_same_icon_size_and_align_name_ranges() {
    for key in ["icon_size", "align_name"] {
        assert_eq!(whole_number_range("master.new", key), whole_number_range("master.properties", key), "`{key}`");
    }
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_and_connector_commands() {
    // The editing commands keep the names of the table; `page` is optional on all but `shape.drop`.
    assert_eq!(keys("shape.drop"), ["master", "stencil", "page", "x", "y", "snap", "into_group", "attach", "zoom"]);
    assert_eq!(keys("shape.move"), ["ids", "dx", "dy", "page", "keys", "snap", "into_group", "zoom"]);
    assert_eq!(keys("shape.resize"), ["id", "ids", "x", "y", "width", "height", "angle", "page", "snap"]);
    assert_eq!(keys("shape.delete"), ["ids", "connectors", "page"]);
    assert_eq!(keys("shape.screen_tip"), ["id", "page"]);
    assert_eq!(keys("shape.set_screen_tip"), ["id", "text", "page"]);
    assert_eq!(keys("shape.set_text"), ["id", "text", "start", "end", "edits", "formats", "paragraph_formats", "page"]);
    assert_eq!(keys("connector.add"), ["from", "to", "page", "stencil", "master", "snap", "context", "bpmn_check"]);
    assert_eq!(keys("connector.reconnect"), ["id", "end", "target", "page", "snap", "bpmn_check"]);
    assert_eq!(keys("connector.reverse_ends"), ["id", "ids", "page", "bpmn_check"]);
    // The routing styles with a direction and the route a connector has.
    assert_eq!(keys("connector.style"), ["style", "direction", "ids", "page"]);
    assert_eq!(keys("connector.path"), ["id", "page"]);
    assert_eq!(keys("page.routing"), ["page"]);
    // Ruler & Grid: the dialog's five fields on each axis, and the page.
    assert_eq!(keys("page.ruler_grid_settings"), ["page"]);
    assert_eq!(
        keys("page.ruler_grid"),
        [
            "grid_x",
            "grid_y",
            "min_spacing_x",
            "min_spacing_y",
            "grid_origin_x",
            "grid_origin_y",
            "subdivisions_x",
            "subdivisions_y",
            "ruler_zero_x",
            "ruler_zero_y",
            "grid_follows",
            "page"
        ]
    );
    assert_eq!(
        keys("page.set_routing"),
        [
            "style",
            "direction",
            "separate",
            "overlap",
            "appearance",
            "plow",
            "split",
            "between_shapes",
            "shape_size",
            "connector_to_connector",
            "connector_to_shape",
            "page"
        ]
    );
}

#[test]
fn the_params_docs_name_the_keys_of_the_effect_commands() {
    // The five effects beside the shadow; the four a theme answers take `theme`.
    assert_eq!(keys("shape.reflection"), ["ids", "page", "preset", "transparency", "size", "blur", "distance", "theme"]);
    assert_eq!(keys("shape.glow"), ["ids", "page", "preset", "colour", "size", "transparency", "theme"]);
    assert_eq!(keys("shape.soft_edges"), ["ids", "page", "preset", "size", "theme"]);
    assert_eq!(
        keys("shape.bevel"),
        [
            "ids",
            "page",
            "top",
            "top_width",
            "top_height",
            "bottom",
            "bottom_width",
            "bottom_height",
            "depth_colour",
            "depth_size",
            "contour_colour",
            "contour_size",
            "material",
            "lighting",
            "lighting_angle",
            "reset",
            "theme"
        ]
    );
    assert_eq!(keys("shape.rotation_3d"), ["ids", "page", "preset", "x", "y", "z", "perspective", "keep_text_flat", "distance_from_ground", "reset"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_sketch_command() {
    params::assert_sketch_command_keys();
}

#[test]
fn the_params_docs_name_the_keys_of_the_array_and_move_commands() {
    assert_eq!(keys("shape.array"), ["ids", "rows", "row_spacing", "columns", "column_spacing", "between", "match_rotation", "page"]);
    assert_eq!(keys("shape.move_by"), ["ids", "dx", "dy", "distance", "angle", "duplicate", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_distribute_commands() {
    assert_eq!(keys("shape.distribute"), ["ids", "how", "guides", "label", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_arrange_and_format_commands() {
    params::assert_arrange_command_keys();
    params::assert_format_command_keys();
    params::assert_format_effect_and_text_command_keys();
    params::assert_insert_tab_command_keys();
    params::assert_shape_data_command_keys();
    params::assert_callout_command_keys();
}

/// The language commands.
#[test]
fn the_params_docs_name_the_keys_of_the_language_commands() {
    assert_eq!(keys("document.language"), ["language"]);
    assert_eq!(keys("language.editing"), ["languages"]);
    assert_eq!(keys("language.list"), ["filter", "in_document"]);
    assert_eq!(keys("language.at"), ["ids", "page", "start", "end"]);
    assert!(keys("language.kinds").is_empty());
}

/// The spelling check's commands.
#[test]
fn the_params_docs_name_the_keys_of_the_spelling_commands() {
    assert_eq!(keys("spelling.next"), ["from", "until", "budget", "suggestions"]);
    assert_eq!(keys("spelling.check"), ["ids", "page", "max", "budget", "from", "suggestions"]);
    assert_eq!(keys("spelling.check_text"), ["text", "language", "spans", "suggestions"]);
    assert_eq!(keys("spelling.suggest"), ["word", "language", "max"]);
    assert_eq!(keys("spelling.change"), ["page", "id", "nth", "start", "end", "word", "to"]);
    assert_eq!(keys("spelling.change_all"), ["word", "to", "language", "resume", "until"]);
    assert_eq!(keys("spelling.delete"), ["page", "id", "nth", "start", "end", "word"]);
    assert_eq!(keys("spelling.delete_all"), ["word", "resume", "until"]);
    assert_eq!(keys("spelling.ignore"), ["page", "id", "nth", "start", "end", "word"]);
    assert_eq!(keys("spelling.ignore_all"), ["word"]);
    assert!(keys("spelling.ignored").is_empty());
    assert_eq!(
        keys("proofing.options"),
        ["check_as_you_type", "hide_errors", "ignore_uppercase", "ignore_numbers", "ignore_internet", "flag_repeated", "main_dictionary_only"]
    );
    assert!(keys("dictionary.list").is_empty());
    assert_eq!(keys("dictionary.words"), ["dictionary"]);
    assert_eq!(keys("dictionary.add_word"), ["word", "dictionary"]);
    assert_eq!(keys("dictionary.remove_word"), ["word", "dictionary"]);
    assert_eq!(keys("dictionary.new"), ["name", "language"]);
    assert_eq!(keys("dictionary.attach"), ["file", "language"]);
    assert_eq!(keys("dictionary.detach"), ["dictionary"]);
    assert_eq!(keys("dictionary.set_default"), ["dictionary"]);
    assert_eq!(keys("dictionary.set_language"), ["dictionary", "language"]);
    assert_eq!(keys("dictionary.clear"), ["dictionary"]);
    assert!(keys("language.dictionaries").is_empty());
    assert_eq!(keys("language.add_dictionary"), ["aff", "dic", "file", "language"]);
    assert_eq!(keys("language.remove_dictionary"), ["language"]);
}

/// The data sets.
#[test]
fn the_params_docs_name_the_keys_of_the_data_set_commands() {
    const FILE: [&str; 12] =
        ["kind", "path", "bytes", "selection", "named_range", "headers", "delimiter", "encoding", "columns", "filter", "key", "name"];
    assert_eq!(keys("data.import"), [&FILE[..], &["quick_link", "page"]].concat());
    assert_eq!(keys("data.preview"), [&FILE[..], &["count"]].concat());
    assert!(keys("data.sets").is_empty());
    assert_eq!(keys("data.rows"), ["set", "ids", "from", "count"]);
    assert_eq!(keys("data.set"), ["set", "rename", "remove", "replace_links"]);
    assert_eq!(
        keys("data.columns"),
        ["set", "column", "display_name", "reset_name", "visible", "order", "width", "type", "unit", "currency", "calendar", "lang_id", "hyperlink"]
    );
    assert_eq!(keys("data.view"), ["order", "active", "sort", "refresh_on_open"]);
}

/// Refreshing linked data.
#[test]
fn the_params_docs_name_the_keys_of_the_data_refresh_commands() {
    assert_eq!(keys("data.refresh"), ["sets", "trust", "bytes", "autolink", "page"]);
    assert_eq!(keys("data.autolink_after_refresh"), ["on"]);
    assert_eq!(keys("data.configure_refresh"), ["set", "interval", "overwrite", "key", "source"]);
    assert!(keys("data.refresh_status").is_empty());
    assert_eq!(keys("data.conflicts"), ["set"]);
    assert_eq!(keys("data.resolve"), ["set", "action", "shape", "page", "shapes", "row"]);
}

/// Linking rows to shapes.
#[test]
fn the_params_docs_name_the_keys_of_the_data_linking_commands() {
    assert_eq!(keys("data.link"), ["set", "row", "shapes", "replace", "page"]);
    assert_eq!(keys("data.unlink"), ["shapes", "rows", "set", "page"]);
    assert_eq!(keys("data.autolink"), ["set", "rules", "shapes", "replace", "page"]);
    assert_eq!(keys("data.create_shapes"), ["set", "rows", "master", "stencil", "at", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_shape_data_set_commands() {
    assert!(keys("shapedata.sets").is_empty());
    assert_eq!(keys("shapedata.set_add"), ["name", "source", "shape", "from", "page"]);
    assert_eq!(keys("shapedata.set_rename"), ["name", "to"]);
    assert_eq!(keys("shapedata.set_define"), ["name", "fields"]);
    assert_eq!(keys("shapedata.set_delete"), ["name"]);
    assert_eq!(keys("shapedata.set_apply"), ["sets", "ids", "masters", "remove_existing", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_commands_that_say_who_does_what() {
    assert!(keys("bpmn.resources").is_empty());
    assert_eq!(keys("bpmn.resource_add"), ["name", "kind"]);
    assert_eq!(keys("bpmn.resource_set"), ["resource", "name", "kind"]);
    assert_eq!(keys("bpmn.resource_delete"), ["resource", "clear"]);
    assert_eq!(keys("bpmn.raci"), ["ids", "page"]);
    assert_eq!(keys("bpmn.raci_set"), ["ids", "page", "responsible", "accountable", "consulted", "informed", "add", "remove"]);
}

#[test]
fn the_params_doc_names_the_keys_of_the_data_callout_command() {
    assert_eq!(keys("callout.fields"), ["id", "page", "rows", "separator", "labels"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_auto_align_commands() {
    assert_eq!(keys("shape.autoalign"), ["ids", "page"]);
    assert_eq!(keys("shape.autoalign_space"), ["ids", "horizontal", "vertical", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_control_handle_commands() {
    assert_eq!(keys("shape.controls"), ["id", "page"]);
    assert_eq!(keys("shape.move_control"), ["id", "row", "x", "y", "dx", "dy", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_my_shapes_commands() {
    assert!(keys("stencil.my_shapes").is_empty());
    assert_eq!(keys("master.add_to_my_shapes"), ["stencil", "masters", "to"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_template_commands() {
    // File > New uses the catalogue list, with an optional search query.
    assert_eq!(keys("template.list"), ["query", "language"]);
    assert!(keys("sample.list").is_empty());
}

#[test]
fn the_params_docs_name_the_keys_of_the_text_box_and_text_block_commands() {
    // The Text tool's commands: the box is placed by its centre as `shape.drop` places a shape; the block commands name one shape by `id`.
    assert_eq!(keys("text.box"), ["page", "x", "y", "width", "height", "text", "vertical", "formats", "paragraph_formats", "box_formats"]);
    // The drawing tools; `begin` and `end` glue the ends of a drawn line.
    assert_eq!(keys("shape.draw"), ["page", "tool", "points", "shift", "tolerance", "smoothing", "continue", "vertex", "close", "begin", "end"]);
    assert_eq!(keys("shape.close"), ["id", "page"]);
    assert_eq!(keys("shape.vertices"), ["id", "page"]);
    assert_eq!(keys("shape.vertex_move"), ["id", "section", "row", "point", "x", "y", "page"]);
    assert_eq!(keys("shape.vertex_add"), ["id", "x", "y", "section", "reach", "page"]);
    assert_eq!(keys("shape.vertex_delete"), ["id", "section", "row", "page"]);
    assert_eq!(keys("shape.segment_bend"), ["id", "section", "row", "x", "y", "page"]);
    assert_eq!(keys("shape.arc_eccentricity"), ["id", "section", "row", "angle", "ratio", "page"]);
    // Select by Type, Area Select and Lasso Select.
    assert_eq!(keys("select.by_type"), ["mode", "types", "roles", "layers", "no_layer", "page"]);
    assert_eq!(keys("select.by_region"), ["polygon", "rect", "partial", "page"]);
    assert_eq!(keys("select.choices"), ["page"]);
    assert_eq!(keys("text.block"), ["id", "page"]);
    assert_eq!(keys("text.block_move"), ["id", "dx", "dy", "page"]);
    assert_eq!(keys("text.block_resize"), ["id", "x", "y", "width", "height", "page"]);
    assert_eq!(keys("text.block_rotate"), ["id", "angle", "by", "page", "label"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_theme_commands() {
    // The Design tab's Themes and Variants galleries: a page is `page`, as in the page setup commands, and `scope` widens it to every page.
    assert_eq!(keys("theme.list"), ["page"]);
    assert_eq!(keys("theme.apply"), ["theme", "variant", "scope", "page"]);
    assert_eq!(keys("theme.variant"), ["variant", "colors", "styles", "scope", "page"]);
    // The palette of a page's theme and the preview of a theme or a variant on a copy.
    assert_eq!(keys("theme.colors"), ["page"]);
    assert_eq!(keys("theme.colors_new"), ["name", "colors", "scope", "page"]);
    assert_eq!(keys("theme.colors_edit"), ["name", "colors", "new_name"]);
    assert_eq!(keys("theme.colors_duplicate"), ["name"]);
    assert_eq!(keys("theme.colors_delete"), ["name"]);
    // A colour set goes to pages as a theme does, and the preview takes one too.
    assert_eq!(keys("theme.color_set"), ["set", "scope", "page"]);
    // The effects or the connectors of a scheme go to pages as a theme does, and the preview takes either.
    assert_eq!(keys("theme.effects"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.connectors"), ["scheme", "scope", "page"]);
    assert_eq!(keys("theme.embellishment"), ["level", "scope", "page"]);
    assert_eq!(keys("theme.apply_to_new_shapes"), ["on"]);
    assert_eq!(keys("theme.preview"), ["theme", "variant", "colors", "styles", "color_set", "effects", "connectors", "scope", "page", "ids"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_size_and_position_commands() {
    // The Size & Position window's commands: the shapes are `ids` where several can be given one thing, `id` or `ids` for lines; `page` last.
    assert_eq!(keys("shape.pin"), ["ids", "at", "shape_stays", "page"]);
    assert_eq!(keys("shape.place"), ["ids", "x", "y", "unit", "page", "snap"]);
    assert_eq!(keys("shape.size"), ["ids", "width", "height", "unit", "page"]);
    assert_eq!(keys("shape.set_end"), ["id", "ids", "end", "x", "y", "unit", "page"]);
    assert_eq!(keys("shape.set_length"), ["id", "ids", "length", "unit", "page"]);
    assert_eq!(keys("shape.placement"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_behavior_commands() {
    // The Behavior dialog's Placement tab: the shapes are `ids`, each box of the tab a key, `page` last.
    assert_eq!(keys("shape.behavior"), ["ids", "page"]);
    assert_eq!(
        keys("shape.set_behavior"),
        [
            "ids",
            "placement",
            "route_through_x",
            "route_through_y",
            "do_not_move",
            "no_move_on_drop",
            "allow_on_top",
            "plow",
            "show_handles",
            "show_control_handles",
            "show_box",
            "in_group",
            "can_be_split",
            "splits",
            "non_printing",
            "joins_groups",
            "select",
            "own_content",
            "edit_group_text",
            "snap_to_members",
            "takes_drops",
            "double_click",
            "help_text",
            "goto_page",
            "new_window",
            "route_style",
            "direction",
            "appearance",
            "reroute",
            "jump_add",
            "jump_style",
            "interaction",
            "page"
        ]
    );
}

#[test]
fn the_params_docs_name_the_keys_of_the_protection_commands() {
    // The Protection dialog: the shapes are `ids`, the locks one object, `page` last.
    assert_eq!(keys("shape.protection"), ["ids", "page"]);
    assert_eq!(keys("shape.protect"), ["ids", "locks", "page"]);
    assert_eq!(keys("shape.allow_themes"), ["ids", "allow", "page"]);
    assert_eq!(keys("shape.remove_theme"), ["ids", "page"]);
}

#[test]
fn the_params_docs_name_the_keys_of_the_connection_point_commands() {
    // The shapes are `id` or `ids`, then the page and the minimum distance between points.
    assert_eq!(keys("shape.connection_edges"), ["id", "ids", "page", "min_gap"]);
    // The shapes, what to do, which edge (by number or by a place with its reach), then the page and the minimum distance.
    assert_eq!(keys("shape.connection_points"), ["id", "ids", "action", "edge", "at", "reach", "page", "min_gap"]);
}

/// The Text dialog's reading.
#[test]
fn the_params_doc_of_text_settings_names_its_keys() {
    assert_eq!(keys("text.settings"), ["ids", "page", "start"]);
}

fn param_definition_start(rest: &str) -> Option<&str> {
    let len = rest.char_indices().find(|(_, c)| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_')).map_or(rest.len(), |(at, _)| at);
    if len == 0 || !rest.as_bytes().first().is_some_and(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let name = &rest[..len];
    let after = rest[len..].trim_start().strip_prefix(':')?.trim_start();
    PARAM_TYPES.iter().any(|kind| after.strip_prefix(kind).is_some_and(boundary)).then_some(name)
}

fn boundary(tail: &str) -> bool {
    tail.chars().next().is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
}

fn params_doc_problems(id: &str, doc: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut brackets: Vec<char> = Vec::new();
    for (at, c) in doc.char_indices() {
        match c {
            '(' => brackets.push(')'),
            '[' => brackets.push(']'),
            '{' => brackets.push('}'),
            ')' | ']' | '}' => {
                if brackets.last() == Some(&c) {
                    brackets.pop();
                }
            }
            ';' if !brackets.is_empty() => problems.push(format!("`{id}`: a `;` inside brackets")),
            ',' if brackets.is_empty() => {
                if let Some(name) = param_definition_start(doc[at + 1..].trim_start()) {
                    problems.push(format!("`{id}`: `{name}: ...` follows a comma, not a `;`"));
                }
            }
            _ => {}
        }
    }
    problems
}

#[test]
fn no_params_doc_hides_a_semicolon_in_brackets_or_joins_entries_with_a_comma() {
    let mut problems = Vec::new();
    for c in command_specs() {
        problems.extend(params_doc_problems(c.id, c.params));
    }
    assert!(problems.is_empty(), "params docs with a semicolon in brackets or a parameter after a comma:\n{}", problems.join("\n"));
}
