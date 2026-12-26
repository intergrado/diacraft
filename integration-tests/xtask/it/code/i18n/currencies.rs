//! `cargo xtask i18n currencies`: the names of currencies of CLDR written into the catalogs, on a tiny CLDR folder made here.

use std::collections::{BTreeMap, BTreeSet};

use xtask::code::i18n;

/// The table of names as the window's file writes it: a pair with one name, and a name already marked for the lookup.
const NAMES: &str = r#"
const NAMES: [(&str, &str); 6] = [
    ("EUR", "Euro"),
    ("USD", nc_!("currency", "U.S. dollar")),
    ("PLZ", "Polish Zloty"),
    ("PLN", "Polish Zloty"),
    ("XEU", "ECU (pre-1998)"),
    ("MZM", "Metical"),
];
"#;

const HEAD: &str = "# DiaCraft's own rows.\n# A row is: context, the English text, the translation, separated by tabs.\n";

const GERMAN: [(&str, &str); 6] = [
    ("EUR", "Euro"),
    ("USD", "US-Dollar"),
    ("PLZ", "Polnischer Zloty (1950–1995)"),
    ("PLN", "Polnischer Zloty"),
    ("XEU", "Europäische Währungseinheit (XEU)"),
    ("MZM", "Mosambikanischer Metical (1980–2006)"),
];

/// CLDR's Italian lacks the two codes that the window's table has, as the real archive does.
const ITALIAN: [(&str, &str); 4] = [("EUR", "euro"), ("USD", "dollaro statunitense"), ("PLZ", "zloty (1950-1995)"), ("PLN", "zloty polacco")];

fn repo(tag: &str, locales: &[&str]) -> crate::TempDir {
    let dir = crate::TempDir::new(tag);
    dir.write("crates/ui-egui/src/panes/external_data/currency_names.rs", NAMES);
    for code in locales {
        let catalog = format!("{HEAD}\tCut\tx\nmenu\tCut\ty\nribbon\tCut\tz\n");
        dir.write(&format!("i18n/app/locales/{code}/diacraft.tsv"), &catalog);
    }
    dir
}

/// Writes the CLDR folder's file for `language` with `names`.
fn cldr_file(dir: &crate::TempDir, language: &str, names: &[(&str, &str)]) {
    let codes: serde_json::Map<String, serde_json::Value> =
        names.iter().map(|(code, name)| ((*code).to_owned(), serde_json::json!({ "displayName": name }))).collect();
    let mut main = serde_json::Map::new();
    main.insert(language.to_owned(), serde_json::json!({ "numbers": { "currencies": codes } }));
    dir.write(&format!("cldr/cldr-numbers-full/main/{language}/currencies.json"), &serde_json::json!({ "main": main }).to_string());
}

fn cldr(dir: &crate::TempDir, files: &[(&str, &[(&str, &str)])]) {
    dir.write("cldr/cldr-numbers-full/package.json", r#"{ "name": "cldr-numbers-full", "version": "49.0.0" }"#);
    for (language, names) in files {
        cldr_file(dir, language, names);
    }
}

fn run(dir: &crate::TempDir, more: &[&str]) -> Result<(), String> {
    let folder = dir.path().join("cldr").to_string_lossy().into_owned();
    let mut args = vec!["currencies", "--cldr", &folder];
    args.extend(more);
    i18n::run(dir.path(), &args)
}

fn catalog(dir: &crate::TempDir, code: &str) -> String {
    std::fs::read_to_string(dir.path().join(format!("i18n/app/locales/{code}/diacraft.tsv"))).unwrap()
}

/// The rows of the context `currency` of a catalog: the English text and the translation.
fn currency_rows(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.strip_prefix("currency\t"))
        .filter_map(|row| row.split_once('\t'))
        .map(|(english, translation)| (english.to_owned(), translation.to_owned()))
        .collect()
}

#[test]
fn a_row_for_each_name_goes_into_each_catalog_in_the_lists_order_with_a_capital_first_letter() {
    let dir = repo("i18n-currencies", &["de", "it"]);
    cldr(&dir, &[("de", &GERMAN), ("it", &ITALIAN)]);
    run(&dir, &[]).unwrap();
    let german = catalog(&dir, "de");
    let lines: Vec<&str> = german.lines().collect();
    assert_eq!(
        lines[..2],
        [
            "# DiaCraft's own rows.",
            "# The rows of the context `currency` are the names of Unicode CLDR 49.0.0 (Unicode-3.0), written by `cargo xtask i18n currencies`; see ATTRIBUTION.md.",
        ]
    );
    assert_eq!(
        lines[3..],
        [
            "\tCut\tx",
            "currency\tECU (pre-1998)\tEuropäische Währungseinheit (XEU)",
            "currency\tEuro\tEuro",
            "currency\tMetical\tMosambikanischer Metical (1980–2006)",
            "currency\tPolish Zloty\tPolnischer Zloty",
            "currency\tU.S. dollar\tUS-Dollar",
            "menu\tCut\ty",
            "ribbon\tCut\tz",
        ]
    );
    let italian = currency_rows(&catalog(&dir, "it"));
    assert_eq!(italian["U.S. dollar"], "Dollaro statunitense");
    assert_eq!(italian["Polish Zloty"], "Zloty polacco");
}

/// PLN and PLZ share one English name: the name of the code in use stands, never the one with the years of the other.
#[test]
fn a_name_of_two_codes_takes_cldrs_name_of_the_code_in_use() {
    let dir = repo("i18n-currencies-pair", &["de"]);
    cldr(&dir, &[("de", &GERMAN)]);
    run(&dir, &[]).unwrap();
    assert_eq!(currency_rows(&catalog(&dir, "de"))["Polish Zloty"], "Polnischer Zloty");
}

#[test]
fn italian_writes_by_hand_the_two_names_cldr_has_not() {
    let dir = repo("i18n-currencies-hand", &["it"]);
    cldr(&dir, &[("it", &ITALIAN)]);
    run(&dir, &[]).unwrap();
    let rows = currency_rows(&catalog(&dir, "it"));
    assert_eq!(rows["ECU (pre-1998)"], "Unità di conto europea");
    assert_eq!(rows["Metical"], "Metical mozambicano");
}

#[test]
fn a_code_without_a_name_is_an_error_that_names_it_and_writes_nothing() {
    let dir = repo("i18n-currencies-missing", &["de"]);
    let short: Vec<(&str, &str)> = GERMAN.into_iter().filter(|(code, _)| *code != "USD").collect();
    cldr(&dir, &[("de", &short)]);
    let before = catalog(&dir, "de");
    let error = run(&dir, &[]).unwrap_err();
    assert!(error.contains("de: no name for USD"), "{error}");
    let named_only_by_code: Vec<(&str, &str)> = GERMAN.into_iter().map(|(code, name)| (code, if code == "USD" { "USD" } else { name })).collect();
    cldr(&dir, &[("de", &named_only_by_code)]);
    let error = run(&dir, &[]).unwrap_err();
    assert!(error.contains("de: no name for USD"), "a name that is only the code is none: {error}");
    assert_eq!(catalog(&dir, "de"), before);
}

#[test]
fn check_says_what_a_changed_row_differs_in_and_passes_on_what_the_command_wrote() {
    let dir = repo("i18n-currencies-check", &["de", "it"]);
    cldr(&dir, &[("de", &GERMAN), ("it", &ITALIAN)]);
    let error = run(&dir, &["--check"]).unwrap_err();
    assert!(error.ends_with(": de, it"), "no rows yet: {error}");
    assert!(currency_rows(&catalog(&dir, "de")).is_empty(), "--check writes nothing");
    run(&dir, &[]).unwrap();
    run(&dir, &["--check"]).unwrap();
    let changed = catalog(&dir, "it").replace("Zloty polacco", "Zloty");
    dir.write("i18n/app/locales/it/diacraft.tsv", &changed);
    let error = run(&dir, &["--check"]).unwrap_err();
    assert!(error.ends_with(": it"), "{error}");
}

/// Two currencies with different English names must not get one name in a language.
#[test]
fn two_names_that_translate_alike_are_refused() {
    let dir = repo("i18n-currencies-same", &["de"]);
    let alike: Vec<(&str, &str)> = GERMAN.into_iter().map(|(code, name)| (code, if code == "USD" { "euro" } else { name })).collect();
    cldr(&dir, &[("de", &alike)]);
    let error = run(&dir, &[]).unwrap_err();
    for words in ["de:", "Euro", "U.S. dollar", "the same name"] {
        assert!(error.contains(words), "{words}: {error}");
    }
}

#[test]
fn another_release_of_cldr_is_refused_and_so_is_a_folder_with_no_catalog() {
    let dir = repo("i18n-currencies-release", &["de"]);
    cldr(&dir, &[("de", &GERMAN)]);
    dir.write("cldr/cldr-numbers-full/package.json", r#"{ "version": "48.0.0" }"#);
    let error = run(&dir, &[]).unwrap_err();
    assert!(error.contains("48.0.0") && error.contains("49.0.0"), "{error}");
    let empty = repo("i18n-currencies-none", &[]);
    cldr(&empty, &[]);
    let error = run(&empty, &[]).unwrap_err();
    assert!(error.contains("no folder of a language"), "{error}");
}

/// A language whose folder is there is written even with no catalog yet; a language with no folder needs no file of CLDR.
#[test]
fn a_folder_of_a_language_gets_its_rows_when_it_is_there() {
    let dir = repo("i18n-currencies-new", &[]);
    dir.write("i18n/app/locales/zh-hans/glossary.tsv", "");
    cldr(&dir, &[("zh-Hans", &[("EUR", "欧元"), ("USD", "美元"), ("PLN", "波兰兹罗提"), ("XEU", "欧洲货币单位"), ("MZM", "旧莫桑比克梅蒂卡尔")])]);
    run(&dir, &[]).unwrap();
    let rows = currency_rows(&catalog(&dir, "zh-hans"));
    assert_eq!(rows.len(), 5);
    assert_eq!(rows["U.S. dollar"], "美元");
}

/// The committed catalogs hold the 186 names, the same ones in each, and no two of a language are alike.
#[test]
fn each_catalog_of_the_tree_holds_186_names_of_currencies_and_no_two_alike() {
    let root = xtask::root();
    let mut english: Option<BTreeSet<String>> = None;
    for code in ["da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"] {
        let text = std::fs::read_to_string(root.join(format!("i18n/app/locales/{code}/diacraft.tsv"))).unwrap();
        let rows = currency_rows(&text);
        assert_eq!(rows.len(), 186, "{code}");
        let names: BTreeSet<String> = rows.values().map(|name| name.to_lowercase()).collect();
        assert_eq!(names.len(), rows.len(), "{code}: two currencies have one name");
        assert!(rows.values().all(|name| !name.starts_with(char::is_lowercase)), "{code}");
        assert!(rows.contains_key("Euro") && rows.contains_key("Yemeni Rial"), "{code}");
        let keys: BTreeSet<String> = rows.into_keys().collect();
        assert_eq!(*english.get_or_insert_with(|| keys.clone()), keys, "{code}");
    }
}
