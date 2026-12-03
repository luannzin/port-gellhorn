// The mark, 32 by 32 pixels: a sun going down behind a water line, in the dusk of Deskline's mark (4x4 Bayer
// dither). Drawn by code, so there is no picture of anyone else in it. Shared with build.rs, which makes the
// executable's icon of it.

const DUSK_RGB: [[u8; 3]; 4] = [[0x3a, 0x2a, 0x6b], [0x7a, 0x33, 0x61], [0xe0, 0x70, 0x3f], [0xff, 0xd1, 0x80]];
const NIGHT: [u8; 3] = [0x11, 0x0d, 0x24];
const BAYER: [u8; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];

/// RGBA, row by row.
pub fn mark() -> Vec<u8> {
    let mut out = Vec::with_capacity(32 * 32 * 4);
    for y in 0..32i32 {
        for x in 0..32i32 {
            let bayer = f32::from(BAYER[((y % 4) * 4 + x % 4) as usize]) / 16.0;
            let (dx, dy) = (x as f32 - 15.5, y as f32 - 17.5);
            let corner = (x == 0 || x == 31) && !(2..30).contains(&y) || (y == 0 || y == 31) && !(2..30).contains(&x);
            let sun = y < 20 && dx * dx + dy * dy < 64.0;
            let color = if sun {
                DUSK_RGB[if (y as f32 - 10.0) / 10.0 > bayer { 2 } else { 3 }]
            } else if y < 20 {
                // The sky: violet above, plum towards the water.
                DUSK_RGB[usize::from(y as f32 / 20.0 > bayer)]
            } else if y % 3 == 2 && (dx.abs() < 12.0 - (y - 20) as f32 * 0.7) {
                // The sun's light on the water.
                DUSK_RGB[if bayer < 0.5 { 3 } else { 2 }]
            } else {
                NIGHT
            };
            out.extend_from_slice(&[color[0], color[1], color[2], if corner { 0 } else { 255 }]);
        }
    }
    out
}
