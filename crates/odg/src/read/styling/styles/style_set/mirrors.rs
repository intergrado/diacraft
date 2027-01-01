//! What a `style:mirror` value says.

/// What a `style:mirror` value says as (`FlipX`, `FlipY`) (ODF 1.4 Part 3 §20.321): `horizontal` and `vertical`, alone or together; `none`, `horizontal-on-odd` and
/// `horizontal-on-even` are no flip.
pub(crate) fn mirrors_said(value: &str) -> (bool, bool) {
    let has = |word: &str| value.split_ascii_whitespace().any(|t| t == word);
    (has("horizontal"), has("vertical"))
}
