//! The window commands of Format, Arrange, Clipboard and Operations, which act on shapes.

pub(super) mod arrange_rows;
pub(super) mod format_rows;
pub(super) mod operation_rows;

use diacraft_engine::doc::MAX_SHAPES_PER_PAGE;
use diacraft_engine::draw::Op;
use diacraft_engine::{Result, shown};
use serde_json::{Map, Value, json};

use super::{bad, flag, number, optional_text, optional_whole, text};
use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the Format, Arrange, Clipboard or Operations command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn format_arrange_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        if gives_a_look(id)
            && !(id == "format.painter" && self.painter_fits_the_box())
            && let Some(why) = self.table_look_refusal(id)
        {
            return Some(Err(why));
        }
        Some(match id {
            crate::features::operations::UPDATE_ALIGNMENT_BOX => self.alignment_box_verdict(),
            // Any page can be copied as a picture: it needs a drawing and nothing else, as the page is the argument.
            "window.copyPagePicture"
            // The Font, Paragraph and Shape Styles controls act on the selection, and with nothing selected on what the next shapes drawn take.
            | "format.shape"
            | "format.text"
            | "format.toggle"
            | "format.size"
            // The Colors dialog opens on a drawing; what its target sends says whether it can, at its opening (a selection for a shape's colours, a ground for Background Color).
            | "window.colorsDialog"
            // The drawing's dialogs.
            | "window.protectDocument" => self.drawing_verdict(),
            "window.defineStyles" => self.styles_verdict(),
            "window.themeColors" => self.theme_colours_enabled(),
            // Remove Theme waits for a shape selected that has a theme it can lose.
            "format.removeTheme" => self.remove_theme_verdict(),
            // They act on the selection.
            "draw.closeShape"
            | "format.gradient"
            | "format.shadow"
            | "format.reflection"
            | "format.glow"
            | "format.softEdges"
            | "format.bevel"
            | "format.rotation3d"
            | "format.allowThemes"
            | "format.options"
            | "format.rotateText"
            | "window.protection"
            | "window.behavior"
            | "arrange.rotate"
            | "arrange.flip" => self.selection_verdict(),
            "arrange.order" => self.order_verdict(),
            // The Text dialog formats the shapes selected, and the text of a new box that is open, which is no shape yet.
            "window.textDialog" if self.new_box_open() => Ok(()),
            "window.textDialog" => self.selection_verdict(),
            // Background Color paints the ground of the background design the page on view shows (provisional: `features/page_design.rs`).
            "format.backgroundColor" => self.background_ground().map(|_| ()),
            // Add Paper and Remove Paper send `page.design_background`, which needs a document.
            "format.paper" => self.command_enabled("page.design_background"),
            // Re-Layout Page, Auto Space and the commands with them work on a drawing with shapes ("Auto Space ... work on the selected
            // shapes, or on every shape when nothing is selected"), so they are quiet in an empty drawing. The Position menu opens there all the same, for Array Shapes and Move Shapes.
            "window.relayout"
            | "window.relayoutOptions"
            | "window.autoSpace"
            | "window.autoAlign"
            | "window.autoAlignAndSpace"
            | "arrange.moveOffPageBreaks"
            | "window.spacingOptions"
            | "arrange.avoidPageBreaks"
            | "arrange.rotate_diagram" => self.relayout_enabled(),
            // The layers' dialogs send `layer.*`, which need a document; Assign to Layer works on the shapes selected.
            "window.layerProperties" => self.command_enabled("layer.add"),
            "window.assignLayer" => self.assign_layer_verdict(),
            // Reverse Ends works on the connectors and lines among the shapes selected (`arrange.rs`).
            "arrange.reverseEnds" => self.reverse_ends_enabled(),
            "arrange.align" | "window.alignShapes" => self.align_verdict(),
            // Distribute works on three shapes or more (`features/distribute.rs`).
            "arrange.distribute" | "window.distributeShapes" => self.distribute_enabled(),
            // Change Shape works on the shapes selected, and the document may turn swapping off (`DocLockReplace`).
            "arrange.changeShape" => self.selection_verdict().and_then(|()| self.command_enabled("shape.change")),
            // Duplicate works on the shapes selected, and on guides selected.
            "clipboard.duplicate" if self.ui.edit.guides().is_empty() => self.selection_verdict(),
            "clipboard.duplicate" => self.drawing_verdict(),
            // The dialogs of Array Shapes and Move Shapes open with nothing selected too, and refuse their OK then.
            "arrange.array_shapes" | "arrange.move_shapes" => self.drawing_verdict(),
            "clipboard.copy" | "clipboard.copyDrawio" | "clipboard.copyExcalidraw" | "clipboard.copyPageExcalidraw" | "clipboard.copyMermaid" | "clipboard.copyPageMermaid"
            | "clipboard.cut" => self.copy_enabled(id),
            "window.pasteSpecial" => self.paste_special_enabled(),
            "window.pasteAsHyperlink" => self.paste_hyperlink_enabled(),
            "clipboard.paste" => self.paste_verdict(),
            "format.painter" => self.format_painter_enabled(),
            "format.quickStyle" => match self.quick_refusal() {
                Some(why) => Err(why),
                None if self.ui.edit.selection().is_empty() => Err("nothing is selected".to_owned()),
                None => Ok(()),
            },
            "arrange.group" => self.group_enabled(),
            "arrange.ungroup" => self.ungroup_verdict(),
            "arrange.convert_to_group" => self.convert_to_group_enabled(),
            "arrange.add_to_group" | "arrange.remove_from_group" => self.group_members_enabled(id),
            _ => return None,
        })
    }

    /// Whether `window.assignLayer` can run: the drawing takes `layer.assign` and a shape is selected.
    fn assign_layer_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("layer.assign")?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Whether `arrange.order` can run: a shape is selected, and another stands beside it to be put before or behind it.
    fn order_verdict(&self) -> std::result::Result<(), String> {
        self.selection_verdict()?;
        self.room_to_order()
    }

    /// Whether `arrange.align` can run, and the Align Shapes dialog open: two shapes or more are selected.
    pub(crate) fn align_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.selection().len() < 2 { Err("select two shapes or more: the others move to the first".to_owned()) } else { Ok(()) }
    }

    /// Whether `clipboard.paste` can run: a drawing with no open text box, and a clipboard that may hold something.
    fn paste_verdict(&self) -> std::result::Result<(), String> {
        self.drawing_verdict()?;
        if self.ui.edit.editing_text() {
            // i18n: A key is a key of the keyboard.
            Err("a text box is open: its text is pasted by its own key".to_owned())
        } else if !self.pastes_from_the_system() && self.session().clipboard().is_none_or(|clip| clip.is_empty()) {
            // Where the person's paste asks the system clipboard, what it holds is known only when it is asked.
            Err("the clipboard is empty".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether a shape selected is a group that `shape.ungroup` takes apart: any but a callout of the Insert tab, which is one shape to a person.
    fn selection_has_a_group_to_take_apart(&self) -> bool {
        if self.is_large_selection() {
            return true;
        }
        self.selection_has_group()
            && !self
                .ui
                .edit
                .selection_page()
                .zip(self.session().document())
                .is_some_and(|(page, doc)| diacraft_engine::draw::only_callouts(doc, page, self.selection()))
    }

    /// Whether `arrange.ungroup` can run: a selected shape is a group, or a picture that holds shapes.
    fn ungroup_verdict(&self) -> std::result::Result<(), String> {
        self.selection_verdict()?;
        if self.selection_has_a_group_to_take_apart() || self.selection_has_picture_of_shapes() {
            Ok(())
        } else {
            Err("no shape selected is a group or an SVG, EMF, WMF or StarView picture".to_owned())
        }
    }

    /// Whether a shape selected is a picture that `shape.ungroup` takes apart (an SVG, EMF, WMF or StarView picture).
    fn selection_has_picture_of_shapes(&self) -> bool {
        let Some(page) = self.ui.edit.selection_page() else { return false };
        self.session().document().is_some_and(|doc| diacraft_engine::draw::convert_group::ungroup_takes_a_picture(doc, page, self.selection()))
    }

    /// Whether the one shape selected is a bitmap inside a group.
    fn selection_is_a_bitmap_member(&self) -> bool {
        let ([only], Some(page)) = (self.ui.edit.selection(), self.ui.edit.selection_page()) else { return false };
        self.session().document().is_some_and(|doc| diacraft_engine::draw::convert_group::member_shows_a_bitmap(doc, page, *only))
    }

    /// Runs the Format command `id`; `None` for an id of another area.
    pub(super) fn format_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.colorsDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_colors_dialog();
                } else {
                    let target = match p.get("target") {
                        Some(Value::String(word)) => word.as_str(),
                        _ => {
                            return Err(bad(
                                id,
                                "`target` must be fill, line, color, stop_color, line_stop_color, fill_background, shadow_color, glow_colour, depth_colour, contour_colour, background_color, data_graphic_fill, data_graphic_text or a theme_ colour of New Theme Colors",
                            ));
                        }
                    };
                    self.open_colors_dialog(target)?;
                }
            }
            "window.themeColors" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_theme_colours();
                } else {
                    let set = optional_text(id, p, "edit")?;
                    self.open_theme_colours(set)?;
                }
            }
            "window.textDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_text_dialog();
                } else {
                    let name = text(id, p, "tab")?;
                    let tab = crate::dialogs::text::TextTab::from_name(name).ok_or_else(|| {
                        bad(id, format!("no tab `{}`; the tabs are: Font, Character, Paragraph, Text Block, Tabs, Bullets", shown(name, 32)))
                    })?;
                    self.open_text_dialog(tab)?;
                }
            }
            "format.rotateText" => self.rotate_text(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "format.shape" => self.format_shape(p)?,
            "format.gradient" => self.format_gradient(p)?,
            "format.shadow" => self.format_shadow(p)?,
            "format.reflection" | "format.glow" | "format.softEdges" | "format.bevel" | "format.rotation3d" => self.format_effect(id, p)?,
            "format.backgroundColor" => self.format_background_colour(p)?,
            "format.paper" => self.format_paper(flag(id, p, "on")?)?,
            "format.quickStyle" => self.format_quick_style(p)?,
            "format.allowThemes" => self.format_allow_themes(p)?,
            "format.removeTheme" => self.format_remove_theme()?,
            "format.options" => {
                let tab = match p.get("tab") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(tab)) => Some(tab.as_str()),
                    Some(_) => return Err(bad(id, "`tab` must be text")),
                };
                let section = match p.get("section") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(section)) => Some(section.as_str()),
                    Some(_) => return Err(bad(id, "`section` must be text")),
                };
                self.format_options_command(tab, section)?;
            }
            "format.painter" => {
                let to = match p.get("to") {
                    None | Some(Value::Null) => None,
                    Some(Value::Array(list)) => Some(
                        list.iter()
                            .take(MAX_SHAPES_PER_PAGE)
                            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(id, "`to` must hold whole numbers")))
                            .collect::<Result<Vec<u32>>>()?,
                    ),
                    Some(_) => return Err(bad(id, "`to` must be an array of whole numbers")),
                };
                self.format_painter_command(flag(id, p, "on")?, flag(id, p, "keep")?.unwrap_or(false), to)?;
            }
            "format.text" => self.format_text(p)?,
            "format.toggle" => self.format_toggle(text(id, p, "what")?)?,
            "format.size" => self.format_size_step(text(id, p, "step")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the Arrange command `id`, or a command of the layout and layer dialogs; `None` for an id of another area.
    pub(super) fn arrange_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.layerProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_layer_properties();
                } else {
                    self.open_layer_properties()?;
                }
            }
            "window.assignLayer" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_assign_layer();
                } else {
                    self.open_assign_layer()?;
                }
            }
            "window.protection" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_protection();
                } else {
                    self.open_protection()?;
                }
            }
            "window.protectDocument" | "window.defineStyles" => self.window_drawing_dialog(id, p)?,
            "window.behavior" => self.window_behavior(id, p)?,
            "window.relayout" => self.window_relayout(p)?,
            "window.relayoutOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_relayout_dialog();
                } else {
                    self.open_relayout_dialog()?;
                }
            }
            "window.autoSpace" | "window.autoAlign" | "window.autoAlignAndSpace" => self.window_space(id)?,
            "window.spacingOptions" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_spacing_dialog();
                } else {
                    self.open_spacing_dialog()?;
                }
            }
            "arrange.moveOffPageBreaks" => self.window_move_off_breaks()?,
            "arrange.avoidPageBreaks" => self.window_avoid_breaks(flag(id, p, "on")?)?,
            "arrange.rotate_diagram" => self.window_rotate_diagram(text(id, p, "how")?)?,
            "draw.closeShape" => self.close_selected_shapes()?,
            "window.copyPagePicture" => self.copy_page_picture(optional_whole(id, p, "page")?)?,
            "arrange.rotate" => self.arrange_rotate(number(id, p, "by")?.ok_or_else(|| bad(id, "missing `by`"))?)?,
            "arrange.flip" => self.arrange_flip(text(id, p, "axis")?)?,
            "arrange.reverseEnds" => self.arrange_reverse_ends()?,
            "arrange.order" => self.arrange_order(text(id, p, "to")?)?,
            "arrange.align" => self.arrange_align(text(id, p, "how")?)?,
            "window.alignShapes" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_align_shapes();
                } else {
                    self.open_align_shapes()?;
                }
            }
            "arrange.distribute" => self.arrange_distribute(text(id, p, "how")?, flag(id, p, "guides")?.unwrap_or(false))?,
            "arrange.array_shapes" | "arrange.move_shapes" => self.arrange_dialog(id, flag(id, p, "close")?.unwrap_or(false))?,
            "window.distributeShapes" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_distribute_dialog();
                } else {
                    self.open_distribute_dialog()?;
                }
            }
            "arrange.changeShape" => self.arrange_change_shape(text(id, p, "master")?, optional_text(id, p, "stencil")?)?,
            "arrange.group" => self.arrange_group(flag(id, p, "break_master")?.unwrap_or(false))?,
            "arrange.ungroup" => self.arrange_ungroup(flag(id, p, "break_master")?.unwrap_or(false))?,
            "arrange.convert_to_group" => self.arrange_convert_to_group(flag(id, p, "break_master")?.unwrap_or(false))?,
            "arrange.add_to_group" => self.arrange_add_to_group()?,
            "arrange.remove_from_group" => self.arrange_remove_from_group(flag(id, p, "break_master")?.unwrap_or(false))?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Opens or closes Protect Document or Define Styles, the dialogs of the drawing's row.
    fn window_drawing_dialog(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        match (id, flag(id, p, "close")?.unwrap_or(false)) {
            ("window.protectDocument", true) => self.close_protect_document(),
            ("window.protectDocument", false) => self.open_protect_document()?,
            (_, true) => self.close_define_styles(),
            (_, false) => self.open_define_styles(optional_whole(id, p, "style")?)?,
        }
        Ok(())
    }

    /// Runs the Operations command `id`; `None` for an id of another area.
    pub(super) fn operations_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "operations.union" => self.run_shape_op(Op::Union, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.combine" => self.run_shape_op(Op::Combine, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.fragment" => self.run_shape_op(Op::Fragment, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.intersect" => self.run_shape_op(Op::Intersect, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.subtract" => self.run_shape_op(Op::Subtract, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.join" => self.run_shape_op(Op::Join, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.trim" => self.run_shape_op(Op::Trim, flag(id, p, "drop_pictures")?.unwrap_or(false))?,
            "operations.updateAlignmentBox" => self.update_alignment_box()?,
            "operations.offset" => {
                let distance = number(id, p, "distance")?.ok_or_else(|| bad(id, "missing `distance`"))?;
                self.run_shape_op_with(Op::Offset, json!({ "distance": distance }), false)?;
            }
            "operations.fitCurve" => {
                let tolerance = number(id, p, "tolerance")?.ok_or_else(|| bad(id, "missing `tolerance`"))?;
                let mut args = json!({ "tolerance": tolerance });
                if let Some(flags) = p.get("flags").filter(|v| !v.is_null()) {
                    args["flags"] = flags.clone();
                }
                self.run_shape_op_with(Op::FitCurve, args, false)?;
            }
            "operations.offsetDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_offset_dialog();
                } else {
                    self.open_offset_dialog();
                }
            }
            "operations.fitCurveDialog" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_fit_curve_dialog();
                } else {
                    self.open_fit_curve_dialog();
                }
            }
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Runs the Clipboard command `id`; `None` for an id of another area.
    pub(super) fn clipboard_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "clipboard.copy" => self.clipboard_copy()?,
            "clipboard.copyDrawio" => self.clipboard_copy_drawio()?,
            "clipboard.copyExcalidraw" => self.clipboard_copy_excalidraw()?,
            "clipboard.copyPageExcalidraw" => self.clipboard_copy_page_excalidraw()?,
            "clipboard.copyMermaid" => self.clipboard_copy_mermaid()?,
            "clipboard.copyPageMermaid" => self.clipboard_copy_page_mermaid()?,
            "clipboard.cut" => self.clipboard_cut()?,
            "clipboard.paste" => self.clipboard_paste(number(id, p, "x")?, number(id, p, "y")?)?,
            "window.pasteSpecial" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_paste_special();
                } else {
                    let at = match (number(id, p, "x")?, number(id, p, "y")?) {
                        (Some(x), Some(y)) => Some((x, y)),
                        (None, None) => None,
                        _ => return Err(bad(id, "`x` and `y` go together: give both or neither")),
                    };
                    match optional_text(id, p, "format")? {
                        Some(word) => {
                            let format = crate::host::system_clipboard::PasteFormat::from_id(word).ok_or_else(|| {
                                bad(
                                    id,
                                    format!(
                                        "no format `{}`; the formats are: {}",
                                        shown(word, 32),
                                        crate::host::system_clipboard::paste_format_words()
                                    ),
                                )
                            })?;
                            self.paste_special_as(format, at)?;
                        }
                        None => self.open_paste_special(at)?,
                    }
                }
            }
            "window.pasteAsHyperlink" => self.paste_as_hyperlink()?,
            "clipboard.duplicate" => self.clipboard_duplicate(number(id, p, "dx")?, number(id, p, "dy")?)?,
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }

    /// Whether Group can run now (Group renders live for one rectangle, two rectangles and one member, and greyed for a whole group): a
    /// drawing is open and the shapes selected are in one list. One shape alone is grouped too, unless it is a group; a member alone is taken out of its
    /// group into a new one.
    fn group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            return Err("no document open".to_owned());
        }
        match self.ui.edit.selection() {
            [] => Err("nothing is selected".to_owned()),
            [only] => self.group_alone_refusal(*only).map_or(Ok(()), |why| Err(why.to_owned())),
            _ if !self.selection_in_one_list() => Err("the shapes are in different groups: a group is made of shapes in one list".to_owned()),
            _ => Ok(()),
        }
    }

    /// Whether Convert to Group can run now (live for one rectangle, two rectangles and one member, and greyed for a whole group): a drawing
    /// is open and shapes are selected, and not a group alone. What the command does not convert it refuses in its words.
    fn convert_to_group_enabled(&self) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if let [only] = self.ui.edit.selection()
            && self.group_alone_refusal(*only).is_some()
        {
            Err("a group is not converted to a group: select an SVG, EMF, WMF or StarView picture or a plain shape".to_owned())
        } else if self.selection_is_a_bitmap_member() {
            Err("a bitmap holds no shapes: select an SVG, EMF, WMF or StarView picture or a plain shape".to_owned())
        } else {
            Ok(())
        }
    }

    /// Add to Group wants a group selected with the shapes to put in it (the first selected, when several groups are), and Remove from Group a member selected (a second click on a shape of a selected group).
    fn group_members_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.selection().is_empty() {
            Err("nothing is selected".to_owned())
        } else if self.is_large_selection() {
            // A selection of very many shapes is asked nothing for its buttons: the command says what it does not take.
            Ok(())
        } else if id == "arrange.add_to_group"
            && let Err(why) = self.selection_to_add_or_why()
        {
            Err(why.to_owned())
        } else if id == "arrange.remove_from_group" && self.selected_members().is_empty() {
            Err("no shape selected is a member of a group".to_owned())
        } else {
            Ok(())
        }
    }

    /// Whether Copy, Cut or a copy for another editor (`id`) can run now. **While a text box is open, Copy and Cut act on the characters selected in it** and wait for
    /// some, and the copies for other editors leave the box alone. With no box, Copy with nothing selected takes the page on view, when it has a shape,
    /// Cut, Copy as Excalidraw and Copy as Mermaid take only what is selected, Copy Page as Excalidraw asks only for a page that shows a shape, its own or a background's,
    /// and Copy Page as Mermaid for a page with a shape of its own.
    fn copy_enabled(&self, id: &str) -> std::result::Result<(), String> {
        if self.session().document().is_none() {
            Err("no document open".to_owned())
        } else if self.ui.edit.editing_text() {
            let for_other_programs = [
                "clipboard.copyDrawio",
                "clipboard.copyExcalidraw",
                "clipboard.copyPageExcalidraw",
                "clipboard.copyMermaid",
                "clipboard.copyPageMermaid",
            ];
            if for_other_programs.contains(&id) {
                // i18n: A key is a key of the keyboard.
                Err("a text box is open: its text is copied and cut by its own keys".to_owned())
            } else if self.text_selected_in_the_box() {
                Ok(())
            } else {
                Err("no text is selected in the open text box".to_owned())
            }
        } else if matches!(id, "clipboard.copyPageExcalidraw" | "clipboard.copyPageMermaid") {
            // A flowchart holds no shape of a background page.
            if self.page_has_shapes(id == "clipboard.copyPageExcalidraw") { Ok(()) } else { Err("the page has no shapes to copy".to_owned()) }
        } else if self.ui.edit.selection().is_empty()
            && !(matches!(id, "clipboard.copy" | "clipboard.cut") && !self.ui.edit.guides().is_empty())
            && (matches!(id, "clipboard.cut" | "clipboard.copyExcalidraw" | "clipboard.copyMermaid") || !self.page_has_shapes(false))
        {
            Err("nothing is selected".to_owned())
        } else {
            Ok(())
        }
    }

    /// `window.behavior`: opens the Behavior dialog on the selection, or closes it when `close` is true.
    fn window_behavior(&mut self, id: &str, p: &Map<String, Value>) -> Result<()> {
        if flag(id, p, "close")?.unwrap_or(false) {
            self.close_behavior();
            Ok(())
        } else {
            self.open_behavior()
        }
    }
}

/// Whether the command `id` gives the shapes selected a look, a behavior, a group or a shape of their own, which a table takes none of.
fn gives_a_look(id: &str) -> bool {
    matches!(
        id,
        "format.shape"
            | "format.gradient"
            | "format.shadow"
            | "format.reflection"
            | "format.glow"
            | "format.softEdges"
            | "format.bevel"
            | "format.rotation3d"
            | "format.allowThemes"
            | "format.painter"
            | "format.quickStyle"
            | "format.rotateText"
            | "arrange.changeShape"
            | "arrange.convert_to_group"
            | "arrange.add_to_group"
            | "window.behavior"
    )
}
