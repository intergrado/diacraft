//! The window commands of the Insert tab: pictures, callouts, links, fields and symbols.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, bad, flag, optional_text, optional_whole, text};
use crate::app::DiacraftApp;

/// Editing a shape's text.
pub(super) const EDIT_TEXT_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.editText",
    label: "Edit Text",
    menu: &["Home", "Tools"],
    shortcut: None,
    params: "id: whole number, optional, a shape of the page on view, which is selected (default: the one shape selected). It opens the shape's \
                 text for editing in the drawing, as F2 and a double click do: all its characters selected, the edit ended by Escape, Ctrl+Enter or a \
                 click away. One `shape.set_text` is sent when the text changed, and a group whose IsTextEditTarget is FALSE opens the member on top \
                 of it. It is refused in words with nothing or several shapes selected and no id, for a guide, and for locked text (LockTextEdit)",
}];

/// The Insert tab.
pub(super) const INSERT_ROWS: &[UiCommand] = &[
    // The Insert tab.
    UiCommand {
        id: "window.insertPicture",
        label: "Pictures",
        menu: &["Insert", "Illustrations"],
        shortcut: None,
        params: "path: text, optional, the picture file (PNG, JPEG, GIF, BMP, TIFF, EMF, WMF, EMZ, WMZ, SVG or SVGZ). `insert.picture` puts it on the page on view, \
                 with no dialog, its middle in the middle of what the window shows and held to the page, and it becomes the selection. Without it a person's click shows the desktop's file chooser, and the file chosen is inserted the same way. A program's call without it is refused in words",
    },
    UiCommand {
        id: "window.dropFiles",
        label: "Drop Files",
        menu: &["File"],
        shortcut: None,
        params: "paths: array of text, the files dropped, at most 8 taken, each read under the automation roots as file.open reads it; x: number, optional, the window point of the drop \
                 from the left in logical pixels, with y. By the browser's rule, a picture's middle goes under that point, held to the page; y: number, optional, from the top. With no \
                 point, as the desktop's drop: the middle of the part of the page the window shows. A drawing among them opens (with no dialog) and a picture (PNG, JPEG, GIF, BMP, TIFF, \
                 EMF, WMF, EMZ, WMZ, SVG or SVGZ) is placed on the page in view with an undo step of its own. It answers {placed: [{path, page, id}], opened: [path], refused: [{path, says}]}",
    },
    UiCommand {
        id: "window.callout",
        label: "Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "style: text, optional, the id of a tile of callout.styles (default: the first). It adds a callout of that style for each shape selected on the page on view, \
                 tied to it. With no shape selected, it adds one tied to nothing at the middle of the drawing area (`callout.insert`). The callouts made become the selection",
    },
    UiCommand {
        id: "window.calloutFields",
        label: "Configure Callout",
        menu: &["Insert", "Diagram Parts"],
        shortcut: None,
        params: "id: whole number, optional, a data callout of the page on view (default: the one shape selected). It opens the Configure Callout \
                 dialog, which lists the Shape Data of the shape the callout is tied to with a box each. OK sends one `callout.fields`, Cancel and \
                 Escape change nothing. When the callout is tied to no shape, it says why there is nothing to ask; close: true to close the dialog",
    },
    UiCommand {
        id: "window.hyperlinks",
        label: "Link",
        menu: &["Insert", "Links"],
        shortcut: Some("Cmd+K"),
        params: "close: true to close the Hyperlinks dialog, sending nothing, and without it the dialog opens for the shapes selected. For one shape it opens on its hyperlinks, and \
                 OK sends one `hyperlink.set` with the list. With nothing selected it opens on the links of the page on view itself, when it has any, and works the same. For several it opens on one empty row, and OK sends one `hyperlink.add`. That adds the rows to every shape and keeps \
                 the links each has, passing over a shape on a locked layer with a notice. Cancel sends nothing. A program gives links to shapes with `hyperlink.add` and no dialog",
    },
    UiCommand {
        id: "window.screenTip",
        label: "ScreenTip",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true closes the ScreenTip dialog without changing a shape. Otherwise opens it for the one shape selected. OK sends shape.set_screen_tip. A program can set that cell without a dialog.",
    },
    UiCommand {
        id: "window.followLink",
        label: "Follow Hyperlink",
        menu: &["Insert", "Links"],
        shortcut: None,
        params: "id: whole number, optional, the shape whose link is followed (default: the page on view itself, for a link of its own); link: text, optional, the name of one of its links (default: as `hyperlink.follow` picks one). \
                 `hyperlink.follow` says where it goes, and a link of this drawing shows its page (and selects its shape). A web, FTP or mail address is answered with \
                 opened false and a note and is not opened, because only a person's click opens one. A program started with --automation-open-links has it opened under \
                 the same rules and is answered opened true",
    },
    UiCommand {
        id: "window.field",
        label: "Field",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "close: true to close the Field dialog without sending anything, and without it the dialog opens. It opens for the open text box, the \
                 field going where the caret is, or for the one shape selected, the field going at the end of its text. OK sends one `text.insert_field`",
    },
    UiCommand {
        id: "window.symbols",
        label: "More Symbols",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "tab: symbols or special, the tab to show (without it font, subset and code show Symbols); font: the family of the face to show, one of the Font list; subset: a set (Common, \
                 Currency, Arrows, Math, Greek, Shapes) or a Unicode block by its name; code: a character code, hexadecimal with or without U+; insert: true to insert the character \
                 chosen on the tab on view, as Insert does; close: true to close the Symbol dialog without inserting. Without close the dialog opens, if it is not open, for the text box that \
                 is open or the one shape selected, and the rest is done in it in this order (Insert sends `text.insert`, in place of the characters selected in the box)",
    },
    UiCommand {
        id: "window.symbol",
        label: "Symbol",
        menu: &["Insert", "Text"],
        shortcut: None,
        params: "text: text, the characters to put in, with no dialog, where the caret of the open text box is (over the characters selected in it) or at the end of the text of the one shape \
                 selected; font: text, optional, the face of the characters put in, as text.insert takes it",
    },
];

impl DiacraftApp {
    /// Whether the Insert command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn insert_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // A picture needs a document, Link the one shape selected, Field and Symbol a text box that is open or the one shape selected.
            "window.insertPicture" => self.command_enabled("insert.picture"),
            "window.callout" => self.callout_enabled(),
            "window.calloutFields" => self.command_enabled("callout.fields"),
            "window.hyperlinks" => self.links_enabled(),
            "window.screenTip" => self.screen_tip_enabled(),
            // Edit Text opens the text of the one shape selected, unless it is locked (`edit/typing/text.rs`).
            "window.editText" => self.edit_text_verdict(None).map(|_| ()),
            "window.followLink" => self.command_enabled("hyperlink.follow"),
            "window.field" => self.field_enabled(),
            "window.symbols" | "window.symbol" => self.symbol_enabled(),
            _ => return None,
        })
    }

    /// Runs the Insert command `id`; `None` for an id of another area.
    pub(super) fn insert_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.editText" => self.edit_text_command(optional_whole(id, p, "id")?)?,
            "window.dropFiles" => return self.command_drop_files(p).map(Some),
            "window.insertPicture" => {
                let path = match p.get("path") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(path)) => Some(path.as_str()),
                    Some(_) => return Err(bad(id, "`path` must be text")),
                };
                self.command_insert_picture(path)?;
            }
            "window.callout" => {
                let style = match p.get("style") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(style)) => Some(style.as_str()),
                    Some(_) => return Err(bad(id, "`style` must be text")),
                };
                self.insert_callout(style)?;
            }
            "window.calloutFields" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_callout_fields();
                } else {
                    self.callout_fields_command(p)?;
                }
            }
            "window.hyperlinks" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_links();
                } else {
                    self.open_links()?;
                }
            }
            "window.screenTip" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_screen_tip();
                } else {
                    self.open_screen_tip()?;
                }
            }
            "window.followLink" => {
                let shape = optional_whole(id, p, "id")?;
                let link = match p.get("link") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(link)) => Some(link.as_str()),
                    Some(_) => return Err(bad(id, "`link` must be text")),
                };
                return self.command_follow_link(shape, link).map(Some);
            }
            "window.field" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_field();
                } else {
                    self.open_field()?;
                }
            }
            "window.symbols" => self.command_symbols(p)?,
            "window.symbol" => {
                self.command_symbol(text(id, p, "text")?, optional_text(id, p, "font")?)?;
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
