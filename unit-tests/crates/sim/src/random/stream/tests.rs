use super::{STEP, Stream};

/// The first words of SplitMix64 from a bare state. For the seed 0 they are the ones that other programs give too.
#[test]
fn a_state_gives_the_words_of_splitmix64() {
    let cases = [
        (0, [0xE220_A839_7B1D_CDAF, 0x6E78_9E6A_A1B9_65F4, 0x06C4_5D18_8009_454F, 0xF88B_B8A8_724C_81EC]),
        (1, [0x910A_2DEC_8902_5CC1, 0xBEEB_8DA1_658E_EC67, 0xF893_A2EE_FB32_555E, 0x71C1_8690_EE42_C90B]),
        (u64::MAX, [0xE4D9_7177_1B65_2C20, 0xE99F_F867_DBF6_82C9, 0x382F_F84C_B272_81E9, 0x6D1D_B36C_CBA9_82D2]),
    ];
    for (state, wanted) in cases {
        let mut stream = Stream(state);
        assert_eq!([(); 4].map(|()| stream.word()), wanted, "{state}");
    }
}

/// The streams 0, 4 and 8 of the seed 1.
#[test]
fn the_streams_of_a_seed_begin_and_go_on_as_they_always_did() {
    let first = [0.693_512_139_010_229_2, 0.971_766_839_855_231_3, 0.426_568_811_584_797_3, 0.806_207_308_437_003_2];
    let fourth = [0.367_404_059_777_315_3, 0.849_107_610_012_212_1, 0.812_007_238_354_774_8, 0.355_786_288_087_772_8, 0.228_024_978_312_145_52];
    let eighth = [0.457_053_920_002_955_86, 0.498_127_678_737_870_9, 0.660_031_734_831_074_1, 0.085_510_399_777_201_32, 0.491_814_372_987_472_2];
    for (number, state, shares) in
        [(0, 0x5E41_AB08_7439_611E, &first[..]), (4, 0xDEF4_34E3_9805_1D63, &fourth[..]), (8, 0x2C25_5CAC_8788_03D9, &eighth[..])]
    {
        let mut stream = Stream::new(1, number);
        assert_eq!(stream, Stream(state));
        for wanted in shares {
            assert_eq!(stream.share(), *wanted, "stream {number}");
        }
    }
}

#[test]
fn two_streams_of_a_seed_differ_and_a_draw_from_one_leaves_the_other() {
    let (mut one, mut two) = (Stream::new(42, 0), Stream::new(42, 1));
    let untouched = two.clone();
    let of_one = [(); 8].map(|()| one.share());
    assert_eq!(two, untouched);
    let of_two = [(); 8].map(|()| two.share());
    assert!(of_one.iter().all(|share| !of_two.contains(share)));
}

/// The states whose next word is 0 and the largest there is.
#[test]
fn a_share_is_from_0_to_under_1_and_one_for_a_logarithm_is_above_0() {
    let (least, most) = (Stream(0x61C8_8646_80B5_83EB), Stream(0x3162_8AF6_7B21_31AB));
    assert_eq!((least.clone().word(), most.clone().word()), (0, u64::MAX));
    assert_eq!((least.clone().share(), most.clone().share()), (0.0, 1.0 - STEP));
    assert_eq!((least.clone().inner(), most.clone().inner()), (STEP / 2.0, 1.0 - STEP));
}
