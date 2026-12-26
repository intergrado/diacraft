# DiaCraft's translations

The languages of the window, of Help and of the website, and their catalogs.

| Path | What it holds |
|---|---|
| `languages.toml` | The languages offered, each with its own name, its scripts, whether an AI model wrote the translation, and whether Help is translated into it (`help`). |
| `app/locales/<code>/diacraft.tsv` | The catalog of one language: DiaCraft's own rows. |
| `app/locales/<code>/glossary.tsv` | The glossary of one language, for translators: the English term, the language's term and the reason for it. The programs do not read it. |
| `help/<code>/<topic id>.tsv` | The translations of one Help topic: context, the English piece, the translation. A language with `help = "translated"` has them. `cargo xtask help check` holds them to the rules of the program. |
| `app/source.tsv` | The words to translate, one row each: context, English, the files that hold it, a note. `cargo xtask i18n extract` makes it, again after every merge, from the window's code, the tables of commands, tips and Help, the `--help` pages and the reasons a person can meet. `cargo xtask i18n report` names the rows each catalog lacks. |
| `app/lint-allow/` | The lines that hold a word on purpose outside a lookup, for `cargo xtask i18n`: a file for each area of the window. |
| `app/not-yet/` | The places of the window whose words are not looked up yet: a file for each area but the ribbon. The `reasons-*.txt` files list the places whose reasons cannot all be rows yet. The lists only shrink. |
| `app/reasons.txt` | The files whose errors' own words a person can meet. |
| `app/shape-menu.txt` | The items that the built-in shapes bring to their right-click menu, one on each line. A test of the engine holds the list to the shapes. |
| `app/english/` | The reasons that only programs meet, which stay English: a file for each area. |
| `help/<code>/whats-new.tsv` | What's New in the language, which `cargo xtask help --write` makes from the words of the release notes. Never edit it. |
| `site/<code>/<page>.tsv` | The translations of one page of the website; `site/<code>/common.tsv` holds what every page shares. |

The list `app/source.tsv` takes the words of the window's code, of the tables of commands, tips and Help, and of the two `--help` pages (context `cli`). `cargo xtask i18n report` says which of its rows each catalog lacks.

A catalog is UTF-8 text. A row is a context, the English text and the translation, separated by tabs. A line that starts with `#` is a comment.

- **The ribbon's rows** have the context `ribbon`. An English text that means two things on the ribbon has a second row, in a context that names the place (`ribbon.fill`, `ribbon.tab`). The place looks its own row up first, then the ribbon's.
- **A count** is one row of the context `@plural`. Its English is the text for one and the text for other numbers, joined by `|`. Its translation gives the forms of the language, joined the same way.
- **A reason** has the context `@msg`: why a command was refused, what is wrong with a file, what a save left out. Its English holds the places of the values (`{name}`), and its translation holds the same places in any order. A value stays as it is.
- **A reason with a count** has the context `@msgplural`, with the forms joined as in `@plural`.
- **A row with an empty context** translates the text wherever no context row does.
- **A Help row** has the context of the piece it stands for (`title`, `summary`, `keywords`, `description`, `seo_title`, `heading`, `para`, `item`, `note`, `cell`, `alt`). A piece with no row shows in English, so a changed English paragraph is English until its row is written again.

At a release each catalog has a row for every row of the list (`cargo xtask i18n release`). Between releases a word just added can have no row.

The desktop programs build the catalogs in. The browser version fetches the catalog of the language it shows from its own site, and the Help of a language with translated Help as one file, translated already. A text with no row shows in English.

See [how to send a correction or a whole translation](../docs/translating.md), with the style note of each language. Its chapter "Help and the website" says how those catalogs are written and checked.
