# Scene JSON import

Open a supported scene or saved clipboard JSON file as a new editable drawing. The drawing chooser includes `.excalidraw` and `.json`; recognition uses content, including when another filename is used. The source is never a save baseline. Save As defaults to `.diacraft`.

The supported envelopes are scene versions 1 and 2 and clipboard envelopes with either version or no version. System clipboard paste into the existing document, libraries, compressed payloads, wrapped JSON strings and scene-bearing pictures are outside this importer.

## Mapping

| Source content | Editable result and limits |
|---|---|
| Rectangles, ellipses, diamonds | Native geometry and ShapeSheet cells; saved position and rotation preserved; page fitting includes stroke width |
| Text | Editable Unicode text, alignment, line height and saved line breaks; unavailable fonts use the normal fallback |
| Appearance | Solid colours, opacity, line width and dash patterns; sketch marks use clean geometry and patterned fills use a solid background colour |
| Groups | Consistent contiguous memberships become native groups; conflicting or interleaved memberships flatten to preserve drawing order |
| Lines and arrows | Saved path points become native fixed paths and native line ends; curves use straight segments through the saved points |
| Bindings | Supported targets receive native connection points at the saved endpoint, including points outside their outline; missing or unsuitable targets leave free ends |
| Bound text | One editable label peer follows its owner through native geometry formulas, including shared moves, rotation and ungrouping; orphan or degenerate-route labels stay free text |
| Freehand and closed line polygons | Editable vector paths with resize formulas; pen taps become editable dots using the stroke colour, width and opacity; pressure and smoothing use a clean fixed-width approximation |
| Embedded PNG and JPEG pictures | Bounded validated pixels, original encoded media and shared media objects; placement, rotation and flips remain editable |
| Crops and picture opacity | Crops show the whole embedded picture in its saved frame; separate picture opacity is not applied, while embedded pixel alpha survives |
| Frames | Editable named boundary shapes; safe contiguous memberships group, while nested, conflicting or interleaved memberships stay separate |
| Frame clipping | Approximated: all source content remains visible, including outside children and crossing arrows. The name uses native shape text rather than an external frame heading |
| Page colour | A native background page behind the drawing, following page size with an independent background for a duplicated page; transparent colour uses the normal paper/export settings and is reported |
| Unknown elements and embeds | Inert editable boxes retaining the type and available display text; no HTML or embedded program executes |
| Links and locks | Supported HTTP, HTTPS and mail links remain ordinary hyperlinks; unsafe schemes are dropped. Locked shapes stay selectable with editing controls protected |

The import card and command results count approximations and include bounded escaped examples. Bindings use native editing rules, including the existing fixed-path endpoint-following rules; movement, font metrics, label rotation and line-end dimensions may differ from the source editor. No new router runs during import. Source camera, tool, selection, collaboration and preference state are not imported.

## Limits and safety

Inputs are treated as hostile. Admission limits include 64 MiB input, 100,000 elements, 20,000 points per element, one million total points, 64 levels of JSON/group nesting, 1 MiB of text per element and 256-byte IDs. Embedded images have individual and total byte/pixel caps. The reader additionally charges temporary memory, native cells, media and deterministic work; an input below one individual cap may still exceed a combined cap. Callers can lower limits. Work and live-memory grants are checked before allocation; temporary buffers and map comparisons are conservatively priced. Source identity comparisons are charged before insertion, and the remaining index work is reserved before media reference tables are constructed. Visible element bounds are computed once and shared by group planning; `bounds_points` counts their point visits. JPEG admission also prices padded coefficient planes, row buffers, metadata and repeated scans before decoding. Unused PNG text and colour-profile metadata are not decoded. Decoder scratch is charged even for tiny pictures, and reused media is charged once. These combined allowances can refuse a drawing whose individual fields are below their caps.

Only referenced embedded PNG/JPEG data URLs are decoded. Remote image addresses, unsupported codecs and damaged images produce reported placeholders; resource exhaustion refuses the whole import. Reader and engine finish admission happen before replacing the current document. A refused open keeps the existing drawing and history.

## Commands and verification

Use `file.open` through the UI, engine registry or MCP. Command-line `convert` supports native, VSDX and OpenDocument drawing output; `export` supports PNG, SVG and PDF. OpenDocument output currently refuses a scene with a coloured page background; use native or VSDX output instead. The source has no writable baseline, and Save directs the person to Save As. Explicit Save As follows the selected destination and format: scene extensions cannot be written, but an input named with a writable extension can be replaced if selected explicitly.

[Verification evidence](scene-json-import-evidence.md) records generated cases, commands, measured results and remaining acceptance work. Frame clipping, binding movement and appearance limitations require maintainer acceptance before using this feature as issue-closure evidence. Production availability does not imply that a containing build has been deployed.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-07 | minor | Document reviewed scene editing and decoder resource safety |
| 2026-12-07 | minor | Clarify reviewed scene import behaviour and limitations |
| 2026-12-06 | minor | Clarify editable pen taps, early index funding and shared charged bounds |
| 2026-12-06 | major | Document native scene mappings and explicit approximation boundaries |
