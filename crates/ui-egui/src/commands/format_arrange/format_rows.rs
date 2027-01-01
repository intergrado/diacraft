//! The Format rows of the window's command table.

use crate::commands::UiCommand;

/// The Colors dialog.
pub(in crate::commands) const COLORS_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.colorsDialog",
    label: "More Colors",
    menu: &["Home", "Shape Styles", "Fill"],
    shortcut: None,
    params: "target: text, the colour to choose, as the palette's key names it: fill, line, color (the text), stop_color, line_stop_color, fill_background, shadow_color, glow_colour, \
                 depth_colour, contour_colour or background_color (the ground of the page's background design). It may be theme_accent1 to theme_accent6, theme_dark, theme_light or \
                 theme_background, a colour of the open `New Theme Colors` dialog. It may be data_graphic_fill or data_graphic_text, the fill or text colour of the Color assignments row \
                 last used in the open Edit Item dialog, or icon_left or icon_right, the color of a button of the open Edit Icon dialog. And without it the dialog is not opened; close: true to close the Colors dialog without changing anything. OK sends one \
                 `format.shape`, `format.text`, `format.gradient`, `format.shadow`, `format.glow`, `format.bevel` or `format.backgroundColor` with the colour as #rrggbb, a fixed colour \
                 that goes first in Recent Colors. For a colour of `New Theme Colors`, of Edit Item or of Edit Icon, OK only gives the colour to that dialog. Cancel and Escape change nothing",
}];

/// Theme colors.
pub(in crate::commands) const THEME_COLORS_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.themeColors",
    label: "Create New Theme Colors",
    menu: &["Design", "Variants", "Colors"],
    shortcut: None,
    params: "edit: text, optional, the name of a set of the drawing's custom theme colors to change in the Edit Theme Colors dialog. Without it the `New Theme Colors` \
                 dialog opens with a proposed name and the colours of the page on view, which must have a theme; close: true to close the dialog, changing nothing. Apply and OK \
                 make the set with `theme.colors_new` or change it with `theme.colors_edit`, and give it to the page on view if it has a theme. Cancel and Escape send nothing",
}];

/// Rotate Text.
pub(in crate::commands) const ROTATE_TEXT_ROWS: &[UiCommand] = &[UiCommand {
    id: "format.rotateText",
    label: "Rotate Text",
    menu: &["Home", "Paragraph"],
    shortcut: None,
    params: "by: number, degrees on the page, counterclockwise: the text block of every shape selected is turned by this much about its pin (90 is the Rotate Text button)",
}];

/// The Text dialog.
pub(in crate::commands) const TEXT_DIALOG_ROWS: &[UiCommand] = &[UiCommand {
    id: "window.textDialog",
    label: "Text",
    menu: &["Home", "Font"],
    shortcut: None,
    params: "tab: text, Font, Character, Paragraph, Text Block, Tabs or Bullets. The Text dialog opens on it for the shapes selected, or for the characters selected \
                 in the open text box. OK sends one `text.format` with what was changed, and Cancel nothing; close: true to close the dialog without sending anything",
}];

/// Formatting shapes and text.
pub(in crate::commands) const FORMAT_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "format.shape",
        label: "Format Selected Shapes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "fill: text, optional, the fill as a colour #RRGGBB or none. With nothing selected, every key sets what \
                 the next shapes drawn take, as document.next_format does, one undo step; line: text, optional, the line \
                 as a colour #RRGGBB or none; weight: number, optional. The thickness of the line in points on the paper; \
                 pattern: whole number, optional, the line pattern from 0 (no line) to 23; begin_arrow: whole number, \
                 optional. The line end at the start of the line from 0 to 45; end_arrow: whole number, optional, the \
                 line end at the end of the line from 0 to 45; begin_arrow_size: whole number, optional. How big the line \
                 end at the start is, from 0 (very small) to 6 (colossal), 2 being medium; end_arrow_size: whole number, \
                 optional. How big the line end at the end is, from 0 (very small) to 6 (colossal), 2 being medium; \
                 begin_marker: text, optional. One of DiaCraft's line ends at the start of the line by its id \
                 (shape.line_styles lists them), not with begin_arrow; end_marker: text, optional. One of DiaCraft's line \
                 ends at the end of the line by its id, not with end_arrow; dash_style: text, optional, one of DiaCraft's \
                 dash styles by its id, not with pattern; rounding: number, optional. The radius that rounds the corners \
                 in inches; fill_transparency: number, optional, how see-through the fill is, from 0 to 100 percent; \
                 line_transparency: number, optional. How see-through the line is, from 0 to 100 percent; fill_pattern: \
                 whole number, optional, the fill pattern from 1 (solid) to 24 (hatches and stipples); fill_background: \
                 text, optional. The colour between the marks of a pattern as #RRGGBB; fill_pattern_master: text, \
                 optional, the id of a fill pattern master of a built-in stencil, which the Pattern fill list offers \
                 while its stencil is open; line_pattern_master: text, optional. The id of a line pattern master of a \
                 built-in stencil, which the Dash type list offers while its stencil is open; begin_arrow_master: text, \
                 optional. The id of a line end master for the start of the line, with pattern_stencil; end_arrow_master: \
                 text, optional, the same for the end of the line; pattern_stencil: text, optional. Where these four masters \
                 are, document for the drawing's own patterns or the id of an open stencil file, and left out they are \
                 built-in masters; line_cap: text, optional, \
                 round, flat or square; compound: text, optional, single, double, thick_thin, thin_thick or triple; unit: \
                 object, optional. The codes of the units of length (IN, MM, PT) that weight and rounding are to show in, \
                 by their keys; label: text, optional. The name of the undo step (default: the name of the control the keys belong to, and the Format Shape pane gives its section's)",
    },
    UiCommand {
        id: "format.gradient",
        label: "Gradient Fill",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "target: text, optional, fill (the default) or line: which gradient is set; on: boolean, optional, \
                 false to turn the gradient off, and anything else given turns it on; kind: text, optional. It is \
                 linear, radial, rectangular or path, with origin; origin: text, optional. Where a radial or \
                 rectangular gradient starts: center, top_left, top_right, bottom_left or bottom_right, and for a \
                 radial one also top or bottom; direction: whole number, optional, from 0 to 13. The layout and its \
                 origin as FillGradientDir holds them; angle: number, optional. Degrees clockwise from the right as \
                 seen on the page, for a linear gradient; rotate_with_shape: boolean, optional. Whether a fill's \
                 gradient turns with the shape; stops: array, optional, from 2 to 10 objects {position: from 0 to 1, \
                 color: #RRGGBB, transparency: from 0 to 100 percent}. They replace the stops the shape has; stop: \
                 whole number, optional. The stop edited by stop_color, stop_position, stop_transparency or remove_stop \
                 (the one the Format Shape pane has selected when it is left out); stop_color: text, optional. The \
                 colour of that stop as #RRGGBB; line_stop_color: text, optional, the same for the line's gradient; \
                 stop_position: number, optional. Its place from 0 to 1; stop_transparency: number, optional. Its \
                 transparency from 0 to 100 percent; add_stop: boolean, optional, true to add a stop in the widest gap, \
                 in the colour between its neighbours; remove_stop: boolean, optional, true to take that stop away; label: \
                 text, optional. The name of the undo step (default Gradient, and the Format Shape pane gives its section's)",
    },
    UiCommand {
        id: "format.shadow",
        label: "Shadow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "on: boolean, optional, false to take the shadow away, and anything else given turns it on; preset: \
                 text, optional, none, bottom_right, bottom, bottom_left, right, center, left, top_right, top or \
                 top_left; color: text, optional. The colour of the shadow as #RRGGBB; shadow_color: text, optional, \
                 the same (what the palette of the Format Shape pane sends); transparency: number, optional, from 0 \
                 to 100 percent; size: number, optional. In percent of the shape, from 0 to 200; blur: number, \
                 optional, in points on the paper, from 0 to 100; angle: number, optional, degrees clockwise from the \
                 right as seen on the page; distance: number, optional. In points on the paper, from 0 to 1000",
    },
    UiCommand {
        id: "format.reflection",
        label: "Reflection",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the reflection away: shape.reflection of the shapes selected, \
                 whose other keys these are; transparency: number, optional, from 0 to 100 percent; size: number, \
                 optional. How much of the shape the copy shows, from 0 to 100 percent; blur: number, optional. In \
                 points on the paper, from 0 to 100; distance: number, optional, the gap below the shape in points on \
                 the paper, from 0 to 100",
    },
    UiCommand {
        id: "format.glow",
        label: "Glow",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the glow away: shape.glow of the shapes selected, whose other \
                 keys these are; colour: text, optional. The colour of the glow as #RRGGBB; glow_colour: text, \
                 optional, the same (what the palette of the Format Shape pane sends); size: number, optional. In \
                 points on the paper, from 0 (none) to 150; transparency: number, optional, from 0 to 100 percent",
    },
    UiCommand {
        id: "format.softEdges",
        label: "Soft Edges",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the soft edges away: shape.soft_edges of the shapes selected, whose other keys these are; \
                 size: number, optional, in points on the paper, from 0 (none) to 100",
    },
    UiCommand {
        id: "format.bevel",
        label: "Bevel",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "top: text, optional, none or a bevel's name: shape.bevel of the shapes selected, whose keys these \
                 are and which says what each takes; top_width: number, optional, in points; top_height: number, \
                 optional, in points; bottom: text, optional. As top, for the bottom bevel; bottom_width: number, \
                 optional, in points; bottom_height: number, optional, in points; depth_colour: text, optional. The \
                 colour of the sides as #RRGGBB; depth_size: number, optional, in points; contour_colour: text, \
                 optional, the colour of the outline as #RRGGBB; contour_size: number, optional, in points; material: \
                 text, optional. A material's name; lighting: text, optional, a lighting's name; lighting_angle: \
                 number, optional, in degrees; reset: boolean, optional, true to set 3-D Format back first",
    },
    UiCommand {
        id: "format.rotation3d",
        label: "3-D Rotation",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "preset: text, optional, none to take the 3-D rotation away: shape.rotation_3d of the shapes \
                 selected, whose other keys these are; x: number, optional, the turn about the vertical axis in \
                 degrees; y: number, optional. The turn about the horizontal axis in degrees; z: number, optional, \
                 the turn about the view axis in degrees; perspective: number, optional, the field of view in degrees \
                 from 0 to 120; keep_text_flat: boolean, optional. True to leave the text out of the turn; \
                 distance_from_ground: number, optional, in points; reset: boolean, optional, true to set 3-D \
                 Rotation back first",
    },
    UiCommand {
        id: "format.backgroundColor",
        label: "Background Color",
        menu: &["Design", "Backgrounds"],
        shortcut: None,
        params: "background_color: text, the colour of the ground of the background design the page on view shows. It is #RRGGBB, a colour \
                 of the theme of the page the design is drawn on as theme:accent1 (with a shade as theme:accent1:40), or default for the \
                 design's own ink. Design, Backgrounds, Background Color sends it as page.design_background_color for the page on view",
    },
    UiCommand {
        id: "format.paper",
        label: "Add Paper",
        menu: &["Design", "Hand-Drawn"],
        shortcut: None,
        params: "on: true or false, optional. True puts the Sketch Paper design behind the page on view as page.design_background does, and false \
                 takes it off. Without it the page turns the other way from how it is: the row that reads Add Paper or Remove Paper sends no parameter",
    },
    UiCommand {
        id: "format.quickStyle",
        label: "Quick Styles",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "row: whole number, optional, from 1 to 6. The row of the Theme Styles in the gallery, with column; \
                 column: whole number, optional, from 1 to 7. The column of the Theme Styles, with row; variant: \
                 whole number, optional, from 0 to 3: one of the four Variant Styles instead",
    },
    UiCommand {
        id: "format.allowThemes",
        label: "Allow Themes",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "allow: true or false, optional: shape.allow_themes of the shapes selected on the page on view. False clears Allow Themes (the shapes keep the \
                 theme they show and a later theme leaves them), and true ticks it again. Left out, the check item's press: the other way from how the box reads",
    },
    UiCommand { id: "format.removeTheme", label: "Remove Theme", menu: &["Home", "Shape Styles"], shortcut: None, params: "none" },
    UiCommand {
        id: "format.options",
        label: "Format Options",
        menu: &["Home", "Shape Styles"],
        shortcut: None,
        params: "tab: text, optional, Fill & Line (the default), Effects or Alt Text (Size & Properties opens it too). The Format Shape pane opens on it for the shapes selected (Fill Options, Line Options, More Lines and More Arrows are \
                 this); section: text, optional, a section to open and bring into view, the others staying as they are. It is Fill or Line of the Fill & Line tab (the tab is Fill & Line when none is named, and Fill Options and Line Options \
                 are this). Or it is Shadow, Reflection, Glow, Soft Edges, 3-D Format or 3-D Rotation of the Effects tab (the tab is Effects when none is named, and the options items of the six sub-menus of the Effects menu are this)",
    },
    UiCommand {
        id: "format.painter",
        label: "Format Painter",
        menu: &["Home", "Clipboard"],
        shortcut: Some("Cmd+Shift+P"),
        params: "on: true to pick up the formatting of the shape selected. With two shapes selected or more, the first is the one copied and the others are painted at once. False \
                 puts the painter down, and without it the painter is toggled; keep: true to keep the painter on after it paints, until Escape (a double click on the button); to: \
                 array of whole numbers, optional. The shapes of the page shown to paint with what the painter holds, as a click on each would (the painter must be on)",
    },
    UiCommand {
        id: "format.text",
        label: "Format Selected Text",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "font: text, optional, the name of the face. With nothing selected, every key sets what the next \
                 shapes drawn take, as document.next_format does, one undo step; size: number, optional, the size in \
                 points; bold: boolean, optional; italic: boolean, optional; underline: boolean, optional; \
                 double_underline: boolean, optional, two lines under the text, not true together with underline; strike: \
                 boolean, optional; double_strike: boolean, optional, two lines through the text, not true together with \
                 strike; color: text, optional. The colour of the text as #RRGGBB; align: text, optional, \
                 left, center, right, justify or distributed; valign: text, optional, top, middle or bottom; bullet: \
                 whole number, optional. 0 for no bullet and 1 to 7 for the marks of the table; indent: text, \
                 optional, increase or decrease. A quarter inch to the next multiple; case: text, optional, normal, \
                 all_caps, initial_caps or small_caps; direction: text, optional, ltr or rtl. The reading direction \
                 of the paragraphs; vertical: boolean, optional, true to run the text down the block and false \
                 across; position: text, optional, normal, superscript or subscript; language: text, optional. A \
                 language tag such as en-US, or x-none for no language; no_proofing: boolean, optional. True for Do \
                 not check spelling and false to clear it (of the shapes, not of the characters, so a selection is \
                 needed); transparency: number, optional, from 0 to 100 percent; scale: number, optional. The width \
                 of the characters from 1 to 600 percent; spacing: number, optional, the space between letters in \
                 points, from -1584 (condensed) to 1584 (expanded); ind_left: number, optional. The indent before the \
                 text in inches on the paper; ind_right: number, optional, the indent after the text in inches on the \
                 paper; ind_first: number, optional. The indent of the first line in inches on the paper, negative to \
                 hang; space_before: number, optional, the space before a paragraph in points; space_after: number, \
                 optional. The space after a paragraph in points; line_spacing: number, optional, the space between \
                 lines as a percentage of the size, not with line_height; line_height: number, optional. An exact \
                 space between lines in points; bullet_chars: text, optional, the characters of a custom bullet; \
                 bullet_size: number, optional. The size of the bullet as a percentage, not with bullet_points; \
                 bullet_points: number, optional, the size of the bullet in points; text_position: number, optional. \
                 Where the text after a bullet starts in inches on the paper; tabs: array, optional, the tab stops of \
                 the whole text as objects of position (inches) and alignment (left, center, right or decimal); \
                 tabs_add: array, optional. Not with tabs, stops each shape gains beside its own, as objects as tabs \
                 takes them; tabs_slots: object, optional, not with tabs or tabs_add, the dialog's change of its stop \
                 list. It holds from, the stops it opened with, and to, the stops at OK, each as tabs takes it. Each \
                 shape takes to's stop in each slot that changed and keeps its own in the others; default_tab: \
                 number, optional, the distance between the default tab stops in inches on the paper; margin_left: \
                 number, optional. The left margin of the text block in points; margin_right: number, optional, the \
                 right margin in points; margin_top: number, optional, the top margin in points; margin_bottom: \
                 number, optional, the bottom margin in points; unit: object, optional. The codes of the units of \
                 length (IN, MM, PT) that lengths given here are to show in, by their keys, such as margin_left; \
                 label: text, optional. The name of the undo step (the Text dialog's OK sends Character Properties)",
    },
    UiCommand {
        id: "format.toggle",
        label: "Bold, Italic, Underline, Strikethrough, Bullets, Vertical Text, Caps",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "what: text, bold, italic, underline, double_underline, strike, double_strike, subscript, superscript, bullets, vertical, all_caps or small_caps. It is turned off when every shape selected has it and on otherwise (bullets is the first bullet or none, and the two caps and the two positions are their case or position, or normal). With nothing selected, it is turned off when the next shape drawn has it and on otherwise, for the next shapes",
    },
    UiCommand {
        id: "format.size",
        label: "Increase or Decrease Font Size",
        menu: &["Home", "Font"],
        shortcut: None,
        params: "step: text, up or down: the next size of the list above or below the size of the shape selected first, or with nothing selected of the next shape drawn, for the next shapes",
    },
];
