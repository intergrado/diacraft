//! The keys of a style the reader reads, how each value is read, and the values no style sets (S-R5, S-R9).
//!
//! A key that is in [`Key`] is **retained** in a resolved style, typed: a number (S-R5), a flag, a colour (S-R17), a text, or a text that must be one of a few words. Any other key
//! name changes nothing and is counted by name (S-R6). The list is the keys of the mapping spec's M-STYLE-TABLE, with the few keys the model task needs to see (`glass`, `sketch`,
//! `comic` and `rough`, which it counts as dropped effects, and the three keys that name a stencil's icon, M-KEEP); each is read by the rules of its [`Ty`]. A measure of a few
//! shapes that draw.io draws itself is read on those alone ([`Key::shapes`]).
//!
//! **The built-in values of S-R9** are part of the type: a number or a flag that no style sets reads as its [`Ty`] says, so that no consumer decides a default of its own.

/// The longest text read as a number, in bytes: the read's one cap. A decimal number past it is far past any range of a style, and is a bad value.
pub use crate::limits::MAX_NUMBER_BYTES;

use std::fmt;

use crate::read::decode::trim_js;

/// Declares [`Key`]: its variants, their names in a style, and how each is read.
macro_rules! keys {
    ($( $(#[$doc:meta])* $variant:ident = $name:literal => $ty:expr ),* $(,)?) => {
        /// A key the reader reads. The order is the declaration's and has no meaning; `Ord` is for the sorted lists of a style.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Key { $( $(#[$doc])* $variant ),* }

        impl Key {
            /// Every key, in declaration order.
            pub const ALL: &'static [Key] = &[ $( Key::$variant ),* ];

            /// The key's name in a style string.
            pub fn name(self) -> &'static str {
                match self { $( Key::$variant => $name ),* }
            }

            /// How the key's value is read, and its built-in value.
            pub fn ty(self) -> Ty {
                match self { $( Key::$variant => $ty ),* }
            }

            /// The key a name in a style string is, if the reader reads it. Case counts (S-R1).
            pub fn from_name(name: &str) -> Option<Key> {
                match name { $( $name => Some(Key::$variant), )* _ => None }
            }
        }
    };
}

keys! {
    // ---- Flags the stylesheet and S-R9 leave off.
    /// `html`: the label is HTML (S-R24). Off unless set (S-R9).
    Html = "html" => Ty::Flag(false),
    /// `rounded`: rounded corners (S-R19), and rounded bends on a connector.
    Rounded = "rounded" => Ty::Flag(false),
    /// `dashed`: a dashed line (S-R18).
    Dashed = "dashed" => Ty::Flag(false),
    /// `shadow`: a drop shadow (S-R18).
    Shadow = "shadow" => Ty::Flag(false),
    /// `glass`: a gloss (S-R18). Lost: the shape is drawn plain; the model task counts it.
    Glass = "glass" => Ty::Flag(false),
    /// `sketch`: a hand-drawn look (S-R18). Lost, as `glass` is.
    Sketch = "sketch" => Ty::Flag(false),
    /// `comic`: a wobbly line (S-R18). Lost, as `glass` is.
    Comic = "comic" => Ty::Flag(false),
    /// `rough`: a rough line. Lost, as `glass` is.
    Rough = "rough" => Ty::Flag(false),
    /// `absoluteArcSize`: `arcSize` is a length, not a share (S-R19).
    AbsoluteArcSize = "absoluteArcSize" => Ty::Flag(false),
    /// `lineShape`: a stroke of the pen, a stencil filled with its line color (S-R33). A stencil alone reads it.
    LineShape = "lineShape" => Ty::Flag(false),
    /// `transparentBounds`: a container takes the box of its children, whatever size its own geometry holds (S-R33).
    TransparentBounds = "transparentBounds" => Ty::Flag(false),
    /// `container`: the shape holds other shapes (S-R33).
    Container = "container" => Ty::Flag(false),
    /// `curved`: a connector's route is a smooth curve (S-R28).
    Curved = "curved" => Ty::Flag(false),
    /// `noJump`: no connector jumps over this one (S-R70).
    NoJump = "noJump" => Ty::Flag(false),
    /// `orthogonal`: whether a connector's floating ends lie on the level or upright line from the bend next to them, in place of the line to the middle (S-R63).
    Orthogonal = "orthogonal" => Ty::Flag(false),
    /// `boundedLbl`: the label of a `cube` is laid out on its front, that of a `folder` in its body, that of a cylinder under its lid and that of a `document` above its wave (S-R42).
    BoundedLbl = "boundedLbl" => Ty::Flag(false),
    /// `double`: an `ext` has a second box inside it.
    Double = "double" => Ty::Flag(false),
    /// `labelInHeader`: with `boundedLbl`, the label of a `folder` is laid out in its tab (S-R42).
    LabelInHeader = "labelInHeader" => Ty::Flag(false),
    /// `lifelineMirror`: whether a `umlLifeline` has its head at its foot too (S-R41).
    LifelineMirror = "lifelineMirror" => Ty::Flag(false),
    /// `lifelineDashed`: the stem of a `umlLifeline` is dashed (S-R41). Lost: the stem has the line of its head; the model task counts it.
    LifelineDashed = "lifelineDashed" => Ty::Flag(true),
    /// `fixedSize`: `size` is in px, not a share (S-R11).
    FixedSize = "fixedSize" => Ty::Flag(false),
    /// `flipH`: the drawing is mirrored left to right (S-R20).
    FlipH = "flipH" => Ty::Flag(false),
    /// `flipV`: the drawing is mirrored top to bottom (S-R20).
    FlipV = "flipV" => Ty::Flag(false),
    /// `stencilFlipH`: a stencil's own left-to-right flip, beside `flipH` (S-R30).
    StencilFlipH = "stencilFlipH" => Ty::Flag(false),
    /// `stencilFlipV`: a stencil's own top-to-bottom flip, beside `flipV` (S-R30).
    StencilFlipV = "stencilFlipV" => Ty::Flag(false),
    /// `locked`: the cell may not be changed (S-R21, S-R34; M-PROTECT).
    Locked = "locked" => Ty::Flag(false),
    /// `noLabel`: the label is hidden (S-R22).
    NoLabel = "noLabel" => Ty::Flag(false),
    /// `inheritText`: a label cell takes its connector's text format.
    InheritText = "inheritText" => Ty::Flag(false),
    // ---- Flags that are on unless a style turns them off.
    /// `startFill`: the start mark is filled (S-R29).
    StartFill = "startFill" => Ty::Flag(true),
    /// `endFill`: the end mark is filled (S-R29).
    EndFill = "endFill" => Ty::Flag(true),
    /// `entryPerimeter`: the entry point is moved out to the perimeter (S-R30).
    EntryPerimeter = "entryPerimeter" => Ty::Flag(true),
    /// `exitPerimeter`: the exit point is moved out to the perimeter (S-R30).
    ExitPerimeter = "exitPerimeter" => Ty::Flag(true),
    /// `anchorPointDirection`: `direction` turns the shape's fixed points with its drawing (S-R30).
    AnchorPointDirection = "anchorPointDirection" => Ty::Flag(true),
    /// `legacyAnchorPoints`: a flip leaves a fixed point whose perimeter is on where it is; off, it mirrors that one too (S-R30).
    LegacyAnchorPoints = "legacyAnchorPoints" => Ty::Flag(true),
    /// `imageAspect`: a picture keeps its ratio (S-R35).
    ImageAspect = "imageAspect" => Ty::Flag(true),
    /// `horizontal`: the label runs along the shape; off turns it a quarter (S-R20).
    Horizontal = "horizontal" => Ty::Flag(true),
    /// `nl2Br`: each line feed of an HTML label breaks the line (S-R26).
    Nl2Br = "nl2Br" => Ty::Flag(true),
    /// `connectable`: connectors may be attached.
    Connectable = "connectable" => Ty::Flag(true),
    /// `movable` (S-R21, M-PROTECT).
    Movable = "movable" => Ty::Flag(true),
    /// `resizable` (S-R21, M-PROTECT).
    Resizable = "resizable" => Ty::Flag(true),
    /// `rotatable` (S-R21, M-PROTECT).
    Rotatable = "rotatable" => Ty::Flag(true),
    /// `deletable` (S-R21, M-PROTECT).
    Deletable = "deletable" => Ty::Flag(true),
    /// `editable` (S-R21, M-PROTECT).
    Editable = "editable" => Ty::Flag(true),
    /// `swimlaneLine`: the header has a line.
    SwimlaneLine = "swimlaneLine" => Ty::Flag(true),
    /// `swimlaneCorners`: a swimlane's corners may pass its header. Off unless set.
    SwimlaneCorners = "swimlaneCorners" => Ty::Flag(false),
    /// `rowLines`: a `table` draws the lines between its rows.
    RowLines = "rowLines" => Ty::Flag(true),
    /// `columnLines`: a `table` draws the lines between its columns.
    ColumnLines = "columnLines" => Ty::Flag(true),
    /// `left`: the left side of a `partialRectangle` is drawn.
    Left = "left" => Ty::Flag(true),
    /// `right`: the right side of a `partialRectangle` is drawn.
    Right = "right" => Ty::Flag(true),
    /// `top`: the top side of a `partialRectangle` is drawn.
    Top = "top" => Ty::Flag(true),
    /// `bottom`: the bottom side of a `partialRectangle` is drawn.
    Bottom = "bottom" => Ty::Flag(true),
    // ---- Words with no list.
    /// `aspect`: `fixed` keeps the shape's ratio when it is resized (S-R21), the model's `LockAspect`. Any other word says nothing.
    Aspect = "aspect" => Ty::Text,
    /// `fillStyle`: the marks a fill is drawn with, such as `hatch` (S-R69). Any other word is a solid fill.
    FillStyle = "fillStyle" => Ty::Text,
    /// `hachureGap`: the way from line to line of those marks in px, or `auto` (S-R69).
    HachureGap = "hachureGap" => Ty::Text,
    /// `hachureAngle`: the angle of their lines in degrees clockwise from level (S-R69).
    HachureAngle = "hachureAngle" => Ty::Text,
    /// `fillWeight`: the thickness of the marks in px, or `auto` (S-R69).
    FillWeight = "fillWeight" => Ty::Text,
    /// `line`: which way the line of a `lineEllipse` runs, upright for `vertical` and level for every other value. That shape alone reads it.
    Line = "line" => Ty::Text,
    // ---- Numbers.
    /// `fontSize` in px (S-R22). The built-in value is 11 (the vector V2 of the style spec; S-R7 gives the stylesheet's 12 and 11).
    FontSize = "fontSize" => Ty::Num(Some(11.0)),
    /// `fontStyle`: bold 1, italic 2, underline 4, strikethrough 8 (S-R22).
    FontStyle = "fontStyle" => Ty::Num(Some(0.0)),
    /// `strokeWidth` in px (S-R9).
    StrokeWidth = "strokeWidth" => Ty::Num(Some(1.0)),
    /// `jumpSize`: the size of a line jump in px (S-R70), which its chord is by the line's width.
    JumpSize = "jumpSize" => Ty::Num(Some(6.0)),
    /// `opacity`, 0 to 100 (S-R9).
    Opacity = "opacity" => Ty::Num(Some(100.0)),
    /// `fillOpacity`, 0 to 100 (S-R9).
    FillOpacity = "fillOpacity" => Ty::Num(Some(100.0)),
    /// `strokeOpacity`, 0 to 100 (S-R9).
    StrokeOpacity = "strokeOpacity" => Ty::Num(Some(100.0)),
    /// `textOpacity`, 0 to 100 (S-R9).
    TextOpacity = "textOpacity" => Ty::Num(Some(100.0)),
    /// `groupPadding`: how far the box of a container that takes its children's lies outside them, one to four lengths in px as CSS padding takes them (S-R33).
    GroupPadding = "groupPadding" => Ty::Text,
    /// `spacing` in px, added to each side (S-R9).
    Spacing = "spacing" => Ty::Num(Some(2.0)),
    /// `spacingTop` in px (S-R9).
    SpacingTop = "spacingTop" => Ty::Num(Some(0.0)),
    /// `spacingBottom` in px (S-R9).
    SpacingBottom = "spacingBottom" => Ty::Num(Some(0.0)),
    /// `spacingLeft` in px (S-R9).
    SpacingLeft = "spacingLeft" => Ty::Num(Some(0.0)),
    /// `spacingRight` in px (S-R9).
    SpacingRight = "spacingRight" => Ty::Num(Some(0.0)),
    /// `rotation` in degrees clockwise (S-R9, S-R20).
    Rotation = "rotation" => Ty::Num(Some(0.0)),
    /// `segment`: how long the stubs of an entity-relation connector are, and what the other edge styles that read it take for their own measure, in px (S-R65).
    Segment = "segment" => Ty::Num(None),
    /// `jettySize`: how far a route runs straight out of an end before it turns, in px, or `auto` for a measure by the end's arrow (S-R64).
    JettySize = "jettySize" => Ty::Text,
    /// `sourceJettySize`: the same at the source alone (S-R64).
    SourceJettySize = "sourceJettySize" => Ty::Text,
    /// `targetJettySize`: the same at the target alone (S-R64).
    TargetJettySize = "targetJettySize" => Ty::Text,
    /// `perimeterSpacing`: the px by which the box that an end meets is larger on every side, of a shape and of a connector (S-R63).
    PerimeterSpacing = "perimeterSpacing" => Ty::Num(Some(0.0)),
    /// `sourcePerimeterSpacing`: the same at the source alone (S-R63).
    SourcePerimeterSpacing = "sourcePerimeterSpacing" => Ty::Num(Some(0.0)),
    /// `targetPerimeterSpacing`: the same at the target alone (S-R63).
    TargetPerimeterSpacing = "targetPerimeterSpacing" => Ty::Num(Some(0.0)),
    /// `imageWidth` in px (S-R35).
    ImageWidth = "imageWidth" => Ty::Num(Some(42.0)),
    /// `imageHeight` in px (S-R35).
    ImageHeight = "imageHeight" => Ty::Num(Some(42.0)),
    /// `arcSize`: the corner (S-R19). No built-in value: it is 15 for a rectangle and 20 for any other outline.
    ArcSize = "arcSize" => Ty::Num(None),
    /// `size`: the shape's own measure (S-R11). No built-in value: it depends on the shape.
    Size = "size" => Ty::Num(None),
    /// `margin`: the inset of a `doubleEllipse`'s inner ellipse. No built-in value here: the outline gives it.
    Margin = "margin" => Ty::Num(None),
    /// `arrowWidth`: the shaft of a `singleArrow` or a `doubleArrow`, a share of its height (S-R41). No built-in value here: the outline gives it.
    ArrowWidth = "arrowWidth" => Ty::Num(None),
    /// `arrowSize`: the head of a `singleArrow` or each head of a `doubleArrow`, a share of its width (S-R41). No built-in value here: the outline gives it.
    ArrowSize = "arrowSize" => Ty::Num(None),
    /// `jettyWidth`: how wide the jetties of a `module` or a `component` are, in px (S-R41). No built-in value here: the outline gives it.
    JettyWidth = "jettyWidth" => Ty::Num(None),
    /// `jettyHeight`: how high the jetties of a `module` or a `component` are, in px (S-R41). No built-in value here: the outline gives it.
    JettyHeight = "jettyHeight" => Ty::Num(None),
    /// `dx`: how wide the upright bar of a `corner`, a `tee` or an `internalStorage` is, in px. No built-in value here: the outline gives it.
    Dx = "dx" => Ty::Num(None),
    /// `dy`: how high the level bar of those is, in px. No built-in value here: the outline gives it.
    Dy = "dy" => Ty::Num(None),
    /// `inset`: the room between the ball and the socket of an interface, in px. No built-in value here: the outline gives it.
    Inset = "inset" => Ty::Num(None),
    /// `isoAngle`: how steeply the faces of an `isoCube2` run, in degrees. No built-in value here: the outline gives it.
    IsoAngle = "isoAngle" => Ty::Num(None),
    /// `wallThickness`: how thick the walls of a floor plan's shapes are, in px. No built-in value here: the outline gives it.
    WallThickness = "wallThickness" => Ty::Num(None),
    /// `tabWidth`: how wide a `folder`'s tab is, in px (S-R41). No built-in value here: the outline gives it.
    TabWidth = "tabWidth" => Ty::Num(None),
    /// `tabHeight`: how high a `folder`'s tab is, in px (S-R41). No built-in value here: the outline gives it.
    TabHeight = "tabHeight" => Ty::Num(None),
    /// `width`: how wide a `umlFrame`'s tab is (S-R41), the body of a `flexArrow`, or how far apart the lines of a `link` are (S-R44), in px. No built-in value here: the outline gives it.
    Width = "width" => Ty::Num(None),
    /// `height`: how high a `umlFrame`'s tab is, in px (S-R41). No built-in value here: the outline gives it.
    Height = "height" => Ty::Num(None),
    /// `startWidth`: how much wider than the body the head at the start of a `flexArrow` is, in px (S-R44). No built-in value here: the outline gives it.
    StartWidth = "startWidth" => Ty::Num(None),
    /// `endWidth`: the same of the head at its end.
    EndWidth = "endWidth" => Ty::Num(None),
    /// `base`: how wide the tail of a `callout` is at its root, in px (S-R41). No built-in value here: the outline gives it.
    Base = "base" => Ty::Num(None),
    /// `position`: where the root of a `callout`'s tail begins, a share of its width (S-R41). No built-in value here: the outline gives it.
    Position = "position" => Ty::Num(None),
    /// `position2`: where the tip of a `callout`'s tail is, a share of its width (S-R41). No built-in value here: the outline gives it.
    Position2 = "position2" => Ty::Num(None),
    /// `rSize`: the radius of the round corners of a form mock-up's rounded rectangle, in px. No built-in value here: the outline gives it.
    RSize = "rSize" => Ty::Num(None),
    /// `startSize`: a connector's start mark (S-R29, 6 px) or a swimlane's header (S-R9, 40 px). No built-in value: it depends on the cell.
    StartSize = "startSize" => Ty::Num(None),
    /// `endSize`: a connector's end mark in px (S-R29, 6 by default).
    EndSize = "endSize" => Ty::Num(None),
    /// `entryX`: where the target end is on its shape's box, 0 to 1 from the left (S-R30). Not set: the end is floating.
    EntryX = "entryX" => Ty::Num(None),
    /// `entryY`: where the target end is on its shape's box, 0 to 1 from the top (S-R30).
    EntryY = "entryY" => Ty::Num(None),
    /// `entryDx`: the target end's offset in px (S-R30).
    EntryDx = "entryDx" => Ty::Num(Some(0.0)),
    /// `entryDy`: the target end's offset in px (S-R30).
    EntryDy = "entryDy" => Ty::Num(Some(0.0)),
    /// `exitX`: where the source end is on its shape's box, 0 to 1 from the left (S-R30). Not set: the end is floating.
    ExitX = "exitX" => Ty::Num(None),
    /// `exitY`: where the source end is on its shape's box, 0 to 1 from the top (S-R30).
    ExitY = "exitY" => Ty::Num(None),
    /// `exitDx`: the source end's offset in px (S-R30).
    ExitDx = "exitDx" => Ty::Num(Some(0.0)),
    /// `exitDy`: the source end's offset in px (S-R30).
    ExitDy = "exitDy" => Ty::Num(Some(0.0)),
    // ---- Colours.
    /// `fillColor` (S-R17, S-R18).
    FillColor = "fillColor" => Ty::Colour,
    /// `strokeColor` (S-R17, S-R18).
    StrokeColor = "strokeColor" => Ty::Colour,
    /// `fontColor` (S-R17, S-R22).
    FontColor = "fontColor" => Ty::Colour,
    /// `gradientColor`: the colour a gradient fill ends in (S-R18).
    GradientColor = "gradientColor" => Ty::Colour,
    /// `labelBackgroundColor` (S-R22).
    LabelBackgroundColor = "labelBackgroundColor" => Ty::Colour,
    /// `labelBorderColor`: the line round a label's text; a connector's label cell that has one is a box.
    LabelBorderColor = "labelBorderColor" => Ty::Colour,
    /// `swimlaneFillColor`: the body of a swimlane.
    SwimlaneFillColor = "swimlaneFillColor" => Ty::Colour,
    /// `lifelineColor`: the colour of the stem of a `umlLifeline` (S-R41). Lost, as `lifelineDashed` is.
    LifelineColor = "lifelineColor" => Ty::Colour,
    // ---- Words.
    /// `align`: the label's place across its box (S-R22).
    Align = "align" => Ty::OneOf(HORIZONTAL),
    /// `verticalAlign`: the label's place down its box (S-R22).
    VerticalAlign = "verticalAlign" => Ty::OneOf(VERTICAL),
    /// `labelPosition`: where the label's box is across the shape (S-R22).
    LabelPosition = "labelPosition" => Ty::OneOf(HORIZONTAL),
    /// `verticalLabelPosition`: where the label's box is down the shape (S-R22).
    VerticalLabelPosition = "verticalLabelPosition" => Ty::OneOf(VERTICAL),
    /// `imageAlign`: a picture's place across its box (S-R35).
    ImageAlign = "imageAlign" => Ty::OneOf(HORIZONTAL),
    /// `imageVerticalAlign`: a picture's place down its box (S-R35).
    ImageVerticalAlign = "imageVerticalAlign" => Ty::OneOf(VERTICAL),
    /// `direction`: the quarter turns of the drawing (S-R20).
    Direction = "direction" => Ty::OneOf(COMPASS),
    /// `gradientDirection`: where a gradient ends (S-R18).
    GradientDirection = "gradientDirection" => Ty::OneOf(COMPASS),
    /// `elbow`: which way an elbow connector bends first (S-R28).
    Elbow = "elbow" => Ty::OneOf(ELBOW),
    /// `shape`: the drawing's name, or `stencil(...)` (S-R10, S-R14).
    Shape = "shape" => Ty::Text,
    /// `participant`: the shape draw.io draws as the head of a `umlLifeline`, a box when the style names none (S-R41).
    Participant = "participant" => Ty::Text,
    /// `tabPosition`: `left` puts a `folder`'s tab at the left; any other word at the right (S-R41).
    TabPosition = "tabPosition" => Ty::Text,
    /// `folderSymbol`: `triangle` draws one in a `folder`'s body; any other word draws nothing (S-R41).
    FolderSymbol = "folderSymbol" => Ty::Text,
    /// `umlStateSymbol`: `collapseState` draws the sign of a state that holds others; any other word draws nothing.
    UmlStateSymbol = "umlStateSymbol" => Ty::Text,
    /// `umlStateConnection`: `connPointRefEntry` or `connPointRefExit` puts a connection point left of a `umlState`.
    UmlStateConnection = "umlStateConnection" => Ty::Text,
    /// `edgeStyle`: how a connector's route is made (S-R28).
    EdgeStyle = "edgeStyle" => Ty::Text,
    /// `perimeter`: how connectors meet the outline (S-R7).
    Perimeter = "perimeter" => Ty::Text,
    /// `fontFamily`: a name, or a comma list of them (S-R22).
    FontFamily = "fontFamily" => Ty::Text,
    /// `whiteSpace`: only `wrap` wraps (S-R22).
    WhiteSpace = "whiteSpace" => Ty::Text,
    /// `overflow`: `visible`, `hidden`, `fill` or `width` (S-R22).
    Overflow = "overflow" => Ty::Text,
    /// `textDirection`: the direction of the label's paragraphs (S-R40): `rtl` is right to left, and every other value (`ltr`, `auto`, `default`, `vertical-lr`, `vertical-rl`) leaves the label
    /// as it is.
    TextDirection = "textDirection" => Ty::Text,
    /// `startArrow`: the start mark's name (S-R29).
    StartArrow = "startArrow" => Ty::Text,
    /// `endArrow`: the end mark's name (S-R29).
    EndArrow = "endArrow" => Ty::Text,
    /// `image`: a picture's address or data URI, or `def(n)` (S-R3, S-R35).
    Image = "image" => Ty::Text,
    /// `points`: a shape's own connection points (S-R31), as the text of the list.
    Points = "points" => Ty::Text,
    /// `dashPattern`: lengths in multiples of the line width (S-R18).
    DashPattern = "dashPattern" => Ty::Text,
    /// `jumpStyle`: the jump where a connector crosses another (S-R32).
    JumpStyle = "jumpStyle" => Ty::Text,
    /// `defaultLabelBackgroundColor`: known, and it changes nothing.
    DefaultLabelBackgroundColor = "defaultLabelBackgroundColor" => Ty::Text,
    /// `portConstraint`: the sides a floating end may use (S-R30).
    PortConstraint = "portConstraint" => Ty::Text,
    /// `sourcePortConstraint`: the connector's own, when its shape has none (S-R30).
    SourcePortConstraint = "sourcePortConstraint" => Ty::Text,
    /// `targetPortConstraint` (S-R30).
    TargetPortConstraint = "targetPortConstraint" => Ty::Text,
    /// `portConstraintRotation=1`: the shape's own `rotation` turns the sides its end may use (S-R30).
    PortConstraintRotation = "portConstraintRotation" => Ty::Flag(false),
    /// `routingCenterX`: how far right of its centre, by this share of its width, a right-angle connector's end is in line with a shape (S-R58).
    RoutingCenterX = "routingCenterX" => Ty::Num(Some(0.0)),
    /// `routingCenterY`: how far below its centre, by this share of its height, a right-angle connector's end is level with a shape (S-R58).
    RoutingCenterY = "routingCenterY" => Ty::Num(Some(0.0)),
    /// `resIcon`: the icon a library shape names (M-KEEP).
    ResIcon = "resIcon" => Ty::Text,
    /// `prIcon`: the icon a library shape names (M-KEEP).
    PrIcon = "prIcon" => Ty::Text,
    /// `grIcon`: the icon a library shape names (M-KEEP).
    GrIcon = "grIcon" => Ty::Text,
}

/// `left`, `center` and `right`: `align`, `labelPosition` and `imageAlign`.
const HORIZONTAL: &[&str] = &["left", "center", "right"];
/// `top`, `middle` and `bottom`: `verticalAlign`, `verticalLabelPosition` and `imageVerticalAlign`.
const VERTICAL: &[&str] = &["top", "middle", "bottom"];
/// `east`, `south`, `west` and `north`: `direction` and `gradientDirection`.
const COMPASS: &[&str] = &["east", "south", "west", "north"];
/// `horizontal` and `vertical`: `elbow`.
const ELBOW: &[&str] = &["horizontal", "vertical"];
/// The shapes of a floor plan that read `wallThickness`.
const FLOOR_SHAPES: [&str; 9] = [
    "mxgraph.floorplan.wall",
    "mxgraph.floorplan.window",
    "mxgraph.floorplan.room",
    "mxgraph.floorplan.wallCorner",
    "mxgraph.floorplan.wallU",
    "mxgraph.floorplan.doorLeft",
    "mxgraph.floorplan.doorRight",
    "mxgraph.floorplan.doorDouble",
    "mxgraph.floorplan.stairs",
];

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ numbers

/// How the value of a key is read. A value that does not read this way is a bad value (S-R5, S-R17): the key is dropped, so that the built-in value of S-R9 applies, and one
/// `drawio_style_bad_value` names the key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ty {
    /// A finite decimal number (S-R5) within the read's coordinate range, and the built-in value of S-R9 when no style gives one (`None`: the key has no value of its own, and an end
    /// with no `exitX` is floating).
    Num(Option<f64>),
    /// A flag (S-R5): on for a number but 0 and for the text `true`, off for 0 and for any other text. The value when no style gives one. Never a bad value.
    Flag(bool),
    /// A colour or a colour keyword (S-R17), read by [`crate::style::colour`]. An empty value is no colour.
    Colour,
    /// Any text. An empty value is no value.
    Text,
    /// One of these words, as written (case counts). Any other text is a bad value.
    OneOf(&'static [&'static str]),
}

impl Key {
    /// How many keys there are: the size of the table a style is resolved in.
    pub const COUNT: usize = Key::ALL.len();

    /// The names of the shapes that read the key, for a measure of a few shapes that draw.io draws itself; `None` for a key that every cell reads. On any other shape such a key is
    /// one the importer does not read (M-STYLE-TABLE).
    pub fn shapes(self) -> Option<&'static [&'static str]> {
        Some(match self {
            Key::BoundedLbl => &["cube", "folder", "note2", "manualInput", "tape", "umlState", "cylinder3", "cylinder", "document"],
            Key::Line => &["lineEllipse"],
            Key::LabelInHeader | Key::TabWidth | Key::TabHeight | Key::TabPosition | Key::FolderSymbol => &["folder"],
            Key::ArrowWidth | Key::ArrowSize => &["singleArrow", "doubleArrow"],
            Key::JettyWidth | Key::JettyHeight => &["module", "component"],
            Key::Dx | Key::Dy => &["internalStorage", "corner", "tee"],
            Key::Inset => &["requires", "providedRequiredInterface"],
            Key::IsoAngle => &["isoCube2"],
            Key::Double => &["ext"],
            Key::UmlStateSymbol | Key::UmlStateConnection => &["umlState"],
            Key::WallThickness => &FLOOR_SHAPES,
            Key::Width => &["umlFrame", "flexArrow", "link"],
            Key::Height => &["umlFrame"],
            Key::StartWidth | Key::EndWidth => &["flexArrow"],
            Key::Position | Key::Position2 | Key::Base => &["callout"],
            Key::RSize => &["mxgraph.mockup.forms.rrect"],
            Key::Participant | Key::LifelineMirror | Key::LifelineDashed | Key::LifelineColor => &["umlLifeline"],
            Key::SwimlaneCorners => &["swimlane"],
            // A stencil reads it, and a stencil has no one name: `read_by` knows one.
            Key::LineShape => &[],
            _ => return None,
        })
    }

    /// Whether the key says how a fill of marks is drawn (S-R69): read without `sketch=1`, and the three beside `fillStyle` only where it draws marks.
    pub(crate) fn of_fill_marks(self) -> bool {
        matches!(self, Key::FillStyle | Key::HachureGap | Key::HachureAngle | Key::FillWeight)
    }

    /// Whether the shape named `shape` reads this key, one that only some shapes read.
    pub(crate) fn read_by(self, shape: &str) -> bool {
        match self {
            Key::LineShape => is_stencil(shape),
            _ => self.shapes().is_some_and(|shapes| shapes.contains(&shape)),
        }
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// Whether draw.io draws the shape named `shape` from a stencil: the text of one, a reference to one, or a shape of its flowchart library. Which shapes of its other
/// libraries come from a stencil file, a name does not say.
fn is_stencil(shape: &str) -> bool {
    shape.starts_with("stencil(") || shape.starts_with("def(") || shape.starts_with("mxgraph.flowchart.")
}

/// `text` as the decimal number JavaScript's `Number` reads from it, if it is a finite one (S-R5): optional white space round it, an optional sign, digits with an optional fraction
/// (or a fraction alone) and an optional exponent. `0x2`, `Infinity`, `1_000`, `--1` and the empty text are not numbers. `-0` is 0.
///
/// The text is judged by its first [`MAX_NUMBER_BYTES`] bytes after the white space is taken off: a longer one is not a number, and no walk goes further than that.
pub fn parse_decimal(text: &str) -> Option<f64> {
    let t = trim_js(text);
    if t.is_empty() || t.len() > MAX_NUMBER_BYTES || !is_decimal(t.as_bytes()) {
        return None;
    }
    let n: f64 = t.parse().ok()?;
    // `-0` and `1e999` (infinite) are the two surprises of the parse: the first is made 0, the second refused.
    if n.is_finite() { Some(if n == 0.0 { 0.0 } else { n }) } else { None }
}

/// Whether `t` is a decimal literal: `[+-]? (digits [. digits?]? | . digits) ([eE] [+-]? digits)?`, and nothing else. It trims nothing: each caller takes off its own white space.
pub(crate) fn is_decimal(t: &[u8]) -> bool {
    let mut i = 0;
    if matches!(t.first(), Some(b'+' | b'-')) {
        i += 1;
    }
    let digits = |from: usize| t.get(from..).map_or(0, |rest| rest.iter().take_while(|c| c.is_ascii_digit()).count());
    let whole = digits(i);
    i += whole;
    let mut fraction = 0;
    if t.get(i) == Some(&b'.') {
        i += 1;
        fraction = digits(i);
        i += fraction;
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(t.get(i), Some(b'e' | b'E')) {
        i += 1;
        if matches!(t.get(i), Some(b'+' | b'-')) {
            i += 1;
        }
        let exponent = digits(i);
        if exponent == 0 {
            return false;
        }
        i += exponent;
    }
    i == t.len()
}

/// `text` as a number a style may hold: a finite decimal ([`parse_decimal`]) of at most `max` in size, either sign. Anything else is `None`, a bad value (S-R5).
pub fn parse_number(text: &str, max: f64) -> Option<f64> {
    parse_decimal(text).filter(|n| n.abs() <= max)
}

/// `text` as a flag (S-R5): on for any number but 0 and for the text `true`; off for 0 and for any other text.
pub fn parse_flag(text: &str) -> bool {
    match parse_decimal(text) {
        Some(n) => n != 0.0,
        None => text == "true",
    }
}

// ------------------------------------------------------------------------------------------------------------------------------------------------------------ names that stand for text

/// The `n` of a value that is `def(n)` (S-R3): only digits are accepted, and a number too large to name a `def` names none. The consumer looks the `def` up and
/// takes its text in place of the value; **a style's text is never expanded**, so a picture shared by a thousand shapes is held once.
pub fn def_ref(value: &str) -> Option<usize> {
    let digits = value.strip_prefix("def(")?.strip_suffix(')')?;
    if digits.is_empty() || digits.len() > 18 || !digits.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The text of a `shape` value of the form `stencil(<text>)` (S-R14): what lies between `stencil(` and the last character of the value, which draw.io takes without checking that
/// it is the closing bracket. A value that is not of that form, or too short to hold the bracket, is `None`.
pub fn stencil_payload(shape: &str) -> Option<&str> {
    let rest = shape.strip_prefix("stencil(")?;
    let last = rest.char_indices().next_back()?.0;
    rest.get(..last)
}
