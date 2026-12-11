# Localization parity

> **Last reviewed:** 2026-11-27

The target is the reference app's desktop edition, and M1 sets which release. The reference app was never taken apart: what it does comes from public documentation and public sample files, and the files DiaCraft writes are being tested by opening them in it, in LibreOffice Draw and in draw.io.

**Headline:** English is the default. Starter catalogues for Danish, French, German, Italian, Spanish and Swedish cover the ribbon's tab names, overflow, expand button, Comments and Share. Other interface text falls back to English. What the reference app ships in which languages is looked into later, from public sources only. Three designs and their plans were approved by the owner on 2026-11-26: translating the interface and the website, the language of text with spelling and proofing and in-app help, search and contextual help.

| Language | UI strings translated | Status |
|---|---|---|
| English | Source language | Default and fallback |
| Danish | 19 labels in the [ribbon catalogue](../i18n/ui/da/ribbon.tsv) (counted from its rows) | Partial |
| French | 19 labels in the [ribbon catalogue](../i18n/ui/fr/ribbon.tsv) (counted from its rows) | Partial |
| German | 19 labels in the [ribbon catalogue](../i18n/ui/de/ribbon.tsv) (counted from its rows) | Partial |
| Italian | 19 labels in the [ribbon catalogue](../i18n/ui/it/ribbon.tsv) (counted from its rows) | Partial |
| Spanish | 19 labels in the [ribbon catalogue](../i18n/ui/es/ribbon.tsv) (counted from its rows) | Partial |
| Swedish | 19 labels in the [ribbon catalogue](../i18n/ui/sv/ribbon.tsv) (counted from its rows) | Partial |

## Interface language

To try the translated labels in a source build, close the desktop app and add these lines to the profile's `config.toml`, then reopen the app. If the file already has an `[interface]` section, add only the setting to that section. The [settings paths](development.md#the-persons-settings) depend on the platform and whether the app runs in portable mode.

```toml
[interface]
display_language = "de"
```

Choose `"da"` (Danish), `"fr"` (French), `"de"` (German), `"it"` (Italian), `"es"` (Spanish) or `"sv"` (Swedish). Set `display_language = "en"` for English or `display_language = "auto"` to follow the system's preferred language, with English when there is no matching catalogue. The browser build reads the same setting from its local profile, which stores the TOML under `diacraft.config`. There is no language picker yet. This setting does not change document text or its editing language. The command line and the website remain in English.

The ribbon catalogues in `i18n/ui/<language>/ribbon.tsv` use the shared `craft-i18n` format: UTF-8 rows of `@id`, a stable label identifier and the translation, separated by tabs. Keep the identifiers as written. The UI tests check each embedded catalogue for all the labels the tab row uses.

## Document language and help

DiaCraft edits right-to-left text, reads and writes language tags on text runs in VSDX, `.odg` and `.diacraft` files, and seeds the profile's editing language from the system. The language data tables and help crate exist, but there is no spelling check and the app does not yet show in-app help.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-11 | minor | The starter ribbon catalogues add Danish, French, Italian, Spanish and Swedish, with 19 labels each |
| 2026-12-11 | minor | German ribbon labels and the profile's interface-language setting; no language picker or spelling check |
| 2026-11-27 | minor | The headline says what of the three designs is built on `main` (right-to-left text and its editing, the language of text runs, the settings file written at the first start with the editing language from the system, the language data, the help crate, which no program uses yet), and that the window has no interface-language setting, where it said nothing was built |
| 2026-11-26 | minor | The headline says the translation, language and proofing, and in-app help designs were approved with their plans on 2026-11-26, and nothing of them is built |
| 2026-11-23 | minor | The headline says the languages are looked into later, from public sources only |
| 2026-11-23 | minor | The reference product is named only in the format lists ("the reference app" or VSDX elsewhere), and the page keeps to the words of the public tree |
| 2026-10-31 | major | Created for M0 |
