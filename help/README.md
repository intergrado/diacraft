# How to write help

This folder is DiaCraft's help: the topics the Help pane shows, the tables that connect the window to them, and the website's
pages of the published topics. One source makes both, and help works with no network connection. `cargo xtask help check` holds
every file here to the rules below. The program reads the files with the same code, so a topic that passes the check is one the
pane can draw.

## What is here

| Path | What it holds |
|---|---|
| `topics/<folder>/<id>.md` | One topic per file, named by the topic's id. The folders only keep things tidy: a topic keeps its id when its file moves. |
| `sections.tsv` | The sections of the help home, and the topics each lists. |
| `stencil-topics.tsv` | The title, summary, keywords, first paragraph and page description of each topic of stencils (a folder of more than eleven is cut in parts, the letters before each description). `cargo xtask stencils` writes the topics, `topics/generated/stencils-*.md`: do not edit them. |
| `tips.tsv` | A description and search keywords for each control and command. |
| `map.tsv` | The topic of each place in the window (a control, a row of a right-click menu, a dialog, a pane), so that help can open the right topic from it. The coverage test (`integration-tests/crates/ui-egui/it/help/help_map.rs`) refuses a place with no row, its own or its group's, and a row for a place that is gone from the window. |
| `not-yet-described.txt` | The controls and commands with no row in `tips.tsv`, one key a line. A test of the window lets exactly these through. |
| `published.txt` | Every topic id ever published on the website. None may disappear. |

A content task takes the lines it covers out of `not-yet-described.txt`, and the last one removes the file.

The topics of stencils are made, not written: `cargo xtask stencils` makes one for each folder of More Shapes, in parts where a
folder holds many stencils, and `stencils-all`, which names every stencil. Each takes its title, summary, keywords and first
paragraph from its folder's row in `stencil-topics.tsv`; the headings, counts and pictures come from the stencils. To change the
words, edit the row and run the command again, and keep the row true of every part of the folder, because all parts share it.

The three tables are tab-separated, one row a line; a line that starts with `#` and a blank line are skipped. In a column, `\n` is
a new line, `\t` a tab and `\\` a backslash; no other escape exists. The check refuses a row that breaks a rule, and the program
skips and logs it, so a mistake in one row never hides the others.

## A topic

A topic starts with a header: a line of three dashes, one `key: value` per line, and a line of three dashes. The body follows.

| Key | Meaning |
|---|---|
| `id` | Lowercase words joined by dashes (`page-setup`), at most 64 characters, unique, and never changed once published. |
| `title` | At most 80 characters. |
| `summary` | At most 160 characters: the snippet that search shows. |
| `keywords` | Words for search, separated by commas, at most 32: the words people would type, not only the words the topic uses. |
| `unlisted` | `yes` for a topic the help home does not list. |
| `site` | `yes` (the default) for a page of the website, `no` for a topic only in the program. |
| `description` | For the website, required when `site` is `yes`: 140 to 160 characters. |
| `seo_title` | For the website: at most 60 characters, when the page's title differs from `title`. |
| `picture` | For the website: the name of the page's social picture. Unused: every page shares the site's one picture. |
| `path` | For the website: where the page is, under `help/` or `guides/` (`help/<id>` when absent, `help/index` for `home`). |
| `h1` | For the website: the page's heading where it differs from `title`, at most 80 characters, with at most `*emphasis*` in it. |

The check refuses an unknown key, and the program ignores it.

### The body

A body is blocks. A blank line ends a block, and so does a line of another kind.

| Block | Written | Notes |
|---|---|---|
| Heading | `## Text` or `### Text`, optionally ending with `{#anchor}` | No `#`: the title comes from the header. The anchor is the heading's words joined by dashes, unless given, and unique in the topic. |
| Paragraph | lines of text | The lines are joined with one space. |
| List | `- item` or `1. item` | One nested level, by two spaces. An item continues on lines indented by two spaces (four when nested). A list does not mix numbered and bulleted items. |
| Note | lines that start with `> ` | One box of one paragraph, which holds no note. |
| Code | a line of three backticks, an optional word (`text`, `sh` or `json`), the lines, a line of three backticks | Shown as it is, and never translated. |
| Table | a row of cells between pipes, a separator row such as `|---|---|`, more rows | At most 6 columns and 60 rows. Cells hold the inlines below. Write `\|` for a pipe inside a cell. |
| Picture | `![alt text](site:name)` alone on its line | `name` is a picture of the website. The program shows the alt text as a caption, so write alt text that says what the picture shows. |
| Stencil shapes | `![alt text](stencil:id)` alone on its line | The program draws each shape of the built-in stencil `id` as a tile with its name, without opening the stencil. The alt text names the group for a screen reader. The website shows the shapes in its own way (below). |

On the website, stencil shapes are the picture of the shapes (`/shapes/<id>.png`, `cargo xtask stencils --sheets`), with their names in
words under it. The picture's alt text is made from the stencil index. A link to the same stencil in the same section is left out.

The check refuses HTML, a heading underlined with `=` or `-`, indented code, a reference link, a thematic break and a footnote, and
names the line.

### Inlines

`**strong**`, `*emphasis*` (nested once at most), `` `code` `` and links `[text](target)`. A star, a bracket, a backtick or a
backslash that is only itself is written with a backslash: `\*`, `\[`, `\]`, `\(`, `\)`, `` \` ``, `\|` and `\\`. Delimiters pair
from left to right; one left open is an error. An underscore is only an underscore.

### Links

| Target | Means |
|---|---|
| `topic:id`, `topic:id#anchor`, `#anchor` | A topic, a place in it, or a place in this topic. |
| `ctl:ControlId` | A control of the ribbon, or a row of a right-click menu or of the mini toolbar. The program shows its name and key as the window does. A click runs neither: it shows where a ribbon control is, and says which menu a row is on. An id on a tab and in a menu is the tab's. |
| `cmd:command.id` | A command that no control reaches, shown the same way. |
| `stencil:valves-1` | A built-in stencil. A press in the program opens it in the Shapes window, which comes into view, and Help stays on the topic; with no drawing open the status bar says why. The website shows the link's text alone. The id is lowercase letters, digits and dashes, starting with a letter, at most 64 bytes. |
| `key:Cmd+Shift+Z` | A key. `Cmd` is Command on a Mac and Ctrl elsewhere; the modifiers are `Cmd`, `Ctrl`, `Alt` and `Shift`. The program writes the key as the platform does, and the link text is not used. |
| `https://diacraft.dev/…`, `https://diacraft.app/…`, `https://github.com/intergrado/diacraft/…` | The website, the web app, the public repository. |

The check refuses any other address, a link to a topic or an anchor that does not exist, and a `stencil:` id, in a link or in a picture, that is no built-in stencil with a shape to see.

## The pages of the website

A published topic (one that does not say `site: no`) is a page of the website. Write the topic, then run
`cargo xtask help --write` and `cargo xtask site --write`. Commit the topic and the page together: `cargo xtask help check` fails
on a page that is not what its topic makes. `docs/website.md`, "Help pages and guides", says what a page takes from the topic and what from the site. The
`title` of a page, from `seo_title` or `title` with " · DiaCraft", is at most 60 characters. The help home (`home`) is published
before any other topic at `/help/` can be.

## Writing rules

- Short plain sentences. Steps are a numbered list in the imperative: "Choose Page Setup."
- A topic is about one task, in 150 to 800 words, with what a person looks for first. Length counts the words a reader sees: link
  targets, anchors and markup are not words. The help home (`home`) is the one topic under 150 words, since the sections follow it.
- Write from the program as it is: run it and try each step. A topic needs no screenshot to be followed.
- **A changed sentence is English in every translation.** A translation of Help is found by its English sentence. Once you change one, each published language shows it in English until a release translates it again. So change a sentence only when it says something wrong or unclear, not for a matter of taste.
- Where a person would look for what DiaCraft does not do, say so in the words of the control's tip: "not available yet". Keep a
  note (`> `) for what a reader must not miss.
- Name another program only where `docs/writing-style.md`, "Other programs in help topics", allows it: where the reader hands
  something over. Excalidraw and LibreOffice Draw may be named there. The names that `xtask/src/release/brands.rs` denies stand only in
  its `PRODUCT_USES` texts, written exactly as the window writes them: a file-type label, or a list of the formats DiaCraft opens
  and saves. Every other program is "another program".
- A change that adds or changes a command, a control, a dialog or a pane changes the topic, the tips row and the map row of that
  place with it. The tests that cover the window fail otherwise.

### Points of style

These hold the topics to one voice. The start topics (`topics/start/`) show each of them.

- **The reader is "you".** Write in the present tense, and call DiaCraft by its name. A topic opens with one or two sentences that
  say what it is for, with no heading before them.
- **Names.** Write the window's names as `ctl:` and `cmd:` links, so that they follow the labels and keys when those change. A name
  that such a link cannot carry (a menu row, an entry of the File view, a button of a dialog or a pane, a box) is in **bold**,
  exactly as the window writes it. A way through the window takes commas: "File, Options, Advanced".
- **Keys.** Write keys as `key:` links. A `ctl:` or `cmd:` link already shows its key, so add a `key:` link only for a second key.
  The link text is the key as Windows writes it: `[Ctrl+S](key:Cmd+S)`.
- **Anchors.** A heading that a link or a map row points to gets an anchor of its own of one to three words
  (`## The title bar {#title-bar}`), so that rewording the heading keeps the links.
- **Systems.** One difference is a sentence that begins "In the browser version," or "On a Mac,". Several are a list whose items
  begin **Windows and Linux:**, **A Mac:** and **The browser version:**.
- **Spelling is American,** as the window's is: "color", "gray", "center", "license". The keywords may hold both spellings, because
  a person may type either.
- **Links to topics** take the topic's title as their text: `[Use help](topic:use-help)`.
- **Say it so that every language can.** Five kinds of sentence have no good translation:
  - a blank inside quotation marks, which nobody sees: say it in words;
  - a label that reads as a word of the sentence ("the number in to"): put it in bold, or say what the box holds;
  - half of a label ("**Working day starts** and **ends**"): write each label whole;
  - "this one", "its" or "it" with nothing near that it stands for: name the thing;
  - a sentence about the language that Help or the window is in ("this topic gives the English names"): a translation makes it false.
- **No project words.** No task names, rule ids, finding numbers, file paths of the source or names of the code: a reader sees the
  window, not the repository.

### Rows of the tables

- **`tips.tsv`:** the description of a command or a button begins with a verb ("Opens", "Saves"); that of a gallery or a list may
  begin with what it shows ("The color variants of"). In one or two sentences it says what happens and, where a reader would
  wonder, when the control is grayed. The keywords are lowercase words people type, key names among them (`ctrl+s`). A control
  outside the ribbon (the title bar, the Quick Access Toolbar, the File view's rail) has no control id, so its row is keyed by the
  command it runs.
- **`map.tsv`:** the note names the place as a person sees it, in a short phrase that starts in lowercase ("the page tabs, All and
  Insert Page"). A place covered by a section of a broader topic points to that section's anchor until it has a topic of its own.
  - A row of a right-click menu or of the mini toolbar is a `ribbon:` place by its id. Help takes its own row, else its command's,
    else its menu's, a `group:` named `MenuShape`, `MenuEmptyPage`, `MenuConnector`, `MenuLane`, `MenuPhase`, `MenuText`,
    `MenuRibbon`, `MiniToolbarShape` or `MiniToolbarText`. A row that runs a command and is on no tab needs a topic, its own or its
    command's.
- **`sections.tsv`:** the rows stand in blocks, one block a section, in the order of the help home (the file's header lists the
  sections). A new row goes inside the block of its section.

## Checks

`cargo xtask help check`, a step of `cargo xtask ci`, holds that:

- every topic parses within its limits, and each header is complete, with the site fields when the topic is published;
- ids are unique, and none that was published is lost;
- every `topic:` link and `#anchor` resolves, and web links go only to the three sites;
- every `ctl:` names a ribbon control or a row of a menu, every `cmd:` a registered command, every `stencil:` a built-in stencil that
  shows a master (from `crates/engine/stencil-index`), and every `key:` a key;
- every topic is in `sections.tsv` or is `unlisted`;
- the three tables are well formed and name only topics, controls, commands and places that exist;
- the words follow the project's rules about names (`cargo xtask brands`);
- the topics, the tips, the titles of the sections and this page are in American spelling, outside keywords, code and names;
- each translation in `i18n/help/` names a language and a topic, and each row is one the program would use, with a title and a description of a width a result of a search shows whole;
- What's New in each published language is what `cargo xtask help --write` makes of the words of the release notes.
