# Scene JSON import

DiaCraft opens an Excalidraw scene, or a saved clipboard envelope, as an untitled drawing of editable shapes. The chooser
lists `.excalidraw`, `.json`, `.png` and `.svg`, but the contents decide, whatever the name, the clipboard type
`excalidraw-api/clipboard` included. The version is not read, as the source editor does not read it, so a scene of any
version, or of none, opens.

The source file is never the drawing's own file. Save offers the Excalidraw type first, with the file's name, and asks
before it replaces a file. What a scene keeps of a drawing is in [File format parity](file-format-parity.md#excalidraw-scenes).
A scene copied in the source editor also pastes into the open drawing as shapes. Libraries and wrapped JSON strings are not read.

## Scenes in pictures

Open reads the scene that a PNG or an SVG carries, whatever the picture is called. The source editor exports such pictures,
and so does DiaCraft ([Excalidraw scenes](file-format-parity.md#excalidraw-scenes)). The drawing is untitled. The card says
that its shapes come from the scene inside the picture, and Save asks for a file of its own.

- **PNG:** the scene is the first `tEXt` chunk, with the keyword `application/vnd.excalidraw+json`. A later text chunk, a
  `zTXt` and an `iTXt` are not looked at, as in the source editor.
- **SVG:** the file names the payload type `application/vnd.excalidraw+json`, and the scene is the Base64 text between the
  comments `payload-start` and `payload-end`, wherever they stand. With payload version 1, or none, its bytes are UTF-8;
  with any other, each byte is a character.
- **The text** is a JSON envelope whose `encoded` holds one byte to a character, packed as a zlib or a gzip stream or not
  packed. Older pictures hold the scene itself.

| Picture | What Open does |
|---|---|
| A draw.io diagram and a scene | Opens the diagram. |
| A scene that is damaged, cut short or past a limit | Refuses it, says how to use the picture itself, and keeps the open drawing. |
| An SVG without a scene | Opens an untitled drawing with the picture. |
| A PNG without a scene or a diagram | Refuses it and points to Insert > Pictures. |

Insert > Pictures, a paste and a drop on an open drawing give the picture and never the scene. The picture may hold 256 MiB,
and its text and the scene it unpacks to 64 MiB each. Both are charged to the memory of the read, beside the picture.

## Mapping

| Source content | Editable result and limits |
|---|---|
| Rectangles, ellipses, diamonds | Native geometry and ShapeSheet cells, with the saved position and rotation; page fitting includes the stroke width. An ellipse with an `arc` of less than a whole turn is the wedge between its centre and the arc. |
| Rounded corners | A `roundness` object gives `Rounding` of the editor's radius: a quarter of the shorter side for types 1 and 2, and `value` or 32 px for type 3. Circular arcs stand in for the editor's curves, counted. |
| Text | Editable Unicode text, alignment and line height. The [lines of the file](#text-lines) stay. A missing font family is Excalifont, and a missing line height the family's own. [Hand and code faces](#hand-drawn-look) keep their names; other fonts fall back. |
| Older files | `strokeSharpness: round` reads as rounded corners, a text's `font` (such as `20px Virgil`) as its size and family, the type `draw` as a line and `crowfoot_*` line ends as the native ends. |
| Colours | Every CSS form of a solid colour; its alpha multiplies the element's opacity. An unreadable colour takes the default and is counted. A stroke with no colour is `#1e1e1e`, and one with no width is 2 px. |
| Strokes and fills | `dashed` and `dotted` open as line patterns 2 and 3, and from a `strokeWidth` of 1.55 and 1.40 px as 9 and 10, the close ones. Such lines are 0.5 px wider. [Hand-drawn look](#hand-drawn-look) covers hatches. |
| Groups | Consistent contiguous memberships become native groups; conflicting or interleaved memberships flatten to keep the drawing order, and so do groups that hold each other. An empty group id is dropped, and the groups of deleted elements are not looked at. |
| Lines and arrows | Saved points become native fixed paths and line ends; a curve is straight segments through its points. A line end takes the size class nearest to the editor's head. A `bar` end is counted as approximate. |
| Bindings | Only an arrow's bindings attach, as in the source editor. A rectangle, ellipse, diamond, text or picture gets a native connection point at the saved end; a missing or unsuitable target leaves a free end. |
| Bound text | One editable label follows its owner, a rectangle, ellipse, diamond or arrow, through moves, rotation and ungrouping; `labelPosition` places it along an arrow. An orphan label stays free text. |
| Freehand | Editable vector paths with round caps, as wide as the editor draws them; a pen tap is a dot. Pressure and smoothing become a fixed width. A filled line that ends within 8 px of its start is closed. |
| Pictures | PNG, JPEG, GIF, BMP, WebP and SVG data, checked and bounded; placement, rotation, flips and crop stay editable. An unusable crop, picture opacity and rounded corners are not applied, each counted. |
| Frames | A named boundary shape in the editor's style (`#BBBBBB`, 2 px, no fill), whose contiguous members group. Clipping is approximated: everything stays visible, also outside the frame. Of frames that hold each other, the closing reference is dropped and counted. |
| Page colour | A native background page in that colour. White makes none, and a transparent colour is reported. |
| Sticky notes | A filled rectangle, counted as approximated; its label stays free text, counted too. |
| Embeds | `iframe` and `embeddable` elements become inert boxes that keep their type and text; nothing in them runs. |
| Unknown elements | Left out, as the editor leaves them out, and counted. The editor's selection helper is ignored. |
| Damaged input | Opened as its editor opens it, each repair counted ([Damaged input](#damaged-input)). |
| A key written twice | The last value counts, as the editor's own parser takes it, and it is counted once for the element or the drawing. |
| Empty elements | Left out and counted, as the editor deletes them when it opens a file ([Empty elements](#empty-elements)). |
| Identity | Each shape keeps its element's `id` and whole-number `seed` in the `User` rows `excalidraw_id` and `excalidraw_seed`, so a save as a scene gives them back. |
| Links and locks | HTTP, HTTPS and mail links stay hyperlinks; other schemes are dropped. A locked element gets every lock, selection included. |

### Text lines

A text opens with the line breaks that the file has. A face that stands in for the file's face can be wider.

- A text that resizes itself grows as far as its words.
- A label, and a text with a width of its own, grow up to 15% past the element's width. A longer text wraps there.
- A save gives the element its width back while the lines stay.

### Hand-drawn look

A rectangle, diamond, ellipse, line, arrow, embed or sticky note whose `roughness` is above 0 opens as a sketched shape. A
missing or unreadable `roughness` is 1. A text, a picture, a freehand stroke and a frame are never sketched.

A sketched shape holds these cells:

- `SketchEnabled` 1, `SketchAmount` 8, `SketchFillChange` 0.2 and `SketchLineWeight` 0.
- `SketchLineChange` 0.1 for a `roughness` up to 1, and 0.175 above it.
- `SketchSeed`: the element's `seed` modulo 65,536. A seed that is missing or no whole number is 1.

The wobble is DiaCraft's own, so it is near the editor's and not the same. A line with more points than a sketch moves in one
shape is drawn clean and counted ([the sketch of single shapes](commands/format.md#the-sketch-of-single-shapes)).

On an element that is filled, `hachure` opens as `FillPattern` 2 and `cross-hatch` as 4, over a fully transparent ground.
`zigzag` opens as 2, counted. A clear or missing `backgroundColor` leaves nothing to fill. A text, a picture, an arrow, and a
line or stroke that does not close take no pattern.

The hand faces Virgil and Excalifont keep their names in `Font`. Where the machine has none of that name, DiaCraft's
handwriting face draws them. The code faces Cascadia and Comic Shanns keep their names too. A face whose letters share one width
draws them: Liberation Mono or Cousine where the machine has one. A face that is not there is counted as a substituted font.

The browser version fetches the handwriting face when a drawing needs it. Hand faces take the normal fallback until it has come.

The import card and the command results count each approximation, with short escaped examples. Bound ends and labels
follow DiaCraft's own editing rules, so movement, font metrics, label rotation and line ends may differ from the source
editor. No router runs during the import. The source's camera, tool, selection, collaboration and preference state are
not read.

### Damaged input

A damaged scene opens as its editor opens it, and each repair is counted:

- With no `elements`, the drawing is empty. An entry of `elements` that is no object is left out.
- An element whose id is missing or repeated gets an id of its own.
- A missing position or size is 0.
- A `null` point or attach place is left out.
- A `boundElements` item without an `id` or a `type` is skipped.
- A binding without an `elementId` leaves its end free.

A `null` in place of `angle`, `groupIds`, `isDeleted`, `locked`, `points`, `pressures`, `scale` or `files` reads as the value
left out.

### Empty elements

These elements are empty:

- a text with no words;
- an arrow whose two points lie within 0.1 px of each other;
- any other element of no width and no height, a frame too.

A freehand stroke of one point stays, as the editor's dot. An element with one side of 0 is kept at a small size.

## Limits

Input is treated as hostile. A file is refused past 64 MiB, 100,000 elements, 20,000 points in an element or a million in
all, 64 levels of nesting, 1 MiB in a text field or 256 bytes in an id. It is refused too when it is not JSON or not an
object, or when its `elements` is not a list. Pictures have caps of their own, by bytes and by pixels.

What is wrong in one element is repaired where the editor opens it too, and counted ([Damaged input](#damaged-input)).

The reader also charges its memory and work as it goes, so a file can be refused for the sum when no single field is
past its cap. Plain shapes reach the memory budget at about 13,000 rectangles, or 144 closed outlines of 1,000 points
(173 open ones). Callers can lower every limit.

A page too large for the memory left is worked out some shapes at a time. A drawing that does not fit even so is refused before
any page is worked out.

Only the picture data the elements refer to is read. PNG and JPEG data is decoded; of GIF, BMP and WebP data the header is
read, and of SVG data the root element. A remote picture address, another kind of data or a damaged picture becomes a
placeholder, reported. The whole import is checked before it replaces the open drawing, so a refused open keeps
the drawing and its undo history.

## Opening and saving

`file.open` opens a scene from the window, the engine's command registry or [MCP](mcp.md#files). The command line's
`convert` and `export` take one too ([command line](cli.md#other-input-types)). A scene is written back one page at a
time, as [File format parity](file-format-parity.md#excalidraw-scenes) says. [Parity evidence](parity-evidence.md#scene-json-import)
lists what the tests cover, and [gaps](gaps.md) F238 what remains approximate.
