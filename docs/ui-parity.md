# UI parity

> **Last reviewed:** 2026-10-31

This page compares DiaCraft's window, area by area, with the window of the reference app's desktop edition. A command that
exists is not enough: the window has to accept the same input and behave the same way. The layout and the names follow the
reference app; the look (colours, icons and sizes) is DiaCraft's own.

The reference app was never taken apart: what it does comes from public documentation and public sample files. The files
DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.

**Headline:** no area of the window matches the reference app in full (estimated, from the rows below). A control is enabled
only when a registered command stands behind it, and a test holds the ribbon to that. Every other control is drawn and greyed,
and is never counted as parity.

## Window areas

| Area | What works | What is missing | Evidence |
|---|---|---|---|
| Start and layout | The window opens on a blank drawing with Basic Shapes, or on the file named on the command line. Each open drawing has a tab above the drawing area, which a drag moves. The areas are placed as observed. | The tab row's own close button. | `integration-tests/crates/ui-egui/it/window/launch/start_views.rs` and `integration-tests/crates/ui-egui/it/window/launch/launch.rs` hold the first view; `integration-tests/crates/ui-egui/it/drawings/opening.rs` opens drawings beside each other; `integration-tests/crates/ui-egui/it/ribbon/ribbon.rs` holds the tabs and groups to the map. |
| Title bar | The [Quick Access Toolbar](commands/window.md#the-quick-access-toolbar) with its arrow of common commands, which can stand below the ribbon or be hidden. The drawing's name. The Search box (Alt+Q), which finds commands, recent drawings and help topics and runs the row chosen. | The account, which is drawn and greyed. | `integration-tests/crates/ui-egui/it/help/help_search.rs` runs the search; `integration-tests/crates/ui-egui/it/commands/undo_labels.rs` holds the undo names. |
| Ribbon | Every tab and group of the map for a plain drawing, but four groups and six tabs. The contextual tabs for org charts, swimlanes, containers and the ShapeSheet show when they apply. Narrow windows fold groups into buttons. | The groups Flow, Insights, View Direction and the older Themes group. The tabs Add-ins, Stencil, Icon Editor, Picture Format, Data Visualizer Design and Ink Tools Pens. | `integration-tests/crates/ui-egui/it/ribbon/ribbon.rs`, `integration-tests/crates/ui-egui/it/ribbon/ribbon_captions.rs` and `integration-tests/crates/ui-egui/it/ribbon/fold_card.rs` check the tabs, the captions and the folded cards. |
| Home tab | Clipboard, Font, Paragraph, the tools (pointer, connector, text and drawing tools), Shape Styles, Arrange, and Editing (Find, Replace, Layers, Select, Change Shape). | Some greyed controls of the groups. | `integration-tests/crates/ui-egui/it/features/format/formatting.rs`, `integration-tests/crates/ui-egui/it/edit/draw/draw_tools.rs`, `integration-tests/crates/ui-egui/it/dialogs/find/find.rs` and `integration-tests/crates/ui-egui/it/ribbon/change_shape.rs` drive the tab. |
| Insert and Draw tabs | Pages, pictures, containers, callouts, text boxes, hyperlinks and ScreenTips. The Draw tab ends with DiaCraft's own Shape Operations group. | Charts, CAD drawings, objects and online pictures. | `integration-tests/crates/ui-egui/it/insert/insert_tab.rs`, `integration-tests/crates/ui-egui/it/canvas/pictures.rs` and `integration-tests/crates/ui-egui/it/features/operations/operations.rs` drive these tabs. |
| Design tab | Themes, variants, theme colours and effects, backgrounds, borders and titles, Page Setup, Re-Layout Page with its options, and the Hand-Drawn group. | Some greyed controls of the groups. | `integration-tests/crates/ui-egui/it/ribbon/design.rs`, `integration-tests/crates/ui-egui/it/window/theme/theme.rs`, `integration-tests/crates/ui-egui/it/features/page_design/page_galleries.rs` and `integration-tests/crates/ui-egui/it/features/relayout/relayout.rs` drive the tab. |
| Data and Process tabs | Shape Data, data sets, import, the External Data window, Link Data, refresh, and data graphics. Diagram checks with the Issues window. The Subprocess group with its page menu. The BPMN, Simulation and Export groups. | The Data Visualizer. | `integration-tests/crates/ui-egui/it/dialogs/shape_data/shape_data.rs`, `integration-tests/crates/ui-egui/it/panes/external_data.rs`, `integration-tests/crates/ui-egui/it/features/data/link_data.rs`, `integration-tests/crates/ui-egui/it/features/data/data_graphic.rs`, `integration-tests/crates/ui-egui/it/panes/check_diagram.rs` `integration-tests/crates/ui-egui/it/features/subprocess/buttons.rs` and `integration-tests/crates/ui-egui/it/features/simulation/run.rs` drive these tabs. |
| Review tab | Comments, spelling, the proofing language, the accessibility check and Compare Drawings, which is DiaCraft's own. | Track Markup and ink. | `integration-tests/crates/ui-egui/it/features/comments/comments.rs`, `integration-tests/crates/ui-egui/it/features/proof/proof_dialog.rs`, `integration-tests/crates/ui-egui/it/window/i18n/lang_ui.rs`, `integration-tests/crates/ui-egui/it/panes/alt_text.rs` and `integration-tests/crates/ui-egui/it/features/compare/compare_drawings.rs` drive the tab. |
| View tab | The ruler, grid and guide switches, task panes, zoom and the Zoom dialog, Presentation Mode, and the windows of every open drawing as tabs or side by side: `New Window`, Arrange All, Cascade, Switch Windows, Next Window and Close Window. | Diagram Navigation. | `integration-tests/crates/ui-egui/it/canvas/zoom.rs`, `integration-tests/crates/ui-egui/it/dialogs/ruler_grid/ruler_grid.rs`, `integration-tests/crates/ui-egui/it/canvas/presentation.rs`, `integration-tests/crates/ui-egui/it/canvas/drawing_views.rs`, `integration-tests/crates/ui-egui/it/drawings/strip.rs` and `integration-tests/crates/ui-egui/it/drawings/side_by_side.rs` drive the tab. |
| Developer and Help tabs | The ShapeSheet window, the drawing tools, shape operations, Protection and Behavior. The Help tab's Help, Contact Support, Feedback, Show Training, `What's New` and About. | Macros, add-ins and the other developer tools. | `integration-tests/crates/ui-egui/it/sheet/sheet_window.rs`, `integration-tests/crates/ui-egui/it/dialogs/protection/protection_dialog.rs` and `integration-tests/crates/ui-egui/it/help/help_tab.rs` drive these tabs. |
| Shapes window | More Shapes files the built-in stencils by category and folder. Search shapes searches every stencil. Tiles are dropped by the pointer or the keys. A master's menu copies its shape. | Stencil view modes, the stamp tool and online shape search. | See [Stencil gallery](#stencil-gallery). `integration-tests/crates/ui-egui/it/stencils/stencil_tree.rs`, `integration-tests/crates/ui-egui/it/stencils/shape_search.rs`, `integration-tests/crates/ui-egui/it/stencils/stencil_actions.rs` and `integration-tests/crates/ui-egui/it/stencils/embellishments.rs` drive the window. |
| Drawing area | The page is drawn on a worker thread at the screen's density, under the rulers and grid. Shapes are selected, moved, sized, turned, connected and labelled. Connector legs have handles. Tab goes from shape to shape, and Enter selects. | Arrow keys that move that focus between shapes and along connectors. | `integration-tests/crates/ui-egui/it/canvas/canvas.rs`, `integration-tests/crates/ui-egui/it/edit/legs/connector_legs.rs`, `integration-tests/crates/ui-egui/it/edit/text/text_edit.rs`, `integration-tests/crates/ui-egui/it/canvas/render_worker_frame.rs` and `integration-tests/crates/ui-egui/it/edit/shape_focus.rs` drive the drawing area. |
| Menus | The right-click menus of shapes, connectors, lanes, the page and the ribbon, with the mini toolbar, by Shift+F10 and the Menu key too. A long menu has an arrow at each edge with rows past it. | Assign to Layer on a shape's menu. | `integration-tests/crates/ui-egui/it/edit/keyboard_menu/shape_menu.rs`, `integration-tests/crates/ui-egui/it/window/mini_toolbar/mini_toolbar.rs`, `integration-tests/crates/ui-egui/it/window/widgets/submenu_sides.rs`, `integration-tests/crates/ui-egui/it/window/widgets/tall_menus.rs` and `integration-tests/crates/ui-egui/it/window/widgets/menu_strips.rs` drive the menus. |
| Page tabs | Pages by name, background pages after a gap. Insert, rename, delete, reorder and duplicate pages. | None recorded. | `integration-tests/crates/ui-egui/it/window/page_tabs/pages.rs` and `integration-tests/crates/ui-egui/it/window/page_tabs/pages_background.rs` drive the tabs. |
| Status bar | Page number, width, height, length, angle, language, zoom, Switch Windows and Pan & Zoom. Customize Status Bar shows and hides its items. A notice and a mark for parts not shown stand there. | The macro button, which is greyed. | `integration-tests/crates/ui-egui/it/window/status_menu/status_menu.rs` and `integration-tests/crates/ui-egui/it/window/notice/status_notices.rs` drive the bar. |
| File view | Home with recent drawings, `New` with templates and sample drawings, Info, Open, Save, Save As, Export, Close, Print, Options with its Quick Access Toolbar page, Feedback and About. `New` and Open leave the drawings that are open as they are. | Account, and the Accessibility, Add-ins and Trust Center pages of Options. | `integration-tests/crates/ui-egui/it/backstage/templates.rs`, `integration-tests/crates/ui-egui/it/backstage/recent.rs`, `integration-tests/crates/ui-egui/it/files/saving.rs`, `integration-tests/crates/ui-egui/it/files/export.rs`, `integration-tests/crates/ui-egui/it/backstage/options_quick_access.rs` and `integration-tests/crates/ui-egui/it/backstage/print.rs` drive the view. |
| Task panes | Size & Position, Format Shape with Alt Text, Shape Data, Comments, Drawing Explorer, Pan & Zoom, Accessibility, Data Graphic Fields, External Data, Simulation and Help. They dock at any side, float, hide by themselves and share a space. | Some panes of the reference app. | `integration-tests/crates/ui-egui/it/panes/panes.rs`, `integration-tests/crates/ui-egui/it/panes/docks.rs`, `integration-tests/crates/ui-egui/it/window/inner_window/pane_float.rs`, `integration-tests/crates/ui-egui/it/panes/fill_line_pane.rs` and `integration-tests/crates/ui-egui/it/panes/explorer.rs` drive the dock. |
| Dialogs | Page Setup, Text, Snap & Glue, Zoom, Find and Replace, Layer Properties, Define Shape Data, Protection, Hyperlinks, Paste Special, Colors, Configure Layout, Options, Spelling, Language and the output options of a picture. | Dialogs of the missing features. | `integration-tests/crates/ui-egui/it/dialogs/page_setup/page_setup.rs`, `integration-tests/crates/ui-egui/it/dialogs/text/text_dialog.rs`, `integration-tests/crates/ui-egui/it/dialogs/snap/snap_dialog.rs`, `integration-tests/crates/ui-egui/it/dialogs/layers/layers.rs` and `integration-tests/crates/ui-egui/it/dialogs/paste_special/paste_special.rs` drive the dialogs. |
| ShapeSheet window | The sheet of a shape, a page or the drawing. It shows formulas or values, edits cells, and inserts and deletes rows and sections. | AutoComplete, a reference by a click, and functions or cell names from a list. | `integration-tests/crates/ui-egui/it/sheet/sheet_window.rs`, `integration-tests/crates/ui-egui/it/sheet/sheet_edit.rs` and `integration-tests/crates/ui-egui/it/sheet/sheet_rows.rs` drive the window. |
| Help | The Help pane (F1), a ScreenTip with Learn more on every control, the title bar's search and the Help tab. | None recorded. | `integration-tests/crates/ui-egui/it/help/help_pane.rs`, `integration-tests/crates/ui-egui/it/help/help_tips.rs`, `integration-tests/crates/ui-egui/it/help/help_f1.rs` and `integration-tests/crates/ui-egui/it/help/help_search.rs` drive the help. |
| Keys | KeyTips with Alt or F10 on Windows and Linux. The keys of the reference app, with Mac keys that the system does not reserve. | Keys typed on a Mac keyboard, which only tests have pressed. | `integration-tests/crates/ui-egui/it/ribbon/keytips.rs`, `integration-tests/crates/ui-egui/it/ribbon/keytips_platforms.rs` and `integration-tests/crates/ui-egui/it/edit/snapping/arrow_keys.rs` drive the keys. |
| Touch | A finger moves and zooms the page, taps and holds shapes, adds shapes from the Shapes window, and scrolls and reorders the row of drawing tabs. | A test on a touch device. | `integration-tests/crates/ui-egui/it/canvas/touch.rs` plays touch in tests only. |
| Programs | Every control is reachable through the control channel (`ui.elements`, `ui.click`). | None recorded. | `integration-tests/crates/ui-egui/it/host/control.rs` drives the window through the channel. |

## DiaCraft's own additions

These go beyond the reference app and are not counted as parity.

- **Reverse Ends** on a connector's right-click menu, in Rotate Shapes, and as Ctrl+Alt+R.
- **Shape Operations** at the end of the Draw tab.
- **Doubling and halving connection points** with Ctrl+Alt+K and Ctrl+Alt+Shift+K, and rows of the right-click menu and the ribbon.
- **Compare Drawings** in the Review tab, with a Compare pane.
- **Dragging shapes onto a page tab**, which transfers them to that page.

## Look

- Colours come through theme tokens, light by default, with a dark set.
- Interface text prefers a regular Inter face, then Noto Sans, Liberation Sans or DejaVu Sans. The bundled Ubuntu Light and Hack
  are the fallback. Arabic and Hebrew take a face of the machine behind them, else the carried DejaVu Sans. Japanese and Simplified
  Chinese take the carried faces.
- The window icon is DiaCraft's octopus. The File view's Home shows its cover.
- The desktop app's accessibility tree comes from egui through AccessKit. Its root is named by the window's title.

## Stencil gallery

The Shapes window follows the reference app's pane. From the top: the heading Shapes with a minimise arrow, the search box, More
Shapes, the open stencils and their tiles.

- **More Shapes** files the built-in stencils by category and folder, four levels deep. It marks each open stencil and stays
  open after a choice.
- **Search shapes** narrows the stencil on view by name. Enter or the magnifier searches every stencil, the closed ones too.
- **Tiles** are square cards of 72 points, three to a row at the starting width and six in the widest pane. A tile shows its
  name as a tooltip. Its picture is the shape in one ink: thin outlines, with solid parts, broken lines, line ends and the letters
  of a symbol as the page has them.
- **Empty states** cover an empty search, an empty Quick Shapes group and a pane with every stencil closed.
