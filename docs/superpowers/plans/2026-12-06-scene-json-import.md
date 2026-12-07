# `.excalidraw` Import Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Import scene and clipboard JSON as editable native drawings through desktop, browser, CLI and MCP, with bounded resource use and explicit approximation reports.

**Architecture:** Add the L3 `diacraft-scenejson` reader and L5 `scenejsonfile` admission/finish adapter. Build the existing ShapeSheet, keep supplied routes initially, and share the existing UI import card without changing existing import wire results. Browser acceptance uses a changed preview first and `https://diacraft.app/` only when its deployed build contains this feature.

**Tech Stack:** Rust 2024; existing workspace Serde/serde_json, document/formula/geometry/color types, PNG/JPEG header readers, engine/egui/WASM interfaces, proptest and the existing fuzz/Kani tooling.

**Spec:** [Approved design](../specs/2026-12-06-scene-json-import-design.md). The contributor approved it on 2026-12-06; maintainer acceptance of closure limitations is still required. This plan is awaiting review and does not authorize implementation or deployment.

## Global Constraints

- Rust 2024, declared Rust 1.95 minimum, existing workspace dependencies and immutable pins. Add no external crate unless the approved mapping cannot be implemented with the current dependency set.
- One L3 reader builds `diacraft_doc::Document`. It may use L0-L2 crates, never another L3 format or renderer. Engine integration is L5; UI and MCP remain L6.
- The ShapeSheet remains the source of truth. No persistent source JSON or second document model.
- No unsafe code, shipped panic constructs, unchecked hostile indexing, unbounded allocations or recursive input walks. All public fallible operations return `Result` or `Option`.
- Public sources establish behavior. The submitted files are not a behavioral specification and must not become committed fixtures. Tests generate their inputs in Rust.
- Do not change CI workflows in this feature. Register the crate in the existing layer checks and include it in existing WASM/fuzz/test discovery.
- Every shipped crate inherits workspace lints and declares the required root lint attributes. Test-only unwraps/panics follow existing test support conventions.
- Use neutral internal names, `scenejson_` diagnostic classes, exact file-type labels, and existing provenance/asset/license rules. No copied foreign implementation, art, fonts or prose.
- Every task includes red/green evidence and explicit-path commits. No elapsed-time assertions; count work. Run a changed fuzz target for ten minutes before merge.
- Per the spec: scale 96 scene units/inch, 0.75 points/source text unit, 24-unit page margins, nine-decimal scalar output; one foreground page; source camera/preferences never alter geometry or local settings.
- Hard budgets: 64 MiB input; JSON depth 64/tokens 4,000,000; 100,000 elements; 20,000 points/path and 1,000,000 total; label 1 MiB; ID 256 bytes; group depth 64; coordinate and page extent 1,000,000 units; media 16 MiB/image and 64 MiB total; pixels 16,777,216/image and 67,108,864 total; retained records/model/scratch 512 MiB reduced by the process reservation; work 250,000,000; reports 128 classes/5 examples/120 characters. All caller limits can decrease only.
- Accepted approximations are specified in the design. No task may claim exact source rendering/routing/frame clipping. A warning is required for a degraded supported construct.

## Review Focus

1. `files` or `type` after/before large element arrays, escaped discriminator keys, unknown giant strings: property order must not bypass recognition or preallocation bounds (Task 1).
2. IDs shared with deleted objects, bindings to later objects, conflicting reverse label references: no wrong attachment or duplicated label (Tasks 2, 8, 9).
3. Interleaved groups and crossing frame arrows: preserve world positions and stacking rather than regrouping into a different picture (Tasks 7, 12).
4. A small encoded image claiming enormous pixels, or the same image reused thousands of times: refuse before expensive decode and retain one payload (Task 11).
5. A canceled/rejected browser import beside an unsaved drawing, or a production build without the change: no lost work and no false test pass (Tasks 6, 14).

## File and delivery map

| Boundary | New/changed paths | Responsibility |
|---|---|---|
| Reader | `crates/scenejson/Cargo.toml`, `src/{lib,error,limits,work,json,scene,report,geom}.rs`, `src/model/` | Safe bytes-to-ShapeSheet mapping |
| Reader tests | `crates/scenejson/tests/it/main.rs`, `support.rs`, per-area modules below | One integration-test binary; generated inputs |
| Shared test input | `crates/testkit/src/scenejson.rs`, `src/lib.rs` | Original generated scenes for engine/CLI/UI tests |
| Workspace | `Cargo.toml`, `Cargo.lock`, `xtask/src/layers.rs`, `AGENTS.md` layer table | Crate/dependency registration, no new layer |
| Engine | `crates/engine/src/scenejsonfile/{mod,finish,room,words}.rs`, `src/{lib,import}.rs`, `src/cmd/file.rs`, `Cargo.toml` | Reservation, recalculation, report, session admission |
| CLI/MCP | `apps/diacraft-cli/src/{export,convert}.rs`, help text, integration tests; `crates/mcp/src/tests.rs` | Direct export path and existing command transport |
| Desktop/browser | `apps/diacraft/src/dialogs.rs`, `apps/diacraft-web/src/files.rs`, `crates/ui-egui/src/{file_open,open_note}.rs` | Filter/refusal text, existing import card, existing Save As |
| Hardening | `crates/scenejson/fuzz/`, `src/kani_proofs.rs`, `.config/nextest.toml` when measured necessary | Real fuzzing, proofs and constrained-memory tests |
| Help/evidence | `help/topics/files/open-scene-json.md`, `help/{tips,map,sections}.tsv`, affected docs below | User instructions, mapping reference, honest evidence |

Deliver A after Tasks 1-6: usable basic import, with bounded placeholders for later content. Deliver B after Tasks 7-9: hierarchy and connected diagrams. Deliver C after Tasks 10-14: broader content and closure evidence. These are phases of one importer, not separate runtime systems. Early phases do not close #27.

## Shared implementation contracts

Define the following in the owning task, then consume them unchanged. Internal types are `pub(crate)` unless a public/fuzz boundary requires them; do not expose source DOM types as a stable library API.

- `Form::{Scene, Clipboard}`; `ImportError { kind: ErrorKind, class: &'static str, words: String }`; `ErrorKind::{NotMine, Malformed, UnsupportedVersion, TooLarge, TooComplex, OutOfMemory, InvalidNumber, DuplicateId, InvalidReference}`.
- `ReadWork { bytes: u64, tokens: u64, elements: u64, points: u64, lookups: u64, comparisons: u64, model_bytes: u64, peak_live_bytes: u64, total: u64 }`. Counter arithmetic is checked; refusal work is returned through `read_counted`.
- `Limits` fields correspond one-for-one to the design's caps: `max_file_bytes`, `max_json_depth`, `max_tokens`, `max_elements`, `max_points_each`, `max_points_total`, `max_label_bytes`, `max_id_bytes`, `max_group_depth`, `max_coord`, `max_page_extent`, `max_image_bytes`, `max_media_bytes`, `max_image_pixels`, `max_total_image_pixels`, `max_live_bytes`, `max_work`, `max_classes`, `max_cases`, `max_case_chars`.
- `Report { form: Form, notes: BTreeMap<String, Noted>, work: ReadWork }`; `Noted { count: u64, cases: Vec<String> }`; `Read { doc: Document, report: Report }`.
- Public reader: `sniff(&[u8]) -> Option<Form>`, `read(&[u8], &Limits) -> Result<Read, ImportError>`, `read_counted(&[u8], &Limits, &mut ReadWork) -> Result<Read, ImportError>`.
- Internal orchestration: `json::preflight(bytes: &[u8], budget: &mut Budget) -> Result<RootSpans, ImportError>`; `scene::decode(bytes: &[u8], spans: &RootSpans, budget: &mut Budget) -> Result<Scene, ImportError>`; `model::build(scene: Scene, budget: &mut Budget) -> Result<Document, ImportError>`. `Budget` owns limits, live allocation charges, report and work; construct with `Budget::new(&Limits)` and finish with `Budget::into_report()`.
- `RootSpans` records charged byte ranges for root `type`, `version`, `elements`, `appState`, `files`. `Scene` has normalized source records, source-ID lookup and referenced media. Define concrete field types alongside each mapping task. It lives only until model construction completes.
- Tests: `support::encoded(elements: &[serde_json::Value]) -> Vec<u8>` emits a scene/version 2; `rect(id: &str, x: f64, y: f64, w: f64, h: f64) -> Value`; `number(doc: &Document, shape: u32, name: &str) -> f64`; `page_number(doc: &Document, name: &str) -> f64`; `has_note(report: &Report, suffix: &str, count: u64) -> bool`. These helpers may unwrap only in test binaries. Reader integration-test modules are registered in `tests/it/main.rs`.

Run commands from repository root unless a task says otherwise. Existing integration directories are auto-discovered as test binary `it`; preserve this layout. Each `cargo test ... <filter>` run must actually list the named tests; zero matching tests is not a pass. For new packages, add only enough manifest/module wiring to compile the failing test, then establish a behavioral red failure; compilation failure alone is not the final red evidence.

### Task 1: Bound and recognize scene JSON

**Files:** Create `crates/scenejson/Cargo.toml`, `src/{lib,error,limits,work,json,scene,report}.rs`, `tests/it/{main,support,admission}.rs`. Modify root `Cargo.toml`, layer table in `xtask/src/layers.rs` and `AGENTS.md`; lock/notices only if generated by the workspace change.

**Interfaces:** Produce `Form`, `ImportError`, `ErrorKind`, `Limits`, `ReadWork`, `Budget`, `RootSpans`, `sniff`, and `scene::decode` contracts above. Register normal dependencies only on existing workspace `serde`, `serde_json` and lower-layer types needed by the boundary. No engine/testkit normal dependency.

- [ ] Write `admission::{recognizes_reordered_and_escaped_type, rejects_future_scene_version, caps_before_string_decode, skips_unreferenced_files_before_elements}`. Assertions include:
  ```rust
  assert_eq!(sniff(br#"{"elements":[],"type":"excalidraw","version":2}"#), Some(Form::Scene));
  assert_eq!(sniff(br#"{"type":"excalidraw/clipboard","elements":[]}"#), Some(Form::Clipboard));
  assert_eq!(sniff(br#"{"type":"unrelated","elements":[]}"#), None);
  ```
  Internally verify a future version gives `scenejson_version_unsupported`, depth 65 fails at limit 64, escaped duplicate consumed keys fail, and files before elements are never decoded when unreferenced. Test accepted boundary and one past every parser cap with small overridden limits.
- [ ] Run `cargo test -p diacraft-scenejson --test it admission -- --nocapture`; establish the relevant behavioral failure.
- [ ] Implement nonallocating lexical preflight, root span recording, bounded typed seeds and normalized empty `Scene`. Visit elements before referenced media regardless of property order. Return `NotMine` only for a different envelope; reject invalid recognized syntax, trailing input, unsupported versions, nested discriminator lookalikes and wrapped JSON strings. Enforce scratch charges for escaped keys/values before Serde allocations. Unknown subtrees never become a `Value` tree.
- [ ] Repeat the red command; run `cargo test -p xtask layers` and `cargo check -p diacraft-scenejson --target wasm32-unknown-unknown`. Expected: named tests pass, layer checks accept only allowed edges, WASM compiles. Report missing targets/tools; do not install them.
- [ ] Stage only Task 1 paths and required lock/license changes. Commit `Add bounded scene JSON recognition`.

### Task 2: Build editable native basic geometry

**Files:** Create `src/geom.rs`, `src/model/{mod,cost,cells,shapes}.rs`, `tests/it/{geometry,identity}.rs`; update reader `lib.rs`, `scene.rs` and test main. Create shared original scene generators in `crates/testkit/src/scenejson.rs` and export them in testkit `lib.rs` when integration consumers need them.

**Interfaces:** Produce `read`, `read_counted`, `Read`, `Report` and `model::build`; `geom::{Point{x:f64,y:f64}, Bounds{min:Point,max:Point}, PageTransform}`. Methods: `PageTransform::for_bounds(Bounds, &Limits) -> Result<Self, ImportError>`, `map(Point) -> Result<Point, ImportError>`, `page_inches() -> (f64,f64)`. `model::cost::Meter::charge(bytes:u64) -> Result<(),ImportError>` works through the shared live budget. Testkit mirrors `encoded`/`rect` without depending on the reader.

- [ ] Write `geometry::{rectangle_has_expected_paper_pose, rotated_negative_scene_fits_page, size_edits_scale_geometry}` and `identity::{duplicate_deleted_id_is_refused, empty_scene_uses_native_defaults}`. For rectangle `(0,0,96,48)`:
  ```rust
  let r = read(&encoded(&[rect("r", 0.0, 0.0, 96.0, 48.0)]), &Limits::default()).unwrap();
  assert_eq!(page_number(&r.doc, "PageWidth"), 1.5);
  assert_eq!(page_number(&r.doc, "PageHeight"), 1.0);
  assert_eq!(number(&r.doc, 1, "PinX"), 0.75);
  assert_eq!(number(&r.doc, 1, "PinY"), 0.5);
  ```
  Assert duplicate IDs refuse even if one record is deleted; zero-area closed shapes warn; vertical/horizontal lines remain valid; page extents include rotated boxes and margins.
- [ ] Run `cargo test -p diacraft-scenejson --test it geometry`; separately run the `identity` filter and observe the intended failures.
- [ ] Implement two-pass source identity/bounds and native assembly. Assign positive IDs in scene order, map y/rotation exactly as the spec, and write local-size formulas. Use native defaults for empty scenes. Until later tasks add their complete mappings, non-basic visible elements become bounded editable placeholders with `scenejson_element_approximated`; no silent dropping or shipped stubs. Every string/map/formula/model allocation is charged before growth.
- [ ] Repeat both filters; run `cargo test -p diacraft-scenejson --test it`. Expect finite geometry, native document limits and work refusal words verified.
- [ ] Commit explicit paths as `Import native shapes from scene JSON`.

### Task 3: Map styles, text, links and locks

**Files:** Create `src/model/{styles,text}.rs`, `tests/it/{styles,text}.rs`; update source record decoding and model assembly. Modify existing help topic/tips/map as soon as integration exposes any changed user behavior.

**Interfaces:** `styles::apply(sheet:&mut Sheet, element:&Element, budget:&mut Budget) -> Result<(),ImportError>`; `text::apply(shape:&mut Shape, element:&Element, budget:&mut Budget) -> Result<(),ImportError>`. `Element` is the private normalized source record from Task 1 extended with typed optional style/text fields. Font-ID mapping writes font names into the existing document font table; the engine will assess actual availability.

- [ ] Write `styles::{opacity_and_strokes_map_to_cells, rough_and_patterned_fills_are_counted, locks_remain_inspectable, unsafe_link_scheme_is_reported}` and `text::{unicode_breaks_and_pose_survive, source_units_become_points, invalid_style_gets_reported_default, camera_does_not_change_geometry}`. Assert size 20 becomes 15 points, roughness emits `scenejson_sketch_approximated`, and two scenes differing only in zoom/scroll produce equal drawing content. Compare explicit native cells, not only warning existence.
- [ ] Run `cargo test -p diacraft-scenejson --test it styles` and the `text` filter; watch failures.
- [ ] Implement exact spec defaults and existing character/paragraph/text-block cells. Preserve source text/wrap policy, avoiding unwanted text reflow claims. Map allowed links and protection cells; omit unsupported schemes with counted notes. Keep selection access and report the difference for locked inputs. Give patterned fills fixed native counterparts when available, otherwise the specified solid fallback and warning.
- [ ] Repeat tests; use `diacraft-calc` as a dev-dependency to assert complete reevaluation leaves supported cached values unchanged. Run package tests and WASM check.
- [ ] Commit `Import scene text and appearance` using only explicit paths.

### Task 4: Admit imports through the engine and preserve report compatibility

**Files:** Create `crates/engine/src/scenejsonfile/{mod,finish,room,words}.rs`, engine tests `tests/it/{scenejson_open,scenejson_report}.rs`; modify engine `Cargo.toml`, `src/{lib,import}.rs`, `src/cmd/file.rs`, existing `drawiofile/words.rs` compatibility re-exports, and test main.

**Interfaces:** `scenejsonfile::read_unattended(bytes:&[u8], name:&str) -> Result<Option<(Document, crate::import::Imported)>, String>`; crate-private `open(session:&mut Session, cmd:&str, path:&str, bytes:Vec<u8>, reservation:&Reservation) -> Result<Outcome>`, with `Outcome::{Done(Done), NotMine(Vec<u8>)}` and `Done{imported,form,pages,bytes}`. `finish(doc:&mut Document, report:&Report, available:u64) -> Result<(),ImportError>` performs recalculation and font notes, without rerouting supplied paths. Keep shared `Imported`/`Note` fields and serialization compatible.

- [ ] Write `scenejson_open::{opens_clean_without_source, read_failure_restores_previous_snapshot, save_as_never_targets_import_source, finish_respects_process_reservation}`. Assert `file.variant == "excalidraw"`, `file.form == "scene"`, `new_from_import == true`, no retained source/baseline, zero undo/redo, unchanged input bytes, and `file.save` asks for Save As. Snapshot revision/history/journal before refusals. Add `scenejson_report::existing_import_json_and_words_are_unchanged` using existing generated import inputs.
- [ ] Run `cargo test -p diacraft-engine --test it scenejson`; establish failures through real `Session::execute`.
- [ ] Move only shared DTO/serialization and word dispatch into `import.rs`, keeping old paths/re-exports working. Add the new reader after native/ODF recognition and before final package fallback, preserving existing detection order. Clamp reader live memory to the reservation less input bytes, keep finish scratch charged and admit only after completion. General file loading remains held to the existing process reservation; the format's 64 MiB cap is enforced before parser/model allocation once bytes are recognized. Preserve format-specific error words and sanitized reports.
- [ ] Repeat tests; run `cargo test -p diacraft-engine --test it drawio` plus all engine tests. Confirm old report fields and word order stay stable and open/finish does not call connector rerouting.
- [ ] Commit `Open scene JSON through the command engine`. Update `file.open` help text/topic/tips/map in the same commit; add no separate import command.

### Task 5: Connect CLI conversion/export and MCP

**Files:** Modify `apps/diacraft-cli/src/{export,convert}.rs` and relevant files under `src/help/`; create CLI `tests/it/scenejson.rs`, register it. Extend `crates/mcp/src/tests.rs` or add a module through its existing test root. Update `docs/cli.md`, `docs/mcp.md` revision tables for exposed behavior.

**Interfaces:** Consume Task 4 `read_unattended` and existing `Session::execute`; reuse current CLI output fields and add an `imported` field when a scene import supplies notes. Keep output for non-import inputs compatible. MCP still uses `command_run`/`command_batch`; no new transport or tool.

- [ ] Write CLI tests `scenejson::{converts_to_three_drawing_types, export_and_convert_read_scene_bytes, warnings_are_not_lost, refuses_output_over_input}` and MCP `scenejson_open_is_the_engine_open`. Assert native/VSDX/ODG outputs reopen; PNG/SVG/PDF have expected signatures/readback; `in == "excalidraw"` where conversion reports an input type; placeholder warnings survive export; source bytes are unchanged and root restrictions still apply.
- [ ] Run `cargo test -p diacraft-cli --test it scenejson` and `cargo test -p diacraft-mcp scenejson`; observe failures.
- [ ] Add the direct CLI export sniff/read path: changing engine `file.open` alone is insufficient. Carry reports rather than ignoring them. Update file-type help lists and existing root/permission behavior without changing CLI syntax.
- [ ] Repeat the filters; run existing CLI import, export and MCP tests plus `cargo test -p diacraft-mcp`. Stdout must contain results/protocol only; diagnostics go through existing stderr/result conventions.
- [ ] Commit `Support scene JSON in CLI and MCP` with explicit changed paths.

### Task 6: Expose basic desktop and browser import

**Files:** Modify `apps/diacraft/src/dialogs.rs`, `apps/diacraft-web/src/files.rs`, `crates/ui-egui/src/{file_open,open_note}.rs`; create UI `tests/it/scenejson_window.rs` and browser `tests/it/scenejson.rs`, register each test module. Create `help/topics/files/open-scene-json.md`; update `help/{sections,tips,map}.tsv` in the same change.

**Interfaces:** Consume existing `file.open` results and generic report DTO; reuse existing native picker, browser `FileHost`, memfs handoff and Save As workflow. `extensions(Want::Drawing)` includes `excalidraw`/`json`, while stencil/picture filters do not.

- [ ] Write `scenejson_window::{open_shows_report_and_save_as, rejected_open_preserves_unsaved_drawing, card_uses_engine_words}` and browser `scenejson::{chooser_accepts_scene_types, dropped_bytes_open_via_memfs, failed_import_keeps_current_drawing}`. Assert no implicit source-format save option, one card, no source overwrite, unsaved-change cancellation has no effect and settings text is unchanged.
- [ ] Run `cargo test -p diacraft-ui-egui --test it scenejson` and `cargo test -p diacraft-web --test it scenejson`; observe failures.
- [ ] Extend filters/refusal text and generic card support only where needed. Keep actual behavior in engine commands. Update the help topic, tip and map links immediately; do not describe unimplemented later mappings as complete.
- [ ] Repeat tests; run `cargo xtask help check`, `cargo xtask brands`, `cargo xtask wasm`. Inspect native screenshots and the changed web build with original generated basic inputs. This completes Deliver A, with reports for content still approximated.
- [ ] Commit `Expose scene JSON in file opening`.

### Task 7: Preserve safe group hierarchy and stacking

**Files:** Create reader `src/model/groups.rs`, tests `tests/it/groups.rs`; modify model assembly. Extend engine/UI scene tests and the help limitations if needed.

**Interfaces:** `groups::plan(scene:&Scene, budget:&mut Budget) -> Result<GroupPlan,ImportError>`; `GroupPlan` maps element indices to parent groups and defines deterministic children-first assembly. `groups::assemble(shapes:Vec<Shape>, plan:GroupPlan, budget:&mut Budget) -> Result<ShapeList,ImportError>`.

- [ ] Write `groups::{nested_contiguous_groups_keep_world_pose, interleaved_group_is_flattened_without_reorder, cycles_refuse_in_words}`. For scene order `[a(group g), b(no group), c(group g)]`, assert native drawing order remains `[a,b,c]` and one `scenejson_group_flattened` note; for contiguous nested members assert transforms before/after group moves and ungrouping preserve expected coordinates.
- [ ] Run `cargo test -p diacraft-scenejson --test it groups`; watch red.
- [ ] Implement iterative color-marked hierarchy checks, group interval detection and charged membership indexes. Use native group-local frames for valid hierarchies; flatten conflicting/interleaved membership as specified. Never group by repeated whole-scene scans.
- [ ] Repeat reader and engine scene tests, including native save/reopen of grouped geometry and subsequent move/undo/redo.
- [ ] Commit `Preserve scene grouping without reordering content`.

### Task 8: Map line/arrow paths and persistent attachments

**Files:** Create reader `src/model/connectors.rs`, `tests/it/connectors.rs`; extend engine `tests/it/scenejson_open.rs` and model source decoding.

**Interfaces:** `connectors::build(scene:&Scene, groups:&GroupPlan, budget:&mut Budget) -> Result<Vec<BuiltConnector>,ImportError>`; `BuiltConnector` holds native shape plus `Connect` rows and any connection-point additions to targets, consumed by model assembly. Decode released/current binding records into `Binding{target:String}` plus typed optional source attributes; keep endpoint positions from saved path points.

- [ ] Write `connectors::{later_target_resolves, both_binding_variants_attach, initial_waypoints_are_unchanged, missing_target_keeps_free_end, curved_route_reports_polyline}`. Assert actual `Connect` rows, original endpoint positions, no `routed` count, and exact warning counts. Engine test: move/rotate/resize a supported target, undo, redo, native save/reopen, then move it again; endpoints must follow the target's native connection points throughout.
- [ ] Run `cargo test -p diacraft-scenejson --test it connectors` and engine `scenejson` tests; watch failures.
- [ ] Build native 1D geometry, fixed path rows, line ends and charged target-local connection points. Include group/rotation transforms. Map unsupported line ends explicitly; preserve outside-outline endpoint positions and report binding behavior approximation. Do not implement or invoke a new router.
- [ ] Repeat tests plus existing engine connector regressions. A target that is missing/deleted/unsupported gives `scenejson_binding_unresolved`; no endpoint silently jumps to a similarly named element.
- [ ] Commit `Import connected scene arrows and paths`.

### Task 9: Keep shape and arrow labels attached

**Files:** Create reader `src/model/labels.rs`, `tests/it/labels.rs`; extend `text.rs`, engine finish and integration tests; update help's label limitations.

**Interfaces:** `labels::resolve(scene:&Scene, budget:&mut Budget) -> Result<LabelPlan,ImportError>` maps text records to their sole owners; `labels::apply(doc:&mut Document, plan:&LabelPlan, budget:&mut Budget) -> Result<(),ImportError>`. Generated formulas use existing model geometry functions; no persistent `LabelPlan` survives the reader.

- [ ] Write `labels::{one_owner_one_visible_label, orphan_keeps_saved_position, inconsistent_reverse_reference_warns, arrow_label_follows_route, zero_length_route_detaches}`. Assert Unicode contents occur once, a later owner resolves, and conflicting multiple owners refuse. For a polyline `(0,0)->(96,0)->(96,96)` and label position `0.75`, assert the source anchor is `(96,48)` before page conversion. Closest-point ties choose the earliest segment.
- [ ] Run `cargo test -p diacraft-scenejson --test it labels` and engine `scenejson` tests; watch red.
- [ ] Resolve `containerId` ownership, validate reverse references and implement one visible text block or supported editable label shape. Bind labels by normalized path position and offset using native formulas. Font measurement happens in engine finish under the reservation; do not replace all text widths with platform-dependent guesses.
- [ ] Repeat tests, compare cached values with a full evaluator pass, then exercise retext/move/group/undo/save/reopen. Assert no duplicate labels and no frozen supported label after reopen.
- [ ] Commit `Preserve imported scene labels through edits`. Deliver B is now ready for acceptance testing, not issue closure.

### Task 10: Preserve freehand and closed paths as editable vectors

**Files:** Create reader `src/model/freehand.rs`, tests `tests/it/freehand.rs`; extend model dispatch/source records and engine scene persistence tests.

**Interfaces:** `freehand::build(element:&Element, budget:&mut Budget) -> Result<Shape,ImportError>` consumes normalized local points and produces native Geometry rows/formulas. Apply point and live-memory budgets before constructing paths.

- [ ] Write `freehand::{stroke_remains_vector_and_resizes, polygon_stays_closed_and_filled, pressure_difference_is_counted, total_points_cap_is_enforced}`. Assert shape is not foreign media, geometry contains the input path after coordinate conversion, opacity/style survive, and pressure-bearing input reports `scenejson_pressure_approximated`. Test one path at 20,000 points and one past using smaller test limits as well.
- [ ] Run `cargo test -p diacraft-scenejson --test it freehand`; watch red.
- [ ] Implement normalized editable polylines and closed polygon geometry, with fixed-width approximation for pressure/streamlining. Bound generated row/formula counts as well as source point counts; retain zero-length strokes as reported degenerate geometry rather than dividing by zero.
- [ ] Repeat tests and native save/reopen/resize regressions; run counted-work tests over increasing point counts, asserting the documented work bound rather than time.
- [ ] Commit `Import editable freehand scene paths`.

### Task 11: Embed supported media without unbounded decoding

**Files:** Create reader `src/model/images.rs`, tests `tests/it/{images,image_memory}.rs`; update reader manifest to use existing workspace PNG/JPEG crates if needed. Extend shared test generators and native persistence tests.

**Interfaces:** `images::decode_referenced(scene:&mut Scene, budget:&mut Budget) -> Result<(),ImportError>` and `images::build(element:&Element, media:&MediaTable, budget:&mut Budget) -> Result<Shape,ImportError>`. `MediaTable` stores one `Arc<Media>` per distinct referenced file ID. `images::base64_bound(encoded_bytes:usize) -> Option<usize>` is a checked-size helper suitable for Kani.

- [ ] Write `images::{png_and_jpeg_import, reused_media_shares_one_allocation, unreferenced_payload_is_not_decoded, mime_mismatch_uses_actual_bytes, unsupported_crop_is_reported}`. Generate a tiny original PNG and handwritten minimal JPEG test data through existing test helpers/encoders; commit no exported images. Test thousands of references with `Arc::ptr_eq`, missing media placeholders and flips/rotation. `image_memory::huge_declared_pixels_refused_before_decode` must show no oversized pixel buffer allocation.
- [ ] Run `cargo test -p diacraft-scenejson --test it images` and `image_memory`; watch failures.
- [ ] Implement checked Base64 decoding without a new dependency, exact data-URL admission, PNG/JPEG header validation and existing media objects. Enforce single/total encoded, decoded, pixel and live-memory caps before decoding/growth. Preserve supported placement; unsupported codecs/crops use reported placeholders. Global budget exhaustion remains a whole-import refusal.
- [ ] Repeat tests, save/reopen through native and supported model writers, then export images through the existing renderer. Prove Base64 size arithmetic cannot wrap; inspect constrained-memory test results and register only measured memory-heavy tests in nextest configuration.
- [ ] Commit `Import bounded embedded scene images`, including any changed lock/notices.

### Task 12: Account for frames and unsupported content explicitly

**Files:** Create reader `src/model/frames.rs`, tests `tests/it/frames.rs`; extend placeholder dispatch and report wording. Update help limitations and mapping documentation.

**Interfaces:** `frames::plan(scene:&Scene, groups:&GroupPlan, budget:&mut Budget) -> Result<FramePlan,ImportError>`; frame assembly reuses Task 7 group safety rules. No renderer-level clipping change and no new document extension schema.

- [ ] Write `frames::{outside_children_are_not_lost, crossing_arrow_is_not_clipped, flattening_keeps_stacking, name_and_boundary_survive, embeds_are_inert}`. Assert counts for `scenejson_frame_clipping_approximated`, group coupling loss and unknown-type approximation; frame notes distinguish a boundary approximation from exact clipping support. Include child/arrow records before and after their referenced frame.
- [ ] Run `cargo test -p diacraft-scenejson --test it frames`; watch failures.
- [ ] Implement editable frame boundaries/names, safe group coupling only where it preserves order/relationships, and explicit flattening otherwise. Keep all contents, including those outside source bounds. Place newer sticky-note/unknown/embed types as editable inert boxes with preserved text/link where supported. Never execute HTML or fetch remote resources.
- [ ] Repeat reader/engine/UI scene tests; inspect a generated frame scene in the changed browser build. Record expected visual differences in the mapping docs; request maintainer acceptance before treating this approximation as closure evidence.
- [ ] Commit `Report frame and embedded-content approximations`.

### Task 13: Prove resource refusal and compatibility behavior

**Files:** Create reader `tests/it/{compatibility,hostile,work,memory,properties,fuzz}.rs`, `src/kani_proofs.rs`, `fuzz/Cargo.toml`, `fuzz/src/lib.rs`, `fuzz/fuzz_targets/{scenejson_read,scenejson_relationships}.rs`. Update test roots, testkit's hostile-door dispatch if adding this format there, and `.config/nextest.toml` only from measured memory peaks.

**Interfaces:** Consume `read_counted`, lowered `Limits` and generated records. Fuzz functions `exercise_read(data:&[u8])` and `exercise_relationships(data:&[u8])` are shared by deterministic tests and fuzz binaries. Match existing fuzz dependency pins (`libfuzzer-sys = "=0.4.13"`, `arbitrary = "=1.5.0"`) and nested workspace conventions; do not add nightly-only code to shipped crates.

- [ ] Write vectors for missing optional fields, version 1/2, both binding representations, deleted targets, escaped keys, duplicate consumed keys, ID collisions, invalid UTF-8/surrogates, overflow numbers, long unknown fields, reference cycles and every limit at/one past. Assertions include exact refusal-class/message words, deterministic warning order, no camera/settings changes and unchanged previous session. Add allocation-price checks covering escaped strings, map capacity, point lists, formula sharing and simultaneous source/model/finish memory.
- [ ] Run `cargo test -p diacraft-scenejson --test it compatibility` and each new hostile/work/property filter separately. Introduce the intended edge-case failures before fixes; do not add tests that merely restate implementation.
- [ ] Fix any failures at their owning boundary; add Kani harnesses for checked counters, coordinate conversion within the finite range and media size arithmetic. Add generated read/relationship fuzz recipes and corpus seeds in code. Child memory tests use the existing constrained-process pattern; wall-clock measurement remains ignored/manual.
- [ ] Run `cargo xtask fuzz-check`, `cargo xtask kani` when the approved tools are available, and reader/engine scene tests. Run each new fuzz binary with `-max_total_time=600` using the repository's documented nightly/sanitizer recipe and separate target directory. Capture actual commands, seed, result and failures; no type-check-only claim substitutes for ten-minute fuzz evidence.
- [ ] Commit `Harden scene import compatibility and resource limits` with explicit paths. If a tool is missing, report the blocked validation and leave its checkbox unchecked; do not install it without authorization.

### Task 14: Complete evidence, browser acceptance and merge gates

**Files:** Create `docs/scene-json-import.md` (user-facing mapping reference) and `docs/scene-json-import-evidence.md` (generated cases, commands and results). Update `README.md`, `docs/{architecture,editing-commands,cli,file-format-parity,target-app-parity,gaps,parity-checklist,parity-evidence,roadmap}.md`, help topic/tables, and `ROADMAP.md` only if a measured headline changes. No CI/deployment workflow edits.

**Interfaces:** No new production API. Consume the implemented feature and existing test/build/control/browser surfaces. Future executors create ephemeral generated input files outside tracked assets; evidence uses text and licensed original generated screenshots only if publication is needed and attribution is added.

- [ ] Establish acceptance tests before final fixes: generated mixed-content scene with two bound nodes, nested/flattened groups, Unicode labels, freehand, reused PNG/JPEG and a crossing frame arrow. Specify expected shape/text/connection counts, note classes and known visual differences in the evidence doc. Add missing regression assertions to the owning task's test module before correcting a failure.
- [ ] Run targeted tests, then discover normal dependents with `cargo tree -i diacraft-scenejson -e normal --workspace` and `cargo tree -i diacraft-engine -e normal --workspace`. Build and test all affected/dependent workspace packages; run:
  ```bash
  cargo build --workspace --locked
  cargo fmt --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo xtask ci
  ```
  Expected: every required step passes; explicitly record any optional Kani check skip and separate proof evidence. If the lock changed, run `cargo xtask licenses` and commit both generated notice files as required. Re-run only checks justified by later changes.
- [ ] Build the changed browser app with `cargo xtask site --web`; serve `dist/app` locally with the existing preview workflow or an authorized preview URL. Record commit/version, browser and font mode. In Chrome/Chromium and Firefox where available, test chooser/drop, report, selection/move/resize/retext, glue and labels, undo/redo, native save/download/reopen, PNG/SVG/PDF export, malformed/oversized refusal and unsaved-change cancellation. Inspect screenshots in light/dark UI, and confirm local settings are unchanged. Run `cargo xtask web-dpr dist/app` when available. Native control screenshots use `DIACRAFT_NO_SPLASH=1` and an unused loopback port with granted test roots; tests also isolate settings using `DIACRAFT_NO_PREFS=1`.
- [ ] Record `https://diacraft.app/` baseline build separately. Run the same browser checks there only after an authorized deployment reports a build containing this feature. Production availability is not permission to deploy, and an old build is not a failed feature test. If no containing build is deployed, mark production acceptance pending while retaining preview evidence. Do not upload supplied user files or claim untested systems passed.
- [ ] Update mapping/help/evidence and progress rows from actual results, retain all doc revision tables, run `cargo xtask docs`, `cargo xtask help check`, `cargo xtask parity --check`, `cargo xtask brands`, `cargo xtask assets` and `git diff --check`, then commit explicit documentation and regression paths as `Document verified scene import support`. Maintainer acceptance of frame/binding/appearance limitations and separately tracked follow-ups remains required for issue closure.

## Self-review and coverage

| Approved requirement | Tasks |
|---|---|
| Content recognition, compatibility and preallocation | 1, 2, 13 |
| Native geometry, source camera separation | 2, 3 |
| Text/styles/links/locks | 3, 9 |
| Session admission, report and memory ledger | 4, 13 |
| CLI/export/MCP | 5 |
| Desktop/browser chooser/drop/save lifecycle | 6, 14 |
| Hierarchy/stacking | 7, 12 |
| Paths, both bindings and edit persistence | 8, 9 |
| Freehand/media/frames/inert fallback | 10, 11, 12 |
| Native round trip and other saves/exports | 4, 5, 7-12, 14 |
| Fuzz/proofs/price/refusal tests | 13 |
| Help, parity evidence and browser/production distinction | 6, 14 |

Self-review checks: all design sections have owning tasks; shared function/type names are consistent; all five Review Focus items have named tests; each implementation task has red/green checks and an explicit-path commit; source-record structures and model caches are temporary and bounded. Exact library-call bodies, routine helper names and file splits inside an owning module are left to the implementer. No unimplemented behavior is approved by a placeholder task, no production deployment is authorized, and no completion evidence has been claimed by writing this plan.

## Execution handoff

Review this plan before implementation. The user has not selected an execution method.

- **Subagent-driven:** one implementer and independent review per task, followed by a branch review; useful for independently checking parser budgets and relationship preservation.
- **Native:** the current agent implements sequentially with one independent branch review; less context overhead but later independent feedback.

Recommendation: subagent-driven execution because this importer accepts hostile JSON/media and has several persistence-sensitive relationship boundaries. Begin execution with the applicable Superpowers execution and isolation skills. Keep work on an isolated branch/worktree, do not alter CI, and do not push/merge/deploy or close the issue without the relevant authorization and evidence.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-06 | major | Planned fourteen test-first tasks from the approved design, including preview and deployed browser acceptance |
