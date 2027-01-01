//! The helpers of the window's state and commands: whether a command names its own target, and the pieces of the window state.

use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::panes::measure::universal;

impl DiacraftApp {
    /// The window state a window command answers with.
    pub fn window_state(&self) -> Value {
        let mut state = Map::new();
        state.extend(document_state(self));
        state.extend(page_and_view_state(self));
        state.extend(ribbon_and_tabs_state(self));
        state.extend(dialogs_open_state(self));
        state.extend(panes_state(self));
        state.extend(clipboard_state(self));
        state.extend(print_state(self));
        state.extend(help_state(self));
        let mut state = Value::Object(state);
        if let Some(map) = state.as_object_mut() {
            // The shapes a move lock holds in the drag in progress, each with how far its ghost goes (`DragPreview::locked`).
            if let (Some(drag), Some(preview)) = (map.get_mut("drag").and_then(Value::as_object_mut), self.drag_preview()) {
                drag.insert(
                    "locked".to_owned(),
                    json!(preview.locked.iter().map(|(id, by)| json!({"id": id, "by": [by.0, by.1]})).collect::<Vec<_>>()),
                );
                // Where a dragged guide point would land, else null.
                drag.insert("guidePoint".to_owned(), json!(preview.guide_point.map(|p| json!({"x": p.0, "y": p.1}))));
            }
        }
        state
    }
}

/// Whether the command `id` names its own target, so it is not asked of the selection.
pub(super) fn names_its_own_target(id: &str, map: &Map<String, Value>) -> bool {
    let named = |key: &str| map.get(key).is_some_and(|v| !v.is_null());
    match id {
        // Define Shape Data that names a set asks nothing of the shapes selected.
        "window.defineShapeData" => named("set"),
        // Close Window that names a window is asked about that window.
        "window.closeView" => named("view"),
        // Shutting the list beside Undo asks nothing of the history.
        "window.undoList" => map.get("open") == Some(&Value::Bool(false)),
        // Edit Text and Show Linked Row that name a shape are asked about that shape, not about the selection: the menu's row names the shape right-clicked among several selected.
        "window.editText" | "window.openGroup" | "window.showLinkedRow" => named("id"),
        // Copy that names a master is not asked for a selection: the menu's row names the tile right-clicked outside it.
        "shapes.copy" => named("master"),
        // Link to Selected Shapes that names its shapes asks nothing of the selection.
        "window.linkRow" => named("shapes"),
        // Edit Data Graphic that names a data graphic (the gallery's tile menu, Edit...) asks nothing of the selection: the dialog says what it cannot open on.
        "window.editDataGraphic" => named("name"),
        // Edit Theme Colors changes a set and asks nothing of the page on view (a page with no theme keeps it unused): the dialog says what it cannot open.
        "window.themeColors" => named("edit"),
        _ => false,
    }
}

/// The object of a `json!` value as a map.
fn map_of(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        // `json!` of an object always gives an object.
        _ => Map::new(),
    }
}

/// The state of the document and the edit of its shapes.
pub(super) fn document_state(app: &DiacraftApp) -> Map<String, Value> {
    let mut state = map_of(json!({
        "tool": app.ui.edit.tool.name(),
        "textBlock": app.text_block_shown().map(|b| json!({"corners": b.corners, "pin": b.pin, "direction": b.direction})),
        "selection": app.ui.edit.selection(),
        "editingText": app.ui.edit.editing_text(),
        "dirty": app.is_dirty(),
        // Where the drag in progress would land, and the `snap` the last drag's command answered with.
        "drag": app.drag_preview().map(|d| json!({
            "delta": d.delta,
            "copy": app.drag_is_copy(),
            "sized": d.sized,
            "turned": d.turned,
            "corners": d.corners,
            "guideAt": d.guide_at,
            "snap": d.snap,
            "marks": d.marks.iter().map(crate::edit::drags::snapping::mark_json).collect::<Vec<_>>(),
        })),
        "lastSnap": app.last_snap(),
        // Where the marks on the rulers stand while a shape is moved, resized or carried in (`canvas/ruler_marks.rs`), else null.
        "ruler_marks": app.ruler_marks().map(|m| json!({"x": m.x, "y": m.y})),
        // The extension lines shown while a drawing tool is on and no button is down, as the marks of a drag are told (`edit/drags/extend.rs`).
        "extensionMarks": app.extension_marks().iter().map(crate::edit::drags::snapping::mark_json).collect::<Vec<_>>(),
    }));
    // The recovery copies: the minutes between them (0: off), how many the list holds and whether its card is open.
    state.insert("recovery".to_owned(), app.recovery_state());
    // What the tip by the pointer names while a drag holds a point near something (`edit/overlay/snap_tip.rs`), else null.
    state.insert("snapTip".to_owned(), json!(app.snap_tip_words()));
    state.extend(map_of(json!({
        // The list of recent drawings: how many entries it has, and the place the Open page shows; never a path of the list.
        "recentCount": app.recent.count(),
        "openPlace": app.ui.open_place.name(),
        "selectPartially": app.select_partial(),
        // Options, Advanced, Pressing ENTER commits shape text (`edit/typing/enter_ends.rs`).
        "enterEndsText": app.enter_ends_text(),
        // Options, General, Show Mini Toolbar on selection (`ribbon/mini_toolbar/selection.rs`).
        "miniToolbarOnSelection": app.mini_on_selection(),
        // Options, Advanced, Zoom with the mouse wheel.
        "zoomWithWheel": app.zoom_with_wheel(),
        // The least distance between the points a doubling makes, in paper inches (`edit/connectors/conn_edges.rs`).
        "connectionMinGap": app.connection_min_gap(),
        // Options, Advanced, Show this number of Recent Documents (`recent_menu.rs`): the number of recent drawings the list keeps, not how many it has (`recentCount`).
        "recentNumber": app.recent_count(),
        // Options, Advanced, Maximum number of undos (`window.maxUndos`): the most undo steps each drawing keeps, 0 to 1000.
        "maxUndos": app.max_undos(),
        // Options, Advanced, Show New screen on launch (`launch.rs`): what the next start shows.
        "newScreenOnLaunch": app.new_screen_on_launch(),
        // Options, Language: the chosen display language (`auto` or a code), the language in effect, and how print dates are written (`i18n.rs`).
        "displayLanguage": app.language_choice(),
        "displayLanguageNow": app.display_language_code(),
        "regionalFormat": app.regional_format().word(),
        // Options, Advanced, General, Run in developer mode.
        "developerMode": app.developer_mode(),
        // Options, Customize Ribbon, the Developer tab (`window.developer`): whether the tab shows.
        "developerTab": app.developer_tab(),
        // Options, Advanced, Display, Show Action Tags on shapes.
        "showActionTags": app.show_action_tags(),
        "openedUrl": app.ui.insert.last_url,
        // The drag in progress with a drawing tool, and the Freeform tool's precision and smoothing on their 0 to 10 scale (`edit/drawing/draw.rs`).
        "drawing": app.drawing_state(),
        "freeformPrecision": (app.freeform_precision() * 10.0).round(),
        "freeformSmoothing": (app.freeform_smoothing() * 10.0).round(),
        // Drawing aids (the Snap & Glue dialog), the person's setting.
        "drawingAids": app.drawing_aids(),
        // The handles on the legs of the connector selected, its reroute setting and the drag of a leg (`edit/connectors/legs.rs`).
        "legs": app.legs_state(),
        // The control handles of the shape selected and the drag of one (`edit/handles/controls.rs`).
        "controls": app.controls_state(),
        "points": app.points_state(),
        // The containers among the shapes selected, and the containers that hold a member selected (`features/container.rs`).
        "container": app.container_state(),
        // Whether the page has swimlanes, how they lie and which parts are selected (`features/swimlane.rs`).
        "swimlane": app.swimlane_state(),
        "orgChart": app.org_state(),
    })));
    // Options, Advanced, Enable transitions, and whether a glide is on (`canvas/glide.rs`).
    state.insert("transitions".to_owned(), app.transitions_state());
    // The shape the walk by Tab has the focus on, and whether a walk is on (`edit/keyboard/shape_focus.rs`).
    let focus = app.ui.edit.focus_walk.focus().filter(|focus| app.ui.page == Some(focus.page));
    state.insert("shape_focus".to_owned(), json!(focus.map(|focus| focus.id)));
    state.insert("shape_walk".to_owned(), json!(focus.is_some_and(|focus| focus.walking)));
    // Whether Scroll Lock was on at the last press of an arrow key, Page Up or Page Down in the drawing; `null` before one, and where the system cannot tell (`host/scroll_lock.rs`).
    state.insert("scrollLock".to_owned(), json!(app.ui.scroll.lock.told()));
    state
}

/// The state of the page and the view of the drawing.
pub(super) fn page_and_view_state(app: &DiacraftApp) -> Map<String, Value> {
    // The view as the next frame draws it, so that what a pan or a zoom just did is in the answer (`canvas.rs`, `shown_view`).
    let view = app.shown_view().map(|(view, _)| view);
    map_of(json!({
        "grid": app.ui.show_grid,
        "rulers": app.ui.show_rulers,
        "guides": app.ui.show_guides,
        "connectionPoints": app.ui.show_connection_points,
        "guide": app.ui.edit.guide(),
        "page": app.ui.page,
        "zoomPercent": view.map(|v| (v.zoom * 1000.0).round() / 10.0),
        // The colours shown, and the person's choice of them (`window.theme`): `system`, `light` or `dark`.
        "theme": if app.theme_shown() == egui::Theme::Dark { "dark" } else { "light" },
        "theme_choice": app.theme_choice().word(),
        // Where the page is on the screen, in points (left, top, width, height), and points to a paper inch: what a client needs to aim
        // a drag at a place of the page.
        "pageRect": app.shown_page_rect(),
        "pointsPerInch": view.map(|v| v.scale()),
        // The views of the drawing: which one is in front, each with its name, page and zoom (`drawing_views.rs`).
        "views": app.views_state(),
        // Every open drawing of the window: which one is in front, each with its name and the ids of its views (`state/drawings.rs`).
        "drawings": app.drawings_state(),
        // How the windows stand together in the drawing area, and where each is (`drawing_views/tiles.rs`).
        "tiles": app.tiles_state(),
        // The guides selected, by `ID`: none, one (which `guide` names too) or several (Select by Type › Guides takes every guide of the page).
        "selectedGuides": app.ui.edit.guides(),
        // Presentation Mode: `null` while it is off, else the page it shows and where (`presentation.rs`).
        "presentation": app.presentation_state(),
        "autoConnect": app.autoconnect_state(),
        "recentColours": app.recent_colours().iter().map(|c| c.hex()).collect::<Vec<_>>(),
        "themePreview": app.theme_preview_state(),
        // The pictures of the Effects and Connectors tiles: how many the window has made (`ribbon/scheme_tiles.rs`).
        "themeTiles": app.scheme_tiles_state(),
        // The words of the label the Ctrl drag of a page edge shows while the drag is on (`null` otherwise): the sides of the page it would make, in the unit of the Custom size boxes.
        "pageResize": app.ui.page_resize_label.as_deref().map(universal),
        "pageBreaks": app.page_breaks_box(),
    }))
}

/// The state of the ribbon, the tabs and the bars around the drawing.
pub(super) fn ribbon_and_tabs_state(app: &DiacraftApp) -> Map<String, Value> {
    map_of(json!({
        "tab": app.ui.tab,
        "ribbonCollapsed": app.ui.ribbon_collapsed,
        "backstage": app.ui.backstage.map(crate::state::BackstagePage::name),
        // The tool the Drawing Tools split button's own part shows and runs: the drawing tool used last, `rectangle` in a new window.
        "drawingTool": app.drawing_tools_tool().name(),
        // Options, General and Advanced: what the tips show (`help/tips.rs`), and whether the search box is a magnifier. Show Shapes window ScreenTips is `shapesTips`.
        "screentipStyle": app.screentip_style().word(),
        "otherTips": app.other_tips(),
        "tipKeys": app.tip_keys(),
        "collapseSearch": app.search_collapsed(),
        // Options, Advanced, Show KeyTips with (`ribbon/keytips.rs`): what shows them on a Mac desktop.
        "macKeyTips": app.mac_keytips().word(),
        // The status bar's items as Customize Status Bar lists them: each with its key, its name, whether its part is shown, whether the bar has one, and its value.
        "statusBar": app.status_bar_state(),
        // The ribbon's KeyTips (`null` while no box shows): the level, `first`, `File` or a tab's label, what is typed of a two-character key, and the folded group's `card` or the `menu` the boxes are in.
        "keyTips": app.keytips_state(),
        // The list beside Undo (`window/title_bar/undo_list.rs`), `null` while it is shut: how many rows are marked, from the first, and how many there are.
        "undoList": app.ui.undo_list.state(),
        // The Quick Access Toolbar (`window/title_bar/quick_access.rs`): each button with its id, name and whether it can be pressed, and where the toolbar stands.
        "quickAccess": app.quick_access_state(),
    }))
}

/// The state of the dialogs that may be open.
pub(super) fn dialogs_open_state(app: &DiacraftApp) -> Map<String, Value> {
    let mut state = map_of(json!({
        "textDialog": app.text_dialog_tab(),
        "pageSetup": app.page_setup_tab(),
        "reorderPages": app.reorder_pages_open(),
        "snapGlue": app.snap_dialog_tab(),
        "zoomDialog": app.zoom_dialog_choice(),
        "options": app.options_dialog_tab(),
        // The Offset dialog and the Fit Curve dialog, `null` when closed (`dialogs/operations.rs`).
        "offsetDialog": app.offset_dialog_text().map(universal),
        "shapeReports": app.reports_dialog_choice(),
        "shapeReportsMessage": app.reports_dialog_message(),
        "shapeReportsRun": app.reports_dialog_run(),
        "fitCurveDialog": app.fit_curve_dialog_state().map(|(tolerance, flags)| json!({"tolerance": universal(tolerance), "flags": flags})),
        // Compare Drawings, Quick Import and the Data Selector, each `null` while closed.
        "compareDrawings": app.compare_state(),
        "quickImport": app.quick_import_state(),
        "dataSelector": app.data_selector_state(),
        // The Select by Type, Protection and Behavior dialogs.
        "selectByType": app.select_by_type_state(),
        "protection": app.protection_state(),
        "protectDocument": app.protect_document_state(),
        "defineStyles": app.define_styles_state(),
        "behavior": app.behavior_state(),
        "patternProperties": app.pattern_dialog_state(),
        "masterProperties": app.master_dialog_state(),
        "calloutFields": app.callout_fields_state(),
        // The Schedule stencils' drop dialog and the Repeat Plants card (`null` when closed).
        "scheduleDialog": app.schedule_dialog_state(),
        "offPageDialog": app.off_page_dialog_state(),
        "repeatPlants": app.repeat_plants_state(),
        "iconEditor": app.icon_editor_state(),
        // The Colors, Theme Colors, Edit Item and Edit Data Graphic dialogs.
        "colorsDialog": app.colors_dialog_state(),
        "themeColors": app.theme_colours_state(),
        "dataGraphicItem": app.data_graphic_item_state(),
        "dataGraphicEdit": app.data_graphic_edit_state(),
    }));
    state.extend(map_of(json!({
        // The Find dialog, the Insert tab's dialogs, the picture chooser and the Language window.
        "find": app.find_state(),
        "hyperlinks": app.links_state(),
        "screenTip": app.screen_tip_state(),
        "processDocument": app.process_document_card_state(),
        "processProperties": app.process_card_state(),
        "resources": app.resources_card_state(),
        "scenarioSettings": app.scenario_card_state(),
        "field": app.field_state(),
        "symbols": app.symbol_state(),
        "pictureDialog": app.picture_dialog_open(),
        "languageDialog": app.language_dialog_scope(),
        "autoCorrectDialog": app.auto_correct_state(),
        // The file dialog that is open now, by its word (`docs/commands/window.md`, `fileDialog`), or null: one at a time (`file_dialog.rs`).
        "fileDialog": app.file_dialog().map(crate::FileDialog::word),
        // The Layer Properties, Assign to Layer, Define Shape Data, Link Data and Refresh dialogs.
        "layerProperties": app.layer_properties_open(),
        "shapeData": app.shape_data_state(),
        "linkData": app.link_data_state(),
        // What the Data Graphics gallery's tiles show for the expressions of each data graphic.
        "dataGraphicSamples": app.data_graphic_samples_state(),
        "refresh": app.refresh_state(),
        "assignLayer": app.assign_layer_open(),
        "newLayer": app.new_layer_open(),
        // Re-Layout Page and Spacing Options, Distribute Shapes, Array Shapes and Move Shapes, and Ruler & Grid.
        "relayoutDialog": app.relayout_dialog_style(),
        "spacingDialog": app.spacing_dialog_open(),
        "alignShapesDialog": app.align_shapes_state(),
        "distributeDialog": app.distribute_dialog_state(),
        "arrayDialog": app.array_dialog_state(),
        "moveDialog": app.move_dialog_state(),
        "rulerGrid": app.ruler_grid_state(),
        // The Page Setup dialog's layout, draft, scale, size and preview.
        "pageSetupRouting": app.page_setup_routing_state(),
        "pageSetupDraft": app.page_setup_draft_state(),
        "pageSetupScale": app.page_setup_scale_state(),
        "pageSetupSize": app.page_setup_size_state(),
        "pageSetupPreview": app.page_setup_preview_state(),
    })));
    // Inserted by hand: the lists above are at what `json!` takes.
    state.insert("documentation".to_owned(), app.documentation_card_state());
    state
}

/// The state of the panes over and beside the drawing.
pub(super) fn panes_state(app: &DiacraftApp) -> Map<String, Value> {
    let mut state = map_of(json!({
        "shapesCollapsed": app.ui.shapes_collapsed,
        "documentStencil": app.document_stencil_shown(),
        "stencil": app.ui.stencils.list.as_ref().and_then(|list| {
            let chosen = app.ui.stencils.current.as_ref().and_then(|id| list.iter().find(|s| &s.id == id));
            chosen.or(list.first()).map(|s| s.id.clone())
        }),
        "shapeFilter": app.ui.stencils.filter,
        "shapeFilterCount": app.shape_filter_count(),
        "panes": app.panes_state(),
        "paneShares": app.pane_shares(crate::panes::Side::Right),
        "explorerOpen": app.explorer_state(),
        // The External Data window and the search for shapes (`null` when none is shown).
        "externalData": app.external_data_state(),
        "shapeSearch": app.shape_search_state(),
        // What the Shape Data Sets window has chosen and ticked (`panes/shape_data_sets.rs`).
        "shapeDataSets": app.data_sets_pane_state(),
        // The ShapeSheet windows, the Alt Text section and Accessibility pane, and the Issues pane.
        "sheet": app.sheet_state_json(),
        "altText": app.alt_text_state(),
        "accessibility": app.accessibility_state(),
        "issues": app.issues_state(),
        // The view in which a process is checked and run.
        "simulation": app.simulation_state(),
        // The panes that float over the drawing, each with its corner and size in points (`inner_window.rs`); the docked panes are in `panes`.
        "paneFloating": app.floating_state(),
    }));
    // The docks at the four sides, what hides by itself and what is as high as its rows, the folded pane that stands open and the title that is held (`panes/dock/commands.rs`). `panes` is the dock at the right.
    for (key, value) in [
        ("paneDocks", app.docks_state()),
        ("paneAutoHide", app.auto_hide_state()),
        ("paneAutoFit", app.auto_fit_state()),
        ("paneUnfolded", app.unfolded_state()),
        ("paneDrag", app.held_title_state()),
    ] {
        state.insert(key.to_owned(), value);
    }
    // The Shapes window: floating, the side it docks at, the selected masters, the part that has the keyboard, the order of the stencil titles and the tiles' tips.
    for (key, value) in app.shapes_pane_state() {
        state.insert(key.to_owned(), value);
    }
    state
}

/// The state of the clipboard and the format painter.
pub(super) fn clipboard_state(app: &DiacraftApp) -> Map<String, Value> {
    map_of(json!({
        "formatPainter": app.format_painter_state(),
        // The Paste Special dialog (`null` when closed): where it is, the formats listed, the one selected and what it said (`paste_special.rs`).
        "pasteSpecial": app.paste_special_state(),
    }))
}

/// The state of printing.
pub(super) fn print_state(app: &DiacraftApp) -> Map<String, Value> {
    map_of(json!({
        "print": app.print_state_json(),
    }))
}

/// The state of the splash, the licences and the help.
pub(super) fn help_state(app: &DiacraftApp) -> Map<String, Value> {
    map_of(json!({
        // The splash or About panel while it is up (`start` or `about`), else null.
        "splash": app.splash_kind().map(crate::window::splash::SplashKind::name),
        // The Third-party licences window while it is open: its rows and where it is scrolled to; else null.
        "licenses": app.licenses_state(),
        // The Help pane (`null` while it is closed): what it shows (`help.rs`).
        "help": app.pane_open(crate::panes::Pane::Help).then(|| app.help_answer()),
        "search": app.search_state(),
    }))
}
