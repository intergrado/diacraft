//! Which kind each command of the engine that can make an undo step is for Repeat: the one table of it.
//!
//! **A command with no row is never repeated**, and a test walks the registry so that each command that changes something has one row, so that a command added later is not forgotten.

/// Again on what is selected only where the Size & Position pane sent it: a turn by a key or by the handle is not repeated.
const FROM_PANE: &[&str] = &["shape.rotate"];

/// A batch of changes of the same shapes is one change.
const BATCH: &[&str] = &["command.batch"];

/// Made again as it was, where its values name no shape.
#[rustfmt::skip]
const MADE: &[&str] = &[
    "shape.draw", "text.box", "text.insert", "connector.add", "insert.picture",
];

/// One copy more.
#[rustfmt::skip]
const COPIED: &[&str] = &[
    "shape.duplicate", "edit.paste", "edit.paste_external",
];

/// Typed words.
#[rustfmt::skip]
const TYPED: &[&str] = &[
    "shape.set_text", "text.autocorrect",
];

/// The same on what is selected now.
#[rustfmt::skip]
const SELECTION: &[&str] = &[
    "shape.format", "text.format", "shape.quick_style", "shape.shadow", "shape.glow", "shape.soft_edges", "shape.reflection", "shape.bevel",
    "shape.rotation_3d", "shape.gradient", "shape.sketch", "shape.order", "shape.align", "shape.distribute", "shape.size", "shape.place",
    "shape.set_length", "shape.change", "shape.set_behavior", "shape.protect", "shape.restore_default_size", "shape.fit_curve",
    "shape.allow_themes", "shape.remove_theme", "layer.assign", "shapedata.set", "connector.style", "connector.line_jumps", "container.style",
    "container.heading", "container.margin", "data_graphic.apply", "data_graphic.remove", "hyperlink.add", "edit.paste_hyperlink",
    "shape.set_end", "shape.align_shapes", "style.apply",
];

/// Never again: deletions, Undo, pages, layouts, imports, files and what changes no shape.
#[rustfmt::skip]
const NEVER: &[&str] = &[
    "autoconnect.set", "autocorrect.exceptions", "autocorrect.options", "autocorrect.remove_entry", "autocorrect.set_entry", "bpmn.detach_event",
    "bpmn.process_set", "bpmn.raci_set", "bpmn.resource_add", "bpmn.resource_delete", "bpmn.resource_set", "calendar.configure", "callout.attach",
    "callout.detach", "callout.fields", "callout.insert", "comment.add", "comment.delete", "comment.edit", "comment.markers", "comment.reply",
    "connector.autoconnect", "connector.edit_path", "connector.reconnect", "connector.reroute", "connector.reset", "connector.reverse_ends",
    "container.add", "container.add_member", "container.attach_edge", "container.auto_resize", "container.disband", "container.fit",
    "container.lock", "container.remove_member", "data.autolink", "data.autolink_after_refresh", "data.columns", "data.configure_refresh", "data.create_shapes", "data.import",
    "data.link", "data.refresh", "data.resolve", "data.set", "data.unlink", "data.view", "data_graphic.after_link", "data_graphic.define",
    "data_graphic.delete", "data_graphic.duplicate", "data_graphic.edit", "data_graphic.field", "data_graphic.item", "data_graphic.item_delete",
    "data_graphic.item_move", "data_graphic.legend", "data_graphic.position", "data_graphic.rename", "dictionary.add_word", "dictionary.attach",
    "dictionary.clear", "dictionary.detach", "dictionary.new", "dictionary.remove_word", "dictionary.set_default", "dictionary.set_language",
    "document.activate", "document.language", "document.next_format", "document.protect", "document.remove_bpmn_details",
    "document.remove_bpmn_settings", "document.remove_unshown_objects", "document.run", "document.set_properties", "document.sketch",
    "document_stencil.set", "edit.copy", "edit.copy_drawio",
    "edit.copy_excalidraw", "edit.copy_mermaid", "edit.copy_page_excalidraw", "edit.copy_page_mermaid", "edit.cut", "edit.redo", "edit.replace",
    "edit.undo", "file.export", "file.new", "file.open", "file.print", "file.save", "file.save_as", "file.set_print_header_footer", "gantt.chart",
    "gantt.task", "garden.repeat", "guide.add", "guide.delete", "guide.move", "hyperlink.set", "language.add_dictionary",
    "language.remove_dictionary", "layer.add", "layer.apply", "layer.delete", "layer.set", "list.insert", "list.reorder",
    "master.add_to_my_shapes", "master.alt_text", "master.close", "master.copy_to", "master.cut", "master.delete", "master.edit",
    "master.from_shapes", "master.icon", "master.move", "master.new", "master.paste", "master.properties", "master.rename", "master.update_icon",
    "orgchart.arrange", "orgchart.change_family", "orgchart.change_style", "orgchart.export", "orgchart.import", "orgchart.layout", "orgchart.link",
    "orgchart.picture_delete", "orgchart.picture_hide", "orgchart.picture_set", "orgchart.pictures_from_folder", "orgchart.relayout", "page.add",
    "page.alt_text", "page.auto_size", "page.avoid_page_breaks", "page.background", "page.delete", "page.design_background",
    "page.design_background_color", "page.design_border", "page.design_title", "page.duplicate", "page.fit_to_drawing", "page.handwriting",
    "page.move", "page.orientation", "page.paper", "page.relayout", "page.rename", "page.ruler_grid", "page.scale", "page.set_routing",
    "page.size", "page.spacing", "page.type", "page.units", "page_breaks.set", "pattern.delete", "pattern.duplicate", "pattern.new",
    "pattern.properties", "process.check_diagram", "process.create_subprocess",
    "process.document", "process.document_set", "process.ignore_issue", "process.ignore_rule", "process.import_rules", "process.link_subprocess",
    "process.move_to_subprocess", "process.rule_set_enable", "process.show_ignored", "process.stop_ignoring_issue", "process.stop_ignoring_rule",
    "proofing.options", "report.export", "report.run", "shape.add_to_group", "shape.alt_text", "shape.arc_eccentricity", "shape.array",
    "shape.autoalign", "shape.autoalign_space", "shape.autospace", "shape.close", "shape.combine", "shape.connection_points",
    "shape.convert_to_group", "shape.delete", "shape.drop", "shape.flip", "shape.fragment", "shape.group", "shape.in_group", "shape.intersect",
    "shape.join", "shape.link_off_page", "shape.move", "shape.move_by", "shape.move_control", "shape.move_off_page_breaks", "shape.offset", "shape.pin",
    "shape.remove_from_group", "shape.rename", "shape.resize", "shape.rotate_diagram", "shape.run_action", "shape.segment_bend",
    "shape.set_screen_tip", "shape.subtract", "shape.transfer_page", "shape.trim", "shape.ungroup", "shape.union", "shape.update_alignment_box",
    "shape.vertex_add", "shape.vertex_delete", "shape.vertex_move", "shapedata.define", "shapedata.set_add", "shapedata.set_apply",
    "shapedata.set_define", "shapedata.set_delete", "shapedata.set_rename", "sheet.add_row", "sheet.add_section", "sheet.delete_row",
    "sheet.delete_section", "sheet.set_cell", "sheet.set_cells", "simulation.export", "simulation.rows_add", "simulation.scenario_add",
    "simulation.scenario_delete", "simulation.scenario_set", "simulation.set", "snap.set", "spelling.change", "spelling.change_all",
    "spelling.delete", "spelling.delete_all", "spelling.ignore", "spelling.ignore_all", "stencil.add_quick", "stencil.close", "stencil.copy",
    "stencil.edit", "stencil.new", "stencil.open", "stencil.remove_quick", "stencil.reset", "stencil.save", "stencil.save_as", "style.add",
    "style.delete", "style.rename", "style.set",
    "swimlane.create", "swimlane.direction", "swimlane.insert", "swimlane.insert_phase", "swimlane.move", "swimlane.orientation",
    "swimlane.resize", "swimlane.rotate_label", "swimlane.style", "text.block_move", "text.block_resize", "text.block_rotate",
    "text.insert_field", "text.update_fields", "theme.apply", "theme.color_set", "theme.colors_delete", "theme.colors_duplicate",
    "theme.colors_edit", "theme.colors_new", "theme.connectors", "theme.effects", "theme.embellishment", "theme.variant", "timeline.configure",
    "window.settings.set",
];

/// What Repeat does with a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// The same again, at the same place.
    Made,
    /// One copy more.
    Copied,
    /// Words that a person typed: kept where the words are sent, and not by the command.
    Typed,
    /// The same on what is selected now.
    Selection,
    /// The same on what is selected now, where the Size & Position pane sent it.
    FromPane,
    /// A batch: one change where each of its steps is a change of the same shapes.
    Batch,
    Never,
}

/// The row of the command `id`: its id as the table holds it, and its kind. `None` for a command with no row, which is never repeated.
pub(super) fn row_of(id: &str) -> Option<(&'static str, Kind)> {
    let table = [
        (MADE, Kind::Made),
        (COPIED, Kind::Copied),
        (TYPED, Kind::Typed),
        (SELECTION, Kind::Selection),
        (FROM_PANE, Kind::FromPane),
        (BATCH, Kind::Batch),
        (NEVER, Kind::Never),
    ];
    table.iter().find_map(|(ids, kind)| ids.iter().find(|row| **row == id).map(|row| (*row, *kind)))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/repeat/kinds/tests.rs"]
mod tests;
