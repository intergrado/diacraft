# Localization parity

> **Last reviewed:** 2026-12-25

This page says which parts of DiaCraft are translated, and into which languages. The target is the reference app's desktop
edition. The reference app was never taken apart: what it does comes from public documentation and public sample files. The
files DiaCraft writes are tested by opening them in the reference app, in LibreOffice Draw and in draw.io.

**Headline:** English is the default (measured). Nine other languages translate the whole window (measured: `cargo xtask i18n
release` holds every catalog to the full list of the window's texts). Help and the website come in English, Brazilian Portuguese,
French, German and Spanish. The languages of the reference app are not compared.

## Languages

| Language | Catalog | Status |
|---|---|---|
| English | Source language | Default and fallback |
| Danish | [catalog](../i18n/app/locales/da/diacraft.tsv), [style note](translating.md#danish-style-note), [glossary](../i18n/app/locales/da/glossary.tsv) | Whole window |
| French | [catalog](../i18n/app/locales/fr/diacraft.tsv), [style note](translating.md#french-style-note), [glossary](../i18n/app/locales/fr/glossary.tsv) | Whole window, Help and the website |
| German | [catalog](../i18n/app/locales/de/diacraft.tsv), [style note](translating.md#german-style-note), [glossary](../i18n/app/locales/de/glossary.tsv) | Whole window, Help and the website |
| Italian | [catalog](../i18n/app/locales/it/diacraft.tsv), [style note](translating.md#italian-style-note), [glossary](../i18n/app/locales/it/glossary.tsv) | Whole window |
| Japanese | [catalog](../i18n/app/locales/ja/diacraft.tsv), [style note](translating.md#japanese-style-note), [glossary](../i18n/app/locales/ja/glossary.tsv) | Whole window |
| Portuguese (Brazil) | [catalog](../i18n/app/locales/pt-br/diacraft.tsv), [style note](translating.md#brazilian-portuguese-style-note), [glossary](../i18n/app/locales/pt-br/glossary.tsv) | Whole window, Help and the website |
| Simplified Chinese | [catalog](../i18n/app/locales/zh-hans/diacraft.tsv), [style note](translating.md#simplified-chinese-style-note), [glossary](../i18n/app/locales/zh-hans/glossary.tsv) | Whole window |
| Spanish | [catalog](../i18n/app/locales/es/diacraft.tsv), [style note](translating.md#spanish-style-note), [glossary](../i18n/app/locales/es/glossary.tsv) | Whole window, Help and the website |
| Swedish | [catalog](../i18n/app/locales/sv/diacraft.tsv), [style note](translating.md#swedish-style-note), [glossary](../i18n/app/locales/sv/glossary.tsv) | Whole window |

The window draws the letters of Japanese and Simplified Chinese. The desktop programs carry cuts of Noto Sans JP and Noto Sans SC
to the characters of JIS X 0208 and GB 2312, which also draw such text in a window shown in another language. The browser version
fetches the one a window in Japanese or Simplified Chinese needs, and shows English until the catalog and the typeface have both
come ([Web app](web-app.md#data-outside-the-module)).

Each of the nine translates the same words:

- the ribbon, the menus, the mini toolbar, the File view, the status bar and the tabs;
- every dialog, card, pane and window, with their tips and what a screen reader says;
- the items that the built-in shapes bring to their right-click menu;
- the names of commands and of the steps of Undo, and the words that the search finds them by;
- why a command was refused or a control is grayed, and the notes of an opened and a saved file
  ([Translating](translating.md#reasons-and-notes));
- the names, texts and categories of the templates on `File > New`, and the words that a finished BPMN process puts in the
  drawing made ([Templates](commands/file.md#templates));
- the units of measure, the families of page sizes and scales, the variants of a theme and the names of currencies;
- the `--help` page of `diacraft` and of `diacraft-cli` ([The command line](cli.md#the-language-of-the-help)).

The title bar's search finds a command by its words in the display language and by its English words. In Turkish and
Azerbaijani a capital `I` is a `ı` in the language's own words and an `i` in the English ones, so `INSERT` finds Insert.

**What stays in English in every language**

- What a drawing or a file holds: the names of stencils, shapes, masters and layers, and the text of the sample diagrams.
- An item that another program or a person gave a shape's right-click menu.
- The names of themes and of paper sizes, and the column headings of shape reports.
- The sections, cells and functions of the ShapeSheet.
- The names of keys, the legal lines, the names of licenses and the copyright.
- The detail words of the DOT, GraphML, Mermaid and BPMN readers.
- What a program reads. The command line, the MCP server and the control channel answer in English, whatever the language of the
  window.

## Help and the website

Every topic of Help, the guides and the pages of the website are translated into Brazilian Portuguese, French, German and Spanish
(measured: `cargo xtask i18n release` holds each catalog to every piece). In a window in another language Help is in English, and a
line above each topic says so. These stay in English:

- the release notes of older versions;
- the pictures of the window on the website, and the videos;
- the trademark notice, the page for a missing address and the pages of the repository.

## Interface language

- **File, Options, Language** lists **Use the system's language** under **Display language**, and each language by its own name.
  OK applies the choice at once, on the desktop and in the browser, and keeps it with the settings (`[interface] language`).
- The first choice follows the system. A system in any Portuguese gets Brazilian Portuguese. A system in Traditional Chinese, or in
  another language that is not offered, gets English.
- The command `window.displayLanguage {code}` does the same for a program. For one run, `--lang <code>`, `DIACRAFT_LANG` and,
  in the browser, `?lang=<code>` choose a language without saving it.
- The numbers of the window have the decimal mark of the person's region, whatever the language is
  ([the decimal mark](commands/window.md#the-decimal-mark)). `--lang en-DE` sets both for one run.
- **Regional format** chooses whether the dates of print headers and footers follow the system or the display language
  (`window.regionalFormat`).
- The display language changes no document text of a drawing that exists and no editing language. A drawing made from a
  template takes the display language's words.

## Catalogs

- A catalog is `i18n/app/locales/<code>/diacraft.tsv`: UTF-8 rows of a context, the English text and the translation, separated
  by tabs. `i18n/languages.toml` lists the languages.
- A label with no row shows in English.
- At a release each catalog has a row for every row of the [list of the texts](../i18n/app/source.tsv): `cargo xtask i18n release`
  holds it so. A test checks that the window's faces have a glyph for each character. `cargo xtask i18n report` says which rows a
  catalog lacks.
- [Translating](translating.md) says how to correct a translation and how to send a whole one.

## Document language and help

- DiaCraft edits right-to-left text.
- It reads and writes the language tags of text runs in VSDX, `.odg` and `.diacraft` files.
- It takes the editing language from the system at the first start.
- It checks spelling while text is edited and in the Spelling window (F7). Programs check spelling by command. [Gaps](gaps.md)
  says what the check leaves out.
- The frame of the Help pane, the words of ScreenTips and the title bar's search are translated into every language of the window.
- A printed header or footer writes its date and time in the formats of the system's region, from CLDR's data. A date in the
  Shape Data window is written in the US form.
