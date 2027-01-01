//! Kani harnesses of what a code of a symbol face stands for, and of the parts of a color of rich text, with any code and any number. The tables hold a hash map, which is made with a fixed seed.

use super::*;

/// In place of the thread-local seeds of the standard hash map, which the system gives: two zeros.
#[expect(dead_code, reason = "the stub's stand-in for `LocalKey::with`: only `kani::stub` names it")]
struct FixedHashSeed<T>(std::marker::PhantomData<T>);

impl<T: From<(u64, u64)> + 'static> FixedHashSeed<T> {
    #[expect(dead_code, reason = "the stub's stand-in for `LocalKey::with`: only `kani::stub` names it")]
    fn with<F, R>(_: &'static std::thread::LocalKey<T>, f: F) -> R
    where
        F: FnOnce(&T) -> R,
    {
        f(&T::from((0, 0)))
    }
}

/// [`mark_character`], [`sign_character`] and [`symbol_character`], for **every** code: only the six codes of the marks have a character of the mark, every other sign is a round dot, and the
/// character of a symbol face is in its private-use range, a different one for each code.
#[kani::proof]
#[kani::unwind(8)]
fn a_code_of_a_symbol_face_is_a_mark_or_a_round_dot() {
    let code: u8 = kani::any();
    let mark = mark_character(code);
    assert!(mark.is_some() == matches!(code, 0xB7 | 0xA7 | 0x71 | 0x76 | 0xD8 | 0xFC));
    assert!(sign_character(code) == mark.unwrap_or('\u{2022}'));
    let own = u32::from(symbol_character(code));
    assert!(own >= 0xF000 && own <= 0xF0FF && own & 0xFF == u32::from(code));
    kani::cover!(mark == Some('\u{2022}'), "the round dot");
    kani::cover!(mark.is_none(), "a code of no mark");
}

/// `\red`, `\green` and `\blue` with **every** number: the part is the number held between 0 and 255, and no other part is touched.
#[kani::proof]
#[kani::unwind(8)]
#[kani::stub(std::thread::LocalKey::with, FixedHashSeed::with)]
fn a_part_of_a_color_is_its_number_held_between_0_and_255() {
    let value: i64 = kani::any();
    let at: usize = kani::any();
    kani::assume(at < 3);
    let mut tables = std::mem::ManuallyDrop::new(Tables::default());
    tables.color_part(["red", "green", "blue"][at], value);
    let part = tables.part[at];
    assert!(part.is_some_and(|part| i64::from(part) == value || (value < 0 && part == 0) || (value > 255 && part == 255)));
    assert!(tables.part[(at + 1) % 3].is_none() && tables.part[(at + 2) % 3].is_none());
    kani::cover!((value == i64::MIN) & (at == 2), "the least number there is");
}
