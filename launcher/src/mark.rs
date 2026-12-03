// The inks that every picture here is printed in, and the mark, 32 by 32 pixels: a sun going down behind a water line.
// Drawn by code, so there is no picture of anyone else in it. Shared with build.rs, which makes the executable's icon
// of it.

pub type Ink = [u8; 3];

/// From the night to the sun: night, deep, violet, orchid, rose, coral, peach, sun. DESIGN.md says where each is used.
pub const INKS: [Ink; 8] = [
    [0x12, 0x0c, 0x24],
    [0x24, 0x1a, 0x5e],
    [0x4b, 0x2a, 0x8f],
    [0x8e, 0x3a, 0x9d],
    [0xd9, 0x50, 0x8f],
    [0xff, 0x8a, 0x6b],
    [0xff, 0xc9, 0x8a],
    [0xff, 0xef, 0xc2],
];

/// 0 to 1, the threshold of an ordered dither at a pixel: 8 by 8, as in a printed picture.
pub fn bayer(x: usize, y: usize) -> f32 {
    let (mut value, mut x, mut y) = (0, x, y);
    for _ in 0..3 {
        value = value * 4 + [[0, 2], [3, 1]][y % 2][x % 2];
        (x, y) = (x / 2, y / 2);
    }
    value as f32 / 64.0
}

/// The ink at `tone`, 0 to 7. Between two inks, the dither picks one of them.
pub fn ink(tone: f32, x: usize, y: usize) -> Ink {
    INKS[((tone + bayer(x, y)) as usize).min(7)]
}

/// RGBA, row by row.
pub fn mark() -> Vec<u8> {
    let mut out = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32usize {
        for x in 0..32usize {
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 17.5);
            let corner = (x == 0 || x == 31) && !(2..30).contains(&y) || (y == 0 || y == 31) && !(2..30).contains(&x);
            let sun = y < 20 && dx * dx + dy * dy < 72.0;
            let tone = if sun {
                7.0 - (y as f32 - 9.0) * 0.17
            } else if y < 20 {
                1.2 + y as f32 * 0.14
            } else if y % 3 == 2 && (dx.abs() < 12.0 - (y - 20) as f32 * 0.7) {
                // The sun's light on the water.
                5.2
            } else {
                0.0
            };
            let color = ink(tone, x, y);
            out.extend_from_slice(&[color[0], color[1], color[2], if corner { 0 } else { 255 }]);
        }
    }
    out
}
