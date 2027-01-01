//! A key as text: read from the registry's way of writing it, and written the way people know it.

use diacraft_help::chord::{Chord, Platform};
use egui::{Context, Key, KeyboardShortcut, ModifierNames, Modifiers, TextStyle};

/// The shortcut a registry string names, if it names one this window knows how to press.
pub fn parse(spec: &str) -> Option<KeyboardShortcut> {
    let mut modifiers = Modifiers::NONE;
    let mut key = None;
    let mut words = spec.split('+').peekable();
    while let Some(word) = words.next() {
        // A key that is `+` itself ends the string with an empty last word; it is not one this window uses.
        let last = words.peek().is_none();
        match word {
            "Cmd" if !last => modifiers |= Modifiers::COMMAND,
            "Ctrl" if !last => modifiers |= Modifiers::CTRL,
            "Shift" if !last => modifiers |= Modifiers::SHIFT,
            "Alt" if !last => modifiers |= Modifiers::ALT,
            "=" if last => key = Some(Key::Equals),
            "-" if last => key = Some(Key::Minus),
            name if last => key = Key::from_name(name),
            _ => return None,
        }
    }
    key.map(|k| KeyboardShortcut::new(modifiers, k))
}

/// A key as the window writes it everywhere: in a tip, a menu, the File view, the Customize list and a help link, so that each says it the same way. The
/// modifiers are written as egui writes them, a punctuation key by its sign (`=`, `-`, `[`, `;`) and a named key as the help writes it
/// (`diacraft_help::chord`: Esc, Page Up). On a Mac whose faces have the signs of its menus ([`crate::window::fonts`] adds the face that has them) the key
/// is written with them, in the Mac's order, and a named key has its sign only where the faces have that one too.
pub(crate) fn shown_key(ctx: &Context, shortcut: &KeyboardShortcut) -> String {
    let held = shortcut.modifiers;
    let mac = ctx.os().is_mac();
    let key = key_name(shortcut.logical_key);
    let word = Chord { cmd: false, ctrl: false, alt: false, shift: false, key: key.to_owned() };
    if mac && has_signs(ctx, "\u{2318}\u{2325}\u{2303}\u{21E7}") {
        let sign = word.display(Platform::Mac);
        let key = if has_signs(ctx, &sign) { sign } else { word.display(Platform::Windows) };
        let modifiers = Chord { cmd: held.command || held.mac_cmd, ctrl: held.ctrl, alt: held.alt, shift: held.shift, key: String::new() };
        return modifiers.display(Platform::Mac) + &key;
    }
    let key = word.display(Platform::Windows);
    let modifiers = ModifierNames::NAMES.format(&held, mac);
    if modifiers.is_empty() { key } else { format!("{modifiers}+{key}") }
}

/// The name of `key` as a chord writes it: a punctuation key by its sign, every other key by egui's name, which is the help's name too.
fn key_name(key: Key) -> &'static str {
    match key {
        // egui's sign for the minus key is the mathematical minus, and it has none for the quote.
        Key::Minus => "-",
        Key::Quote => "'",
        // egui's signs for the arrows are triangles: the help says Up, Down, Left, Right.
        Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp => key.name(),
        _ => key.symbol_or_name(),
    }
}

/// Whether the faces the window lays its text out in have every character of `signs`.
fn has_signs(ctx: &Context, signs: &str) -> bool {
    let font = TextStyle::Body.resolve(&ctx.global_style());
    ctx.fonts_mut(|fonts| fonts.has_glyphs(&font, signs))
}
