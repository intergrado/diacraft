//! What keeps a drawn number the same on every machine and in the browser: no source of the crate takes its maths from the system.
//!
//! The draws themselves are private to the crate. Their table of pinned bits is `unit-tests/crates/sim/src/random/draws.rs`.

use std::path::Path;

/// The functions of `f64` whose last digit each system's library rounds its own way, `mul_add`, and the narrower float.
const REFUSED: &[&str] = &[
    "acos", "acosh", "asin", "asinh", "atan", "atan2", "atanh", "cbrt", "cos", "cosh", "erf", "erfc", "exp2", "exp_m1", "f32", "hypot", "ln",
    "ln_1p", "ln_gamma", "log10", "log2", "mul_add", "powf", "powi", "sin", "sin_cos", "sinh", "tan", "tanh",
];

/// What the crate takes from `libm`. The first two are functions of `f64` as well, which are the system's and refused.
const FROM_LIBM: &[&str] = &["exp", "log", "pow"];

/// The names in `source` that it may not use, each with its line. Comments do not count.
fn refused(source: &str) -> Vec<String> {
    let mut found = Vec::new();
    for (at, line) in source.lines().enumerate() {
        let code = line.split("//").next().unwrap();
        let mut end = 0;
        for word in code.split(|c: char| !c.is_alphanumeric() && c != '_') {
            let before = &code[..end];
            end += word.len();
            let follows = code[end..].chars().next();
            end += follows.map_or(0, char::len_utf8);
            let of_float = before.ends_with('.') || before.ends_with("f64::");
            if REFUSED.contains(&word) || (FROM_LIBM[..2].contains(&word) && of_float) {
                found.push(format!("{}: {word}", at + 1));
            }
        }
        for used in code.split("libm::").skip(1) {
            let names = used.strip_prefix('{').map_or_else(
                || used.split(|c: char| !c.is_alphanumeric() && c != '_' && c != '*').next().into_iter().collect::<Vec<_>>(),
                |list| list.split('}').next().unwrap().split(',').map(str::trim).collect(),
            );
            found.extend(names.iter().filter(|name| !FROM_LIBM.contains(name)).map(|name| format!("{}: libm::{name}", at + 1)));
        }
    }
    found
}

/// The sources below `folder`, each with what it may not use.
fn read(folder: &Path, sources: &mut usize, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            read(&path, sources, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            *sources += 1;
            let source = std::fs::read_to_string(&path).unwrap();
            found.extend(refused(&source).into_iter().map(|what| format!("{}:{what}", path.display())));
        }
    }
}

#[test]
fn no_source_takes_its_maths_from_the_machine() {
    let (mut sources, mut found) = (0, Vec::new());
    read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut sources, &mut found);
    assert!(sources > 50, "{sources} sources");
    assert!(found.is_empty(), "take `log`, `exp` or `pow` of `libm`, or write it with the four operations and `sqrt`: {found:#?}");
}

#[test]
fn each_way_to_the_machines_maths_is_seen() {
    let refused_lines = [
        ("let x = y.ln();", "1: ln"),
        ("let x = f64::ln(y);", "1: ln"),
        ("\n        .exp()", "2: exp"),
        ("let x = f64::exp(y);", "1: exp"),
        ("let x = y.log(2.0);", "1: log"),
        ("let x = y.powi(2);", "1: powi"),
        ("let x = a.mul_add(b, c);", "1: mul_add"),
        ("let x: f32 = 1.0;", "1: f32"),
        ("use libm::{exp, sqrt};", "1: libm::sqrt"),
        ("use libm::*;", "1: libm::*"),
        ("let x = libm::tgamma(y);", "1: libm::tgamma"),
        ("use libm::{tgamma as log};", "1: libm::tgamma as log"),
    ];
    for (source, wanted) in refused_lines {
        assert_eq!(refused(source), [wanted], "{source}");
    }
    let allowed = "use libm::{exp, log, pow};\nlet x = libm::exp(y) + log(pow(y, 2.0)) - y.sqrt().floor(); // not y.ln()\nlet y = 2_u64.pow(3);";
    assert_eq!(refused(allowed), Vec::<String>::new());
}
