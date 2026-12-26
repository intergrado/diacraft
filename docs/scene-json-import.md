# Scene JSON import

DiaCraft opens an Excalidraw scene, or a saved clipboard envelope, as an untitled drawing of editable shapes. The chooser
lists `.excalidraw`, `.json`, `.png` and `.svg`, but the contents decide, whatever the name, the clipboard type
`excalidraw-api/clipboard` included. The version is not read, as the source editor does not read it, so a scene of any
version, or of none, opens.

The source file is never the drawing's own file. Save offers the Excalidraw type first, with the file's name, and asks
before it replaces a file. What a scene keeps of a drawing is in [File format parity](file-format-parity.md#excalidraw-scenes).
A scene copied in the source editor also pastes into the open drawing as shapes. Libraries and wrapped JSON strings are not read.

## Scenes in pictures

Open reads the scene from a PNG text chunk or SVG metadata. The media type is `application/vnd.excalidraw+json`.
The picture may be up to 256 MiB. The reader examines at most 65,536 PNG chunks, including those after the pixels.
It checks the text chunk's checksum. The SVG reader looks only at metadata directly inside the root.
To bound its memory use it looks for the end of each tag name or closing tag within 1,024 bytes of the opening bracket.

The payload may hold the scene itself or a binary string in a JSON envelope. SVG uses Base64 over UTF-8 in version 1
and over single bytes in version 2. The reader caps the stored payload and the inflated scene at 64 MiB each.
It allows eight levels in the envelope. Past 1 MiB the scene may be at most 512 times the packed size.
The scene reader then applies its usual limits beside the picture and the decoded scene.

A damaged scene leaves one picture with a note if DiaCraft can still read the picture. The picture itself must then fit
the usual limits of 64 MiB for PNG and 16 MiB for SVG. If there is not enough memory for the scene, Open stops and says so.
A picture with no scene follows the usual picture rules. Insert Pictures always inserts the picture.

## Mapping

| Source content | Editable result and limits |
|---|---|
| Rectangles, ellipses, diamonds | Native geometry and ShapeSheet cells, with the saved position and rotation; page fitting includes the stroke width. An ellipse with an `arc` of less than a whole turn is the wedge between its centre and the arc. |
| Rounded corners | A `roundness` object gives `Rounding` of the editor's radius: a quarter of the shorter side for types 1 and 2, and `value` or 32 px for type 3. Circular arcs stand in for the editor's curves, counted. |
| Text | Editable Unicode text, alignment, line height and saved line breaks. A text with no font family gets Excalifont, and one with no line height gets its family's own. Missing fonts use the normal fallback. |
| Older files | `strokeSharpness: round` reads as rounded corners, a text's `font` (such as `20px Virgil`) as its size and family, the type `draw` as a line and `crowfoot_*` line ends as the native ends. |
| Colours | Every CSS form of a solid colour; its alpha multiplies the element's opacity. An unreadable colour takes the default and is counted. A stroke with no colour is `#1e1e1e`, and one with no width is 2 px. |
| Strokes and fills | Dash patterns are kept, a dashed or dotted line 0.5 px wider, as the editor draws it. Sketchy strokes use clean geometry and patterned fills a solid colour, each counted. |
| Groups | Consistent contiguous memberships become native groups; conflicting or interleaved memberships flatten to keep the drawing order. |
| Lines and arrows | Saved points become native fixed paths and native line ends; a curve is straight segments through its points. A `bar` end is counted as approximate. |
| Bindings | Only an arrow's bindings attach, as in the source editor. A rectangle, ellipse, diamond, text or picture gets a native connection point at the saved end; a missing or unsuitable target leaves a free end. |
| Bound text | One editable label follows its owner, a rectangle, ellipse, diamond or arrow, through moves, rotation and ungrouping; `labelPosition` places it along an arrow. An orphan label stays free text. |
| Freehand | Editable vector paths with round caps, as wide as the editor draws them; a pen tap is a dot. Pressure and smoothing become a fixed width. A filled line that ends within 8 px of its start is closed. |
| Pictures | Embedded PNG and JPEG data, validated and bounded; placement, rotation and flips stay editable. A crop shows the whole picture in its saved frame, a separate picture opacity is not applied, and rounded corners are drawn square, each counted. |
| Frames | A named boundary shape in the editor's frame style (`#BBBBBB`, 2 px, no fill), whose contiguous members group. Clipping is approximated: everything stays visible, children outside the frame included. |
| Page colour | A native background page in that colour. White makes none, and a transparent colour is reported. |
| Sticky notes | A filled rectangle, counted as approximated; its label stays free text. |
| Embeds | `iframe` and `embeddable` elements become inert boxes that keep their type and text; nothing in them runs. |
| Unknown elements | Left out, as the editor leaves them out, and counted. The editor's selection helper is ignored. |
| Damaged input | Opened as its editor opens it, each repair counted: no `elements` is an empty drawing, a repeated or missing id gets its own, a missing position or size is 0, a `null` point or attach place is left out. |
| Identity | Each shape keeps its element's `id` and whole-number `seed` in the `User` rows `excalidraw_id` and `excalidraw_seed`, so a save as a scene gives them back. |
| Links and locks | HTTP, HTTPS and mail links stay hyperlinks; other schemes are dropped. A locked element gets every lock, selection included. |

The import card and the command results count each approximation, with short escaped examples. Bound ends and labels
follow DiaCraft's own editing rules, so movement, font metrics, label rotation and line ends may differ from the source
editor. No router runs during the import. The source's camera, tool, selection, collaboration and preference state are
not read.

## Limits

Input is treated as hostile. A file is refused past 64 MiB, 100,000 elements, 20,000 points in an element or a million in
all, 64 levels of nesting, 1 MiB in a text field or 256 bytes in an id. It is refused too when it is not JSON or not an
object, or when its `elements` is not a list. Pictures have caps of their own, by bytes and by pixels.

The reader also charges its memory and work as it goes, so a file can be refused for the sum when no single field is
past its cap. Plain shapes reach the memory budget at about 13,000 rectangles, or 144 closed outlines of 1,000 points
(173 open ones). Callers can lower every limit.

Only the PNG and JPEG data the elements refer to is decoded. A remote picture address, another codec or a damaged picture
becomes a placeholder, reported. The whole import is checked before it replaces the open drawing, so a refused open keeps
the drawing and its undo history.

## Opening and saving

`file.open` opens a scene from the window, the engine's command registry or [MCP](mcp.md#files). The command line's
`convert` and `export` take one too ([command line](cli.md#other-input-types)). A scene is written back one page at a
time, as [File format parity](file-format-parity.md#excalidraw-scenes) says. [Parity evidence](parity-evidence.md#scene-json-import)
lists what the tests cover, and [gaps](gaps.md) F238 what remains approximate.
