# diacraft-i18n

The languages DiaCraft's window is offered in.

It holds:

- the catalogs of `i18n/app/locales/`, built in by `build.rs` from `i18n/languages.toml`, except in a `wasm32` build, which is given them while it runs (`provide`);
- the current language and the macros `tl!`, `tc!`, `tn!`, `n_!` and `nc_!`;
- the lookup of a finished English reason of the engine or a reader of files (`reason`), which finds the row whose text with places fits it;
- the choice of a language from the system's preferred ones;
- the reading of a contributor's folder of catalogs.

The crate never panics and never reads a file of its own accord. A catalog past 2 MiB is not used, a row past 16 KiB is left out, a catalog keeps 20,000 rows, and a language tag past 35 bytes names no language (`src/limits.rs`).
