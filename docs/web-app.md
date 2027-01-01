# DiaCraft web app

The web app is DiaCraft's editor window in a browser tab, at `https://diacraft.app/`. `apps/diacraft-web` starts the window, `DiacraftApp`, on a canvas through eframe's web runner. It draws with WebGPU where the browser has it and with WebGL 2 where not. [The website notes](website.md) cover the pages of `https://diacraft.dev`, which link the app.

## Build and check

`cargo xtask site --web [--dist DIR] [--out DIR] [--app-out DIR] [--app-url URL] [--stencils DIR] [--module FILE]` builds both sites:

1. It runs `cargo xtask site`, then copies `site/` into the pages' folder (`dist/site`, or `--out DIR`) and checks the copy.
2. It runs `trunk build --release --locked` in `apps/diacraft-web`, or takes a finished build from `--dist DIR`.
3. It makes the app's folder (`dist/app`, or `--app-out DIR`), adds the stencil files ("Stencil files") and checks the folder.
4. It reads the function names of the module cargo built: `wasm32-unknown-unknown/web/diacraft-web.wasm` of the target folder, or `--module FILE`.

`--app-url URL`, or `DIACRAFT_APP_URL`, sets the app's address for a preview: an HTTPS address, `http://localhost:PORT` or `http://127.0.0.1:PORT`. The two folders are two deploys, so neither may be inside the other. A folder under `dist/` from an earlier run is cleared, and any other full folder is refused.

**Tools.** `trunk` 0.22.2, `wasm-bindgen` at the version of its crate in `Cargo.lock`, and binaryen's `wasm-opt` at the version `Trunk.toml` names (`version_133`). Install them with `cargo install --locked trunk@0.22.2` and `cargo install --locked wasm-opt@0.133.0`. The release workflow installs their release archives, each checked against a SHA-256, and `integration-tests/xtask/it/site/web_site.rs` holds its versions to the lock and `Trunk.toml`.

`cargo xtask web-dpr` drives the built app in Chrome: the canvas's size ("The canvas and the device pixel ratio"), the card of "When the program stops", and the recovery copy of a tab that closed.

**No folder of the builder.** A panic says its source file, so a module built plainly names the home folder of whoever built it some seven hundred times. The command gives Trunk's build a `--remap-path-prefix` for each folder that stands before a crate's own, and such a path begins at the crate's name and version. The flags go in `CARGO_ENCODED_RUSTFLAGS`, with those of `.cargo/config.toml`, so the command takes no other `RUSTFLAGS`. `trunk build` run by hand keeps the folders in (`xtask/src/site/web_build.rs`).

The command is no step of `ci`, where `cargo xtask wasm` compiles the app. A warm build takes about 40 seconds, a cold one a few minutes (fat LTO).

**The page.** trunk starts the app with an inline script, which the app's content security policy refuses. The command replaces it with `start.js`, the loader, loaded by `src`; the styles are `apps/diacraft-web/page.css` for the same reason. The start page, `apps/diacraft-web/index.html`, has its own title and description. The command adds the canonical address, the `og:*` and `twitter:*` tags and a `WebApplication` block of structured data. It also writes `robots.txt`, a `sitemap.xml` of the one address and `social.jpg`. `seo::check_app` holds them.

## Loading in parts

`cargo xtask site --web` cuts the module into parts of at most 8 MiB, named `parts/diacraft-web-N-<16 hex digits of its SHA-256>.wasm`. The `.wasm` ending makes Cloudflare compress them. `manifest.json` gives the module's size and SHA-256, and the file, size and SHA-256 of each part and asset.

`start.js` is `apps/diacraft-web/loader.js`, the site's one script that is not generated. It fetches the parts in parallel and has the browser compile them with `WebAssembly.compileStreaming` while bytes arrive. It holds each part to its length and, with `crypto.subtle`, to its SHA-256. The program starts only when every part has passed.

A part that is missing, wrong, an HTML page or stalled for 30 seconds is told in words with **Try again**. A bad manifest or glue is told the same way. The loader takes at most 64 KiB of manifest and 16 parts and 64 MiB in all, and only plain file names of its own folder. The page preloads the manifest and the parts, so the load is 11 requests, all to the app's own address. A progress bar shows the bytes until the first frame.

## When the program stops

The web build ends at a panic (`panic = "abort"`), so a fault stops the whole program. Its own code cannot be trusted to draw then, so the loader shows a card of `index.html` over the dimmed canvas:

- **DiaCraft stopped working**, and what is lost. Where the program told the time of its newest recovery copy, the card says that a copy from that time is kept. A reload opens it, and later changes are lost.
  Else the card says to reload the page, which offers a copy of your drawing if DiaCraft kept one. Other changes you had not saved are lost.
- **What it said:** the panic's words, as one line of at most 300 characters. Another trap has no such line.
- **Reload**, which has the keyboard. The browser does not ask about unsaved changes, since the program can save nothing.
- **Report the fault**, a link that opens a new issue of the project in a new tab. Nothing is filled in or sent.

The loader takes a `WebAssembly.RuntimeError` for the program's end. It takes too deep a recursion for it too, when the stack names `wasm`. Every other error stays in the console, and a second fault changes nothing. The canvas is `inert` and the program hears no more keys. The card's words are English.

A panic hook (`apps/diacraft-web/src/stopped/web.rs`) leaves the words in `window.diacraftStopped`. eframe's runner keeps that hook and calls it.

## Data outside the module

The window fetches these files from the app's folder when it first needs them, through an `AssetHost` (`crates/ui-egui/src/host/asset_host.rs`; the page's side is `apps/diacraft-web/src/assets/web.rs`). Each has a hashed name.

| File | Size | Fetched when |
|---|---|---|
| Splash picture | 0.20 MiB | the program starts |
| The list of shapes, `stencil-masters-<16 hex>.txt` | 2.21 MiB, about 0.31 MiB as it is sent | always, from the window's second frame |
| Cover | 2.29 MiB | the File view first shows Home |
| Licence list, `THIRD-PARTY-LICENSES-WEB.txt` | 0.21 MiB | the licence window first opens |
| Help topics, `help-en-<16 hex>.md` | at most 4 MiB | the Help pane first draws, in a window whose language has no translated Help |
| Help topics of a language, `help-<code>-<16 hex>.md`, one for each language with translated Help | at most 4 MiB | the Help pane first draws in that language, in place of the English file |
| English dictionaries (`en-us`, `en-gb`, `en-ca`, `en-au`) | about 0.51 MB a pair | a check meets text in that English |
| Interface catalogs, `catalog-<code>` | | the window shows that language |
| Japanese typeface, `noto-sans-jp-<16 hex>.otf` | 1.44 MiB | the window shows Japanese, with its catalog |
| Simplified Chinese typeface, `noto-sans-sc-<16 hex>.otf` | 1.51 MiB | the window shows Simplified Chinese, with its catalog |
| Handwriting typeface, `caveat-<16 hex>.ttf` | 0.28 MiB | once a session: a page on view, or its background, is handwritten or has a text in the face, or a person picks it in the Font box |
| Five illustrations, such as `empty-start` | | their place first shows |
| Template pictures, `template-previews-<16 hex>.bin` | 0.18 MiB | the File view first shows the New tiles |

`cargo xtask site --web` makes the help files. The English one holds the topics of [`help/topics/`](../help/topics) as they are written. A language's file holds every topic translated with the catalogs of `i18n/help/<code>/`, written back as Help Markdown, with the English title and keywords beside its own, and the list of the topics that are still English.

The manifest gives each file a size limit and a SHA-256. The window reserves the memory with `try_reserve_exact` before it reads, stops at the size and holds the whole to its digest. While a file is on its way, the window shows a placeholder or **Loading help...**, and English until a catalog comes, and for Japanese and Simplified Chinese until the typeface has come too, so that no letter is a box. A file that cannot be had is said in words, with a way to try again.

**The list of shapes** is the whole stencil index as text ([Architecture](architecture.md), "Built-in stencils"). `cargo xtask site --web` writes it from `crates/engine/stencil-index` (`xtask/src/site/stencil_rows.rs`). The module holds each stencil's first line, the rows of Basic Shapes, Basic Flowchart and the line ends, and a mark of the file, so a file of another version is refused. The window asks for it whether or not a person needs it yet, and until it is here:

- The window draws, and the two built-in stencils and the names in More Shapes work.
- Opening a file, a template or a recovered drawing waits, and so does pasting shapes of another drawing or a diagram. Without the list, a shape of a built-in stencil would be taken for a foreign one and saved so. The card says "Loading the list of shapes for notes.vsdx…", with **Cancel**.
- A command that needs a shape of another stencil waits as it does for a stencil's file, with "Loading the list of shapes…" in the status bar.
- A search shows what it found in the built-in stencils and "Searching the other stencils…", and goes on when the list has come.

If the list cannot be had, each of these says "The list of shapes could not be loaded. Check the connection and try again, or reload the page." Asking again fetches it once more: the search has **Try Again**, and so has a stencil's title.

Until the handwriting typeface has come, each text of a drawing stands in its own face. If it cannot be had, the status bar says so once. The window asks again for a print or an export, and in the next session.

A print, an export and a picture copied for other programs wait for the face when their words are drawn in it, and so does the print preview of such a page. A card says what waits, with **Cancel**, and the window stays usable. When the face cannot be had, the card offers **Try Again**, **Use Stand-in Typeface** and **Cancel**.

An export is of the drawing as it was when asked for. What waits still goes out when its drawing is behind another tab or closed, but a cut then takes nothing off the page. A browser may refuse a copy made after a wait: the status bar then says so.

The template pictures are one file of the pictures of `crates/ui-egui/previews/`, with a header that names each one (`crates/ui-egui/src/backstage/template_previews/pack.rs`), at most 1 MiB. While it is on its way, and when it cannot be had, a tile shows the diagram of a template with no picture, with no notice.

**Language data.** The dictionaries and catalogs come from the craft-i18n checkout that `CRAFT_I18N_DIR` names. A build without it says English proofing is not available in this build. `CRAFT_I18N_REQUIRED=1`, which a release sets, refuses such a build.

**Kept inside the module.** The fonts Ubuntu Light and Hack, compressed with Brotli (0.27 MB, 0.67 MB unpacked): Ubuntu Light draws the first frame, and Hack's bytes are in a crate's source. Each is unpacked the first time the window asks for it. It carries no Japanese, Chinese or handwriting typeface: the window fetches the one that is needed.

These are deflated in the module and unpacked when first asked for:

- the tables of the help tree (tips, map and sections), about 76 KB for 287 KB of text;
- the tips of the general shapes' handles, about 22 KB for 166 KB;
- the browser's half of the stencil index, about 18 KB for 89 KB;
- four small tables of the stencils (cloud import keys, former identities, search words, identities of the bundled stencils), about 35 KB for 148 KB;
- the names of draw.io's library shapes, about 8 KB for 48 KB;
- the kinds of the reasons an `.odg` save is refused for, about 8 KB for 28 KB.

The desktop programs keep all the data inside, the templates' pictures too, which `cargo xtask previews` holds under 600,000 bytes.

## Stencil files

Only Basic Shapes, Basic Flowchart and the hidden line ends are built into the module. Of the others it holds the names, and the page fetches the list of their shapes ("Data outside the module"). Every other built-in stencil is one file of the app's `stencils/`, named `<id>.<16 hex digits of its SHA-256>.diacraft-stencil`: 274 files, 13.95 MB in all. The window asks through a `StencilHost` (`crates/ui-egui/src/host/stencil_host.rs`; the page's side is `apps/diacraft-web/src/stencils/web.rs`).

- A file is fetched when a person first opens its stencil, or a command needs one of its masters. At most four fetches run at once.
- An opened drawing's stencils follow, one at a time, while fewer than four files are on their way.
- **File > New** from a template waits for its files with a card ("Loading 3 stencils for Office Layout…") and **Cancel**. Finish in the template setup, an import of an organization chart into the open drawing, and a draw.io diagram that uses a master, opened or pasted, wait the same way. Cancel on an import's card goes back to its dialog, and Cancel on a paste's card pastes nothing.
- A command that needs a missing file says "Loading Arrow Shapes…" in the status bar, and runs when the file arrives.

The name, size and SHA-256 come from the engine's stencil index, so no stencil file is asked for before the list of shapes is here. The window checks them as it reads, and the engine again before it parses. A failure is said in words, such as "Arrow Shapes could not be loaded: the server answered 404.", and **Try Again** asks once more. Basic Shapes, Basic Flowchart and the drawing work with no network.

**The folder check.** `cargo xtask site --web` copies the files from the stencil generator, or from `--stencils DIR`. It holds `stencils/` to the committed index, `crates/engine/stencil-index`: every file there with its size and SHA-256, no other file, and none over 4 MiB (`xtask/src/site/stencil_dir.rs`). The web download holds `stencils/` too ([Releasing](releasing.md), "The web download").

**The builders' code.** The code that builds those masters compiles only with the engine's feature `stencil-tables`. A web crate that turned it on would add 1.4 MB unseen. `site --web` reads the `name` section of the module and fails on any function of the 61 modules the generator lists in `builders.txt`.

## A missing file

The app's folder holds `404.html`, a copy of `apps/diacraft-web/404.html`: the heading "This page is not here" and a link to the app. It loads and runs nothing. Without it, Pages answers a missing path with the start page and a 200 ([Serving Pages](https://developers.cloudflare.com/pages/configuration/serving-pages/)). With it, a stencil file that a deploy left out answers 404, and the window says so. The site build refuses an app folder without the page, and `cargo xtask deploy-check` fails unless a stencil file no release has answers 404.

## Size and budget

Cloudflare Pages refuses any file over 25 MiB. `cargo xtask site --web` fails for:

- a part of the module over **8 MiB**;
- the module over **42 MiB** in all (44,040,192 bytes);
- a stencil file or any other file of the app over **4 MiB**.

The module holds the names of each command's parameters and whether each may be left out, and not the prose that describes them, which only agents and the command line read.

The budget of 0.3.1 is 42 MiB, the owner's decision of 2026-12-28: every feature stays in the browser version, the whole of drawing and editing with it, and `wgpu` draws it. At each release candidate the budget is set to the next whole MiB above the candidate's module.

Measured on 2026-12-25, with a first visit at 20 Mbit/s:

| Module | Bytes | MiB | First visit |
|---|---|---|---|
| 0.3.0 | 33,489,411 | 31.94 | 4.4 s |
| 0.3.1 on that day, drawn with `wgpu` | 40,241,888 | 38.38 | 5.2 s |
| the same, drawn with WebGL 2 alone (eframe's `glow` renderer) | 38,571,817 | 36.78 | 5.0 s |

On 2026-12-31, with the second pass of `wasm-opt`, the module of 0.3.1 has 43,735,514 bytes (41.71 MiB). Its first visit is not measured.

The module fits the budget with both renderers. 0.3.1 stays with `wgpu`: on a page of 20,000 shapes `glow` had slow frames more often while the page was moved, on one Linux machine. Before a later release changes to `glow`, it is measured again, in Firefox and Safari too.

**When it is measured.** Once for each group of changes, before the group is merged, and once for each release candidate, always built as `cargo xtask site --web` builds it. No check of a branch or a pull request builds the module that way, so none of them says that it has outgrown its budget: the build of the two sites is the first that fails. A thousand lines of Rust add about 50,000 to 65,000 bytes.

The budget is time to load, not the file limit: a larger module still deploys, in up to 16 parts.

**If the module outgrows its budget,** take a reader or writer the browser version can do without out of the web build, or move to opt-level `s`, or tell the owner.

**What is not in the module.** Data the first picture does not need is fetched, and the tables that stay are deflated in it ("Data outside the module").

**How the build keeps it small.** The `web` profile (`[profile.web]` in `Cargo.toml`, named in `index.html`) uses opt-level `z` and fat LTO, and `wasm-opt -Oz -Oz` follows, the same passes twice. One build measured at each step, before the passes ran twice:

| Step | Bytes | MiB |
|---|---|---|
| `release` profile (opt-level 3, thin LTO), with the names section | 35,039,386 | 33.42 |
| the same after `wasm-bindgen` | 26,870,644 | 25.63 |
| the same with `wasm-opt -Oz` | 25,509,464 | 24.33 |
| `web` profile at opt-level `s`, with `wasm-bindgen` and `wasm-opt -Oz` | 21,224,304 | 20.24 |
| `web` profile at opt-level `z`, with `wasm-bindgen` and `wasm-opt -Oz` | 20,634,896 | 19.68 |

`wasm-opt --all-features` was rejected: it lets the optimiser use every proposal (atomics, SIMD, garbage collection, memory64).

`wasm-opt --reorder-functions` was rejected: measured on 2026-12-26, it makes the module 463,000 bytes smaller and its download with Brotli 273,000 bytes larger.

**One font stack.** The app's text crates, egui's `epaint` and the PDF writer share one version of `skrifa`, `read-fonts`, `harfrust`, `font-types`, `vello_cpu`, `vello_common` and `fearless_simd`. Three stacks cost 2,433,994 bytes more. Keep `cargo tree -d` for the web target free of them.

**One copy of the sort.** The standard library writes its sort out again for each element type and comparator, 3 to 5 KB each time. Where a path is not hot, call `diacraft_sort::SharedSort` (`shared_sort_by_key` and the like). Collect cells with `diacraft_doc::cells_of` and JSON objects with `diacraft_engine::json_object`.

## What the check holds

`xtask/src/site/app.rs` and `parts.rs`, tested in `unit-tests/xtask/src/site/app/tests.rs` and `unit-tests/xtask/src/site/parts/tests.rs`, hold the app's folder to these rules:

- Every file the page loads exists, nothing leaves the folder, and nothing is inline.
- No file is over its limit or budget.
- The manifest agrees with the folder, the parts joined are the module, and nothing else is in `parts/` or `assets/`.
- The page preloads the manifest and the parts, and nothing else.
- The module holds no path into a home folder: no `/home/`, `/Users/` or `C:\`.
- The module's memory is not shared: the build uses no threads, so no cross-origin isolation headers are sent.
- The JavaScript has no `XMLHttpRequest`, `WebSocket`, `sendBeacon`, `EventSource`, `eval` or `new Function`, and no other site's address.
- The page, script and style name no vendor.
- `_headers` is the app's own ("Headers") and keeps exactly the hashed files for a year ("Caching").

The module's own text is not scanned for names: it carries format namespaces and licence texts, as the desktop downloads do (`docs/gaps.md`, J6).

## Headers

Each site has its own `_headers` file. The pages' is `site/_headers`, and `cargo xtask site` refuses in it a rule for an app path. The app's is `apps/diacraft-web/_headers`, with one policy for every path:

```text
default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; connect-src 'self'; img-src 'self'; style-src 'self'; manifest-src 'self'; frame-ancestors 'none'; object-src 'none'; base-uri 'none'; form-action 'none'
```

`'wasm-unsafe-eval'` lets WebAssembly be compiled and nothing else evaluated. `connect-src 'self'` lets the page fetch its own files only, where the pages' policy allows GitHub's API too. Six rules, `/parts/*`, `/assets/*`, `/stencils/*`, `/diacraft-web-*.js`, `/page-*.css` and `/diacraft-icon-256-*.png`, keep those files for a year. The other headers are the pages'. `Referrer-Policy: no-referrer` on the pages means the app is not told where a visitor came from.

## Caching

**The rule.** A file is kept for a year (`public, max-age=31536000, immutable`) if and only if its name is the hash of its own bytes, and no other file is kept. A release reaches a visitor on the next visit, and an unchanged file is never sent twice. A name is a hash in these forms, with the first digits of the file's SHA-256:

- `<stem>-<16 digits>.<ext>`: the parts, the data, the glue, the style and the icon;
- `<stem>.<12 digits>.<ext>`: the pictures of `assets/hashed/`;
- `<stem>.<16 digits>.diacraft-stencil`: the stencil files.

Trunk hashes the glue, style and icon in its own way, so `cargo xtask site --web` renames them by SHA-256 (`rehash` in `xtask/src/site/app.rs`).

**Not kept.** The pages, the loader, the manifests, `styles.css`, `download.js` and the icons without hashes cost one small conditional request each. So do the glue's snippets (`snippets/eframe-<hash>/inline0.js`), whose folder's hash is of the crate, not the file.

**What Cloudflare documents** ("Serving Pages" and "Headers", read 2026-11-23): static requests are free and unlimited, Pages answers `304` to a matching `If-None-Match`, and a file gets `max-age=0, must-revalidate` unless `_headers` says otherwise. Pages serves Gzip and Brotli. A path gets the headers of every rule that matches it, and a repeated header is joined with a comma.

**The check** (`xtask/src/site/cache.rs`, tests in `unit-tests/xtask/src/site/cache/tests.rs`) reads `_headers` as Pages applies it. For each file and each address it is served at, it fails when:

1. a file not named by its own hash is kept;
2. a file named by its own hash is not kept for a year;
3. two rules give a file two `Cache-Control` values;
4. a page has no content security policy, two, or another than its site's.

The deploy check of 0.2.0 showed that Pages reads a splat in the middle of a path (`/page-*.css`) as the check does ([Website](website.md#the-check-after-a-deploy)).

## Hosting the app on another server

The release holds the app as `diacraft-<version>-web.zip`, for any folder of a person's own server. It holds the deployed files, less `_headers`, `.well-known/`, `robots.txt`, `sitemap.xml` and `social.jpg` ([Releasing](releasing.md), "The web download"). Every file is named from the page's own address (`./name`), and the web app manifest's `start_url` and `scope` are `./`, with no `id`. `cargo xtask site --web` refuses anything else. A server must send `.js` files as JavaScript. The zip's `README.txt` and the browser page's "Host it yourself" say what else helps.

## What the browser version lacks

- **Files.** A drawing too large for the browser's memory is refused in words: a read may hold 1 GiB, where the desktop's may hold 2.6 GB. The browser may clear what it keeps for the page, the recovery copies too ("Recovery copies"; `docs/gaps.md` J5).
- **Printing.** A page cannot reach a printer, so the Print view offers Save as PDF and says so.
- **Fonts.** Only the typefaces built in: Hack and Ubuntu Light for the window, and DejaVu Sans, which two of DiaCraft's five themes name. The window also draws in DejaVu Sans what Hack and Ubuntu Light lack, Arabic and Hebrew among it. A window shown in Japanese or Simplified Chinese fetches the typeface for that language from the site and draws the drawing in it too. A window in another language fetches none, so Japanese or Chinese text in a drawing shows as boxes there. Caveat, the handwriting face, is fetched when a drawing needs it.
- **The control channel, the CLI and the MCP server.** They need a program that runs on the computer.
- **Threads.** The window draws, reads and snaps on one thread.
- **The window frame.** The page is the window.

## Files in the browser

A tab has no paths, so the engine keeps files in memory (`crates/engine/src/io/disk/memfs.rs`). The page stores a chosen file under `/web/N/name`. A name longer than 160 bytes is cut before its type, and a cut never gives a file another type (`crates/ui-egui/src/host/file_host/file_place.rs`). A character that a file name cannot hold becomes `_`.

The card that asks for a name, and the Run Report step, show the name the file will have, and why, as soon as it is not the name in the box (`name_note.rs`). A name that `place` changed is marked in the number of its place (`/web/Nc/name` for a cut, `/web/Nr/name` for a replaced character), so that the notice of a download says the name. A file written in place keeps the name the person chose, and nothing is said.

The commands read and write it there with the desktop's budgets and refusals. The window gets the page's side as a `FileHost` (`crates/ui-egui/src/host/file_host.rs`; the page's is `apps/diacraft-web/src/files/web.rs`).

- **Choosing.** The File System Access API where the browser has it, else a file input. A file dropped on the page is judged before a byte is read, and one that waits behind a question takes no work of the window until the question is answered.
- **Judging.** A file is judged from its size (`memfs::admit`) against the web budget of 1 GiB (`diacraft_vsdx::WEB_MAX_MEMORY`). The store holds at most 64 files and 768 MiB.
- **Handing over.** A download, or a write in place to a file chosen with the File System Access API. A failed write is downloaded instead, and said. While the browser takes a saved file, no tab switches and none closes, and the words name the drawing. A save that failed or was given up leaves it unsaved.
- **Several drawings.** Each drawing has a tab. Files dropped together open in tabs in the order dropped, one read after the other. The page lets go of a file once it is read, or refused. A drawing that closes lets go of its file handle too. The page keeps at most 32 handles.
- **Memory.** All drawings share the one budget. A drawing that does not fit is refused in words, and with several open the words say that closing a drawing makes room. The module's memory never shrinks: closing gives its room to the next drawing, not back to the browser.
- **Work.** Reading and exporting run on the page's thread, one frame after the progress card is drawn.
- **Process documents.** The engine of the browser version writes a process document as a web page or a PDF, as on a desktop ([process documentation](commands/diagrams.md#process-documentation)). It writes no Word document: **Word** of the Export group is greyed and says why, and a `.docx` path is refused. The desktop version writes Word too.

**Measured** in headless Chrome 158 and Firefox 160 on Linux. `.vsdx`, `.diacraft` and `.odg` drawings were opened, edited, saved and read back; export, the print's PDF, stencils, pictures and a dropped file worked. Seven hostile files were refused in words, and no request followed the load. Drawings of up to 20,000 shapes opened (peak 489 MiB); 40,000 shapes were refused with "There is not enough memory to open ...". `.cargo/config.toml` gives the module 8 MiB of stack as a margin. Not run: the real File System Access dialogs, other browsers and systems, phones and a real GPU.

## Recovery copies

A drawing with unsaved changes is copied into the browser's database from time to time, with the words of a text box that is still open. After a crash, a closed tab or a browser that ended, the next visit lists the copies in the card Recover drawings. What is in a copy, when one is written and what is said are the window's ([Recovery in the browser](commands/file.md#recovery-in-the-browser), [Recovery copies](architecture.md#recovery-copies)). The page's side is `apps/diacraft-web/src/recovery_store.rs`, over `browser_store.rs`.

- **Where.** The database `diacraft` (IndexedDB) has two stores with one key, the copy's id, `recovery-<milliseconds>-<random number>`. `recovery` holds `{info, bytes}`: the details as JSON text, and the drawing as a `.diacraft` file. `recovery_info` holds `{info, length, written}`, so a list reads no drawing. One transaction writes both, so a copy is there whole or the one before it is. Any other key is left alone.
- **Nothing drawn, nothing kept.** The first change to a drawing makes the database. A list that finds none has the browser undo the making.
- **Limits.** A copy holds at most 64 MiB. There are at most 32 copies and 160 MiB of them. The oldest go for a new one, and never one that a page holds. Each start takes away the copies older than 30 days. A browser that is full says so (`QuotaExceededError`), and the window then gives up its oldest copy and tries once more.
- **Two tabs.** A page holds a lock of the browser (`navigator.locks`) named by the copy's id for as long as it lives. The browser lets go of it when the page ends, however it ends. The list leaves held copies out. Opening or discarding a copy asks for its lock first, and one that is held elsewhere says "This drawing is open in another tab." A browser without locks goes by the time in `recovery_info`: the page writes it each minute, and a copy whose time is under three minutes old counts as held.
- **A page that goes.** A hidden page (`visibilitychange`) and one that is being closed or left (`beforeunload`) write at once what no copy holds, inside the event. The browser may end the page before it has ended the write, so nothing promises that last copy.
- **What is being typed.** A page that is being closed or left first ends what is typed, in a text on the page or in a box of a pane, as one undo step. So the copy holds it, and a person who stays finds it in the drawing. A value that is refused leaves the old one in both. A page that is only hidden ends nothing: the open text keeps its cursor, and the copy is without it.
- **The Back button.** A page that the browser had put aside and shows again (`pageshow`) asks for its locks again. A copy that another page opened meanwhile stays that page's, and this one writes a copy of its own.
- **Not to be offered again.** After Don't Save or a save, the id goes into the `localStorage` key `diacraft.recovery.gone` at once, at most 64 of them. The next list leaves those copies out and takes them away, and the key goes with the last of them.
- **How long they stay.** The page asks for no lasting storage. The browser may clear the copies when its disk is full, a private window drops them when it closes, and clearing the site's data removes them. Safari removes what a site keeps once a person has used the browser for seven days without a visit to the site.

- **A slow disk.** The page waits a minute for the browser to open the database, then counts it as refused for the visit. A page that ends before the first opening has ended leaves no copy.

**Measured** in headless Chrome 159 on Linux, on a drawing of one shape. Firefox, Safari and a phone were not tried.

| What happened | What the next visit offers |
|---|---|
| Nothing was drawn | Nothing, and the browser's storage is empty |
| The tab was left, and the browser's question answered with Leave | The drawing as it was 0.1 s after leaving |
| The hidden tab's process ended | The drawing as it was when the tab was hidden |
| The browser was killed 1.5 s after the tab was hidden | The same |
| Two tabs with a drawing each, and one ended | The drawing of the tab that ended |
| A private window | Its drawings, until the window closes |
| The site's data was cleared under an open page | The drawing, once it was changed again |
| 10 MB of storage, all used | The copy before that. The window says that there is no room for a new one |

A record of 60 MiB came back byte for byte. It took 0.4 s to write and 0.3 s to read, and 5 to 28 s to write when two tabs wrote one each on a busy disk. The first opening of the database took up to 18 s there.

## Load times

Measured in headless Chrome 158 and Firefox 160 on Linux, through a server that applied `_headers` as Pages does, with Brotli at quality 5. *Fast 4G* is 9 Mbit/s and 60 ms, *Slow 4G* 1.6 Mbit/s and 150 ms, *LAN* no limit and 20 ms. Times are milliseconds to the first frame, medians of three to six loads; *cold* is a fresh profile. "One file" is the module served whole, 21.0 MB with its data inside; "parts" is the loader, 18.2 MB in three parts.

| | Chrome, one file | Chrome, parts | Firefox, one file | Firefox, parts |
|---|---|---|---|---|
| Fast 4G, cold | 8,003 | **5,972** | 8,102 | **5,964** |
| Fast 4G, warm | 290 | 287 | 431 | 394 |
| Slow 4G, cold | 43,323 | **31,536** | | |
| LAN, cold | 654 | 626 | 394 | 408 |
| LAN, warm | 252 | 292 | 264 | 287 |

The parts send 24.9% fewer bytes (6,398,387). A cached visit on a fast link starts a little later in parts, by 23 to 100 ms. A module compiled from the loader's stream has no address, so the browser cannot keep its compiled code; the owner chose parts (`docs/gaps.md`, J7). Each fault the server made (a part missing, changed, cut or stalled; a bad manifest) was told in words with **Try again**.

## Settings in the browser

Everything stays on the person's own computer: drawings in the page's memory, their recovery copies in the browser's database, settings in the page's `localStorage`. The program sends none of it anywhere.

- **Settings.** The text of `config.toml` as the key `diacraft.config`, within 1 MiB, never a drawing. A text that is not read (not TOML, over 1 MiB or with more than 256 top-level keys) is copied to `diacraft.config.broken` before a save writes over it. The copy is outside the 1 MiB. When the browser will not take it, the settings of the run are kept in memory only, as on the desktop when a file cannot be moved aside.
- **What the window writes.** The settings a person changes, the last five commands run from Search, as command ids, and the last sixteen characters put into text from the Symbol list. Opening writes nothing for a person with nothing stored.
- **The last version seen** (`interface.last_seen_version`), so the status bar says once that DiaCraft was updated.
- **Word lists.** `diacraft.proofing.<folder>/<name>`, written when a word is added, within the same 1 MiB.
- **My Shapes.** `diacraft.myshapes/<name>`, within 2 MiB of their own (`apps/diacraft-web/src/my_shapes.rs`). A write past it is refused in words.
- **The browser's database.** The database `diacraft` (IndexedDB, `apps/diacraft-web/src/browser_store.rs`) is for data too large for `localStorage`. It holds the recovery copies and nothing else ("Recovery copies").
- **Copies not to be offered again.** `diacraft.recovery.gone`, the ids of recovery copies that are on their way out.

`site/privacy.html` (`#browser-storage`), `site/browser.html`, `site/features.html` and the home page say this, and `integration-tests/apps/diacraft-web/it/storage_words.rs` holds them to it. **Measured** in Chrome 158 and Firefox 160: the page makes eleven requests at the load, all to its own folder, and later asks only for the files a person reaches. With no setting changed and nothing drawn, every browser storage was empty and the policy raised no violation.

## Browsers

WebAssembly and WebGL 2 are required; WebGPU is used where there is an adapter. The app was run headless in Chrome 158 and Firefox 160 on Linux, with software graphics: it drew, connected and typed, and took a random run of 400 actions with no error. No script has run it in Safari, Edge, on Windows or macOS, on a phone or tablet, or on a real GPU. [Platform parity](hardware-parity.md) records a check by hand on one phone.

## The canvas and the device pixel ratio

Chrome's device emulation (`Emulation.setDeviceMetricsOverride`, used by DevTools' device mode and Lighthouse) reports the canvas's pixel box in CSS pixels. eframe took those for device pixels, so at a ratio of 2 the window used half the page. Real browsers report device pixels and were right.

**The guard.** `apps/diacraft-web/src/canvas_size.rs` (`correction`) gives the canvas's pixels when they are more than 3 pixels off its CSS size times the ratio. `apps/diacraft-web/src/canvas_size/web.rs` sets them in that frame and logs one warning. It writes nothing when they are right, because setting a canvas's size clears it.

**The check** is `cargo xtask web-dpr [DIR]` (`xtask/src/site/dpr.rs`). It serves `dist/app`, or DIR, and drives a headless Chrome (`CHROME`, `CHROME_ARGS`) over the DevTools protocol. It loads a desktop page at ratios 1 to 3, a phone page and a resized app. It fails when the canvas's pixels are off by more than 3. Then it throws errors at a started page and reads the card of a stopped program.

Last come the recovery copies. These visits drew nothing, so the browser's storage must be empty. The check then draws, hides the page and ends the tab. The next visit must list the copy, which the check discards. It needs Chrome, so it is no step of `ci`: run it after a change to the web shell, the canvas size, the loader, the card or the recovery copies.

## Keys

A browser tab keeps some keys and never passes them to the page, such as Ctrl+N, Ctrl+T and Ctrl+W (Command on a Mac). In a window of its own, or in full screen with the keyboard locked, the page gets them.

**A window of its own.** The web app manifest is `apps/diacraft-web/diacraft.webmanifest`, with `display: standalone` and no service worker. `xtask/src/site/web_manifest.rs` holds it to its keys. Where the browser offers to install, the File view's Home page has **Open in its own window** (`app.ownWindow`), which shows the browser's prompt. Elsewhere it says what to do: in Safari, File, then Add to Dock; Firefox has no such windows on Linux or macOS.

**The keys taken.** eframe's runner prevents only Ctrl+O, Ctrl+P, Ctrl+S, the arrows, Tab, Backspace and Space. So a handler of the page calls `preventDefault()` on every chord of the command key, and every function key, that a window command has (`shortcuts::keys_to_take`). Ctrl+C, Ctrl+X and Ctrl+V stay the browser's, for its clipboard events. An extra Alt is not taken, and AltGr still types its character.

- **Ctrl+N** is New. In a tab, the Blank drawing tile's tooltip says Ctrl+N belongs to the browser there.
- **Ctrl+W** closes the tab of the drawing in front, as on the desktop, after its question. With one tab it is **Close** (`app.closeWindow`, the browser version only): it asks about unsaved changes, then calls `window.close()`. If the browser keeps the tab, the status bar says so.
- **Ctrl+Tab** shows the next drawing tab. A browser's own tab keeps both Ctrl+Tab and Ctrl+W, and Ctrl+F6 goes round the drawing tabs there. The tip of the cross of the tab in front says who has Ctrl+W.
- **Ctrl+F4** closes the tab in front where the page gets it. Whether a browser keeps it in a tab is not measured.

**Full Screen** on the View tab (`window.fullScreen`, DiaCraft's own) asks for full screen with the keyboard locked. The status bar says "Full screen. Hold Esc to leave it." A second press, or Esc held for about two seconds, leaves. On the desktop the box is disabled.

**Leaving the page.** `apps/diacraft-web/src/page/web.rs` puts a `beforeunload` handler on the page while something would be lost. That is an open drawing, in front or behind, a stencil being edited or a master window with unsaved changes, or a file of an export or a report on its way. Words in an open text box that the drawing does not hold yet count too. The browser then asks before the tab is closed, reloaded or left. A saved, new or empty drawing has no handler (`LeaveGuard`, `apps/diacraft-web/src/page.rs`).

**Close** asks DiaCraft's own question about each unsaved drawing and takes the handler off, so the browser does not ask a second time.

The handler also has the window write what no recovery copy holds. A person who leaves all the same is offered the drawing at the next visit ("Recovery copies").

**Scroll Lock.** The event of an arrow key, Page Up or Page Down says whether Scroll Lock is on (`apps/diacraft-web/src/scroll_lock.rs`). While it is, these keys scroll the drawing and what is selected stays.

**KeyTips.** **Alt+Period**, or **Control+Period** in a browser on a Mac, shows and hides the ribbon's KeyTips. Alt and F10 alone are taken only for a browser listed in `ALT_KEYS_SAFE` (`crates/ui-egui/src/host/page_host.rs`). The list is empty: no measurement shows a browser leaving those keys to the page.

## Measured keys

Real key presses with `xdotool` on Linux, in Chrome 158 and Firefox 160. "Given" means the page received the key. "Acted on" means the browser did its own thing unless the page prevented the key.

| Keys | Chrome tab | Chrome window of its own | Chrome full screen, keyboard locked | Firefox tab |
|---|---|---|---|---|
| Ctrl+N, Ctrl+Shift+N, Ctrl+T, Ctrl+W, Ctrl+Shift+W, Ctrl+Tab, Ctrl+PageDown | not given | given; a key the page prevents does nothing | given; the browser does nothing | not given (Ctrl+Shift+N given) |
| Ctrl+R, Ctrl+U, Ctrl+D, Ctrl+H, Ctrl+J, Ctrl+L, Ctrl+F, Ctrl+K, Ctrl+G, Ctrl+P, Ctrl+- | given; acted on unless prevented | given; a key the page prevents does nothing | given; the browser does nothing | given; acted on unless prevented |
| Ctrl+S, Ctrl+O, Ctrl+Q, Ctrl+Shift+Q | given; the browser does nothing | given; the browser does nothing | given; the browser does nothing | given (Ctrl+Q quits Firefox) |

Without the page's handler, Ctrl+R reloads the tab and loses the drawing, Ctrl+H opens History and Ctrl+- zooms the page. The built app prevents each key that a command has, and the browser then did nothing. Firefox has no keyboard lock, so in its full screen the page's handler is what keeps the keys. **Leaving, measured:** a changed drawing made Chrome and Firefox ask before a reload, and Chrome before Ctrl+W; a saved or undone one did not. Not measured: macOS, Windows, Edge, Safari and a real keyboard.

## Notices

`cargo xtask licenses` also writes `THIRD-PARTY-LICENSES-WEB.txt`, the crates of the web build. The licence window fetches it from `assets/`, and `browser.html` links the repository's copy. The copy passes the site's name check, except the licence lines `cargo xtask brands` keeps as written (`xtask::release::brands::NAME_EXCEPTIONS`).

## Release workflow

The `site` job of `.github/workflows/release.yml` installs trunk, `wasm-bindgen` and `wasm-opt` from their checked release archives. It runs `cargo xtask site --web --stencils stencil-files --out site-dist --app-out app-dist`, with the files of the `stencils` job. It keeps the two folders as the artifacts `diacraft-site-<name>` and `diacraft-app-<name>`, which the `deploy` job sends to Pages ([Website](website.md#deploy-to-cloudflare-pages)).

## The registry's proof of the domain

The official MCP Registry lists the server as `app.diacraft/diacraft`, the reverse of `diacraft.app`. It fetches `https://diacraft.app/.well-known/mcp-registry-auth`, and wants a `200` with no redirect and the body `v=MCPv1; k=ed25519; p=<the public key, base64>`. The app's site has a real file there.

- The record is `apps/diacraft-web/mcp-registry-auth`, the public key only ([Releasing](releasing.md), "Publish the MCP server to the registry").
- `cargo xtask site --web` checks it as the registry reads it (`registry_record`) and puts it at `.well-known/mcp-registry-auth`.
- `apps/diacraft-web/_headers` sends it as `text/plain; charset=utf-8`.
- The workflows keep hidden files in the app's artifact (`include-hidden-files: true`), which a test holds.
- `cargo xtask deploy-check` fails unless the deployed file is a `200` of `text/plain` with a record.
