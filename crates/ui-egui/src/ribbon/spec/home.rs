//! The Home tab, and the menus of it and of the mini toolbar that are not styles.

use diacraft_engine::formatting::{Align, VAlign};
use diacraft_i18n::{n_, nc_};

use super::canvas_menus::{CONNECTION_POINT_ITEMS, CONNECTOR_TOOL_ITEMS};
use super::insert::{TEXT_BOX_HORIZONTAL, TEXT_BOX_VERTICAL};
use super::shape_styles::{EFFECT_ITEMS, FILL_ITEMS, LINE_ITEMS, STYLES_ITEMS};
use super::{Body, Ctl, Kind, Mark, NONE, PLUS, Press, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

const PASTE_ITEMS: &[Ctl] = &[
    c("Paste", i(Base::Clipboard)).k("P").g(n_!("Paste")).cmd("clipboard.paste"),
    // Paste Special... with the ellipsis the spec gives: the dialog of `paste_special.rs`.
    c("PasteSpecialDialog", i(Base::Clipboard)).k("S").l(n_!("Paste Special...")).cmd("window.pasteSpecial"),
    // Paste as Hyperlink, the label the spec gives: a link to the address the clipboard's text is, or to the drawing copied shapes came from.
    c("PasteAsHyperlink", i(Base::Link)).k("H").l(n_!("Paste as Hyperlink")).cmd("window.pasteAsHyperlink"),
    // The row reads Duplicate, as the spec has it; the id and the KeyTip are the control list's.
    c("PasteDuplicate", i(Base::Pages)).k("L").l(n_!("Duplicate")).cmd("clipboard.duplicate"),
];
/// The items of Change Case: the dialog's Case box, one at a time. **Their parameters are `text.format`'s.** The
/// captions are the four the spec gives; the Text dialog's Case box keeps its own words.
const CASE_ITEMS: &[Ctl] = &[
    // i18n: Change Case: the letters as they were typed.
    c("TextNormalCase", i(Base::CaseAa)).k("N").l(n_!("Normal")).cmd_with("format.text", r#"{"case":"normal"}"#).mark(Mark::Case("normal")),
    c("TextAllCaps", i(Base::CaseAa)).k("A").l(n_!("All Caps")).cmd_with("format.text", r#"{"case":"all_caps"}"#).mark(Mark::Case("all_caps")),
    c("TextInitialCaps", i(Base::CaseAa))
        .k("E")
        .l(n_!("Capitalize Each Word"))
        .cmd_with("format.text", r#"{"case":"initial_caps","label":"Capitalize Each Word"}"#)
        .mark(Mark::Case("initial_caps")),
    c("TextSmallCaps", i(Base::CaseAa))
        .k("S")
        .l(n_!("Small Caps"))
        .cmd_with("format.text", r#"{"case":"small_caps"}"#)
        .mark(Mark::Case("small_caps")),
];
/// The items of the Bullets menu: None and the seven marks of `Bullet`'s table. **The ids and the captions are ours**: the map names the button
/// and no style (the glyphs of the styles are not described).
const BULLET_ITEMS: &[Ctl] = &[
    c("BulletNone", i(Base::Bullets))
        // i18n: The first row of the Bullets menu: the paragraphs have no bullet.
        .g(nc_!("ribbon.bullet", "None"))
        .of("ribbon.bullet")
        .cmd_with("format.text", r#"{"bullet":0}"#)
        .mark(Mark::Bullet(0)),
    c("BulletRound", i(Base::Bullets)).g(n_!("Round Bullet")).cmd_with("format.text", r#"{"bullet":1}"#).mark(Mark::Bullet(1)),
    c("BulletCircle", i(Base::Bullets)).g(n_!("Circle")).cmd_with("format.text", r#"{"bullet":2}"#).mark(Mark::Bullet(2)),
    c("BulletSquare", i(Base::Bullets)).g(n_!("Square")).cmd_with("format.text", r#"{"bullet":3}"#).mark(Mark::Bullet(3)),
    c("BulletHollowSquare", i(Base::Bullets)).g(n_!("Hollow Square")).cmd_with("format.text", r#"{"bullet":4}"#).mark(Mark::Bullet(4)),
    c("BulletDiamond", i(Base::Bullets)).g(n_!("Diamond")).cmd_with("format.text", r#"{"bullet":5}"#).mark(Mark::Bullet(5)),
    // i18n: A bullet in the shape of an arrowhead.
    c("BulletArrow", i(Base::Bullets)).g(n_!("Arrow")).cmd_with("format.text", r#"{"bullet":6}"#).mark(Mark::Bullet(6)),
    c("BulletCheck", i(Base::Bullets)).g(n_!("Check Mark")).cmd_with("format.text", r#"{"bullet":7}"#).mark(Mark::Bullet(7)),
];
pub(super) const DRAWING_TOOLS: &[Ctl] = &[
    c("RectangleTool", i(Base::Rect)).k("R").l(n_!("Rectangle")).cmd("tool.rectangle"),
    c("EllipseTool", i(Base::Ellipse)).k("E").l(n_!("Ellipse")).cmd("tool.ellipse"),
    // i18n: The drawing tool that draws a straight line.
    c("LineTool", i(Base::Line)).k("L").l(nc_!("ribbon.tool", "Line")).of("ribbon.tool").cmd("tool.line"),
    c("FreeformTool", i(Base::Freeform)).k("F").l(n_!("Freeform")).cmd("tool.freeform"),
    c("ArcTool", i(Base::Arc)).k("A").l(n_!("Arc")).cmd("tool.arc"),
    c("PencilTool", i(Base::Pencil)).k("P").l(n_!("Pencil")).cmd("tool.pencil"),
];
/// The items of Rotate Shapes. **Their ids and captions are ours**: the map names the gallery and says nothing of what is in it. **Reverse Ends** is the last: the
/// reference application keeps the command off its ribbon, and older versions of it kept it in this menu, which the project follows (
/// "Reverse Ends"). It acts on the connectors and lines selected and is greyed for any other shape.
const ROTATE_ITEMS: &[Ctl] = &[
    c("ShapesRotateRight", i(Base::TurnRight)).k("R").g(n_!("Rotate Right 90\u{b0}")).cmd_with("arrange.rotate", r#"{"by":-90}"#),
    c("ShapesRotateLeft", i(Base::TurnLeft)).k("L").g(n_!("Rotate Left 90\u{b0}")).cmd_with("arrange.rotate", r#"{"by":90}"#),
    c("ShapesFlipVertical", i(Base::FlipV)).k("V").g(n_!("Flip Vertical")).cmd_with("arrange.flip", r#"{"axis":"vertical"}"#),
    c("ShapesFlipHorizontal", i(Base::FlipH)).k("H").g(n_!("Flip Horizontal")).cmd_with("arrange.flip", r#"{"axis":"horizontal"}"#),
    c("ShapesReverseEnds", i(Base::Swap)).k("E").g(n_!("Reverse Ends")).cmd("arrange.reverseEnds"),
];
/// The items of Rotate Diagram, which turn the places of the shapes that connectors join and leave each shape as it stands. The four captions are
/// the reference application's, in its order; the ids are ours.
const ROTATE_DIAGRAM_ITEMS: &[Ctl] = &[
    c("DiagramRotateRight", i(Base::TurnRight)).k("R").g(n_!("Rotate Right")).cmd_with("arrange.rotate_diagram", r#"{"how":"rotate_right"}"#),
    c("DiagramRotateLeft", i(Base::TurnLeft)).k("L").g(n_!("Rotate Left")).cmd_with("arrange.rotate_diagram", r#"{"how":"rotate_left"}"#),
    c("DiagramFlipVertical", i(Base::FlipV)).k("V").g(n_!("Flip Vertical")).cmd_with("arrange.rotate_diagram", r#"{"how":"flip_vertical"}"#),
    c("DiagramFlipHorizontal", i(Base::FlipH)).k("H").g(n_!("Flip Horizontal")).cmd_with("arrange.rotate_diagram", r#"{"how":"flip_horizontal"}"#),
];
/// The two commands that the add-ons of the reference application hold, **one table of entries for both places**: the end of Position and
/// View, Macros, Add-Ons, Extras. The captions, ids and KeyTips are ours.
const ARRAY_SHAPES_ITEM: Ctl = c("ArrayShapes", i(Base::Align)).k("R").g(n_!("Array Shapes...")).cmd("arrange.array_shapes");
const MOVE_SHAPES_ITEM: Ctl = c("MoveShapes", i(Base::Move)).k("S").g(n_!("Move Shapes...")).cmd("arrange.move_shapes");
const EXTRAS_ITEMS: &[Ctl] = &[ARRAY_SHAPES_ITEM, MOVE_SHAPES_ITEM];
/// The items of Add-Ons: macros and add-ons are not run here, so the menu holds only Extras. **`V` is the reference's key of its own extras submenu** (View, Add-Ons).
pub(super) const ADD_ONS_ITEMS: &[Ctl] = &[c("AddOnsExtras", i(Base::Gear)).k("V").g(n_!("Extras")).menu(EXTRAS_ITEMS)];
/// The items of Position: the space commands first, as the menu's pages list them, then the page breaks, then the rotations. The ids and captions of
/// Auto Space, Spacing Options and the two of the page breaks are ours, as the map lists none for them, and it gives Auto Align & Space an id and no caption.
const POSITION_ITEMS: &[Ctl] = &[
    c("AutoSpace", i(Base::Align)).g(n_!("Auto Space")).cmd("window.autoSpace"),
    c("AutoAlignAndSpace", i(Base::Align)).g(n_!("Auto Align & Space")).cmd("window.autoAlignAndSpace"),
    c("SpacingOptionsDialog", i(Base::Gear)).k("O").g(n_!("Spacing Options...")).cmd("window.spacingOptions"),
    // The ids of the first two are the reference's, though their ways are equal gaps across and down; the dialog's id is ours.
    c("DistributeCenter", i(Base::Align)).k("H").g(n_!("Distribute Horizontally")).cmd_with("arrange.distribute", r#"{"how":"space_across"}"#),
    c("DistributeMiddle", i(Base::Align)).k("V").g(n_!("Distribute Vertically")).cmd_with("arrange.distribute", r#"{"how":"space_down"}"#),
    c("DistributeShapesDialog", i(Base::Gear)).k("M").g(n_!("More Distribute Options...")).cmd("window.distributeShapes"),
    c("ShapesMoveOffPageBreaks", i(Base::Page)).k("P").g(n_!("Move off Page Breaks")).cmd("arrange.moveOffPageBreaks"),
    c("AvoidPageBreaks", i(Base::Page)).k("A").g(n_!("Avoid Page Breaks")).check().cmd("arrange.avoidPageBreaks"),
    c("ShapesRotateGallery", i(Base::Resize)).k("T").l(n_!("Rotate Shapes")).menu(ROTATE_ITEMS),
    c("RotateDiagram", i(Base::Resize)).k("D").l(n_!("Rotate Diagram")).menu(ROTATE_DIAGRAM_ITEMS),
    c("PositionExtrasLine", i(Base::Line)).separator(),
    ARRAY_SHAPES_ITEM,
    MOVE_SHAPES_ITEM,
];
/// Auto Align, which lines joined shapes up along their connectors.
const AUTO_ALIGN: Ctl = c("AutoAlign", i(Base::Align)).k("A").g(n_!("Auto Align")).cmd("window.autoAlign");
/// The items of Align: six moves to the shape selected first, and Auto Align, which works with nothing selected too,
/// so the menu opens in any drawing that has a shape. Ids and captions ours.
const ALIGN_ITEMS: &[Ctl] = &[
    c("AlignShapesLeft", i(Base::Align)).k("L").g(n_!("Align Left")).cmd_with("arrange.align", r#"{"how":"left"}"#),
    c("AlignShapesCenter", i(Base::AlignCenter)).k("C").g(n_!("Align Center")).cmd_with("arrange.align", r#"{"how":"center"}"#),
    c("AlignShapesRight", i(Base::AlignRight)).k("R").g(n_!("Align Right")).cmd_with("arrange.align", r#"{"how":"right"}"#),
    c("AlignShapesTop", i(Base::AlignTop)).k("T").g(n_!("Align Top")).cmd_with("arrange.align", r#"{"how":"top"}"#),
    c("AlignShapesMiddle", i(Base::AlignMiddle)).k("M").g(n_!("Align Middle")).cmd_with("arrange.align", r#"{"how":"middle"}"#),
    c("AlignShapesBottom", i(Base::AlignBottom)).k("B").g(n_!("Align Bottom")).cmd_with("arrange.align", r#"{"how":"bottom"}"#),
    AUTO_ALIGN,
];
/// The mini toolbar's Align lists the same rows with Auto Align first.
const MINI_ALIGN_ITEMS: &[Ctl] = &[AUTO_ALIGN, ALIGN_ITEMS[0], ALIGN_ITEMS[1], ALIGN_ITEMS[2], ALIGN_ITEMS[3], ALIGN_ITEMS[4], ALIGN_ITEMS[5]];
pub(super) const FRONT_ITEMS: &[Ctl] = &[
    c("ObjectBringForward", i(Base::Front)).g(n_!("Bring Forward")).cmd_with("arrange.order", r#"{"to":"forward"}"#),
    c("ObjectBringToFront", i(Base::Front)).l(n_!("Bring to Front")).cmd_with("arrange.order", r#"{"to":"front"}"#),
];
pub(super) const BACK_ITEMS: &[Ctl] = &[
    c("ObjectSendBackward", i(Base::Back)).g(n_!("Send Backward")).cmd_with("arrange.order", r#"{"to":"backward"}"#),
    c("ObjectSendToBack", i(Base::Back)).l(n_!("Send to Back")).cmd_with("arrange.order", r#"{"to":"back"}"#),
];
pub(super) const GROUP_ITEMS: &[Ctl] = &[
    c("ObjectsGroup", i(Base::Group)).k("G").l(n_!("Group")).cmd("arrange.group"),
    c("ObjectsUngroup", i(Base::Group).with(Badge::Cross)).k("U").l(n_!("Ungroup")).cmd("arrange.ungroup"),
    c("ObjectsAddToGroup", i(Base::Group).with(PLUS)).k("A").l(n_!("Add to Group")).cmd("arrange.add_to_group"),
    c("ObjectsRemoveFromGroup", i(Base::Group).with(Badge::Minus)).k("R").l(n_!("Remove from Group")).cmd("arrange.remove_from_group"),
    c("ObjectsConvertToGroup", i(Base::Group)).k("C").l(n_!("Convert to Group")).cmd("arrange.convert_to_group"),
];
const FIND_ITEMS: &[Ctl] = &[
    c("FindDialog", i(Base::Magnifier)).k("F").l(n_!("Find...")).cmd_with("window.find", r#"{"mode":"find"}"#),
    c("ReplaceDialog", i(Base::Magnifier)).k("R").l(n_!("Replace...")).cmd_with("window.find", r#"{"mode":"replace"}"#),
];
const LAYER_ITEMS: &[Ctl] = &[
    c("LayerDialog", i(Base::Layers)).k("A").l(n_!("Assign to Layer")).cmd("window.assignLayer"),
    c("LayerPropertiesDialog", i(Base::Layers)).k("L").l(n_!("Layer Properties")).cmd("window.layerProperties"),
];
const SELECT_ITEMS: &[Ctl] = &[
    c("SelectAll", i(Base::Select)).k("A").l(n_!("Select All")).cmd("edit.selectAll"),
    c("SelectByTypeDialog", i(Base::Select)).k("T").l(n_!("Select by Type")).cmd("window.selectByType"),
    c("AreaSelect", i(Base::Select)).k("S").l(n_!("Area Select")).cmd("tool.area_select"),
    c("LassoSelect", i(Base::Select)).k("L").l(n_!("Lasso Select")).cmd("tool.lasso_select"),
];

/// The buttons that align the text of a shape: the Paragraph group's.
const TEXT_ALIGN_TOP: Ctl =
    c("TextAlignTop", i(Base::TextTop)).k("AT").l(n_!("Align Top")).cmd_with("format.text", r#"{"valign":"top"}"#).press(Press::Top);
const TEXT_ALIGN_MIDDLE: Ctl =
    c("TextAlignMiddle", i(Base::TextMiddle)).k("AM").l(n_!("Align Middle")).cmd_with("format.text", r#"{"valign":"middle"}"#).press(Press::Middle);
const TEXT_ALIGN_BOTTOM: Ctl =
    c("TextAlignBottom", i(Base::TextBottom)).k("AB").l(n_!("Align Bottom")).cmd_with("format.text", r#"{"valign":"bottom"}"#).press(Press::Bottom);
const ALIGN_LEFT: Ctl =
    c("AlignLeft", i(Base::TextLeft)).k("AL").l(n_!("Align Left")).cmd_with("format.text", r#"{"align":"left"}"#).press(Press::Left);
const ALIGN_CENTER: Ctl =
    // i18n: The command that centres the paragraphs of a text.
    c("AlignCenter", i(Base::TextCenter)).k("AC").l(n_!("Center")).cmd_with("format.text", r#"{"align":"center"}"#).press(Press::Center);
const ALIGN_RIGHT: Ctl =
    c("AlignRight", i(Base::TextRight)).k("AR").l(n_!("Align Right")).cmd_with("format.text", r#"{"align":"right"}"#).press(Press::Right);
const ALIGN_JUSTIFY: Ctl =
    c("AlignJustify", i(Base::TextJustify)).k("AJ").l(n_!("Justify")).cmd_with("format.text", r#"{"align":"justify"}"#).press(Press::Justify);

/// The nine places of the mini toolbar's Align Text menu: each sets how the words stand up and down and across in one command.
const MINI_ALIGN_TEXT_ITEMS: &[Ctl] = &[
    c("MiniAlignTopLeft", i(Base::TextLeft))
        .g(n_!("Align Top Left"))
        .cmd_with("format.text", r#"{"valign":"top","align":"left"}"#)
        .press(Press::Place(VAlign::Top, Align::Left)),
    c("MiniAlignTopCenter", i(Base::TextCenter))
        .g(n_!("Align Top Center"))
        .cmd_with("format.text", r#"{"valign":"top","align":"center"}"#)
        .press(Press::Place(VAlign::Top, Align::Center)),
    c("MiniAlignTopRight", i(Base::TextRight))
        .g(n_!("Align Top Right"))
        .cmd_with("format.text", r#"{"valign":"top","align":"right"}"#)
        .press(Press::Place(VAlign::Top, Align::Right)),
    c("MiniAlignCenterLeft", i(Base::TextLeft))
        .g(n_!("Align Center Left"))
        .cmd_with("format.text", r#"{"valign":"middle","align":"left"}"#)
        .press(Press::Place(VAlign::Middle, Align::Left)),
    // i18n: The text is put in the middle of its shape, up and down and across. A row of a menu of nine places.
    c("MiniAlignCenter", i(Base::TextCenter))
        .g(nc_!("ribbon.text", "Align Center"))
        .of("ribbon.text")
        .cmd_with("format.text", r#"{"valign":"middle","align":"center"}"#)
        .press(Press::Place(VAlign::Middle, Align::Center)),
    c("MiniAlignCenterRight", i(Base::TextRight))
        .g(n_!("Align Center Right"))
        .cmd_with("format.text", r#"{"valign":"middle","align":"right"}"#)
        .press(Press::Place(VAlign::Middle, Align::Right)),
    c("MiniAlignBottomLeft", i(Base::TextLeft))
        .g(n_!("Align Bottom Left"))
        .cmd_with("format.text", r#"{"valign":"bottom","align":"left"}"#)
        .press(Press::Place(VAlign::Bottom, Align::Left)),
    c("MiniAlignBottomCenter", i(Base::TextCenter))
        .g(n_!("Align Bottom Center"))
        .cmd_with("format.text", r#"{"valign":"bottom","align":"center"}"#)
        .press(Press::Place(VAlign::Bottom, Align::Center)),
    c("MiniAlignBottomRight", i(Base::TextRight))
        .g(n_!("Align Bottom Right"))
        .cmd_with("format.text", r#"{"valign":"bottom","align":"right"}"#)
        .press(Press::Place(VAlign::Bottom, Align::Right)),
];

/// The mini toolbar's Drawing Tools lists the two text boxes and then the drawing tools of the ribbon's.
pub(crate) const MINI_DRAWING_TOOLS: &[Ctl] = &[
    TEXT_BOX_HORIZONTAL,
    TEXT_BOX_VERTICAL,
    DRAWING_TOOLS[0],
    DRAWING_TOOLS[1],
    DRAWING_TOOLS[2],
    DRAWING_TOOLS[3],
    DRAWING_TOOLS[4],
    DRAWING_TOOLS[5],
];

// The colour controls and Effects, on the Home tab and, under the mini toolbar's Styles, as rows of its menu.
const FILL_CONTROL: Ctl = c("FillColorGallery", i(Base::Bucket))
    .k("I")
    .l(n_!("Fill"))
    .menu(FILL_ITEMS)
    .cmd("format.shape")
    .palette("fill", Some(n_!("No Fill")))
    .keyed_rows();
const LINE_CONTROL: Ctl = c("LineColorGallery", i(Base::PenLine))
    .k("L")
    // i18n: The menu beside Fill and Effects: the colour, the weight and the dashes of a shape's outline and of a line.
    .l(n_!("Line"))
    .menu(LINE_ITEMS)
    .cmd("format.shape")
    .palette("line", Some(n_!("No Line")))
    .keyed_rows();
const FONT_COLOUR_CONTROL: Ctl =
    c("FontColorGallery", i(Base::FontColor)).k("FC").l(n_!("Font Color")).split(NONE).cmd("format.text").palette("color", None).keyed_rows();
const EFFECTS_CONTROL: Ctl = c("ShapeEffectsMenu", i(Base::Shadow)).k("SE").l(n_!("Effects")).menu(EFFECT_ITEMS);

/// The rows after the gallery in the mini toolbar's Styles menu: Fill, Line, Font Color and Effects. Font Color is a menu here, not a split button: a colour picked in it
/// is not the text strip's.
pub(super) const MINI_STYLES_ITEMS: &[Ctl] = &[FILL_CONTROL, LINE_CONTROL, Ctl { kind: Kind::Menu, ..FONT_COLOUR_CONTROL }, EFFECTS_CONTROL];

// The controls of the mini toolbar of shapes that are not the ribbon's as they are (`mini_strip.rs`). **Their ids are ours.** The others are taken from the Home tab.

/// Align: the ribbon's menu, live whatever the selection.
pub(crate) const MINI_ALIGN: Ctl = c("MiniAlign", i(Base::Align)).l(n_!("Align")).menu(MINI_ALIGN_ITEMS);
/// Align Text: a menu of the text buttons.
pub(crate) const MINI_ALIGN_TEXT: Ctl = c("MiniAlignText", i(Base::TextMiddle)).l(n_!("Align Text")).menu(MINI_ALIGN_TEXT_ITEMS);
/// Bring Forward and Send Backward of the text strip: buttons of their own, so that the strip's greying of them is not the ribbon's.
pub(crate) const MINI_BRING_FORWARD: Ctl =
    c("MiniBringForward", i(Base::Front)).g(n_!("Bring Forward")).cmd_with("arrange.order", r#"{"to":"forward"}"#);
pub(crate) const MINI_SEND_BACKWARD: Ctl =
    c("MiniSendBackward", i(Base::Back)).g(n_!("Send Backward")).cmd_with("arrange.order", r#"{"to":"backward"}"#);

pub(super) static HOME: Tab = Tab {
    id: "TabHome",
    label: n_!("Home"),
    key: "H",
    groups: &[
        g(
            "GroupClipboard",
            n_!("Clipboard"),
            true,
            i(Base::Clipboard),
            &[
                Slot::Big(c("PasteMenu", i(Base::Clipboard)).k("V").l(n_!("Paste")).split(PASTE_ITEMS).cmd("clipboard.paste")),
                Slot::Stack(&[
                    c("Cut", i(Base::Scissors)).k("X").l(n_!("Cut")).cmd("clipboard.cut"),
                    c("Copy", i(Base::Pages)).k("C").l(n_!("Copy")).cmd("clipboard.copy"),
                    c("FormatPainter", i(Base::Brush)).k("FP").l(n_!("Format Painter")).cmd("format.painter"),
                ]),
            ],
        )
        .k("ZL"),
        g(
            "GroupFont",
            n_!("Font"),
            true,
            i(Base::TextA),
            &[Slot::Rows(&[
                &[
                    c("Font", i(Base::TextA)).k("FF").l(n_!("Font")).combo().cmd("format.text"),
                    c("FontSize", i(Base::TextA)).k("FS").l(n_!("Font Size")).combo().cmd("format.text"),
                    c("FontSizeIncrease", i(Base::FontUp)).k("FG").l(n_!("Increase Font Size")).cmd_with("format.size", r#"{"step":"up"}"#),
                    c("FontSizeDecrease", i(Base::FontDown)).k("FK").l(n_!("Decrease Font Size")).cmd_with("format.size", r#"{"step":"down"}"#),
                ],
                &[
                    c("Bold", i(Base::Bold)).k("1").l(n_!("Bold")).cmd_with("format.toggle", r#"{"what":"bold"}"#).press(Press::Bold),
                    c("Italic", i(Base::Italic)).k("2").l(n_!("Italic")).cmd_with("format.toggle", r#"{"what":"italic"}"#).press(Press::Italic),
                    c("Underline", i(Base::Underline))
                        .k("3")
                        .l(n_!("Underline"))
                        .cmd_with("format.toggle", r#"{"what":"underline"}"#)
                        .press(Press::Underline),
                    c("Strikethrough", i(Base::Strike))
                        .k("4")
                        .l(n_!("Strikethrough"))
                        .cmd_with("format.toggle", r#"{"what":"strike"}"#)
                        .press(Press::Strike),
                    c("ChangeCaseDialogClassic", i(Base::CaseAa)).k("5").g(n_!("Change Case")).menu(CASE_ITEMS),
                    FONT_COLOUR_CONTROL,
                ],
            ])],
        )
        .k("ZF")
        .launch(c("FontDialog", i(Base::TextA)).k("FN").g(n_!("Font")).cmd_with("window.textDialog", r#"{"tab":"Font"}"#)),
        g(
            "GroupParagraph",
            n_!("Paragraph"),
            true,
            i(Base::TextLeft),
            &[Slot::Rows(&[
                &[
                    TEXT_ALIGN_TOP,
                    TEXT_ALIGN_MIDDLE,
                    TEXT_ALIGN_BOTTOM,
                    c("Bullets", i(Base::Bullets))
                        .k("U")
                        .l(n_!("Bullets"))
                        .split(BULLET_ITEMS)
                        .cmd_with("format.toggle", r#"{"what":"bullets"}"#)
                        .press(Press::Bullets),
                    c("TextRotate90Degrees", i(Base::TextTurn)).k("R").l(n_!("Rotate Text")).cmd_with("format.rotateText", r#"{"by":90}"#),
                    c("TextDirectionLeftToRight", i(Base::ArrowRight))
                        .k("AD")
                        .g(n_!("Left-to-Right"))
                        .cmd_with("format.text", r#"{"direction":"ltr"}"#)
                        .press(Press::Ltr),
                    c("TextDirectionRightToLeft", i(Base::ArrowLeft))
                        .k("AK")
                        .g(n_!("Right-to-Left"))
                        .cmd_with("format.text", r#"{"direction":"rtl"}"#)
                        .press(Press::Rtl),
                ],
                &[
                    ALIGN_LEFT,
                    ALIGN_CENTER,
                    ALIGN_RIGHT,
                    ALIGN_JUSTIFY,
                    c("TextDirectionVertical", i(Base::TextTurn))
                        .k("AV")
                        .g(n_!("Vertical Text"))
                        .cmd_with("format.toggle", r#"{"what":"vertical"}"#)
                        .press(Press::Vertical),
                    c("IndentDecreaseWord", i(Base::IndentLess))
                        .k("AO")
                        .l(n_!("Decrease Indent"))
                        .cmd_with("format.text", r#"{"indent":"decrease"}"#),
                    c("IndentIncreaseWord", i(Base::IndentMore))
                        .k("AI")
                        .l(n_!("Increase Indent"))
                        .cmd_with("format.text", r#"{"indent":"increase"}"#),
                ],
            ])],
        )
        .k("ZP")
        .launch(c("ParagraphDialog", i(Base::TextLeft)).k("G").g(n_!("Paragraph")).cmd_with("window.textDialog", r#"{"tab":"Paragraph"}"#)),
        g(
            "GroupTools",
            n_!("Tools"),
            true,
            i(Base::Pointer),
            &[
                Slot::Stack(&[
                    c("PointerTool", i(Base::Pointer)).k("P").l(n_!("Pointer Tool")).cmd("tool.pointer"),
                    c("ConnectorTool", i(Base::Connector)).k("H").l(n_!("Connector")).split(CONNECTOR_TOOL_ITEMS).cmd("tool.connector"),
                    c("TextTool", i(Base::TextA)).k("T").l(n_!("Text")).cmd("tool.text"),
                ]),
                Slot::Stack(&[
                    c("DrawingToolsMenu", i(Base::Rect)).k("D").l(n_!("Drawing Tools")).split(DRAWING_TOOLS).cmd("tool.rectangle"),
                    c("ConnectionPointTool", i(Base::Dot)).k("K").l(n_!("Connection Point")).menu(CONNECTION_POINT_ITEMS),
                    c("TextBlockTool", i(Base::TextBlock)).k("B").l(n_!("Text Block")).cmd("tool.text_block"),
                ]),
            ],
        )
        .k("ZO"),
        g(
            "GroupShapeStyles",
            n_!("Shape Styles"),
            true,
            i(Base::Swatches),
            &[
                Slot::Big(
                    c("ShapeStylesGallery", i(Base::Swatches))
                        .k("SS")
                        .l(n_!("Quick Styles"))
                        .cmd("format.quickStyle")
                        .menu(STYLES_ITEMS)
                        .body(Body::QuickStyles),
                ),
                Slot::Stack(&[FILL_CONTROL, LINE_CONTROL, EFFECTS_CONTROL]),
            ],
        )
        .k("ZY")
        .launch(
            c("ObjectFormatDialog", i(Base::Swatches))
                .k("SP")
                .l(n_!("Format Object"))
                .cmd_with("window.pane", r#"{"pane":"format_shape","shown":true}"#),
        ),
        g(
            "GroupArrange",
            n_!("Arrange"),
            true,
            i(Base::Align),
            &[
                Slot::Big(c("AlignGallery", i(Base::Align)).k("AS").l(n_!("Align")).menu(ALIGN_ITEMS)),
                Slot::Big(c("PositionMenu", i(Base::Move)).k("O").l(n_!("Position")).menu(POSITION_ITEMS)),
                Slot::Stack(&[
                    c("ObjectBringToFrontMenu", i(Base::Front))
                        .k("AF")
                        .g(n_!("Bring to Front"))
                        .split(FRONT_ITEMS)
                        .cmd_with("arrange.order", r#"{"to":"front"}"#),
                    c("ObjectSendToBackMenu", i(Base::Back))
                        .k("AE")
                        .g(n_!("Send to Back"))
                        .split(BACK_ITEMS)
                        .cmd_with("arrange.order", r#"{"to":"back"}"#),
                    c("ObjectsGroupMenu", i(Base::Group)).k("AG").l(n_!("Group")).menu(GROUP_ITEMS),
                ]),
            ],
        )
        .k("ZA"),
        g(
            "GroupEditing",
            n_!("Editing"),
            true,
            i(Base::Magnifier),
            &[
                Slot::Big(c("ReplaceShape", i(Base::Swap)).k("N").l(n_!("Change Shape")).cmd("arrange.changeShape").menu(NONE).body(Body::Masters)),
                Slot::Stack(&[
                    c("FindMenu", i(Base::Magnifier)).k("FD").l(n_!("Find")).menu(FIND_ITEMS),
                    c("LayersMenu", i(Base::Layers)).k("M").l(n_!("Layers")).menu(LAYER_ITEMS),
                    c("SelectMenu", i(Base::Select)).k("E").l(n_!("Select")).menu(SELECT_ITEMS),
                ]),
            ],
        )
        .k("ZN"),
    ],
};
