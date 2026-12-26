//! The window commands of the Data tab and the External Data window: shape data, data graphics, linking and refresh.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, number, optional_text, optional_whole, optional_wholes, text};
use crate::app::DiacraftApp;

/// The most row ids `window.externalDataSelect` takes in one list.
const MAX_SELECTED_ROWS: usize = 100_000;

/// Quick Import and the Data Selector.
pub(super) const IMPORT_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.quickImport",
        label: "Quick Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close Quick Import, which changes nothing, and without it the box that takes a file opens. Done imports it with `data.import` and brings up the External \
                 Data window. When the build has `data.autolink`, Done links with it the rows to the shapes of the page on view whose text is a value of the data. It shows how far it got",
    },
    UiCommand {
        id: "window.dataSelector",
        label: "Custom Import",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "close: true to close the Data Selector, which changes nothing, and without it the Data Selector opens on its first page. Its \
                 pages choose a file, its worksheet or range or its delimiter, the columns, rows and key, and Finish sends one `data.import`",
    },
];

/// The data graphic items and dialogs.
pub(super) const DATA_GRAPHIC_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.dataGraphicItem",
        label: "Edit Item",
        menu: &["Data", "Data Graphics", "Configure"],
        shortcut: None,
        params: "name: text, the data graphic the item is in (data_graphic.list names them), needed unless close is true; index: whole number, optional, \
                 the item to edit, counting from 1, with the Data field list greyed. Without it the dialog is titled `New Item` and its OK adds an item; \
                 close: true to close the dialog without changing anything. OK sends one `data_graphic.item`, and Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.newDataGraphic",
        label: "Create New Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "close: true to close the `New Data Graphic` dialog, changing nothing, and without it the dialog opens with no item, Far Right and Middle as the default \
                 position and both display options clear. `New Item` opens Edit Item to add an item to its list. OK and Apply send one `command.batch` named `New Data \
                 Graphic`, making the data graphic. With shapes selected, they ask whether to give it to them in the same undo step. Cancel and Escape send nothing",
    },
    UiCommand {
        id: "window.editDataGraphic",
        label: "Edit Data Graphic",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "name: text, optional, the data graphic of the drawing to open on, as Edit... in the gallery's tile menu does. Only selected shapes then means the selected shapes \
                 that have it; close: true to close the Edit Data Graphic dialog without changing anything, and without it the dialog opens. It opens on the data graphic of the \
                 first shape selected that has one, and is refused when no shape selected has one. OK and Apply send one `data_graphic.edit` with the whole list of items, the \
                 default position and the two display options. With Only selected shapes chosen, that is for the shapes selected when it opened. Cancel and Escape send nothing",
    },
];

/// Shape data, data graphics, linking and refresh.
pub(super) const SHAPE_DATA_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.defineShapeData",
        label: "Define Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "set: text, optional, the name of a shape data set, to open the dialog on the set's fields and not a shape's. OK then sends one `shapedata.set_define`, \
                 and the Define... button of the Shape Data Sets window runs it so; close: true to close the Define Shape Data dialog without sending anything, and \
                 without it the dialog opens. It opens on the fields of the shape selected, hidden ones too, or of several selected on the one whose rows the Shape Data window lists, else the first. OK sends one `shapedata.define` with the whole list, \
                 and Cancel nothing. The shape's right-click menu (Data, Define Shape Data) and the Shape Data window's own menu open it",
    },
    UiCommand {
        id: "window.dataField",
        label: "Choose Data Field",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "field: text, optional, the label of a data field of the page on view: it is highlighted in Data Graphic Fields, and the Data Graphics gallery, Position and Configure act on it. \
                 Without it no field is highlighted",
    },
    UiCommand {
        id: "window.dataGraphicPosition",
        label: "Position",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "horizontal: text, optional, far_left, left_edge, left, center, right, right_edge or far_right; \
                 vertical: text, optional, above, top_edge, top, middle, bottom, bottom_edge or below. \
                 Moves the data graphic items of the field highlighted in Data Graphic Fields, on the shapes selected, to the place or the pair of places given (the presets of the Position menu give both). \
                 Greyed with no shape selected, where `data_graphic.position` without `ids` still moves every shape of the page that shows the field",
    },
    UiCommand { id: "window.dataGraphicConfigure", label: "Configure", menu: &["Data", "Data Graphics"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.renameDataGraphic",
        label: "Rename Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the dialog without renaming anything. Opens the Rename Data Graphic dialog, as Rename... in the gallery's tile menu does: its Name box holds the name, OK sends one \
                 `data_graphic.rename` and Cancel nothing",
    },
    UiCommand {
        id: "window.deleteDataGraphic",
        label: "Delete Data Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete a data graphic that shapes use, as Delete in the gallery's tile menu does. Yes sends one \
                 `data_graphic.delete` and No nothing. A data graphic no shape uses is deleted at once",
    },
    UiCommand {
        id: "window.dataGraphicSelect",
        label: "Select Shapes that use this Graphic",
        menu: &["Data", "Data Graphics"],
        shortcut: None,
        params: "name: text, the data graphic of the drawing. It selects the shapes of the page on view that have it, and is refused where none has",
    },
    UiCommand {
        id: "window.addShapeDataSet",
        label: "Add Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "close: true to close the Add Shape Data Set dialog without sending anything, and without it the dialog opens (OK sends one `shapedata.set_add`, and Cancel nothing). The Add... button of the \
                 Shape Data Sets window opens it",
    },
    UiCommand {
        id: "window.deleteShapeDataSet",
        label: "Delete Shape Data Set",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "name: text, the set to ask about, not needed with close; \
                 close: true to close the question without deleting anything. Asks Yes or No whether to delete the set, as the Delete button of the Shape Data Sets window does (Yes sends one \
                 `shapedata.set_delete`, No nothing)",
    },
    UiCommand {
        id: "window.askShapeData",
        label: "Ask for Shape Data",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "id: whole number, the shape (not needed with close); page: whole number, optional, the page's id (default: the page on view); close: true to close \
                 the card, sending nothing. It opens the card a drop asks: the shape's fields that have Ask on drop, each with an editor of its type. OK sends one \
                 `shapedata.set` of the values changed, and Cancel nothing. A shape with no field that asks opens nothing. The Shapes window runs it after each drop",
    },
    UiCommand {
        id: "window.linkData",
        label: "Link Data",
        menu: &["Data", "Advanced Data Linking"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first set); close: true to close \
                 the wizard, sending nothing, and without it the Automatic Link wizard opens. Its first page asks which shapes, all of the page's or the ones \
                 selected. Its second asks which Data Column equals which Shape Field and whether to Replace existing links. Finish sends one `data.autolink`",
    },
    UiCommand { id: "window.refreshAll", label: "Refresh All", menu: &["Data", "External Data"], shortcut: None, params: "none" },
    UiCommand {
        id: "window.refreshData",
        label: "Refresh Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it, which is selected in the list; close: true to close the \
                 box, which changes nothing, and without it the Refresh Data box opens. It lists each data set with when it was last refreshed and \
                 how its last refresh went. It has Refresh, Refresh All, Stop, Configure..., Show this dialog box on file open, Close and Help",
    },
    UiCommand {
        id: "window.configureRefresh",
        label: "Configure Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set as data.sets lists it (default: the tab in front, else the first data set); close: \
                 true to close the box without sending anything, and without it Configure Refresh opens. OK sends one `data.configure_refresh`. Change \
                 Data Source... first warns that replacing the source might break existing shape links, then opens the Data Selector on its file page",
    },
    UiCommand {
        id: "window.autolinkAfterRefresh",
        label: "Autolink After Refresh",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "on: true or false, optional, whether Autolink After Refresh is ticked, and without it the box is turned the other way. While it is ticked, the refreshes the window makes ask \
                 `data.refresh` to link the rows they add to shapes of the page on view. They link by the rules of the data set's last Link Data run, and the Automatic Link wizard opens when it has none",
    },
    UiCommand {
        id: "window.selectMatchingRow",
        label: "Select Matching Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of a data set; shape: whole number, optional, the shape in conflict; page: whole number, optional, the id of the \
                 shape's page. Left out, the shape selected in the Refresh Conflicts pane, else the first shape whose row cannot be told from another; close: true to \
                 close the box, and without it the box opens. It lists the rows the shape could be linked to, and OK sends one `data.resolve` with action row",
    },
    UiCommand {
        id: "window.linkRow",
        label: "Link to Selected Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, a data set's id as data.sets lists it (not needed with close); row: whole number, \
                 a row's id as data.rows lists it (not needed with close); shapes: array of 1 to 5000 whole numbers, \
                 optional. The shapes to link to the row (default: the shapes selected); page: whole number, \
                 optional, the id of the shapes' page (default: the page on view); replace: true or false, optional, \
                 as data.link takes it. Left out, a shape that holds another row of the set is asked about where the \
                 set's link replace rule is prompt, and otherwise nothing is asked. In the question, Replace links \
                 the shapes and Cancel changes nothing; close: true to close the question without linking",
    },
    UiCommand { id: "window.unlinkFromRow", label: "Unlink from Row", menu: &["Data", "External Data"], shortcut: None, params: "none" },
];

/// The External Data window.
pub(super) const EXTERNAL_DATA_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.externalData",
        label: "External Data Window",
        menu: &["Data", "Show/Hide"],
        shortcut: None,
        params: "shown: true to show the External Data window, false to close it, and without it and without dock the window is toggled; dock: text, optional, bottom (below the \
                 drawing, the default) or right (a pane of the right dock). It moves the window there, open or closed as it is, and a window that opens docks where it was put last",
    },
    UiCommand {
        id: "window.externalDataArrange",
        label: "Arrange External Data",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "column: text, optional, the identity of a column of the data set as data.sets lists it, to arrange the rows by it, and left out or null for Original Order, the data set's own order. \
                 Choosing the column the rows are arranged by turns them the other way, and arranging is not a step of Undo; \
                 set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedRow",
        label: "Show Linked Row",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "id: whole number, optional, a shape linked to a row of a data set (default: the one shape selected); page: whole \
                 number, optional, the id of the shape's page (default: the page on view); set: whole number, optional. The id of \
                 the data set whose row to go to (default: the first one in tab order that the shape is linked to). It shows the \
                 External Data window with the row's data set tab in front, and selects that row alone and scrolls it into view",
    },
    UiCommand {
        id: "window.columnSettings",
        label: "Column Settings...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Opens the Column Settings dialog of that data set, its first column highlighted; \
                 close: true to close the dialog without sending anything",
    },
    UiCommand {
        id: "window.externalDataSelect",
        label: "Select External Data Rows",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "rows: array of whole numbers, optional, the ids of rows of the data set as data.rows lists them, to \
                 select alone, and a missing row is refused. Unless the focus row is among them, the first one is the \
                 focus row. Give rows or all and not both. Selecting is no undo step; all: true, optional, selects every \
                 row of the data set; set: whole number, optional, the id of the data set (default: the tab in front)",
    },
    UiCommand {
        id: "window.showLinkedShapes",
        label: "Linked Shapes",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front); row: whole number, optional, the \
                 id of a row of it (default: the focus row of the tab); shape: whole number, optional. A shape the row is linked \
                 to, shown on its page, which comes to the front, and selected alone. Left out, every shape the row is linked to \
                 on the page on view is selected, which is More... of the row menu's Linked Shapes; page: whole number, optional. \
                 The id of the shape's page (default: the page that holds the link, and with no shape the page on view)",
    },
    UiCommand {
        id: "window.renameDataSet",
        label: "Rename Data Source",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). Shows the External Data window and opens an editor in the data set's tab, holding its name. \
                 Enter sends one data.set with rename, Escape keeps the old name, and an empty name and the name of another data set are refused; \
                 close: true to close the editor without sending anything",
    },
    UiCommand {
        id: "window.sourceProperties",
        label: "Source Properties...",
        menu: &["Data", "External Data"],
        shortcut: None,
        params: "set: whole number, optional, the id of the data set (default: the tab in front). It opens Source Properties, \
                 which says what kind of source the data set was read from, where it is, when it was last read, how many rows it \
                 holds and how many are linked. It also sets the data set's display name and its rule for linking a row to a \
                 shape that holds another of its rows (OK sends one undo step); close: true to close the dialog, sending nothing",
    },
];

impl DiacraftApp {
    /// Whether the data command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn data_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // Quick Import and the Data Selector end in `data.import`, which needs a drawing and nothing else.
            "window.quickImport" | "window.dataSelector" | "window.externalData"
            // Edit Item opens on a data graphic of the drawing, which the command names.
            | "window.dataGraphicItem" => self.drawing_verdict(),
            // The Shape Data dialog sends `shapedata.define` for one shape: the one selected, or one of several.
            "window.defineShapeData" => self.define_data_enabled(),
            "window.dataField" => self.command_enabled("data_graphic.field"),
            "window.dataGraphicPosition" => self.data_position_verdict(),
            "window.dataGraphicConfigure" => self.data_configure_verdict(),
            "window.dataGraphicSelect" => self.command_enabled("data_graphic.list"),
            "window.deleteDataGraphic" => self.command_enabled("data_graphic.delete"),
            "window.renameDataGraphic" => self.command_enabled("data_graphic.rename"),
            "window.newDataGraphic" | "window.editDataGraphic" => self.data_graphic_edit_verdict(id),
            "window.addShapeDataSet" => self.command_enabled("shapedata.set_add"),
            "window.deleteShapeDataSet" => self.delete_shape_data_set_verdict(),
            "window.askShapeData" => self.command_enabled("shapedata.set"),
            // Link Data needs a data set, Link to Selected Shapes shapes too, and Unlink from Row a linked shape selected (`features/data/link_wizard.rs`).
            "window.linkData" => self.link_data_enabled(),
            // Refresh All and Refresh Data need a data set, Configure Refresh too, Autolink After Refresh a drawing, and Select Matching Row the engine's `data.resolve` (`features/data/refresh.rs`).
            "window.refreshAll" | "window.refreshData" => self.refresh_enabled(),
            "window.configureRefresh" => self.configure_refresh_enabled(),
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_enabled(),
            "window.selectMatchingRow" => self.select_matching_row_enabled(),
            "window.linkRow" => self.link_row_enabled(),
            "window.unlinkFromRow" => self.unlink_row_enabled(),
            // Arrange by needs a data set with a tab in the External Data window, and Show Linked Row a shape linked to a row (`external_data/`).
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_verdict(id),
            _ => return None,
        })
    }

    /// Whether `window.deleteShapeDataSet` can run: the drawing has a shape data set.
    fn delete_shape_data_set_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("shapedata.set_delete")?;
        let any = self.session.document().is_some_and(|doc| !doc.shape_data_sets.sets.is_empty());
        // i18n: A data set is a table of data that shapes are linked to.
        if any { Ok(()) } else { Err("the drawing has no shape data sets".to_owned()) }
    }

    /// Runs the command `id` of the data sets: import, the External Data window, linking and refresh; `None` for an id of another area.
    pub(super) fn data_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.quickImport" | "window.dataSelector" => self.data_import_command(id, flag(id, p, "close")?.unwrap_or(false)),
            "window.linkData" => self.link_data_command(p)?,
            "window.refreshAll" => return self.refresh_all_command().map(Some),
            "window.refreshData" => self.refresh_data_command(p)?,
            "window.configureRefresh" => self.configure_refresh_command(p)?,
            "window.autolinkAfterRefresh" => self.autolink_after_refresh_command(p)?,
            "window.selectMatchingRow" => self.select_matching_row_command(p)?,
            "window.linkRow" => return self.link_row_command(p).map(Some),
            "window.unlinkFromRow" => return self.unlink_from_row().map(Some),
            "window.externalData" => self.external_data_command(flag(id, p, "shown")?, optional_text(id, p, "dock")?)?,
            "window.externalDataArrange"
            | "window.showLinkedRow"
            | "window.columnSettings"
            | "window.externalDataSelect"
            | "window.showLinkedShapes"
            | "window.renameDataSet"
            | "window.sourceProperties" => self.external_data_row_command(id, p)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the command `id` of data graphics and shape data; `None` for an id of another area.
    pub(super) fn data_graphic_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.dataGraphicItem" => self.data_graphic_item_command(p)?,
            "window.newDataGraphic" | "window.editDataGraphic" => {
                self.data_graphic_edit_command(id, flag(id, p, "close")?.unwrap_or(false), optional_text(id, p, "name")?)?
            }
            "window.defineShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_define_shape_data();
                } else if let Some(set) = optional_text(id, p, "set")? {
                    self.open_define_data_set(set)?;
                } else {
                    self.open_define_shape_data()?;
                }
            }
            "window.addShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_add_data_set();
                } else {
                    self.open_add_data_set();
                }
            }
            "window.deleteShapeDataSet" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_set();
                } else {
                    self.ask_delete_data_set(text(id, p, "name")?)?;
                }
            }
            "window.askShapeData" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_ask_data();
                } else {
                    let shape = number(id, p, "id")?
                        .filter(|n| *n >= 0.0 && n.fract() == 0.0 && *n <= f64::from(u32::MAX))
                        .ok_or_else(|| bad(id, "`id` must be a whole number, the shape"))?;
                    let page = match number(id, p, "page")? {
                        Some(n) if n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) => n as u32,
                        Some(_) => return Err(bad(id, "`page` must be a whole number, the id of a page")),
                        None => self.current_page().ok_or_else(|| bad(id, "no document open"))?,
                    };
                    self.ask_for_data(page, shape as u32);
                }
            }
            "window.dataField" => self.data_field_command(optional_text(id, p, "field")?)?,
            "window.dataGraphicPosition" => self.data_position_command(optional_text(id, p, "horizontal")?, optional_text(id, p, "vertical")?)?,
            "window.dataGraphicConfigure" => self.data_configure_command()?,
            "window.dataGraphicSelect" => self.data_graphic_select_command(text(id, p, "name")?)?,
            "window.renameDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_rename_data_graphic();
                } else {
                    self.open_rename_data_graphic(text(id, p, "name")?)?;
                }
            }
            "window.deleteDataGraphic" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_delete_data_graphic();
                } else {
                    self.delete_data_graphic_command(text(id, p, "name")?)?;
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Whether `window.externalDataArrange`, `window.showLinkedRow`, `window.columnSettings`, `window.externalDataSelect`, `window.showLinkedShapes`, `window.renameDataSet` or
    /// `window.sourceProperties` can run.
    fn external_data_row_verdict(&self, id: &str) -> std::result::Result<(), String> {
        if id == "window.showLinkedRow" {
            self.linked_rows_of(None, None).map(drop)
        } else {
            // i18n: A data set is a table of data that shapes are linked to.
            self.external_data_front().map(|_| ()).ok_or_else(|| "the drawing holds no data set".to_owned())
        }
    }

    /// `window.externalDataArrange {column?, set?}`, `window.showLinkedRow {id?, page?, set?}`, `window.columnSettings {set?, close?}`, `window.externalDataSelect {set?, rows?, all?}`,
    /// `window.showLinkedShapes {set?, row?, shape?, page?}`, `window.renameDataSet {set?, close?}` and `window.sourceProperties {set?, close?}`.
    fn external_data_row_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        match id {
            "window.showLinkedRow" => {
                self.show_linked_row(optional_whole(id, p, "id")?, optional_whole(id, p, "page")?, optional_whole(id, p, "set")?)
            }
            "window.externalDataSelect" => {
                self.external_data_select(optional_whole(id, p, "set")?, optional_wholes(id, p, "rows", MAX_SELECTED_ROWS)?, flag(id, p, "all")?)
            }
            "window.showLinkedShapes" => self.show_linked_shapes(
                optional_whole(id, p, "set")?,
                optional_whole(id, p, "row")?,
                optional_whole(id, p, "shape")?,
                optional_whole(id, p, "page")?,
            ),
            "window.renameDataSet" if flag(id, p, "close")? == Some(true) => {
                self.close_rename();
                Ok(())
            }
            "window.renameDataSet" => self.open_rename(optional_whole(id, p, "set")?),
            "window.sourceProperties" if flag(id, p, "close")? == Some(true) => {
                self.close_source_properties();
                Ok(())
            }
            "window.sourceProperties" => self.open_source_properties(optional_whole(id, p, "set")?),
            "window.columnSettings" if flag(id, p, "close")? == Some(true) => {
                self.close_column_settings();
                Ok(())
            }
            "window.columnSettings" => self.open_column_settings(optional_whole(id, p, "set")?),
            _ => self.external_data_arrange(optional_whole(id, p, "set")?, optional_text(id, p, "column")?),
        }
    }
}
