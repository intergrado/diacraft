# `.excalidraw` import design

This is a proposed design for issue #27, based on the requirements proposed in [the issue comment](https://github.com/intergrado/diacraft/issues/27#issuecomment-7454082454). The contributor approved this design on 2026-12-06 as the basis for implementation planning. The maintainer's acceptance of the documented import limitations remains a closure requirement. No behavior described as proposed below is implemented by this document.

## Intent and success

People migrating a scene should obtain editable shapes, text, paths, media and relationships in the existing ShapeSheet model. They should be told what was approximated or omitted. The reader must be safe on hostile input, work in WASM, preserve the previous drawing on failure, and never overwrite the imported source.

Success means the agreed mapping works through desktop and browser Open/drop, `file.open`, CLI conversion/export and MCP; edits, undo/redo and native save/reopen retain that content. Exact sketch rendering, external services and source-format writing are outside the goal.

## Evidence and constraints

- The repository baseline inspected is commit `74c1308`, workspace version 0.2.5. Recheck integration points when execution begins; do not develop on an outdated snapshot if the maintainer has changed them.
- Read `AGENTS.md`, `ROADMAP.md`, `docs/gaps.md`, `docs/roadmap.md`, `docs/architecture.md`, `docs/development.md` and `docs/editing-commands.md` before execution.
- Rust 2024, declared Rust 1.95 minimum, existing workspace dependencies and immutable pins. Add no external crate unless the approved mapping cannot be implemented with the current dependency set.
- One L3 reader builds `diacraft_doc::Document`. It may use L0-L2 crates, never another L3 format or renderer. Engine integration is L5; UI and MCP remain L6.
- The ShapeSheet remains the source of truth. A temporary parsed input is permitted only during import and is dropped before the new session is admitted. No persistent source JSON or second document model.
- No unsafe code, shipped panic constructs, unchecked hostile indexing, unbounded allocations or recursive input walks. All public fallible operations return `Result` or `Option`.
- Public sources establish behavior. The submitted files are not a behavioral specification and must not become committed fixtures. Tests generate their inputs in Rust.
- Preserve attribution, provenance, licensing and brand rules. Do not copy upstream implementation, assets, fonts or documentation prose. New generated fixtures contain original content and no upstream artwork.
- Do not change CI workflows in this feature. Register the crate in the existing layer checks and include it in existing WASM/fuzz/test discovery.

## Approaches

A dedicated bounded reader, following `mxfile` and the engine's `drawiofile` pattern, is the recommended approach. It preserves the established layer boundary and produces editable model content. This is the approach proposed throughout the issue discussion; detailed choices below are author proposals rather than prior maintainer decisions.

Extending `mxfile` with JSON input would couple independent formats and their compatibility rules. Rendering a scene to an image would lose the required editability. Embedding an upstream browser editor or calling a remote converter conflicts with the Rust-only, offline architecture. Those alternatives do not meet this project's requirements.

## Scope and compatibility

Accept UTF-8 JSON with an optional UTF-8 BOM and a root object whose `type` is `excalidraw` or `excalidraw/clipboard`. A scene supports integer versions 1 and 2; a missing scene version is refused. Clipboard input may omit `version`; if present it must also be 1 or 2. Unknown versions are refused in words. The source URL is informational and is never fetched or required to match a host.

Recognize content independent of filename and root-property order. Both `.excalidraw` and `.json` appear in the drawing file filters, with labels confined to the allowed file-type context. A clipboard envelope supplied as a file also creates a new drawing. System clipboard paste into the existing document, JSON strings wrapping another JSON document, unwrapped element arrays, libraries, compressed payloads, and scene-bearing image files are excluded.

Compatibility fixtures separately cover the public v0.18.1 element representation and revision `b03c3bb2c6ca1022b3149cd7fc39071fdbe8ccf1`. Supporting a version number does not imply supporting every later field or element type. Unknown fields are skipped within budgets, unknown visible elements have counted placeholders, and unknown optional appearance values use documented defaults with a warning.

The `elements` field is required and must be an array. `appState` and `files` may be absent. An empty scene is valid. Duplicate element IDs are refused, including IDs of deleted elements, because guessing a binding target is ambiguous. Duplicate keys for fields the reader consumes and duplicate media IDs are refused. Unknown metadata keys may be skipped without interpretation.

## Reader boundary and files

Create package `diacraft-scenejson` in `crates/scenejson/`, inheriting workspace metadata and lint settings. Proposed public interfaces:

```rust
pub enum Form { Scene, Clipboard }
pub struct Read { pub doc: diacraft_doc::Document, pub report: Report }
pub fn sniff(bytes: &[u8]) -> Option<Form>;
pub fn read(bytes: &[u8], limits: &Limits) -> Result<Read, ImportError>;
pub fn read_counted(bytes: &[u8], limits: &Limits, work: &mut ReadWork)
    -> Result<Read, ImportError>;
```

`sniff` scans at most the default file-byte cap without allocating a document; it locates the root discriminator regardless of property order and rejects non-JSON candidates. `read` independently validates syntax, supported envelope and limits. Recognition must not allocate in proportion to a declared collection or decoded media. `NotMine` means another reader may try the bytes; malformed recognized scenes are a refusal, never a successful blank document.

Proposed reader modules and responsibilities:

| Path under `crates/scenejson/src/` | Responsibility |
|---|---|
| `lib.rs` | Public boundary and import orchestration |
| `error.rs` | Stable refusal classes and sanitized messages |
| `limits.rs`, `work.rs` | Test-adjustable caps and precharged work/memory |
| `json.rs`, `scene.rs` | Nonallocating lexical preflight and typed streaming deserialization |
| `report.rs` | Stable counted warning classes and bounded examples |
| `geom.rs` | Scene transforms, finite bounds, page transform, path helpers |
| `model/mod.rs`, `model/cost.rs`, `model/cells.rs` | Model assembly, allocation prices, cell/formula constructors |
| `model/shapes.rs`, `model/styles.rs`, `model/text.rs` | Basic shapes, appearance and editable text |
| `model/groups.rs`, `model/connectors.rs`, `model/labels.rs` | Hierarchy and relationship mapping |
| `model/freehand.rs`, `model/images.rs`, `model/frames.rs` | Paths, media and explicit frame approximation |

These filenames are proposed interfaces for the later plan, not existing modules. Keep files focused; do not extract a generic import framework.

## Parsing, memory and work

Use the workspace `serde` and `serde_json` without building a `serde_json::Value` tree. A lexical pass bounds raw strings, number tokens, nesting and token counts before deserialization can allocate escaped strings or collections. Preflight records only charged byte offsets for the root fields. Decode `elements` and relevant `appState` fields first, then visit `files` with the referenced-image ID set, regardless of root property order. No unreferenced image is Base64-decoded or retained. Typed `DeserializeSeed` visitors charge retained strings, element records, points, identifiers and maps before growth; unknown subtrees use bounded skipping. Do not use untagged deserialization that buffers arbitrary values.

The lexical pass is not a replacement JSON parser: `serde_json` validates syntax, Unicode escapes and trailing content. Preflight must conservatively bound allocations for escaped strings, including keys and unknown fields; the visitors enforce stricter field-specific caps before retaining data. The peak includes input bytes, deserializer scratch, parsed records, lookup maps, decoded media, model and engine finish scratch simultaneously. A model-only byte cap is insufficient.

Proposed initial project limits, not upstream format limits:

| Quantity | Default |
|---|---|
| File bytes | 64 MiB |
| JSON nesting, root included | 64 |
| JSON lexical tokens | 4,000,000 |
| Elements, including deleted ones | 100,000 |
| Points in one path | 20,000 |
| Points across all paths | 1,000,000 |
| UTF-8 label bytes per element | 1 MiB |
| Source ID bytes | 256 |
| Group depth | 64, and never above the model's own cap |
| Absolute source coordinate or dimension | 1,000,000 scene units |
| Page extent including margin | 1,000,000 scene units per axis |
| Decoded image bytes per image / total | 16 MiB / 64 MiB |
| Declared image pixels per image / total | 16,777,216 / 67,108,864 |
| Retained input records plus built model and scratch | 512 MiB, reduced by the engine's available reservation |
| Counted work | 250,000,000 units |
| Warning classes / examples per class | 128 / 5 |
| Warning example length | 120 Unicode characters, escaped |

Every raw JSON string is bounded by the file cap before deserialization; image data strings have a stricter bound of `4 * ceil(max_image_bytes / 3) + 128` raw bytes. Other retained strings use their field limit; skipped strings are streamed. Checked arithmetic rejects impossible sizes. Limit fields may be lowered in tests and by the caller; the reader never raises them.

Charge each byte scanned/decoded, token visited, record examined, point transformed, map operation, formula node and model allocation. Sorting is charged by comparisons, not one step for a whole sort. Use deterministic scene order for output and warning order. The measured allocation-price tests and child-process memory checks must pass before these defaults are advertised; lower defaults if measurements invalidate the proposed price. Never raise a cap merely to pass a fixture.

Any hard resource limit refuses the whole import. Optional unsupported media becomes a placeholder, but exceeding the global parsing, memory or work budget does not produce a misleading partial-success drawing.

## Coordinates and native content

The following are proposed project rules, not claims of physical scale in the source editor:

- One scene unit is `1/96` paper inch; one source text-size unit becomes `0.75` point.
- One foreground page named `Page-1`; drawing scale 1:1. Empty input uses `Document::new_blank()` page dimensions.
- For nonempty input, use the finite rotated bounds of visible content, path points and placeholder/image boxes, with 24 scene units of margin on every side. Deleted elements contribute neither geometry nor bounds.
- If content bounds are `(min_x, min_y, max_x, max_y)`, a source page point maps to `((x-min_x+24)/96, (max_y-y+24)/96)`. Page dimensions are `(max_x-min_x+48)/96` and `(max_y-min_y+48)/96`, with each span at least one scene unit before margins.
- Reverse the rotation sign when crossing from source y-down coordinates to model y-up coordinates. Rotate around the same element center, not the page origin. Normalize negative zero; round written cached scalar values to nine decimal places, following existing reader conventions.
- Reject nonfinite values, negative dimensions and extents beyond the limits. Zero-width/height linear geometry is valid; zero-area closed shapes use a minimum dimension of one scene unit and a counted `degenerate_shape` warning.
- Use the root style of a blank document. Geometry that must resize uses formulas of local `Width` and `Height`; no engine-maintained side geometry.
- Supplied paths are not laid out again at open. Curved/rounded source routes initially become editable polylines if no verified native curve mapping exists, with `curve_approximated` warnings. Fixed elbow waypoints are kept initially; routing behavior after editing follows native commands.

Source selection, scroll, zoom, active tools, collaboration clocks and editor preferences do not become drawing geometry or application preferences. `viewBackgroundColor` maps to page appearance through existing page/background constructs; the mapping must not insert an ordinary selectable rectangle over content. Dark UI/export settings do not invert stored colors.

## Appearance and text

Write direct ShapeSheet cells for supported solid fills, transparency, strokes, line weight and dash patterns. Clean geometry replaces roughness, with `sketch_approximated`. Patterned fills use a fixed documented native counterpart; if none is available, use the source background color as a solid fill and report `fill_approximated`. Do not copy upstream pattern art.

Preserve textual content, explicit breaks, alignment, paragraph/character formatting and text-block pose through the model's existing text fields and cells. Missing optional style fields default to black stroke, transparent background, solid stroke/fill, width 1, opacity 100, angle 0, font size 20, left/top alignment and line height 1.25; each defaulted invalid value is reported. A missing required identity, type, position or geometry field is refused rather than guessed. Unknown font IDs retain editable text with the existing fallback and `font_substituted`.

Use `originalText` as editable content when present and valid; treat `text` as the saved presentation/wrap hint. If the source's explicit line breaks cannot be distinguished from inserted wraps, keep `text` and report `text_wrap_approximated` instead of silently changing the label. Do not promise exact text metrics without the named font. Font availability is assessed by the engine's measurement context; do not scan the system or fetch a font from the reader.

A valid container/text relationship produces one visible editable label. Resolve owners using the label's `containerId`; cross-check reverse references and warn on stale ones. Orphan labels become free text at their saved position. Multiple conflicting owners are refused; multiple labels that cannot fit one native text block remain editable text children/peers and are reported.

Map ordinary web/mail links through the existing hyperlink model. Other schemes are omitted with `link_dropped`. A source lock maps to native move, resize, rotate, delete and text-edit protection; preserve selection access so the person can inspect/unlock imported content. The selection difference is reported once for affected elements.

## Groups, connectors and labels

Assign native positive IDs in scene order and keep a charged map from source IDs. Binding lookup is by this map, never repeated full-scene scans. All group and owner graphs are iteratively walked with color/state markers and charged work; cycles refuse the import.

`groupIds` lists inner-to-outer groups. Preserve nested groups only when membership is a consistent laminar hierarchy and each group's visible descendants occupy one contiguous scene-order interval. Flatten conflicting or interleaved groups, preserving world geometry and stacking, and report `group_flattened`; do not reorder objects to force grouping. Native group-local transforms must round-trip to the original world pose.

Preserve arrow endpoint positions and supplied waypoints on initial import. For a binding to a supported nondegenerate 2D target, create native connection-point/glue rows from the saved endpoint in that target's local coordinates, accounting for rotation and parent transforms. Both released and current binding records resolve their `elementId`; native attachment follows those connection points. Preserve the original endpoint even when it lies beyond the outline. This deliberately approximates source gap/orbit/inside behavior on subsequent resizes; report `binding_approximated`. Missing, deleted or unsupported targets leave the original endpoint free with `binding_unresolved`.

This mapping is not an implementation of the source editor's routing algorithm. Test moving, rotating, resizing and regrouping supported native targets, and retain any existing engine refusal for unsupported edits. Do not silently discard a relationship because its target appears later in the file.

Shape labels use native shape text when their layout can be represented. Arrow labels use existing geometry-following text formulas, retaining a normalized position along the saved route when available. Otherwise derive that position from the closest point on the original polyline, with ties choosing the earliest segment. Preserve perpendicular offset. Degenerate routes retain free text with `label_detached`. Editing and reopening must not duplicate, lose or freeze supported labels silently.

## Freehand, images, frames and placeholders

Freehand points become one editable open polyline per stroke, normalized in its native box. Pressure/streamlining become a fixed-width stroke and `pressure_approximated` where relevant. Closed source line polygons remain closed filled geometry; source helper/selection elements are not visible content.

Embedded PNG/JPEG files are decoded from validated data URLs with checked output-size estimates and precharged buffers. Validate actual bytes and dimensions, rather than trusting the declared MIME type. Share one `Arc<Media>` per referenced file, avoiding copies for repeated uses. The reader does not depend on L3 render for header parsing: use the existing workspace PNG/JPEG parsing crates within their budgets. Browser and native rendering decode the retained media through the current renderer.

Unsupported codecs and missing files create positioned editable placeholder shapes with `image_omitted`. Unsupported crop rectangles show the whole supported picture in its saved frame and report `image_crop_approximated`. Supported flips/rotation are preserved. Global media/memory exhaustion is a hard refusal, not a placeholder loophole. Unreferenced media is skipped without Base64 decoding. No network URLs, SVG scripts or generated HTML are executed/fetched.

Initial frames are boundaries plus editable names and native grouped children only when that preserves scene stacking and connector behavior; otherwise keep independent editable contents in scene order. Source clipping is not implemented by this slice and is reported with `frame_clipping_approximated`; frame movement coupling lost by flattening is also reported. This is an explicit closure limitation requiring maintainer acceptance. Children outside frames are never lost. Arrows crossing frames remain intact.

Unknown visible element types, including newer sticky-note variants and embeds, become a box at their saved geometry with a short editable type label and `element_approximated`. Source display text is preserved where available. They never become active embedded content.

## Engine and UI integration

Create `crates/engine/src/scenejsonfile/` with `mod.rs` (reserved open/admission), `finish.rs` (recalculation, labels and measurement notes), `room.rs` (reservation accounting if not safely shared), and `words.rs` (format-specific report conversion). Use one import reservation covering input, reader and finish. Finish and model admission complete before `Session::replace_document`.

In `crates/engine/src/cmd/file.rs`, try the new reader after native/ODF detection and before the final package fallback; preserve the existing `mxfile` route and its ordering. Both file and in-memory browser inputs must reach the new detection. An imported scene has no source path/bytes or save baseline and starts clean with empty undo/redo, exactly like the established import lifecycle. Native defaults remain unchanged.

The `file.open` result adds `file.variant = "excalidraw"`, `file.form = "scene" | "clipboard"`, `new_from_import = true`, `bytes`, `pages`, warning counts and the existing `imported` envelope. Source names are sanitized and bounded. Strip `.excalidraw` or `.json` when naming a drawing; a clipboard input without a filename is `Untitled`.

Move only the shared `Imported`/`Note` DTO and serialization/word-dispatch boundary into `crates/engine/src/import.rs`. Existing engine paths must continue to compile, and existing import JSON fields/wording remain stable. Keep format-specific class tables in their current module and the new `scenejsonfile/words.rs`; use unambiguous warning prefixes for dispatch. Keep the current `routed` and `left_unrouted` fields at zero for new imports, because no source route is regenerated at open. All new warning class names have the `scenejson_` prefix; the short names elsewhere in this document denote their suffixes. No format enum is needed in the public JSON.

Audit direct reader entry points: `apps/diacraft-cli/src/export.rs` currently reads formats directly and would otherwise miss the new reader. Preserve the import report in CLI export/convert results rather than dropping its warnings. Add to desktop filters in `apps/diacraft/src/dialogs.rs`, browser filters in `apps/diacraft-web/src/files.rs`, CLI help format lists and UI refusal/help text. Reuse `crates/ui-egui/src/open_note.rs` for the report card and existing Save As behavior. No new import dialog.

Add focused generated test helpers under `crates/testkit/src/` only when multiple test consumers need them. New tests mirror `drawio_open`, existing CLI import tests and the window import tests without copying foreign documents or unrelated implementation.

## Browser acceptance and diacraft.app

The user explicitly identified <https://diacraft.app/> as an acceptance-test surface. Record its reported build/version before tests. The current production deployment can establish the baseline only; it proves new behavior only after a build containing this feature is deployed there. Do not claim a production pass for a local branch. Deploying is not part of this planning request.

Before deployment, build the changed web app through the existing site tooling and test it locally or at an authorized preview URL. A native-only test is insufficient. Use Chrome/Chromium and Firefox when available; record browser versions and any unavailable platform coverage.

For both the changed preview and the deployed build, test chooser and drop with original generated scene files; import card; move/resize/retext; connected arrows and bound labels; undo/redo; native download/reopen; PNG/SVG/PDF export; empty files; malformed input; bounded refusal beside an existing drawing; browser storage/settings unchanged. Inspect screenshots, not only command results. Do not upload the user's supplied files to another service or publish them as test assets.

## Verification and completion

Execution is test-first: fail a meaningful regression, implement, pass it, commit one change with explicit paths. The detailed plan will define exact test names, signatures, task dependencies and commit boundaries after this design is approved.

Required evidence includes generated mapping vectors, property tests of transforms and ID/binding resolution, counted work/price tests, constrained-memory child tests, source-format refusal tests that assert words, native save/reopen equality of supported content, engine/CLI/MCP/window/browser integration, and ten-minute runs for new/changed fuzz targets. Add Kani proofs for finite numeric/checked-size helpers where feasible. Actual proof runs are separate from optional harness compilation in CI.

Before merge run build, fmt, workspace Clippy, changed-crate and normal-dependent tests (discover via `cargo tree -i <crate> -e normal --workspace`), and the full repository gate including WASM. Run targeted browser checks for the changed web shell and inspect screenshots. If the lock changes regenerate and commit required license notices. Do not install missing tools or alter machine configuration without authorization.

Update help topic/tips/map, README format lists, `docs/architecture.md`, format/parity/checklist/evidence/gap/milestone documentation, and `ROADMAP.md` only where headline numbers change. Never mark feature completion or measured scores from this design alone. Keep every changed doc's revision table and the scored-doc status-line rules.

The first working slice is not closure of issue #27. Close only after the proposed content and integration tests pass, accepted approximations are explicit, and the maintainer has accepted them. Future clipboard paste, scene-bearing images, libraries, exact frame clipping and sketch rendering remain separately tracked work; this design does not authorize posting new issues or deploying.

## Review decisions

The author proposes the numeric budgets, 96-unit scale, one-page layout, strict duplicate-ID refusal, clipboard-file support, fixed native attachment approximation, group flattening rules, PNG/JPEG baseline and disclosed frame-clipping limitation. These are implementation policy choices for review, not inferred upstream guarantees. The later detailed plan must preserve or explicitly revise these choices.

## Public references

- [Issue and proposed criteria](https://github.com/intergrado/diacraft/issues/27#issuecomment-7454082454).
- [Scene and clipboard format](https://plus.excalidraw.com/docs/sdk/codebase/json-schema).
- [Released element definitions](https://github.com/excalidraw/excalidraw/blob/v0.18.1/packages/excalidraw/element/types.ts).
- [Current public element definition revision](https://github.com/excalidraw/excalidraw/blob/b03c3bb2c6ca1022b3149cd7fc39071fdbe8ccf1/packages/element/src/types.ts).
- [Frame ordering and clipping](https://plus.excalidraw.com/docs/sdk/codebase/frames).
- [Restoration and binding repair](https://plus.excalidraw.com/docs/sdk/excalidraw/api/utils/restore).
- [Text containers and elements](https://plus.excalidraw.com/docs/sdk/excalidraw/api/excalidraw-element-skeleton).
- [Export and embedded-scene options](https://plus.excalidraw.com/docs/sdk/excalidraw/api/utils/export).

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-07 | minor | Clarify reviewed scene import behaviour and limitations |
| 2026-12-06 | major | Proposed the native import design and acceptance evidence, including preview and deployed browser checks |
