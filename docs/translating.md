# Translations of DiaCraft

This page says how to correct a translation, how to see the correction before it is built in, how to send a whole translation, how Help and the website are translated, and how each language is written.

## Where the words are

Each language has a catalog: `i18n/app/locales/<code>/diacraft.tsv`. [`i18n/README.md`](../i18n/README.md) says what a row holds. The languages are listed in `i18n/languages.toml`.

An AI model wrote the translations. Each catalog has the whole window. Brazilian Portuguese, French, German and Spanish have Help and the website too. [Localization parity](localization-parity.md#languages) says what is translated and which words stay in English in every language.

The reasons and notes of the engine, such as why a command was refused, are looked up where the window shows them ([Reasons and notes](#reasons-and-notes)). A catalog with no row for a word shows it in English. Corrections are welcome.

The rows of the context `cli` are the `--help` pages of the two programs. In them the names of options, commands and variables, the file types, the numbers and the words in backticks stay as they are. A long paragraph is written in several rows, which print as one paragraph, so read the rows around yours. A language shows its help once it has at least half of these rows, and English before that. The page is broken into lines for you: write none of your own.

Each language has a style note on this page and a glossary beside its catalog, `glossary.tsv`. The note says how the language is written, and the glossary gives the word for each core term, with the reason.

## One English text, two meanings

A row is found by its context and its English text. Most rows of the ribbon have the context `ribbon`. An English text that means two things has a second row, in a context that names the place:

| Context | The place | Texts |
|---|---|---|
| `dialog.align` | The Align Shapes dialog | None |
| `dialog.behavior` | The Behavior dialog: the choice of a double click that is a formula of the shape's own | Custom |
| `dialog.colors` | The Colors dialog | New, none, Standard |
| `dialog.date` | The days of the date box | Mo, Tu, We, Th, Fr, Sa, Su |
| `dialog.grid` | The Ruler & Grid dialog | Coarse, Fine, Fixed, Normal |
| `dialog.hyperlink` | The zoom of a link to a page | Default, Page, Width |
| `dialog.layers` | Layer Properties and the Layer dialog | Active, All, Color, Glue, Lock, Name, None, Print, Snap, Visible |
| `dialog.page` | Page Setup | bottom, down, None, right, top |
| `dialog.protection` | The Protection dialog | All, None and the names of the locks |
| `dialog.reports` | The Reports dialogs | Comma, Semicolon, Tab, and the names and descriptions of the built-in reports |
| `dialog.routing` | Layout and Routing in Page Setup, Configure Layout, and the Connector tab of the Behavior dialog | Direction, Never, None, Separate, Square, Straight |
| `dialog.schedule` | The calendar, timeline and Gantt chart dialogs | Location (of an event), Mon, Tue, Wed, Thu, Fri, Sat, Sun |
| `dialog.select` | Select by Type | The kinds and roles of shapes, the buttons and the entry for no layer |
| `dialog.symbol` | The sets of the Symbol dialog | Arrows, Common, Currency, Greek, Math, Shapes, Paragraph |
| `dialog.text` | The Text dialog | None, Position, Tabs and the names of the dialog's tabs |
| `dialog.theme` | The Theme Colors dialog | Accent {number}, Background, Dark, Light |
| `ribbon.bullet` | The Bullets menu | None |
| `ribbon.data-graphic` | The menus of a data graphic | Callout, Center |
| `ribbon.fill` | The patterns of a fill | Grid, Solid |
| `ribbon.font` | The box of the font size | Size |
| `ribbon.group` | The name of a group | Design |
| `ribbon.tab` | The name of a tab | Insert |
| `ribbon.text` | The Align Text menu of the mini toolbar | Align Center (in the middle of the shape, both ways) |
| `ribbon.tool` | A drawing tool | Line |
| `group window` | The row of a group's menu that opens it in a window of its own | Open {name} |
| `window title` | The title of a window that shows one group alone | `<GROUP>` |
| `weekday` | The days above the calendar of a data graphic's item | Mo, Tu, We, Th, Fr, Sa, Su |
| `sheet.dock` | The button that docks the ShapeSheet so that it fills the middle of the window | Fill |
| `currency` | The names of currencies in the Currency list of Types and Units | Every name of a currency, such as Euro |
| `data.type` | The type Number in the Type list of Types and Units and of the document's custom properties | Number |
| `format.material` | The see-through material of 3-D Format | Clear |
| `shapes.menu` | The command of a stencil's title menu that saves the stencil, a verb | Save |
| `comments.pane` | The Comments pane: the buttons, the filter and the author line | All, Change, Expanded, Next, Save |
| `bpmn.trigger` | The trigger of an event in the process document, put into "{} Start Event" and its sisters | Cancel, Error, Link, Message and the other triggers |
| `simulation.results` | The tab of the simulation results about the run itself | Run |
| `simulation.scenario` | The button that makes a scenario | New |
| `simulation.value` | The ways to draw a time in a simulation | Normal, Time |
| `line.cap` | The cap of a line in the Format Shape pane | Flat, Round, Square |
| `format.gradient` | A gradient in the Format Shape pane: the way it runs, and a direction that is none of the list's | Custom, Direction |
| `effect.preset` | The list of presets in the Format Shape pane, for a look that no preset stands for | Custom |
| `color.sets` | The heading over the color sets a person made, in the Colors menu | Custom |
| `picture.options` | The output options of a picture: its resolution and size, its compression, reduction and rotation | Custom, General, None |
| `dialog.pages` | The list of pages of a process document | None |
| `data.colour` | A colour box of a data graphic's item | None |
| `data.column` | A column of an import of an organization chart | None |
| `rules` | The button that adds a second condition in the Link Data wizard | and |
| `data.refresh` | The filter of a data source in Refresh | None |
| `data.units` | The lists of the Types and Units dialog | None |
| `rounding` | The presets of the rounding of a shape's corners | No rounding, Medium rounding, Most rounding |
| `unit` | The units of measure and of duration in the lists of the page and of a data column | Inches, Degrees, Seconds, None |
| `paper.family` | The families of Page Size and Drawing Scale | Standard, Metric (ISO), Architectural |
| `theme.variant` | The variants of a theme | Original, Shifted, Single hue, Opposite |
| `data.format` | The List formats menu of a shape data field | General, Floating pt, Weeks |
| `text.bullets` | The square of the Text dialog that takes a bullet away. It has room for five letters | None |
| `data.graphic` | The styles of a data graphic's item, their settings and the choices of those | Progress bar, Label Position, None |
| `color.name` | The standard colors, in the tip of a color's square | Orange, Light Blue |
| `shape.menu` | The items that the built-in shapes bring to their right-click menu, from [their list](../i18n/app/shape-menu.txt). An item of another program or of a person shows as the drawing has it | Change Position Type, Hide Footer, Set to Default Size |
| `shape.menu.arrowhead`, `shape.menu.direction`, `shape.menu.form`, `shape.menu.position-type`, `shape.menu.road`, `shape.menu.workflow` | The items of a shape's menu whose English word means something else, or needs another ending, in the menus of other shapes ([`item_words.rs`](../crates/ui-egui/src/ribbon/shape_actions/item_words.rs)) | Position (a type of position), Both (both directions) |
| `compare.item` | The head of a line of Compare Drawings, where it names no cell. Here "title" is that of a position in an organization chart, a job | page added, shape moved |
| `compare.group` | The filter of Compare Drawings for changes of the look | Format |
| `sample` | The names and descriptions of the sample diagrams of File, New; the drawing a sample makes stays English | Order process |
| `pages.range` | The words before the first and the last page of a range of pages to print or export, as in "From 1 to 3" | From, To |

The [list of the texts](../i18n/app/source.tsv) has a note in its fourth column for each of these rows and for other words that need one: read it before you choose a word. A row with no context belongs to a dialog.

A catalog is held to the whole list at a release, not at every change: `cargo xtask i18n release` fails when a language lacks a row of the list or holds a row the list has not. So between releases a new word can have no row yet, and shows in English. `cargo xtask i18n report` says which rows a catalog lacks, and which rows it holds that the list has not.

A count, such as a number of pages, is one row of the context `@plural`. The English column holds the text for one and the text for other numbers, joined by `|`. Your column holds the forms of your language, joined the same way. Each form keeps the placeholders, such as `{n}`.

`cargo xtask brands` reads the catalogs of the window and of the Help. A translation may hold a program's name that the English text of its row holds, and no other. The English of a row is judged as the text it translates. The window's words are judged by `i18n/app/source.tsv`. A piece of a topic is judged by the uses of names that the topic may hold, and a piece of a page of the website by what that page may hold. The public export reads these catalogs, and those of the website, in the same way.

## The words of the templates

The list takes the words of File > New and of the drawings the built-in templates make, beside the window's own. Their contexts:

| Context | The words |
|---|---|
| `template` | The names, texts and categories of the templates on File > New, and the names of the kinds of the cross-functional flowchart |
| `template.<id>` | The words the template `<id>` puts in a drawing: a finished BPMN process has its pools, lanes, tasks, events, gateways, flows and page text here, and its name and text on File > New. The cross-functional flowchart has the lane and phase titles of its variants |

**A text in a process has a room.** The process is drawn with shapes of fixed sizes, so a text that is too long is cut or runs into a neighbour.

- A task takes two lines of 0.86 inch in 8 point letters. It takes a third when the first is short enough to stay clear of the marker in the corner.
- No word of a task may be wider than the task.
- A name below a shape and a flow's text have set widths too, which the test below measures.
- The name of a pool or a lane is one line of 12 point bold.

A test measures every language's words and says which are too long and by how much: `cargo nextest run -p diacraft-engine has_its_room`.

## The words of commands, tips and Help

The list takes these from the tables of the program, beside the words the window's own code holds.

| Context | The words |
|---|---|
| `command` | The names of commands and of the menus that hold them, of the commands that a topic of Help links to, of the steps that Undo and Redo take back, and the names on the rail of the File view |
| `tip` | The description that a tip shows for a command or a control |
| `tip.words` | The words that the Search box finds a command by, with a space between them |
| `help` | The titles of the sections on the home of the Help pane |
| `search.kind` | What a screen reader says a row of the Search box is: a command, a menu, a help topic or a drawing |

A command's name takes the row of the context `command`, and where there is none, the ribbon's row of the same text. So a
command needs a row of its own only where the ribbon's words do not fit. **The key of a command's name is its English text,
not its id**: two commands with one English name share one row.

The words of `tip.words` are what a person would type. Write the words of your language, as many or as few as you need: the
English words find the command as well.

## Reasons and notes

A reason is a sentence that says why something was not done or what was left out: a refused command, a greyed button, the card of an
opened or saved file, a note in the status bar. Reasons come from the engine, the file readers and the window itself. The list takes
them from the code, and the window finds the row of a finished sentence by its English words.

| Context | The row |
|---|---|
| `@msg` | One sentence. Its English holds a place in braces for each value: `the page already has a layer named "{name}"` |
| `@msgplural` | A sentence with a count, its two English forms joined by a vertical bar. The translation gives one form for each plural form of the language |

- **A place stays in braces.** The translation holds the same places as the English text, in the order the language needs.
- **A value stays as it is.** The name of a shape, a page or a file, a number and a text in quotes are put in as the drawing has
  them, also when a name is a word that has a row of its own.
- **A reason inside a reason** is looked up as well. Where a place is named `why`, `reason`, `msg`, `words` or `error`, its
  value is often a sentence with a row of its own, so write the outer sentence so that a clause can follow.
- **A very short row** such as `link {n}: {why}` or `{why} (shape {id})` is used only when the number is a number and the reason
  has a row. In any other case the whole text stays English. Where a frame such as `it is {why}` does not fit the reasons in
  your language, the translation is the place alone, `{why}`.
- **A note about a file** is one sentence for one and one for more, each with `{n}`. The names it is about stand after it,
  in brackets or after a colon, and stay as they are: the row holds neither them nor the full stop.
- **Several sentences in one text** are looked up one by one, as is a class word in brackets at the end, which stays as it is.
  The text is translated only where each of its sentences has a row.
- **A word that the code puts in** (`{what}`) has a row for each word, so that gender and case can be right.
- **Keep the form of the English text.** Most reasons start in lower case and have no full stop, since they also stand inside a
  sentence. Where a reason stands alone, the window gives it a capital letter and a full stop. It adds none after `.`, `!`, `?`,
  `:`, `…`, `。`, `！` or `？`, and a sentence that ends with a Chinese or Japanese character gets `。`.
- **Programs read English.** The command line, the MCP server and the control channel answer with the English text in every
  language, so a script can compare it.

## See a correction before it is built in

1. Make a folder with a folder for your language inside it, for example `my-translation/de/`.
2. Put a file named `diacraft.tsv` in it with the rows you want to change, as they should read.
3. Start DiaCraft with the variable `DIACRAFT_I18N_DIR` set to the folder.
4. Choose the language in File, Options, Language.

Your rows replace the built-in ones. The rows you do not have stay. A catalog past 2 MiB is not used, a row past 16 KiB is left out, and what is wrong goes to the log. This is a feature of the desktop app.

The Help of a language whose Help is translated can be corrected the same way. Put a file for the topic beside `diacraft.tsv`, for example `my-translation/de/help/use-help.tsv`, with the rows you want to change. The name is the `id` of the topic in [`help/topics/`](../help/topics), and [`i18n/README.md`](../i18n/README.md) says what a row holds. A language whose Help is not translated is not read there.

## Send the correction

Open an issue or a pull request at the [public repository](https://github.com/intergrado/diacraft) with the file, or the rows you changed, and say which language. Keep every row's English text as it is: it is the row's key.

## Send a whole translation

A whole translation brings a language that DiaCraft does not offer, or a catalog that a person wrote to replace an AI-written one. It is welcome when it is original work and says where its words come from.

Open an issue before you start, with the language and its script, and [ask to be assigned](../CONTRIBUTING.md#pick-up-an-issue). The [roadmap](../ROADMAP.md) names the languages we plan to translate ourselves. In the issue we say whether the language is free and whether the window's fonts have its letters. A language written from right to left has to wait: the window is not mirrored, and the build refuses it.

Then send one pull request with these parts. `<code>` is the language's code in lower case, such as `nl` or `pt-br`.

| Part | What it holds |
|---|---|
| `i18n/app/locales/<code>/diacraft.tsv` | A row for every row of the [list of the texts](../i18n/app/source.tsv), in the list's order and with the same context. A text with two meanings has a row for each. |
| `i18n/app/locales/<code>/glossary.tsv` | A row for each core term: the English term, your term and the reason for your choice. Take the English terms from the glossary of another language. |
| The provenance statement | Comment lines at the top of both files, which say what the next section asks. |
| A style note on this page | How the language speaks to the person, the form of a command, a name and a state, the capitals, the punctuation, the numbers and the dates, with examples. |
| `i18n/languages.toml` | The language's table. The comments of the file explain each key. Leave out `model` when a person wrote the translation. |
| `ATTRIBUTION.md` | A row for the two files: who wrote them, the date and the licence. |

### Say where the words come from

The statement gives these facts, and the pull request repeats them:

- **Who and when.** The name to credit and the date. Say which AI model or translation service wrote any part of it, and that you read every row of that part.
- **How the words were chosen.** Each came from the meaning of the English text and from everyday usage, and the glossary gives the reasons.
- **What was not used.** No other program's translated window, help or documentation was opened, copied or compared. No vendor's terminology list, style guide or translation memory was used.
- **The licence.** You offer the files under DiaCraft's two licences, MIT and Apache 2.0.

We cannot take a translation that was made from another program's translated interface, however good it is.

### Write it from a sheet

Two commands save you from copying the English texts. Add your language's table to `i18n/languages.toml` first. The rows of the context `currency` are Unicode CLDR's names, which `cargo xtask i18n currencies` writes for the nine languages it knows.

1. Run `cargo xtask i18n sheet <code> sheet.tsv`. It writes the rows your catalog lacks: a number, the context, the English text, the note and the files.
2. Answer in a second file, one line for each row: the number, a tab and your translation.
3. Run `cargo xtask i18n fill <code> answers.tsv`. It writes the catalog in the order of the list.

`fill` keeps the comment lines at the head of the catalog and takes out rows that the list does not have. It reads past a line that starts with `#`. A number is the place of its row in the list, so make the sheet again after the list changes.

In a translation, `\n` is a line break, `\t` a tab and `\\` a backslash. `fill` writes nothing when any line is wrong, and it names each one. It refuses:

- a number that is not in the list, or one given twice;
- another set of `{names}` than the English text;
- three dots or a full stop that differ from the English text (Japanese and Simplified Chinese end a sentence with `。`);
- blanks at the ends, or two blanks together where the English text has no run of as many;
- a row with a count that does not hold one form for each of your language's plural forms, joined by `|`.

### Check it before you send it

1. Build DiaCraft with your table and catalog in place. The folder of `DIACRAFT_I18N_DIR` serves offered languages only, so a language without a table does not show from there.
2. Run `cargo xtask i18n report`. It lists the rows your catalog lacks and the rows the list does not have.
3. Run `cargo nextest run -p diacraft-i18n`. The tests ask for the rows of the ribbon. In every row they hold the placeholders such as `{name}`, the three dots, the full stops and the lengths of the English text.
4. Choose the language in File, Options, Language, and look for labels that are cut.

Some tests name the offered languages one by one, so they fail for a language they do not list. We add it there, in the [localization page](localization-parity.md) and to the help when we port your pull request.

The list grows with the window, and `cargo xtask i18n release` holds every catalog to the whole list before a release. We write the rows that are added later with AI, by your glossary and style note, and your corrections to them are welcome.

## Help and the website

Help, its guides and the website are translated into Brazilian Portuguese, French, German and Spanish. Each translation is a catalog of rows, as the window's is.

| Words | Catalog | Where they show |
|---|---|---|
| A topic of Help | `i18n/help/<code>/<topic id>.tsv` | The Help pane, `site/<code>/help/` and `site/<code>/guides/` |
| A page of the website | `i18n/site/<code>/<page>.tsv` | `site/<code>/<page>.html` |
| What every page shares: the header, the footer and the frame of a help page | `i18n/site/<code>/common.tsv` | Every page of the language |
| What's New | Nobody writes it | Help and `site/<code>/help/` |

What's New is made. `cargo xtask help --write` takes the words of the release notes from `i18n/site/<code>/changelog.tsv` and writes `i18n/help/<code>/whats-new.tsv`. Do not edit that file. A release note with no translation shows in English.

A row is a context, the English text and the translation, separated by tabs, and `\n`, `\t` and `\\` are the only escapes. In a topic the context says what the piece is: `title`, `summary`, `keywords`, `description`, `seo_title`, `heading`, `para`, `item`, `note`, `cell` or `alt`. In `common.tsv` the context `help` is a word of the frame of a help page and `site` is a word the site's tool writes. Keep the English exactly as it is: it is the row's key.

In the translation, keep every link target, key and code span of the English text; the words of a link may change. A name of the window, in bold or in a `ctl:` or `cmd:` link, takes the word the window has for it in your language. The title of a published topic, with " · DiaCraft", is at most 60 width units and its description 140 to 160, a full-width character counting two.

`cargo xtask help check` refuses:

- a folder that is no language of `i18n/languages.toml`;
- a file that names no topic;
- a row the program leaves out;
- a translation it would skip: a link, a key or a code span is changed, or the text is no Help Markdown;
- a title or a description of a wrong width.

### Send a correction

Change the translation in the row and leave the context and the English text as they are. Run `cargo xtask help check` if you can, then open an issue or a pull request at the [public repository](https://github.com/intergrado/diacraft) with the file or the rows you changed.

### When an English page changes

A row is found by its English text. After a change of that text the row translates nothing, so the piece shows in English and the page says that the English page has changed. `cargo xtask i18n report` names, for each language, the topics and pages that are new, the pieces with no row and the rows with no piece. It puts a changed piece next to its old English text and its old translation. None of this is an error before a release.

### Write it from a work sheet

1. Run `cargo xtask i18n sheet <code> sheet.tsv --help --site`. It writes the pieces your catalogs lack: a number, the kind, the English text and a note. Name topics or pages after a flag to take only those, as in `--help page-setup --site features`.
2. Answer in a second file, one line for each piece: the number, a tab and your translation.
3. Run `cargo xtask i18n fill <code> answers.tsv --help --site`, then `cargo xtask help --write` and `cargo xtask site --write`.

- **A piece in several topics** is on the sheet once. `fill` writes it in each of those topics that you name after `--help`, and in all of them when you name none.
- **A `# window:` line** under a piece says a word the window has for a name in it, and in brackets the contexts and files that say it. A name with two meanings has two lines: take the word of the place the piece speaks of. A line also says when the name is that of a stencil, which the window shows in English.
- **A piece whose English text changed** has the old text and the old translation in its note.
- **A piece that holds only names,** such as the names of stencils, is filled with the English text by the tool and is not on the sheet.
- **A heading in the words of a stencil's name,** such as "Resources", is a name only over the pictures of that stencil. Anywhere else it is on the sheet.
- **A number** is the place of its piece, so make the sheet again after a topic or a page changes.

`fill` writes each catalog again in the order of its topic or page, without the rows of pieces that are gone. It writes nothing when any line is wrong, and names each one. It refuses what `cargo xtask help check` refuses, and a number whose piece stands in none of the topics you name. It names each place where a translation has another word than the window's for a name; that is no error.

### Before a release

`cargo xtask i18n release` holds the catalogs to the topics and pages. It fails when a language with the help translated or the website published lacks a row for a piece, holds a row of no piece, or has a file that names no page. The notes of older releases may stay in English.

## Rules for every language

A row and its correction follow the style note of the language below and its glossary.

- **One term, one word.** A term of the glossary is written the same way in every row. A new term is chosen from the meaning of
  the English text, never from another program's translation, and goes into the glossary with its reason.
- **Names stay as written:** DiaCraft, ShapeSheet, the names of other programs and products, file types, font names, and cell and
  function names.
- **A plain word for a part of the window.** Where another program coined a name for its own part, describe the part in plain
  words.
- **Capitals.** Only the first word of a label and proper names take a capital, unless the language's spelling asks for more.
- **Three dots.** A command that opens a dialog keeps the three dots of the English text, with no space before them.
- **Full stops.** A sentence ends with one, and a label has none.
- **`&`** is written as the language's word for "and".
- **Four keys keep one name in every language:** Page Up, Page Down, Home and End. The window writes them so in its menus and tips.
- **Scroll Lock** has the name on the keyboard of the language. Help sets the English name behind it once in a topic:
  `Rollen (Scroll Lock)`.
- **A reason after a name**, or why a control is off, starts in lower case and has no full stop, as the English text does.
- **Measurements** keep a point for decimals in every language, and the unit as DiaCraft writes it (`2.5 mm`, `0.25 in`,
  `1 1/2 pt`, `90°`). The window puts the decimal mark of the person's region on them.
- **Examples in Help** show decimals with the mark of the language, as the window does there: `2,5 cm` in German. The point stays
  in a formula, in a file and where the sentence speaks of the point itself.
- **Length.** A label that is cut or pushes a control off the ribbon is shortened in the catalog, by a shorter wording or the
  shorter of two right words. Never cut a word, never abbreviate with a full stop, and never change the layout for one language.

## Brazilian Portuguese style note

### Words

- **Brazilian words.** Write what people in Brazil say at a computer: `arquivo`, `salvar`, `excluir`, `tela`, `usuário`, `grade`.
  The European words are wrong here: `ficheiro`, `guardar`, `eliminar`, `ecrã`, `utilizador`, `grelha`.
- **Diagram words.** `forma` (shape), `conector`, `fluxograma`, `organograma`, `raia` (swimlane), `camada` (layer), `modelo`
  (template), `desenho` (drawing).
- **English words that stay.** Common usage keeps `software`, `mouse`, `zoom`, `link`, `layout`, `design`, `feedback`, `online`,
  `site`, `e-mail` and `backup`, with no italics and no quotation marks.
- **Borrowed words with a Portuguese spelling** take it: `hiperlink`, `contêiner`, `estêncil` (plural `estênceis`), `ícone`,
  `macro`.
- The ribbon is `barra de comandos`.

### Tone

- Speak to the person as `você`, most often left unsaid: `Selecione uma forma`. Never `tu`, `o senhor` or `a senhora`.
- Be direct and neutral. No `por favor`, no exclamation mark, no joke.
- Do not give the person a gender: `Selecione uma forma`, not `Você está pronto`.

### The form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command: a button, a menu row, a check box | The infinitive | `Colar`, `Enviar para trás`, `Mostrar grade` |
| A step in the lists of Undo and Redo | As a command or a noun, since it stands after `Desfazer` | `Mover raia`, `Tamanho da página` |
| A tab, a group, a pane, a window, a gallery | A noun | `Área de transferência`, `Estilos de forma` |
| An instruction or a hint in a box | The imperative of `você` | `Selecione uma forma para dar um estilo a ela.` |
| A state | A short phrase with no verb where it reads well | `Revisão de texto pronta` |
| A reason in brackets after a name | Lower case, no period | `(nenhum documento aberto)` |
| A choice in a list | A noun or an adjective | `Paisagem`, `Tracejado` |

An adjective agrees with the noun of its list: `Sombra`, so `Centralizada`. A row that serves lists of both genders takes the
masculine, which reads as the level or the kind: `Baixo`, `Médio`. A word whose two places want two forms has a row for each:
`Nenhum` for no bullet, `Nenhuma` for no line end.

### Capital letters and punctuation

- Labels take capitals as in `Colar especial...` and `Enviar para trás`: Portuguese writes no capital on each word of a title. An
  English text that begins in lower case stays in lower case.
- The name of a window or a pane keeps its capital inside a label: `Janela Dados da forma`, `Opções de Colar`. Languages, months
  and days of the week are in lower case.
- No space before `:`, `;`, `?`, `!`, `%` or `°`. One space after a comma or a colon.
- Quotation marks are the curved double ones, `“Raia”`; inside them, the single ones, `‘ ’`. `&` is `e`: `Régua e grade`.
- A slash joins two choices with no spaces: `Mostrar/ocultar subordinados`. A name that is only such a pair cannot break over two
  lines, so the name of a group takes `ou`: `Mostrar ou ocultar`.
- No abbreviation with a period (`Config.`). Units are the only short forms.

### Numbers, units and dates

- A count or a share is written the Brazilian way: a comma for decimals, a point for thousands, `%` joined to the number
  (`1.000`, `12,5%`).
- A date is day, month, year: `15/12/2026`, `15 de dezembro de 2026`. The clock has 24 hours: `14:30`.

### When a label is too long

Portuguese runs about a quarter longer than English: drop an article, or take the shorter of two words the glossary allows. The
row of an editing language in Options, Language is the tightest place. The language's name, `(preferido)` and the state of
proofing share one line, so a state is as short as the English one (`Revisão de texto: do sistema`, `Erro ao ler o dicionário`).
A word that the place already says is left out: under the heading `Distribuição horizontal` a button is `Espaços iguais` and
`Centros`, with no word for the direction.

### Running text

These rules are for Help and the website, where the words of the window stand inside sentences.

- **A step** is the imperative of `você`, verb first: `Escolha Conector em Início, Ferramentas.`, `Arraste até a segunda forma e solte.` A
  condition stands before it: `Para excluir uma página, clique com o botão direito na aba dela.`
- **What a command does** is told in the present, in the third person: `Salvar grava o desenho no próprio arquivo.`,
  `A ferramenta continua ativa.`
- **A name of the window** stands as the window writes it, with its capital and no quotation marks. It takes no article of its own. The
  kind of the thing takes it: `na aba Design`, `o painel Comentários`, `Escolha Configuração de página.`
- **A part of the window that has a plain description** stays in lower case: `a barra de acesso rápido`, `a barra de comandos`.
- **Names of stencils, shapes and themes** stay English, with the kind before them: `o estêncil Basic Shapes`, `o tema Tidepool`. The
  names of the templates are translated: `o modelo Organograma`.
- **A place in the window** is given with commas, as in the English text: `em Arquivo, Opções, Idioma`, `em Início, Ferramentas`.
- **Words that the window says** are quoted as they show there: `a barra de status diz *{name} foi salvo.*`,
  `a dica diz “ainda não disponível”`. Look the row up in the catalog, never translate it anew.
- **A key** has the name on its cap and is feminine, as `tecla`: `Pressione Esc.`, `Mantenha Shift pressionada enquanto arrasta.` The
  long key is `barra de espaço`, and the arrows are `teclas de seta`.
- **A heading or a title** for something the reader does is an infinitive: `Alinhar e espaçar formas`, `Salvar com outro nome`. For a
  thing it is a noun: `Tipos de arquivo`, `Limites`. Only the first word takes a capital, and there is no full stop.
- **A button of the website** is an imperative: `Baixe o DiaCraft`, `Abra no navegador`.
- **The tone** is that of a person who shows the way: short sentences, `você` only where the verb alone is not clear, no praise and no
  `basta` or `é fácil`. The program takes its article: `O DiaCraft pergunta antes de substituir o arquivo.`, `as formas que você desenha`.
- **A list with bold openings** keeps the colon inside the bold text: `**Em um ponto de conexão:** a extremidade fica nesse ponto.`,
  `**Windows e Linux:** use Alt.`
- **A system** is named first: `Na versão web, ...`, `Em um Mac, ...`.
- **A link to a topic** has the topic's title as its text, after `Veja`: `Veja Alinhar e espaçar formas.`, `Veja Camadas.`
- **Numbers** take the comma and the point of Brazil: `12,5%`, `1.024 formas`. A length that a box reads keeps its point: `2.5 mm`.

## Danish style note

The note describes common Danish usage. No other program's Danish text was read.

### Words

- **Everyday words.** The rows use the words people say: "fil", "side", "figur", "tegning", "lag", "skrifttype", "udklipsholder".
- **English words that stay.** Danish keeps "design", "layout", "link", "zoom", "feedback", "support" and "online". "Makro" and
  "ikon" take the Danish spelling.
- **Names of keys** stay as the English text writes them.
- **One text, two places.** Most English texts have one row, and its Danish text fits every place the ribbon shows it. A text that
  needs two Danish words has a row for each place: "Centrér" is the command and "Midt" is the place between left and right.

### Form

| Point | Rule | Example |
|---|---|---|
| Address | The reader is "du", in lower case. Wording that addresses nobody is better. | "tilføjet af dig" |
| A command | A button or a menu row that does something is an imperative. | "Markér alt" |
| A name | A tab, a group, a gallery, a pane or a choice is a noun or an adjective. | "Sideopsætning", "Lodret" |
| A verb in -ere | Its imperative takes é. The mark tells "Gruppér" from the noun "grupper". | "Kopiér", "Formatér figur" |
| Capitals | As for every language. | "Justér tekst" |
| Compounds | A compound is one word. A hyphen joins a name, an abbreviation or a number to a Danish word. | "baggrundsside", "CAD-tegning", "3D-rotation" |
| `&`, three dots | As for every language. | "Lineal og gitter", "Erstat..." |
| Quotation marks | The marks of the English text stay. | "Indsæt 'Svømmebane' før" |
| Full stop, reasons | As for every language. | "Tegningen har intet regelsæt.", "markér en figur" |

### Numbers, units and dates

| Kind | Rule | Example |
|---|---|---|
| Percent | A space stands before the sign. | "25 %" |
| Degrees | No space stands before the sign. | "90°" |
| Other numbers | A comma marks decimals and a point marks thousands. | "1.234,5" |
| Dates | The day comes first, then the month and the year. | "15. december 2026", "15.12.2026" |

## French style note

The language is the French of France, in words that readers in Belgium, Switzerland and Canada also use. The words are those of
everyday office work: no slang, and no English word where French has a common one.

| Subject | Rule | Example |
|---|---|---|
| Address | `vous`, never `tu`. A sentence that tells the person what to do is in the imperative, with no "veuillez". | Sélectionnez une forme pour lui donner un style. |
| A command | The infinitive, with the article of the thing it acts on. | Coller, Insérer une image, Fermer la fenêtre |
| A thing or a place | A tab, pane, window, gallery, heading or feature is a noun with no article. A feature's own name inside a longer label keeps its capital. | Insertion, Presse-papiers, Volet Commentaires |
| A group of the ribbon | A noun, or the infinitive when the group is named by what its buttons do. | Police, Organiser |
| A choice in a list | A noun or an adjective. An adjective agrees with the noun the list is about. | Paysage; Horizontale (orientation) |
| Capitals | Capitals keep their accents. | À propos de DiaCraft, Édition |
| `:` `;` `?` `!` `%` | A no-break space (U+00A0) before the mark. The narrow no-break space is not used: the window's typeface has no glyph for it. | Champ : {name}, 25 % |
| Quotation marks | « and », each with a no-break space inside. | Insérer « Couloir » avant |
| Apostrophe | The typographic one (U+2019). | Jeu d’icônes |
| `&` | Written "et". | Règle et grille |
| Numbers in a sentence | A decimal comma. Thousands take a no-break space from five digits. | 1,5 and 10 000 |
| Dates | Day, month in lower case, year. The short form is day/month/year. | 15 décembre 2026, 15/12/2026 |
| Keys | As a French keyboard labels them. | Échap |
| Names with parts | The general word first, then the parts with commas. | Triangle, base creusée, vide |
| Words kept in English | Names of products, formats and programming interfaces. "Zoom", "macro" and "design" are French words. | DiaCraft, ShapeSheet |
| Length | The short everyday word. | Synonymes |
| One row, several places | A row may serve a group and a button. The form that fits the place seen most wins. A text that needs two forms has a row for each place. | Insertion (the tab), Insérer (a button) |

### Running text

These rules are for Help and the website. The table above holds for them too.

| Subject | Rule | Examples |
|---|---|---|
| A step | The imperative of `vous`, one action a step. The place or the condition comes first, then a comma. | `Dans l’onglet Généralités, cochez Prolongements des formes.` `Faites glisser une forme sur la page.` |
| What the program does | The present, in the third person. `DiaCraft` takes no article. No future and no `on`. | `La boîte de dialogue s’ouvre à l’onglet Généralités.` `DiaCraft garde la copie 30 jours.` |
| What a person can do | `vous pouvez`, or the imperative where the sentence tells how. | `Vous pouvez faire défiler le volet.` `Pour l’annuler, appuyez sur Échap.` |
| A name of the window | The word the window has, with its capital, bold or in the link where the English text has it. No quotation marks. The kind of thing stands before it with its article: `la boîte de dialogue`, `le volet`, `l’onglet`, `la case`. | `Ouvrez la boîte de dialogue Magnétisme et collage.` `Choisissez OK.` |
| A path through the window | The names in the order of the English text, with its sign between them. | `Fichier > Nouveau`, `Conception, Disposition` |
| A verb for the hand | `choisir` a command, `cliquer sur` a place, `cocher` and `décocher` a box, `saisir` a value, `faire glisser` a shape, `poser le pointeur sur` a thing. | `Décochez la case.` `Saisissez un nombre de 0 à 999.` |
| A key | As a French keyboard labels it, with no article. A key that is held is `maintenue enfoncée`. Keys pressed together have a plus sign and no spaces. | `Appuyez sur Entrée.` `Maintenez Maj enfoncée.` `Ctrl+Maj+G` |
| A heading or a title for a task | The infinitive, with the article of the thing. No full stop. | `Ouvrir la boîte de dialogue`, `Enregistrer un dessin` |
| A heading for a thing | A noun with no article. | `Limites`, `Sauts de page` |
| A list | An item that is a sentence has a capital and a full stop. An item that is not has neither, unless it begins with a name. | `Ajoute une page.` `une forme sélectionnée` |
| The tone | Neutral and direct: say what happens, then what to do. No `veuillez`, no `s’il vous plaît`, no exclamation mark, no praise. | `Le fichier n’a pas été lu. Choisissez-le de nouveau.` `Une feuille ne peut pas contenir plus de lignes.` |
| The person | No word shows whether the reader is a man or a woman. | `Votre nom est inscrit dans les commentaires.` `Si vous préférez les touches, appuyez sur F1.` |
| Length | French runs about a fifth longer. In a title or a description with a set width, leave out the article first, then a word the page already says. | `Taille et orientation de la page`, `Exporter un dessin` |

## German style note

### Words

- **Use the everyday German word** where German has one: `Form` for a shape, `Schablone` for a stencil, `Ebene` for a layer,
  `Verbinder` for a connector, `Zwischenablage` for the clipboard.
- **Keep the English words that German speakers use themselves:** Layout, Container, Link, Hyperlink, Icon, Zoom, Code, Feedback,
  Support, Workflow, Tooltip, Add-In, Add-On, Master. Unit symbols stay as they are.
- **One term each.** `Ausrichten` is to align and `Einrasten` is to snap. `Stil` is a style, `Design` is a theme and `Entwurf` is
  the Design tab.
- **Plain descriptions** of parts that another program named: `Befehlsleiste` for the ribbon, `Textprüfung` for proofing.

### Form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command, a button, a row of a menu | The object first and the verb last, in the infinitive | `Text bearbeiten`, `Seite einrichten` |
| A command that only says where a thing goes | The direction alone | `In den Vordergrund`, `Nach vorn` |
| A group, a gallery, a pane, a tab | A noun, or the infinitive of what the group does | `Zwischenablage`, `Formstile`, `Anordnen` |
| A check box | The thing it shows, or an infinitive | `Lineal`, `Seitenumbrüche vermeiden` |
| A choice of a list | A noun or an adverb, with no article | `Hochformat`, `Von links nach rechts` |
| A sentence to the person | `Sie`, never `du` | `Wählen Sie eine Form aus, um ihr einen Stil zu geben.` |
| A state | A short clause with no pronoun | `Schriftarten werden geladen` |
| Why a control is off, a fragment in lower case in English | An infinitive phrase or a clause, lower case but for its nouns | `zuerst ein Design anwenden` |

### Spelling and punctuation

- **Capital letters as German spelling has them:** the first word and every noun. English title case is not copied:
  `Am Raster einrasten`, not `Am Raster Einrasten`.
- **A compound is one word:** `Seitenumbrüche`, `Datengrafik`. A hyphen joins a name, a number or an abbreviation to the word:
  `ShapeSheet-Entwurf`, `3D-Drehung`, `CAD-Zeichnung`.
- **`&` is `und`.** A choice of two takes a slash and the shared part once: `Ein-/Ausblenden`.
- **Quotation marks are `„` and `“`.** A colon and a semicolon take no space before them.
- **Spelling follows the current rules:** `ä`, `ö`, `ü` and `ß` are written out, `dass` and `Paragraf` as the reform has them.

### Numbers, units and dates

- **A space stands between a number and the per cent sign:** `25 %`. A degree sign follows its number with no space: `90°`.
- **Dates follow the regional format.** A date written out in a text is day, month, year: `15.12.2026`.
- German words are longer than English ones, so the length rule for every language matters most here.

### Running text

These rules are for Help and the website. The tables above hold for them too.

| Subject | Rule | Examples |
|---|---|---|
| A step | The imperative with `Sie`, one action a step. The place or the condition comes first. | `Wählen Sie im Dialog einen Typ.` `Klicken Sie auf **OK**.` |
| What the program does | The present, with DiaCraft or the thing as the subject. DiaCraft takes no article. No `werden` for the future and no `man`. | `DiaCraft fragt nach einem Namen.` `Der Bereich öffnet sich rechts.` |
| What a person can do | `Sie können`, the imperative where the sentence tells how, or `lässt sich` where nobody is named. | `Sie können den Namen später ändern.` |
| A heading or a title for a task | The object first, with no article, and the infinitive last. No full stop. | `Zeichnung öffnen`, `Text ausrichten` |
| A heading for a thing | A noun with no article. | `Grenzen`, `Dateitypen` |
| A name of the window | The word of the catalog, unbent. In bold or in a link it has no quotation marks. Elsewhere it stands in `„` and `“`, as in the window's own tips. The kind of thing stands before it. | `im Bereich **Formdaten**`, `im Dialog „Seite einrichten“` |
| A path through the window | The names in the order of the English text, with its sign between them. | `Datei > Optionen > Erweitert` |
| A verb for the hand | `wählen` a command, `auswählen` a shape, `klicken auf` a place, `aktivieren` and `deaktivieren` a check box, `eingeben` a value, `ziehen` a shape, `zeigen auf` a thing. | `Aktivieren Sie **Raster**.` |
| A key | As a German keyboard labels it. In a sentence a single key takes `-taste` where its name allows it. Keys pressed together have a plus sign and no spaces. | `Halten Sie die Umschalttaste gedrückt.` `Strg+Umschalt+G` |
| A list | An item that is a sentence has a capital and a full stop. After a bold lead with a colon a sentence starts with a capital, and a phrase does not. | `**Fehler:** Die Form hat keinen Text.` |
| The tone | Neutral and direct. No `bitte`, no exclamation mark, no `einfach`, no praise. | `Speichern Sie oft.` |
| The person | No word shows whether the reader or another person is a man or a woman. | `wer die Zeichnung öffnet`, `die Person` |
| Numbers | A decimal comma in a sentence, a point for thousands from 10.000 on, a space before `%`. An example for a box has the comma too: the boxes read both marks. | `2,5 cm`, `50.000 Zeilen`, `0,25 in` |
| Names in English | Names of shapes, stencils, cells and functions stay, and so do the names that the program gives by itself. | `Page-1`, `Basic Shapes` |

## Italian style note

| Subject | Rule | Example |
|---|---|---|
| Everyday words | Use the word an Italian speaker uses for the thing in a drawing program. | `forma`, `disegno`, `livello`, `sfondo`, `sfumatura` |
| English words kept | Keep the words that Italian usage keeps in English. They take no plural ending. | `file`, `font`, `link`, `layout`, `zoom`, `report`, `macro`, `stencil`, `software` |
| Names | Product and format names stay as written. | DiaCraft, ShapeSheet, SharePoint, Visual Basic |
| Address | Speak to the person as `tu`. Never use `Lei` or `voi`. A sentence that states a fact stays impersonal. | `Seleziona una forma per darle uno stile.` |
| Commands | A button or a menu item that does something is a verb in the imperative of `tu`. | `Incolla`, `Raggruppa`, `Porta in primo piano` |
| Names of places | A group, a pane, a gallery or a window is a noun with no article. Leave out a preposition where the label stays clear. | `Appunti`, `Stili forma`, `Formato contenitore` |
| Capitals | A window's own name keeps its capital after `Finestra` or `Riquadro`. | `Incolla speciale...`, `Finestra Dati forma` |
| Agreement | An adjective agrees with the noun it stands for, also when only the menu names that noun. | `Scostata in basso` (for `ombra`), `Basso` (for `abbellimento`) |
| Places | Say where with a preposition, not with a noun. | `A sinistra`, `Al centro`, `In alto`, `In mezzo` |
| Accents | Write accented letters as letters, never with an apostrophe after the vowel. | `Accessibilità`, `Proprietà`, `Novità` |
| Apostrophe | Use the straight apostrophe, as the English text does. | `Contatta l'assistenza` |
| Punctuation | No space stands before `:`, `;`, `?`, `!` or `...`. | `Trova...`, `Campo: {name}` |
| Quotation marks | A quoted name stands between `«` and `»`. | `Inserisci «Corsia» prima` |
| Percentages | A percentage has no space before `%`. | `25%` |
| Other numbers and dates | In a sentence a decimal takes a comma, and a date is day, month, year. | `1,5`, `15 dicembre 2026` |
| Length | Shorten first the article and the preposition, then the word. Here an abbreviation with a full stop is allowed, as the last choice. | `Opzioni riempimento...` |

## Japanese style note

The words come from the meaning of the English text and from everyday Japanese. The spelling of foreign words follows the
government's [notice on loanwords](https://www.bunka.go.jp/kokugo_nihongo/sisaku/joho/joho/kijun/naikaku/gairai/honbun06.html).
No other program's Japanese window, help or documentation was opened.

### How the window speaks

- **A sentence is polite.** It ends in です or ます: `スペルチェックが完了しました。` A label is no sentence and takes neither.
- **Nobody is addressed.** No `あなた` and no `お客様`: a Japanese sentence needs no word for the person.
- **An instruction ends in してください:** `スタイルを付ける図形を選択してください。` A tip that says what a command does ends in します:
  `選択した図形を1つ前へ移動します。`
- **Plain, not humble.** No `お選びください`, no `申し訳ありません` and no exclamation mark. A message says what happened, then what to
  do.

### The form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command: a button, a menu row, a step of Undo | A noun of action, without する. The thing it acts on comes first, with を. | `貼り付け`, `画像を挿入`, `図をチェック` |
| A command whose verb has no such noun | The dictionary form of the verb | `閉じる`, `戻る`, `書式を写す` |
| A command that only says where a thing goes | The direction alone | `最前面へ`, `1つ後ろへ` |
| A tab, a group, a pane, a window, a gallery | A noun | `挿入`, `図形のスタイル`, `コメントパネル` |
| A check box that shows a thing | The name of the thing | `ルーラー`, `ガイド線` |
| A check box that says what the program does | The dictionary form | `入力中にスペルをチェックする` |
| A choice in a list | A noun; "No" before a thing is なし after it | `横向き`, `実線`, `塗りつぶしなし` |
| A row that opens more choices | その他の before the thing, のオプション after it | `その他の色...`, `影のオプション...` |
| A state | A noun, or a noun with 中 or 済み | `フォントを読み込み中`, `修復済み` |
| A reason in brackets after a name | A short form with no です, no ます and no `。` | `{name}（先にテーマを適用）`, `{name}（開いている図面なし）` |
| A message that something failed | The thing with を, then the verb in ませんでした; the cause follows a colon | `{name}の復元用コピーを書き込めませんでした：{error}` |
| A text in the process of a template | A task is a noun of action, an event is a state, a gateway asks in a word or two | `請求書の支払い`, `支払い完了`, `承認？` |

`画像を挿入` is a command and `ページ設定` is a name: the を tells them apart. So a command is not written `画像の挿入`.

### Katakana, kanji and Latin letters

- **The long vowel mark stays at the end** of a word that ends in -er, -or, -ar or -ry in English: `レイヤー`, `フォルダー`,
  `ユーザー`, `コンテナー`, `カテゴリー`. There is no exception for a long word. A word in -ty ends in ティ, as everybody writes it:
  `セキュリティ`, `プロパティ`.
- **A compound is written together,** with no space and no middle dot: `データグラフィック`, `ルールセット`. Where it is hard to read,
  の parts it: `マクロのセキュリティ`.
- **Katakana only for a word people say.** Where Japanese has a short word of its own, that word is used: `接続線`, `取り込み`, `手書き`.
- **Latin letters** are kept for names (DiaCraft, ShapeSheet, Excalidraw), for abbreviations (`CAD`, `PDF`, `BPMN`, `AI`, `3D`,
  `URL`), for `OK` and `Web`, and for the keys as the keyboard shows them: `Escキー`, `Ctrl`, `Shift`.
- **Kanji are those of the common-use list,** with one exception: 揃 in `左揃え`, which people read every day. Helping words are in
  kana: `すべて`, `できる`, `ください`, `または`, `および`.
- **The everyday word before the learned one:** `縦` and `横`, not `垂直` and `水平`.
- **Only characters of JIS X 0208.** The window's Japanese typeface has no others: a rarer one shows as a box or in its Chinese
  form.

### Punctuation and spaces

| Subject | Rule | Example |
|---|---|---|
| Comma and full stop | `、` and `。`. A sentence ends with `。` where the English one ends with a full stop. No semicolon: `。` or `、` stands for it. | `Escキーを長押しすると終了します。` |
| Three dots | The three points of the English text, `...`, and not `…` or `・・・`. | `ページ設定...` |
| Brackets | Full width, with no space around them. | `{name}（優先）` |
| Quotation marks | `「` and `」`. A quotation inside one takes `『` and `』`. | `「スイムレーン」を前に挿入` |
| Colon, question mark | Full width, with no space after them. A question ends with `？` and no `。`. | `フィールド：{name}`, `図面を保存しますか？` |
| Slash | Half width, with no spaces. | `部下の表示/非表示` |
| `&` | と between two things. | `ルーラーとグリッド` |
| Latin letters, figures and `{name}` beside Japanese | No space on either side, everywhere. | `DiaCraftについて`, `3ページ`, `{name}の辞書` |
| Formulas, cell names, file names | As they are typed, in half width. | `SUM(1,2)`, `PinX` |

### Numbers, units and dates

| Subject | Rule | Example |
|---|---|---|
| Figures | Half width, with the counter joined. A comma marks thousands and a point marks decimals. | `{n}語`, `1つ`, `1,234.5` |
| Counters | `個` for a shape, a layer and a group, `本` for a line, a connector and a guide, `件` for a drawing and an issue, `回分` for a step of Undo, `ページ` for a page, `行` and `列` for rows and columns. | `{n}個の図形`, `{n}本のガイド線` |
| Percent and degrees | No space before the sign. | `25%`, `90°` |
| A measurement | As for every language, with the space the boxes read. | `2.5 mm` |
| A range | `〜` with no spaces. | `1〜1000` |
| Date | Year, month, day. The short form has slashes. The day of the week follows in brackets. | `2026年12月15日`, `2026/12/15`, `2026年12月15日（火）` |
| Clock | 24 hours. | `14:30` |

Japanese has no plural, so a row with a count has one form. The order of the words is Japanese, so a `{name}` may move: "Checking
page {page} of {pages}..." is `{pages}ページ中{page}ページ目をチェック中...`.

### When a label is too long

A Japanese label has fewer characters than the English one, but each is as wide as two Latin letters. The list of pages of the
Options dialog has room for 11. A task in the process of a template has two lines of 7, and the name of a lane takes 6 to an inch.
Leave out する, then の, then a word that the place already says. Never cut a katakana word, and never write half-width katakana.

## Simplified Chinese style note

The note describes common written Chinese on the mainland. No other program's Chinese text was read.

### Words

- **Mainland words.** Write what people on the mainland say at a computer: `文件`, `默认`, `窗口`, `软件`, `鼠标`, `屏幕`, `打印`. The words of
  Taiwan and Hong Kong are wrong here, also in simplified characters: `档案`, `预设`, `视窗`, `软体`, `滑鼠`, `萤幕`, `列印`.
- **Everyday characters.** Every character is one of GB 2312, the everyday set. The window can show a rarer one as a box.
- **Drawing words.** `形状` (shape), `形状库` (stencil), `连接线` (connector), `泳道` (swimlane), `图层` (layer), `模板` (template),
  `绘图` (drawing). A drawing's text is `文本`.
- **Latin letters stay** in names (`DiaCraft`, `ShapeSheet`, `Visual Basic`), in file types (`SVG`, `PDF`), in the names of keys
  (`Esc键`) and in the short forms people write that way (`3D`, `CAD`, `AI`, `BPMN`). Every other English word becomes Chinese:
  `软件`, `链接`, `插件`, `宏`, `反馈`.
- **Plain descriptions** of parts that another program named: `命令栏` for the ribbon, `快捷工具栏` for the Quick Access Toolbar,
  `自动纠错` for AutoCorrect.

### Tone

- **No pronoun**, neither `你` nor `您`. A sentence says what to do or what happened: `选择一个形状，为它设置样式。` Where English says
  "by you", Chinese says `自行`: `自行添加`.
- Be direct and neutral. No `请`, no exclamation mark, no joke.

### The form of each kind of text

| Text | Form | Example |
|---|---|---|
| A command: a button, a menu row, a step of Undo | The verb first, then the thing it acts on | `粘贴`, `插入图片`, `取消组合` |
| A tab, a group, a gallery, a pane, a window | A noun, or the verb that names the group in English | `剪贴板`, `排列`, `批注面板`, `形状数据窗口` |
| A check box | The thing it shows, or a verb with its object | `标尺`, `避开分页线` |
| A choice in a list | A noun or an adjective, with no `的` | `横向`, `空心`, `无填充` |
| A name with a word that describes it | The describing word first, with no comma | `空心菱形` (Diamond, hollow) |
| A name with a direction or a second part | A comma between the two | `流程图，从下到上` |
| An instruction, or a tip that says what a command does | The verb first, or `将` with the thing before it, and a full stop | `按住Esc键退出。`, `将所选形状前移一步。` |
| A state | `已`, `正在`, `未` or `无法` with a verb, and no full stop | `校对已就绪`, `正在加载字体` |
| A reason in brackets after a name | A short clause with no full stop | `{name}（未打开文档）` |
| A question | `是否` with a verb | `是否保存对“{name}”的更改？` |
| A message that something failed | `无法` with the verb; the cause follows a colon | `无法写入“{name}”的恢复副本：{error}` |
| A text in the process of a template | A task is a verb with its object, an event is a state, a gateway asks in a few characters | `支付发票`, `发票已支付`, `是否批准？` |

A count takes a measure word, the same one each time. Chinese has no plural, so a row with a count has one form.

| Measure word | What it counts | Example |
|---|---|---|
| `个` | A shape, a layer, a drawing, a file, an issue | `{n}个形状` |
| `条` | A line, a connector, a guide, a swimlane | `{n}条参考线` |
| `步` | A step of Undo | `撤销{n}步` |
| `页`, `行`, `列` | A page, a row, a column | `{n}页` |

### Punctuation and spaces

- **Full-width marks:** `，` `。` `：` `；` `？` and the brackets `（` `）`. The marks inside a Latin name or a measurement stay as
  they are: `1 1/2 pt`, `.svg`, `2.5 mm`.
- **`、` parts the items of a list**, with `和` before the last: `线条、填充和阴影`.
- **Quotation marks** are `“` and `”`, with `‘` and `’` inside them. The name of a thing stands in them within a sentence.
- **A sentence ends with `。`** and a label with nothing.
- **Three dots** are the three points of the English text, right after the last character: `查找...`. Never `……`.
- **`&` is `和`:** `标尺和网格`. A slash joins two choices: `显示/隐藏`.
- **No space** between a Chinese character and a Latin letter, a figure or a name in braces: `导出为PDF`, `3个形状`, `第{page}页`. A space
  stands only inside a Latin name or a measurement: `Visual Basic`, `0.25 in`.

### Numbers, units and dates

- Figures are half-width: `3个形状`, `25%`, `90°`. A small number that belongs to a name is a character: `两条横杠` (Two crossbars).
- A number takes a point for decimals and a comma for thousands: `1,234.5`. A round number from ten thousand up takes `万`:
  `100万个字符`.
- A range takes `～` with no spaces: `1～1000`.
- A date is `2026年12月15日`, in short `2026/12/15`. The clock has 24 hours: `14:30`.

### When a label is too long

Chinese is shorter than English, so most labels fit. Each character is as wide as two Latin letters: a task in the process of a
template has two lines of 7, and the name of a lane takes 6 to an inch. Drop a word that the place already says, and keep the
glossary's term whole: `连接线`, never `连线`.

## Spanish style note

The Spanish catalog is in international Spanish: one catalog for Spain and the Americas.

| Subject | Rule | Example |
|---|---|---|
| Variety | Where countries differ, take the word that every one of them reads easily. | `archivo`, not `fichero`; `agregar`, not `añadir`; `presionar`, not `pulsar` |
| Everyday words | Take the word people say in an office or a drawing class, not a copy of the English form. | `diagrama de flujo`, `organigrama`, `cuadrícula`, `portapapeles` |
| English kept | Keep the English words that Spanish speakers use unchanged. | `software`, `web`, `zoom`, `copyright`; DiaCraft, ShapeSheet, CAD |
| Address | Speak to the person rarely. Use the polite form with no pronoun, and no word that depends on the person's gender. | `Seleccione una forma`, not `Selecciona una forma` |
| Commands | A button, a menu row or a check box that does something is an infinitive. | `Copiar`, `Alinear a la izquierda` |
| Names | A tab, group, pane, list or dialog is a noun where its English name is one. A text format takes its everyday name. | `Portapapeles`, `Fuente`, `Negrita` |
| Reasons | As for every language. | `seleccione una forma` |
| Capitals | Sentence case. | `Pegado especial`, not `Pegado Especial` |
| Agreement | An adjective that stands alone takes the gender and number of the thing it names. | `Decorativas` over the callouts, `Integrados` over the themes |
| Punctuation | A question opens with `¿` and an exclamation with `¡`. Quotation marks are `«` and `»`. | `Buscar...`, `Insertar «Carril» antes` |
| Abbreviations | A plural abbreviation doubles its letters, with a space between the pairs. | `EE. UU.` |
| Numbers | A percentage and an angle take their sign with no space. | `25%`, `90°` |
| Large numbers | From five digits up, a no-break space sets the groups of three digits apart. The decimal mark is a point: Spanish has both marks, this catalog serves every country, and a box reads the point in all of them. | `1000`, `32 768`, `0.375 in` |
| Dates | The catalog holds no date. DiaCraft writes a date in the regional format. | |
| Length | A label fits its button. | `Nuevo catálogo (EE. UU.)` |

### Running text

Help and the website follow the table above and these rules. The glossary has the terms that Help uses and the window does not.

| Subject | Rule | Examples |
|---|---|---|
| A step | One action, in the polite imperative with no pronoun. What the person does it with or where comes after the verb. | `Arrastre una forma desde la ventana Formas.`, `Elija Diseño y luego Configuración de página.` |
| A step's result | The present, in a sentence of its own. DiaCraft or the thing itself is the subject. | `DiaCraft agrega un punto de conexión.`, `El conector termina ahora en la forma nueva.` |
| What a person can do | `puede` with an infinitive, or the infinitive after `para`. Never `usted puede` where `puede` is clear. | `Puede cambiar el título más tarde.`, `Para desactivarla, elija Diseño.` |
| Heading of a task | An infinitive, with no full stop. | `Dividir un conector`, `Agregar una página de fondo` |
| Heading of a thing | A noun with no article. A heading that says where, what or when takes the accent and no question marks. | `Accesibilidad`, `Dónde queda la forma` |
| Title of a topic | As a heading: the English imperative becomes an infinitive. | `Conectar formas`, `La pestaña Datos` |
| Summary and description | The imperative, as in a step, or a noun. It speaks of what the page gives. | `Elija conectores rectos o curvos para una página.`, `Cinco guías cortas: su primer diagrama y cuatro más.` |
| Name of the window | As the catalog writes it, with its capital and no quotation marks, in bold where the English text has it bold. The kind of thing stands before it where the name alone could be read as a verb or a common noun. | `el menú **Relleno**`, `la pestaña Distribución y enrutamiento` |
| Command in a sentence | The name after `elija`, never bent into the sentence. The three dots stay only where the English text has them. | `Elija Guardar como.`, `Actualizar todo vuelve a leer el archivo.` |
| Path | The places in order, with `y luego` between two and commas between more. | `Elija Diseño y luego Configuración de página.`, `Archivo, Opciones, Avanzadas` |
| Key | The name on a Spanish keyboard, after `presione` or `mantenga presionada`: `Mayús`, `Entrar`, `Supr`, `Tab`, `Espacio`, `Opción`, `Comando`. Keys pressed together are joined by `+` with no spaces. The words of a `key:` link stay as the English text has them. | `Presione Entrar.`, `Mantenga presionada Mayús mientras arrastra.` |
| Mouse | `hacer clic en`, `hacer doble clic en`, `hacer clic con el botón derecho en`, `arrastrar`, `soltar`. | `Haga clic en la forma.`, `Haga doble clic en el texto.` |
| Check box | `marcar` and `desmarcar`. An option that is a switch is `activar` and `desactivar`. | `Desmarque **Mostrar saltos de cruce**.`, `Active el ajuste.` |
| Stencil | `catálogo de formas` at the first mention on a page, then `catálogo`. The names of stencils, masters, themes and designs stay in English. | `el catálogo Basic Shapes`, `Suelte un patrón de otro catálogo.` |
| Item of a list with a bold lead | Lower case after the colon, unless a sentence of its own with a capital stands in the English text. | `**Cerca de una esquina:** la forma queda sobre ella.`, `**Tema:** elija uno de los cinco.` |
| Tone | Plain, short and friendly. No joke, no exclamation mark, no `simplemente` or `solo tiene que`. `por favor` stands only where we ask for a report. | `No hace falta soltarla con exactitud.`, `Guarde a menudo.` |
| Units | The unit's name in a sentence, its short form where the window shows it. | `a menos de 1.5 pulgadas`, `un margen de 0.25 in` |

## Swedish style note

The note describes common Swedish usage and copies no other program's interface.

**Voice.** Write as people speak to each other at work: plain and friendly. Address the person as `du`, in lower case, and only
where a sentence needs a person. Most labels name an action or a thing and address nobody.

**The form of a label.**

| Label | Form | Example |
|---|---|---|
| A command: a button or a menu row | The imperative, verb first | `Klistra in`, `Gruppera`, `Infoga bild` |
| A thing: a tab, a group, a gallery, a pane | A noun with no article | `Teckensnitt`, `Stycke`, `Former` |
| A switch that shows or hides a thing | The noun of what shows | `Linjal`, `Rutnät`, `Stödlinjer` |
| A choice in a list | A noun, or an adjective or adverb in its neuter form | `Ingen fyllning`, `Stående`, `Vågrätt` |
| A sentence in a tip or on a page | A whole sentence with its full stop | `Håll ned Esc för att avsluta.` |
| A reason in brackets after a name | Lower case and no full stop, as the English text | `(inget dokument är öppet)` |

**Capitals.** Sentence case, as in `Klistra in special...` and `Lägg till i grupp`. Names keep their spelling: DiaCraft,
ShapeSheet, PowerPoint, Word, SharePoint, Visual Basic, Esc.

**Compounds.** A compound is one word: `textruta`, `sidbrytningar`, `kopplingspunkt`. Never write it as two words. A hyphen joins
a name, an abbreviation or a digit to a word: `ShapeSheet-design`, `CAD-ritning`, `3D-rotation`, `COM-tillägg`.

**Words.**

- Use the everyday Swedish word where people have one: `teckensnitt`, `urklipp`, `rutnät`, `vågrätt` and `lodrätt`.
- Keep the loanwords Swedish has taken in, with Swedish spelling and endings: `design`, `layout`, `zoom`, `tema`, `makro`, `ikon`,
  `stencil`, `feedback`, `support`, `online`.
- `Ta bort` serves both Delete and Remove, which everyday Swedish does not tell apart.
- In the ribbon, prefer the shorter of two right words.

**Punctuation.**

- Quotation marks are `”` at both ends: `Infoga ”Simbana” före`.
- A colon, a semicolon and a question mark have no space before them.
- `&` is `och`: in Swedish the sign belongs to company names. A slash between two choices has no spaces: `Visa/dölj`.

**Numbers, units and dates.**

- A percentage has a space before the sign: `25 %`.
- Running text uses a decimal comma, and a space between thousands.
- A date is `2026-12-15` or `15 december 2026`, and the clock has 24 hours. The names of months and days are in lower case.
