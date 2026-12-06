//! The picture over each page: a run-down coast at dusk, printed in eight inks with an ordered dither. It is drawn
//! here, from numbers alone. The sun goes down as the launcher gets ready, and a lamp on the pier is lit for each step
//! that is done.

use crate::mark::{INKS, Ink, ink};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// Where the sun stands from left to right, 0 to 1.
    pub across: f32,
    /// How far the middle of the sun is over the water, in sun radiuses. Under 0 it sinks.
    pub up: f32,
    /// The lamps on the pier that are lit, when there is a pier.
    pub lamps: Option<usize>,
    pub shore: Shore,
}

/// What stands before the sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shore {
    Palms,
    Poles,
    Cranes,
}

pub const LAMPS: usize = 4;
/// The lamps' light, and its halo.
pub const TEAL: Ink = [0x7f, 0xe3, 0xd4];
const GLASS: Ink = [0x2f, 0x7f, 0x8f];

struct Paper {
    w: usize,
    h: usize,
    dots: Vec<Ink>,
}

impl Paper {
    fn put(&mut self, x: f32, y: f32, color: Ink) {
        if x >= 0.0 && y >= 0.0 && (x as usize) < self.w && (y as usize) < self.h {
            self.dots[y as usize * self.w + x as usize] = color;
        }
    }

    fn bar(&mut self, x: f32, y: f32, w: f32, h: f32, color: Ink) {
        for row in 0..h.round() as usize {
            for column in 0..w.round() as usize {
                self.put(x + column as f32, y + row as f32, color);
            }
        }
    }

    /// A stroke along `at`, which gives a place for 0 to 1.
    fn stroke(&mut self, steps: f32, thick: impl Fn(f32) -> f32, at: impl Fn(f32) -> (f32, f32), color: Ink) {
        for n in 0..=steps as usize {
            let t = n as f32 / steps;
            let ((x, y), size) = (at(t), thick(t).max(1.0));
            self.bar((x - size / 2.0).round(), (y - size / 2.0).round(), size, size, color);
        }
    }

    fn line(&mut self, from: (f32, f32), to: (f32, f32), thick: f32, color: Ink) {
        let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).max(1.0);
        self.stroke(steps, |_| thick, |t| (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t), color);
    }
}

/// 0 to 1, the same every time for the same two numbers.
fn chance(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x9e37_79b1) ^ (y as u32).wrapping_mul(0x85eb_ca77);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    ((n ^ (n >> 15)) & 0xffff) as f32 / 65536.0
}

fn smooth(from: f32, to: f32, x: f32) -> f32 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// `chance` with soft passages between the whole numbers.
fn drift(x: f32, y: f32) -> f32 {
    let (column, row) = (x.floor(), y.floor());
    let (tx, ty) = (smooth(0.0, 1.0, x - column), smooth(0.0, 1.0, y - row));
    let at = |dx: i32, dy: i32| chance(column as i32 + dx, row as i32 + dy);
    let line = |dy: i32| at(0, dy) + (at(1, dy) - at(0, dy)) * tx;
    line(0) + (line(1) - line(0)) * ty
}

/// The picture, row by row. Its last rows are all night, so that the page goes on from it without an edge.
pub fn draw(w: usize, h: usize, view: &View) -> Vec<Ink> {
    let (fw, fh) = (w as f32, h as f32);
    let sea = (fh * 0.72).round();
    // What stands in it keeps its size where the picture is tall and narrow.
    let unit = fh.min(fw * 0.42);
    let radius = unit * 0.19;
    // Never behind a title, which takes 0.7 of the width.
    let sun_x = (fw * view.across).max(fw * 0.72 + radius).round();
    let sun_y = (sea - radius * view.up).round();
    // Lower sun, darker sky: 1 high up, 0 when it is gone.
    let day = smooth(-1.6, 1.8, view.up);

    let sky = |x: f32, y: f32| {
        let (dx, dy) = ((x - sun_x) / fh, (y - sun_y) / fh);
        let low = (y / sea).clamp(0.0, 1.0);
        let far = smooth(0.2, 1.25, dx.abs());
        let base = 1.05 + (2.6 + 1.2 * day) * low.powf(1.25) * (1.0 - 0.74 * far);
        let glow = (1.2 + 1.3 * day) * (-(dx * dx * 0.8 + dy * dy * 2.4) / 0.24).exp();
        // Long thin clouds, dark against the light.
        let cloud =
            drift(x / (fh * 0.42) + 7.0, y / (fh * 0.035)) * 0.7 + drift(x / (fh * 0.11), y / (fh * 0.018)) * 0.3;
        let band = smooth(0.2, 0.55, low) * (1.0 - smooth(0.9, 1.0, low));
        let tone = base + glow - smooth(0.5, 0.72, cloud) * band * (0.5 + 0.22 * (base + glow));
        // The words stand at the left: there it stays dark enough for them. A soft lower of the two.
        let most = 2.95 + 6.0 * ((x / fw - 0.52) / 0.48).max(0.0).powi(2);
        -((-2.0 * tone).exp() + (-2.0 * most).exp()).ln() / 2.0
    };

    let mut paper = Paper { w, h, dots: vec![INKS[0]; w * h] };
    for row in 0..h {
        for column in 0..w {
            let (x, y) = (column as f32, row as f32);
            let (dx, dy) = (x - sun_x, y - sun_y);
            let tone = if y < sea {
                if dx * dx + dy * dy < radius * radius {
                    // The sun itself, paler above.
                    5.6 + 0.5 * day - 0.95 * dy / radius
                } else {
                    sky(x, y)
                }
            } else {
                let z = (y - sea) / (fh - sea);
                let wave = drift(x / (3.0 + 16.0 * z) + y * 3.7, y / (1.0 + 2.4 * z)) - 0.5;
                let sheen = sky(x, sea - (y - sea) * 1.6 - 1.0);
                let half = radius * (0.75 + 1.1 * z);
                let path = (1.0 - dx.abs() / half).max(0.0) * smooth(-1.4, 0.0, view.up);
                let broken = drift(x / (2.0 + 7.0 * z) + y * 9.1, y / (0.8 + 1.6 * z));
                let light = if broken < path * 1.15 { 2.6 + 1.6 * path } else { 0.0 };
                (sheen * 0.62 - 0.5 + wave * 1.3 + light) * (1.0 - smooth(0.25, 0.94, z))
            };
            let star = y < sea * 0.5 && dx.abs() > fh * 0.7 && chance(column as i32, row as i32) > 0.9965;
            paper.dots[row * w + column] = if star { INKS[5] } else { ink(tone.max(0.0), column, row) };
        }
    }

    far_shore(&mut paper, sea, sun_x, radius);
    if let Some(lit) = view.lamps {
        pier(&mut paper, sea, lit);
    }
    match view.shore {
        Shore::Palms => {
            palm(&mut paper, (fw - unit * 0.14, fh * 1.02), (fw - unit * 0.24, fh * 0.26), unit * 0.33, 3);
            palm(&mut paper, (fw - unit * 0.06, fh * 1.02), (fw + unit * 0.01, fh * 0.44), unit * 0.27, 8);
            palm(&mut paper, (fw - unit * 0.24, fh * 1.02), (fw - unit * 0.34, fh * 0.64), unit * 0.14, 5);
        }
        Shore::Poles => poles(&mut paper, sea),
        Shore::Cranes => cranes(&mut paper, sea, sun_x),
    }
    paper.dots
}

/// A low town and its trees across the water.
fn far_shore(paper: &mut Paper, sea: f32, sun_x: f32, radius: f32) {
    let (fw, fh) = (paper.w as f32, paper.h as f32);
    let mut x = -2.0;
    let mut n = 0;
    while x < fw {
        let wide = (fh * (0.018 + 0.05 * chance(n, 1))).round().max(2.0);
        // Nothing stands right before the sun.
        let off = ((x + wide / 2.0 - sun_x).abs() - radius * 1.25) / fh;
        if off > 0.0 {
            let tall = fh * (0.012 + 0.075 * chance(n, 2).powi(3) + 0.05 * smooth(0.0, 0.5, off) * chance(n, 3));
            let tall = tall.round().max(1.0);
            paper.bar(x, sea - tall, wide, tall, INKS[1]);
            for window in 0..(tall as i32 / 3) {
                if chance(n * 31 + window, 4) > 0.72 {
                    paper.put(
                        x + (wide * chance(n, window + 9)).floor(),
                        sea - tall + 2.0 + window as f32 * 3.0,
                        INKS[6],
                    );
                }
            }
        }
        x += wide + (2.0 * chance(n, 5)).floor();
        n += 1;
    }
}

/// A pier from the left, with a lamp for each step.
fn pier(paper: &mut Paper, sea: f32, lit: usize) {
    let (fw, fh) = (paper.w as f32, paper.h as f32);
    let deck = (sea + (fh - sea) * 0.36).round();
    let end = (fw * 0.5).round();
    let unit = (fh / 220.0).max(0.6);
    paper.bar(0.0, deck, end, (2.0 * unit).round().max(1.0), INKS[0]);
    let gap = end / (LAMPS as f32 * 2.0);
    for n in 0..LAMPS * 2 {
        let x = (gap * (n as f32 + 0.5)).round();
        paper.bar(x, deck, (2.0 * unit).round().max(1.0), (fh - deck) * 0.5, INKS[0]);
        if n % 2 == 0 {
            continue;
        }
        let top = deck - (12.0 * unit).round();
        paper.bar(x, top, 1.0, deck - top, INKS[0]);
        let on = n / 2 < lit;
        paper.bar(x - 1.0, top - 2.0, 3.0, 2.0, if on { TEAL } else { INKS[1] });
        if on {
            for (dx, dy) in [(-3, -1), (3, -1), (0, -4), (-2, 1), (2, 1), (-2, -3), (2, -3)] {
                paper.put(x + dx as f32, top - 1.0 + dy as f32, GLASS);
            }
            // Its light on the water.
            for row in 5..((fh - deck) * 0.5) as i32 {
                if chance(n as i32, row) > 0.35 {
                    let wide = 1.0 + (3.0 * chance(row, n as i32)).floor();
                    let color = if row % 3 == 0 { TEAL } else { GLASS };
                    paper.bar(x - (wide / 2.0).floor(), deck + row as f32, wide, 1.0, color);
                }
            }
        }
    }
}

fn palm(paper: &mut Paper, root: (f32, f32), crown: (f32, f32), reach: f32, seed: i32) {
    let bend = (root.0 + (crown.0 - root.0) * 0.9, root.1 + (crown.1 - root.1) * 0.45);
    let between = |a: f32, b: f32, c: f32, t: f32| a * (1.0 - t) * (1.0 - t) + 2.0 * b * t * (1.0 - t) + c * t * t;
    paper.stroke(
        (root.1 - crown.1) * 2.0,
        |t| reach * (0.075 - 0.04 * t),
        |t| (between(root.0, bend.0, crown.0, t), between(root.1, bend.1, crown.1, t)),
        INKS[0],
    );
    // Where each frond sets out, in half turns from the right, and how far it falls on its way.
    const FRONDS: [(f32, f32, f32); 9] = [
        (-0.04, 0.85, 0.62),
        (0.10, 1.05, 0.80),
        (0.25, 1.1, 0.80),
        (0.42, 0.95, 0.50),
        (0.60, 0.95, 0.50),
        (0.76, 1.1, 0.80),
        (0.91, 1.05, 0.80),
        (1.05, 0.85, 0.62),
        (1.16, 0.6, 0.50),
    ];
    for (n, (turn, long, fall)) in (0i32..).zip(FRONDS) {
        let turn = -std::f32::consts::PI * (turn + (chance(seed, n) - 0.5) * 0.05);
        let long = reach * long * (0.88 + 0.2 * chance(n, seed));
        let at = |t: f32| {
            let out = long * (t - 0.18 * t * t * t);
            (crown.0 + turn.cos() * out, crown.1 + turn.sin() * out + reach * fall * t.powf(2.2))
        };
        let steps = (long * 1.2).max(8.0);
        paper.stroke(steps * 2.0, |t| reach * 0.028 * (1.0 - t), at, INKS[0]);
        // The leaflets hang to both sides of the rib, with sky between them.
        for k in (1..steps as i32).step_by(2) {
            let t = k as f32 / steps;
            let ((x, y), (nx, ny)) = (at(t), at(t + 0.01));
            let size = (nx - x).hypot(ny - y).max(0.001);
            let (ax, ay) = ((nx - x) / size, (ny - y) / size);
            let leaf = reach * 0.17 * (t * 4.0).min(1.0) * (1.1 - t) * (0.8 + 0.4 * chance(k, seed + n));
            for side in [-1.0f32, 1.0] {
                let (lx, ly) = (ax * 0.8 - ay * side * 0.55, ay * 0.8 + ax * side * 0.55);
                paper.line((x, y), (x + lx * leaf, y + ly * leaf + leaf * 0.3), 1.0, INKS[0]);
            }
        }
    }
}

/// Power poles along a causeway, smaller and smaller towards the sun.
fn poles(paper: &mut Paper, sea: f32) {
    let (fw, fh) = (paper.w as f32, paper.h as f32);
    let tops: Vec<(f32, f32, f32)> = (0..7)
        .map(|n| {
            let near = 0.62f32.powi(n);
            (fw - fh * (0.95 - 0.9 * near), sea + fh * 0.22 * near, fh * 0.86 * near)
        })
        .collect();
    for &(x, foot, tall) in &tops {
        let thick = (tall * 0.022).max(1.0).round();
        paper.bar(x, foot - tall, thick, tall, INKS[0]);
        for (at, wide) in [(0.05, 0.2), (0.15, 0.14)] {
            paper.bar(x - tall * wide / 2.0, foot - tall * (1.0 - at), tall * wide, thick, INKS[0]);
        }
    }
    for pair in tops.windows(2) {
        for (at, side) in [(0.05, -0.09), (0.05, 0.09), (0.15, -0.06), (0.15, 0.06)] {
            let hook = |p: (f32, f32, f32)| (p.0 + p.2 * side, p.1 - p.2 * (1.0 - at));
            let (a, b) = (hook(pair[0]), hook(pair[1]));
            let sag = pair[0].2 * 0.07;
            let steps = (a.0 - b.0).abs().max((a.1 - b.1).abs()) * 1.5;
            let at = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t + sag * 4.0 * t * (1.0 - t));
            paper.stroke(steps.max(2.0), |_| 1.0, at, INKS[0]);
        }
    }
}

/// The old container port: three cranes and their quay.
fn cranes(paper: &mut Paper, sea: f32, sun_x: f32) {
    let fh = paper.h as f32;
    for (away, tall) in [(0.36f32, 0.46), (0.66, 0.36), (-0.52, 0.28)] {
        let (x, t) = (sun_x + fh * away, fh * tall);
        let turn = if away > 0.0 { -1.0 } else { 1.0 };
        let top = sea - t;
        let thick = (t * 0.03).max(1.0).round();
        for leg in [0.0, 0.3] {
            paper.line((x + t * leg, sea + 2.0), (x + t * leg + t * 0.02, top + t * 0.28), thick, INKS[0]);
        }
        paper.line((x, sea - t * 0.3), (x + t * 0.3, sea - t * 0.3), thick, INKS[0]);
        paper.line((x, sea - t * 0.3), (x + t * 0.3, top + t * 0.3), 1.0, INKS[0]);
        // The arm, the mast over it and the two ropes.
        let (root, tip) =
            ((x + t * (0.15 - 0.42 * turn), top + t * 0.28), (x + t * (0.15 + 0.85 * turn), top + t * 0.28));
        paper.line(root, tip, thick + 1.0, INKS[0]);
        let mast = (x + t * 0.15, top);
        paper.line((mast.0, top + t * 0.28), mast, thick, INKS[0]);
        paper.line(mast, (x + t * (0.15 + 0.7 * turn), top + t * 0.28), 1.0, INKS[0]);
        paper.line(mast, root, 1.0, INKS[0]);
        let hook = x + t * (0.15 + 0.55 * turn);
        paper.line((hook, top + t * 0.28), (hook, top + t * 0.62), 1.0, INKS[0]);
        paper.bar(hook - t * 0.07, top + t * 0.6, t * 0.14, t * 0.08, INKS[0]);
        paper.put(mast.0, top - 1.0, INKS[7]);
    }
    paper.bar(sun_x - fh * 0.62, sea, fh * 2.0, (fh * 0.02).max(2.0), INKS[0]);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How bright an ink is, as WCAG counts it.
    fn light(ink: Ink) -> f32 {
        let [r, g, b] = ink.map(|c| {
            let c = f32::from(c) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        });
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    /// The words stand at the left of the picture: the dots behind them, taken together, stay dark enough.
    #[test]
    fn words_on_the_picture_can_be_read() {
        const CREAM: Ink = [0xff, 0xf4, 0xd6];
        let contrast = |dark: f32| (light(CREAM) + 0.05) / (dark + 0.05);
        for (w, h) in [(310, 190), (480, 155), (480, 260), (480, 85), (960, 190)] {
            for up in [1.7, 0.9, 0.26, -1.2] {
                let dots = draw(w, h, &View { across: 0.74, up, lamps: None, shore: Shore::Palms });
                // Squares of 8 dots: from the size of a stroke on, an eye takes the mean of a print.
                for (part, least) in [(0.55, 4.5), (0.70, 3.0)] {
                    for top in (0..h * 7 / 10 - 8).step_by(8) {
                        for left in (0..(w as f32 * part) as usize - 8).step_by(8) {
                            let sum: f32 = (0..64).map(|n| light(dots[(top + n / 8) * w + left + n % 8])).sum();
                            let found = contrast(sum / 64.0);
                            assert!(found >= least, "{found} at {left}, {top} of {w}x{h}, {up}");
                        }
                    }
                }
            }
        }
    }
}
