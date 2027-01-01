use std::collections::HashSet;

use super::*;

#[test]
fn a_token_is_fresh_each_time_and_64_hexadecimal_digits() {
    let tokens: HashSet<String> = (0..8).map(|_| fresh().unwrap()).collect();
    assert_eq!(tokens.len(), 8);
    assert!(tokens.iter().all(|token| is_one(token)), "{tokens:?}");
    // The two halves are of two threads, and so of two keys.
    assert!(tokens.iter().all(|token| token[..32] != token[32..]));
}

#[test]
fn only_the_whole_token_matches() {
    let token = fresh().unwrap();
    assert!(matches(&token, &token));
    let mut last = token.clone();
    let digit = if last.pop() == Some('0') { '1' } else { '0' };
    last.push(digit);
    let (longer, upper, accents) = (format!("{token}0"), token.to_uppercase(), "é".repeat(32));
    let others: [&str; 5] = ["", &token[1..], &longer, &last, &accents];
    for other in others {
        assert!(!matches(&token, other), "{other}");
    }
    // A token is sent as it was written. One of digits alone has no other letters.
    assert_eq!(matches(&token, &upper), token == upper);
    // A window without a token of its own lets nobody through.
    assert!(!matches("", "") && !matches("short", "short"));
}
