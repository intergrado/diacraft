//! The run-length forms against a simple model: a list of the pixels that a stream sets, each with its place, however far the place is outside.

use proptest::prelude::*;

use super::super::unpack;

/// One code of a stream.
#[derive(Clone, Debug)]
enum Code {
    Run(u8, u8),
    Literals(Vec<u8>),
    RowEnd,
    Jump(u8, u8),
    End,
}

fn code() -> impl Strategy<Value = Code> {
    prop_oneof![
        4 => (1..=255u8, any::<u8>()).prop_map(|(count, value)| Code::Run(count, value)),
        4 => (1..=9u8, any::<u8>()).prop_map(|(count, value)| Code::Run(count, value)),
        4 => proptest::collection::vec(any::<u8>(), 3..=255).prop_map(Code::Literals),
        4 => proptest::collection::vec(any::<u8>(), 3..=9).prop_map(Code::Literals),
        4 => Just(Code::RowEnd),
        2 => (0..=9u8, 0..=3u8).prop_map(|(right, down)| Code::Jump(right, down)),
        1 => (any::<u8>(), any::<u8>()).prop_map(|(right, down)| Code::Jump(right, down)),
        1 => Just(Code::End),
    ]
}

/// The bytes of the codes. A literal of the form of 4 bits has the lower halves of two of its numbers in each byte.
fn stream(codes: &[Code], four: bool) -> Vec<u8> {
    let mut out = Vec::new();
    for code in codes {
        match code {
            Code::Run(count, value) => out.extend([*count, *value]),
            Code::RowEnd => out.extend([0, 0]),
            Code::End => out.extend([0, 1]),
            Code::Jump(right, down) => out.extend([0, 2, *right, *down]),
            Code::Literals(values) => {
                out.extend([0, u8::try_from(values.len()).unwrap()]);
                let from = out.len();
                if four {
                    out.extend(values.chunks(2).map(|two| two[0] % 16 * 16 + two.get(1).map_or(0, |low| low % 16)));
                } else {
                    out.extend(values);
                }
                if (out.len() - from) % 2 == 1 {
                    out.push(0xEE);
                }
            }
        }
    }
    out
}

/// What the codes set, by the words of the form.
fn model(codes: &[Code], width: usize, height: usize, four: bool) -> Vec<u8> {
    let stride = width.div_ceil(4) * 4;
    let mut rows = vec![0; stride * height];
    let (mut x, mut y) = (0, 0);
    for code in codes {
        let pixels: Vec<u8> = match code {
            Code::Run(count, value) => {
                let two = if four { [value / 16, value % 16] } else { [*value; 2] };
                two.into_iter().cycle().take(usize::from(*count)).collect()
            }
            Code::Literals(values) => values.iter().map(|value| if four { value % 16 } else { *value }).collect(),
            Code::RowEnd => {
                (x, y) = (0, y + 1);
                continue;
            }
            Code::Jump(right, down) => {
                (x, y) = (x + usize::from(*right), y + usize::from(*down));
                continue;
            }
            Code::End => break,
        };
        for (at, pixel) in (x..).zip(&pixels) {
            if at < width && y < height {
                rows[y * stride + at] = *pixel;
            }
        }
        x += pixels.len();
    }
    rows
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_stream_of_any_codes_gives_the_pixels_that_the_model_says(
        codes in proptest::collection::vec(code(), 0..24), width in 1..300u32, height in 1..12u32, narrow in any::<bool>(), four in any::<bool>(),
    ) {
        let width = if narrow { width % 9 + 1 } else { width };
        let rows = unpack(&stream(&codes, four), width, height, four);
        prop_assert_eq!(rows, Some(model(&codes, width as usize, height as usize, four)));
    }
}
