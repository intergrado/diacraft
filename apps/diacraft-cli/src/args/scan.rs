//! The words looked at alone and loosely, before the line is read or when it is a mistake: what `--color` and `--lang` asked for.

use crate::term::When;

/// What a line that has `--lang` where it does not go is told.
pub(super) const LANG_ALONE: &str = "--lang goes with --help or --version";

/// What `--color` asked for on this line, or `Auto` when it is not given or its value is no choice. Looked at alone, and loosely, so that the page and the messages can be
/// coloured as asked even when the rest of the line is a mistake (`parse` is what says it is).
pub fn scan_color(args: &[String]) -> When {
    let mut found = When::Auto;
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        let value = if arg == "--color" { rest.next().map(String::as_str) } else { arg.strip_prefix("--color=") };
        if let Some(when) = value.and_then(When::of) {
            found = when;
        }
    }
    found
}

/// What `--lang` gave before a `--` that ends the options, so that the help and the page after a mistake follow it.
pub fn scan_lang(args: &[String]) -> Option<String> {
    let mut found = None;
    let mut rest = args.iter().take_while(|arg| *arg != "--");
    while let Some(arg) = rest.next() {
        let value = if arg == "--lang" { rest.next().map(String::as_str) } else { arg.strip_prefix("--lang=") };
        if let Some(value) = value.filter(|value| !value.starts_with('-')) {
            found = Some(value.to_owned());
        }
    }
    found
}

/// How many times `--color` is on the line, before a `--` that ends the options.
pub(super) fn color_given(args: &[String]) -> usize {
    args.iter().take_while(|arg| *arg != "--").filter(|arg| *arg == "--color" || arg.starts_with("--color=")).count()
}
