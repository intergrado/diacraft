use super::*;

/// What [`without_thousands`] is to give, said another way: a number with commas is taken apart from the right, three digits at a time.
fn by_threes(number: &str) -> Option<String> {
    if !number.contains(',') {
        return Some(number.to_owned());
    }
    let whole = number.split('.').next().unwrap_or_default();
    if number.len() > whole.len() && number.get(whole.len()..)?.contains(',') {
        return None;
    }
    let digits = whole.strip_prefix(['+', '-']).unwrap_or(whole);
    let bytes: Vec<u8> = digits.bytes().rev().collect();
    let marks = bytes.iter().enumerate().all(|(at, b)| if at % 4 == 3 { *b == b',' } else { b.is_ascii_digit() });
    let first = digits.split(',').next().unwrap_or_default();
    let stands = marks && !first.is_empty() && first.bytes().any(|b| b != b'0');
    stands.then(|| number.replace(',', ""))
}

/// Every text of up to eight characters of a digit, a 0, a comma, a point and a sign: the commas go exactly where each stands before three digits, and any other text with one is no number.
#[test]
fn commas_go_only_where_marks_of_thousands_can_stand() {
    let characters = ['7', '0', ',', '.', '-'];
    let mut texts = vec![String::new()];
    let mut taken = 0;
    for _ in 0..8 {
        texts = texts.iter().flat_map(|text| characters.map(|c| format!("{text}{c}"))).collect();
        for text in &texts {
            let got = without_thousands(text).map(Cow::into_owned);
            assert_eq!(got, by_threes(text), "{text}");
            taken += usize::from(got.is_some() && text.contains(','));
        }
    }
    assert!(taken > 100, "{taken}");
}
