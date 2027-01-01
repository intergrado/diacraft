//! The fixed colour lists: black and white, the 16 Windows colours, the 216 web colours with 40 greys, and even greys.

/// The levels of a web colour's channel: the multiples of 51.
const SIXTHS: [u8; 6] = [0, 51, 102, 153, 204, 255];

/// The 16 colours of the Windows palette.
pub(super) const WINDOWS: [[u8; 3]; 16] = [
    [0, 0, 0],
    [128, 0, 0],
    [0, 128, 0],
    [128, 128, 0],
    [0, 0, 128],
    [128, 0, 128],
    [0, 128, 128],
    [192, 192, 192],
    [128, 128, 128],
    [255, 0, 0],
    [0, 255, 0],
    [255, 255, 0],
    [0, 0, 255],
    [255, 0, 255],
    [0, 255, 255],
    [255, 255, 255],
];

/// Black, then white.
pub(super) fn black_and_white() -> Vec<[u8; 3]> {
    vec![[0; 3], [255; 3]]
}

/// `levels` greys from black to white, evenly spaced: 16 or 256, which divide 255 without a rest.
pub(super) fn grays(levels: u16) -> Vec<[u8; 3]> {
    let step = 255 / levels.saturating_sub(1).max(1);
    (0..levels).map(|level| [u8::try_from(level.saturating_mul(step)).unwrap_or(u8::MAX); 3]).collect()
}

/// The 216 colours whose channels are multiples of 51, then 40 greys evenly spaced between black and white and none of them.
pub(super) fn web_and_grays() -> Vec<[u8; 3]> {
    let web = SIXTHS.iter().flat_map(|&r| SIXTHS.iter().flat_map(move |&g| SIXTHS.iter().map(move |&b| [r, g, b])));
    // The greys are k/41 of the way to white, for k from 1 to 40, to the nearest level.
    let greys = (1_u32..=40).map(|k| [u8::try_from((k * 510 + 41) / 82).unwrap_or(u8::MAX); 3]);
    web.chain(greys).collect()
}
