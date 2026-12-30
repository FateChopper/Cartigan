//! Made-up screenshots of made-up games, painted by formulas. `demo:screen:3` is one of a game with
//! a wide screen, and `demo:both:3` one of a device with two screens.

use cartigan_core::game::Game;
use cartigan_ui::art::Image;
use cartigan_ui::gallery::{Shot, Stretch};

type Ink = [f32; 3];

const fn ink(hex: u32) -> Ink {
    [((hex >> 16) & 255) as f32, ((hex >> 8) & 255) as f32, (hex & 255) as f32]
}

fn mix(a: Ink, b: Ink, share: f32) -> Ink {
    let share = share.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * share)
}

fn smooth(from: f32, to: f32, at: f32) -> f32 {
    let t = ((at - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Not for secrets either.
fn chance(a: i32, b: i32, seed: u32) -> f32 {
    let mixed = (a.wrapping_mul(374_761_393) as u32)
        .wrapping_add(b.wrapping_mul(668_265_263) as u32)
        .wrapping_add(seed.wrapping_mul(1_274_126_177));
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_103_515_245);
    ((mixed ^ (mixed >> 16)) & 0xffff) as f32 / 65_535.0
}

/// How much of a round box covers a place. `soft` is the width of its edge.
fn plate(at: (f32, f32), middle: (f32, f32), half: (f32, f32), round: f32, soft: f32) -> f32 {
    let far = |a: f32, m: f32, h: f32| (a - m).abs() - h + round;
    let (x, y) = (far(at.0, middle.0, half.0), far(at.1, middle.1, half.1));
    let away = x.max(0.0).hypot(y.max(0.0)) + x.max(y).min(0.0) - round;
    1.0 - smooth(-soft, soft, away)
}

fn disc(at: (f32, f32), middle: (f32, f32), half: f32, soft: f32) -> f32 {
    1.0 - smooth(half - soft, half + soft, (at.0 - middle.0).hypot(at.1 - middle.1))
}

fn hills(x: f32, turn: f32, rough: f32) -> f32 {
    (x * 2.1 * rough + turn).sin() * 0.55
        + (x * 4.7 * rough + 1.7 * turn).sin() * 0.3
        + (x * 9.3 * rough + 2.9 * turn).sin() * 0.15
}

/// Hearts and points, as in many games.
fn hud(color: Ink, x: f32, y: f32, wide: f32, soft: f32) -> Ink {
    let mut color = color;
    for heart in 0..5 {
        let middle = (0.07 + 0.052 * heart as f32, 0.075);
        color = mix(color, ink(0x10202c), 0.6 * disc((x, y), middle, 0.025, soft));
        let full = if heart < 4 { ink(0xff5a6e) } else { ink(0x51606b) };
        color = mix(color, full, disc((x, y), middle, 0.018, soft));
    }
    let bar = (wide - 0.2, 0.075);
    color = mix(color, ink(0x10202c), 0.6 * plate((x, y), bar, (0.15, 0.026), 0.026, soft));
    color = mix(
        color,
        ink(0xffd65c),
        plate((x, y), (bar.0 - 0.045, bar.1), (0.094, 0.015), 0.015, soft),
    );
    color
}

/// A sunny coast with ledges, coins and somebody who jumps.
fn runner(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let turn = seed as f32 * 1.3;
    let late = seed % 4 == 1;
    let (high, low) = if late { (0x5a4fb0, 0xffc7a0) } else { (0x3fa9f0, 0xd5f2ff) };
    let mut color = mix(ink(high), ink(low), y / 0.7);
    // How far the player got.
    let (seen, x) = (x, x + 0.64 * (seed / 6) as f32);
    let start = x - seen;
    color = mix(color, ink(0xfffbe0), disc((seen, y), (wide - 0.36, 0.25), 0.075, 0.02));
    for cloud in 0..4 {
        let (cx, cy) = (start + 0.25 + 0.47 * cloud as f32, 0.2 + 0.09 * chance(cloud, 1, seed));
        for puff in 0..4 {
            let at = (cx + 0.05 * puff as f32, cy - 0.018 * (puff % 2) as f32);
            color = mix(color, ink(0xffffff), 0.85 * disc((x, y), at, 0.042, 0.012));
        }
    }
    for (far, high, shade) in [(0.6, 0.56, 0x79c7d8), (0.9, 0.64, 0x4fb196), (1.3, 0.73, 0x2f9470)]
    {
        let edge = high + 0.05 * hills(x, turn + far * 4.0, far);
        color = mix(color, ink(shade), smooth(-soft, soft, y - edge));
    }
    let ground = |x: f32| {
        let step = (x / 0.32).floor() as i32;
        0.86 - 0.06 * (chance(step, 3, seed) * 3.0).floor()
    };
    let solid = |top: f32, low: f32, color: &mut Ink| {
        if y > top && y < low {
            let (tx, ty) = ((x / 0.08).fract(), ((y - top) / 0.08).fract());
            let line = tx.min(1.0 - tx).min(ty.min(1.0 - ty));
            *color = mix(ink(0x8a5a38), ink(0xb07a4b), smooth(0.03, 0.12, line));
            if y < top + 0.022 {
                *color = ink(0x74d04c);
            } else if y < top + 0.034 {
                *color = ink(0x3f9a3a);
            }
        }
    };
    solid(ground(x), 1.0, &mut color);
    let first = (start / 0.5) as i32;
    for ledge in first..first + 5 {
        let left = 0.42 + 0.5 * ledge as f32;
        if (left..left + 0.24).contains(&x) {
            let top = 0.56 - 0.1 * chance(ledge, 9, seed);
            solid(top, top + 0.08, &mut color);
        }
        for coin in 0..3 {
            let at = (left + 0.04 + 0.08 * coin as f32, 0.47 - 0.1 * chance(ledge, 9, seed));
            color = mix(color, ink(0xd98a10), disc((x, y), at, 0.021, soft));
            color = mix(color, ink(0xffd94a), disc((x, y), at, 0.016, soft));
        }
    }
    let hero = (start + 0.36, ground(start + 0.36) - 0.06 - 0.14 * (seed % 2) as f32);
    color = mix(color, ink(0x20364a), disc((x, y), (hero.0, hero.1 - 0.05), 0.047, soft));
    color = mix(color, ink(0xffd9b3), disc((x, y), (hero.0 + 0.007, hero.1 - 0.043), 0.036, soft));
    color = mix(
        color,
        ink(0xe5484d),
        plate((x, y), (hero.0, hero.1 + 0.022), (0.031, 0.036), 0.018, soft),
    );
    color = mix(color, ink(0x20364a), disc((x, y), (hero.0 + 0.021, hero.1 - 0.047), 0.006, soft));
    hud(color, seen, y, wide, soft)
}

/// A road into the evening.
fn race(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let low = 0.52;
    let middle = wide / 2.0;
    let mut color = mix(ink(0x2b1e5c), ink(0xff9a5c), y / low);
    let sun = disc((x, y), (middle + 0.12, low - 0.06), 0.15, soft);
    let bands = if (y * 46.0).fract() < 0.22 && y > low - 0.12 { 0.35 } else { 1.0 };
    color = mix(color, ink(0xffe07a), sun * bands);
    let edge = low - 0.09 - 0.06 * hills(x, seed as f32, 1.4);
    color = mix(color, ink(0x43265f), smooth(-soft, soft, y - edge));
    if y > low {
        let far = 0.06 / (y - low + 0.012);
        let bend = 0.12 * (far * 0.9 + seed as f32).sin() * far.min(2.0);
        let across = (x - middle - bend) * far * 1.6;
        let stripe = ((far * 5.0) as i32) % 2 == 0;
        color = if stripe { ink(0x2f7d5b) } else { ink(0x2a6f55) };
        if across.abs() < 0.12 {
            color = if stripe { ink(0xf4f4f4) } else { ink(0xe5484d) };
        }
        if across.abs() < 0.108 {
            color = if stripe { ink(0x555a6e) } else { ink(0x50556a) };
            if across.abs() < 0.0025 && stripe {
                color = ink(0xf4f4f4);
            }
        }
        color = mix(color, ink(0xff9a5c), 0.35 * (1.0 - smooth(0.0, 0.2, y - low)));
    }
    for (cx, cy, size, shade) in
        [(0.17 - 0.08 * (seed % 5) as f32, 0.63, 0.4, 0x3aa0ff), (0.03, 0.83, 1.0, 0xe5304d)]
    {
        let at = (middle + cx, cy);
        let body = |dx: f32, dy: f32, w: f32, h: f32, r: f32| {
            let middle = (at.0 + dx * size, at.1 + dy * size);
            plate((x, y), middle, (w * size, h * size), r * size, soft)
        };
        color = mix(color, ink(0x101018), 0.6 * body(0.0, 0.085, 0.17, 0.018, 0.018));
        color = mix(color, ink(0x14141c), body(-0.115, 0.055, 0.03, 0.04, 0.012));
        color = mix(color, ink(0x14141c), body(0.115, 0.055, 0.03, 0.04, 0.012));
        color = mix(color, ink(shade), body(0.0, 0.02, 0.155, 0.045, 0.028));
        color =
            mix(color, mix(ink(shade), ink(0xffffff), 0.25), body(0.0, -0.045, 0.1, 0.04, 0.03));
        color = mix(color, ink(0x1b2740), body(0.0, -0.04, 0.083, 0.026, 0.018));
        color = mix(color, ink(0xffc04a), body(-0.12, 0.016, 0.021, 0.011, 0.008));
        color = mix(color, ink(0xffc04a), body(0.12, 0.016, 0.021, 0.011, 0.008));
    }
    let plate_at = (wide - 0.2, 0.09);
    color = mix(color, ink(0x0d1020), 0.62 * plate((x, y), plate_at, (0.15, 0.045), 0.02, soft));
    for bar in 0..12 {
        let at = (wide - 0.325 + 0.0225 * bar as f32, 0.09);
        let high = 0.01 + 0.0018 * bar as f32;
        let shade = if bar < 9 { ink(0x5ce0c8) } else { ink(0x3a4260) };
        color = mix(color, shade, plate((x, y), at, (0.007, high), 0.003, soft));
    }
    color
}

/// Ships before a planet.
fn space(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let cloud = 0.5 + 0.5 * hills(x + 0.7 * hills(y, 2.0, 1.1), seed as f32, 0.9);
    let mut color = mix(ink(0x090d26), ink(0x4a2378), 0.75 * cloud * (1.0 - y));
    color = mix(color, ink(0x14506e), 0.5 * (1.0 - cloud) * y);
    let cell = ((x * 26.0).floor() as i32, (y * 26.0).floor() as i32);
    if chance(cell.0, cell.1, seed) > 0.8 {
        let at =
            |c: i32, n: i32| (c as f32 + 0.2 + 0.6 * chance(cell.0 + n, cell.1, seed + 5)) / 26.0;
        let star = disc((x, y), (at(cell.0, 0), at(cell.1, 7)), 0.0014, 0.0022);
        color = mix(color, ink(0xffffff), star);
    }
    let (px, py, size) =
        (wide - 0.42 - 0.13 * (seed % 5) as f32, 0.42, 0.22 + 0.03 * (seed % 4) as f32);
    let far = (x - px).hypot(y - py) / size;
    if far < 1.02 {
        let band = 0.5 + 0.5 * ((y - 0.25 * x) * 26.0 + 2.0 * hills(x, 1.0, 2.0)).sin();
        let light = smooth(1.35, 0.2, (x - px + 0.12).hypot(y - py + 0.14) / size);
        let ground = if seed % 4 < 2 {
            mix(ink(0xe08b52), ink(0xf6d6a2), band)
        } else {
            mix(ink(0x3b8fc4), ink(0xa8ecf0), band)
        };
        let ground = mix(ink(0x2b1030), ground, light);
        color = mix(color, ground, 1.0 - smooth(0.99, 1.01, far));
    }
    let own_y = 0.42 + 0.12 * (seed % 3) as f32;
    for ship in 0..4 {
        let own = ship == 0;
        let at =
            if own { (0.42, 0.66) } else { (0.75 + 0.2 * ship as f32, 0.2 + 0.19 * ship as f32) };
        let (size, shade) = if own { (1.0, 0xdfe8f2) } else { (0.62, 0xff7a59) };
        let way = if own { 1.0 } else { -1.0 };
        let (dx, dy) = ((x - at.0) * way / size, (y - at.1) / size);
        let flame = smooth(0.0, 0.07, dx + 0.16) * (1.0 - smooth(0.008, 0.02, dy.abs()));
        if dx < -0.07 {
            color = mix(color, ink(0x6ff0ff), 0.9 * flame);
        }
        let hull = plate((dx, dy), (0.0, 0.0), (0.09, 0.024), 0.024, soft / size);
        let wing = if (-0.07..0.03).contains(&dx) && dy.abs() < 0.075 * (0.03 - dx) / 0.1 {
            1.0
        } else {
            0.0
        };
        color = mix(color, mix(ink(shade), ink(0x26324a), 0.35), wing);
        color = mix(color, ink(shade), hull);
        color = mix(color, ink(0x2fb8ff), disc((dx, dy), (0.035, -0.006), 0.014, soft / size));
        if own {
            for shot in 0..3 {
                let at = (0.62 + 0.13 * shot as f32, own_y);
                color = mix(color, ink(0x9dffb0), plate((x, y), at, (0.028, 0.005), 0.005, soft));
            }
        }
    }
    hud(color, x, y, wide, soft)
}

/// A board of round stones.
fn puzzle(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    const STONES: [u32; 5] = [0xff5f7e, 0x3fb3ff, 0xffc83d, 0x57d28a, 0xa67cff];
    let ray = ((x - wide / 2.0).atan2(y - 0.5) * 9.0).sin();
    let mut color = mix(ink(0x3b2a7a), ink(0x5a3fae), 0.5 + 0.5 * ray.signum());
    let board = (wide / 2.0, 0.5);
    color =
        mix(color, ink(0x140c33), 0.5 * plate((x, y), (board.0, 0.515), (0.45, 0.45), 0.05, 0.03));
    color = mix(color, ink(0xf2ecff), plate((x, y), board, (0.445, 0.445), 0.045, soft));
    color = mix(color, ink(0x2a1d5e), plate((x, y), board, (0.43, 0.43), 0.034, soft));
    let (bx, by) = ((x - board.0 + 0.42) / 0.105, (y - 0.08) / 0.105);
    if (0.0..8.0).contains(&bx) && (0.0..8.0).contains(&by) {
        let (column, row) = (bx.floor(), by.floor());
        let at = (bx - column, by - row);
        let shade = (column + row) as i32 % 2;
        color = mix(color, ink(0x4a3a8c), if shade == 0 { 0.5 } else { 0.25 });
        let stone = ink(STONES[(chance(column as i32, row as i32, seed) * 4.999) as usize]);
        let edge = soft / 0.105;
        color = mix(color, mix(stone, ink(0x000000), 0.35), disc(at, (0.5, 0.53), 0.42, edge));
        color = mix(color, stone, disc(at, (0.5, 0.49), 0.4, edge));
        color = mix(color, ink(0xffffff), 0.55 * disc(at, (0.38, 0.33), 0.11, 0.06));
    }
    for (side, count) in [(0.17, 4), (wide - 0.17, 3)] {
        for line in 0..count {
            let at = (side, 0.24 + 0.15 * line as f32);
            color = mix(color, ink(0xf2ecff), 0.92 * plate((x, y), at, (0.12, 0.05), 0.03, soft));
            let stone = ink(STONES[(line + count) as usize % 5]);
            color = mix(color, stone, disc((x, y), (at.0 - 0.075, at.1), 0.026, soft));
            let bar = (at.0 + 0.03, at.1);
            color = mix(color, ink(0x8d7fc4), plate((x, y), bar, (0.055, 0.008), 0.008, soft));
        }
    }
    color
}

/// Halls under the ground, with torches.
fn cellar(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    const SIDE: f32 = 0.1;
    let (column, row) = ((x / SIDE).floor() as i32, (y / SIDE).floor() as i32);
    let (tx, ty) = ((x / SIDE).fract(), (y / SIDE).fract());
    let last = (wide / SIDE) as i32;
    let wall = |column: i32, row: i32| {
        row <= 1
            || row >= 9
            || column <= 0
            || column >= last
            || (column % 6 == 4 && !(4..=5).contains(&row))
    };
    let line = tx.min(1.0 - tx).min(ty.min(1.0 - ty));
    let mut color = if wall(column, row) {
        let brick = if !wall(column, row + 1) { ink(0x6b7390) } else { ink(0x343a55) };
        let shift = if (ty * 3.0) as i32 % 2 == 0 { 0.0 } else { 0.5 };
        let (bx, by) = ((tx * 2.0 + shift).fract(), (ty * 3.0).fract());
        mix(
            mix(brick, ink(0x000000), 0.4),
            brick,
            smooth(0.02, 0.12, bx.min(1.0 - bx).min(by.min(1.0 - by))),
        )
    } else {
        let much = 0.12 * chance(column, row, seed);
        mix(
            mix(ink(0x51496a), ink(0x000000), 0.35),
            ink(0x5d5478).map(|c| c * (1.0 + much)),
            smooth(0.01, 0.06, line),
        )
    };
    let mut light = 0.0f32;
    for torch in 0..4 {
        let at = (0.35 + 0.42 * torch as f32, 0.215);
        light += (-(((x - at.0) * 3.1).powi(2) + ((y - at.1 - 0.12) * 3.1).powi(2))).exp();
        color = mix(color, ink(0xff9a2e), disc((x, y), at, 0.02, 0.012));
        color = mix(color, ink(0xfff2b0), disc((x, y), (at.0, at.1 + 0.006), 0.009, 0.006));
    }
    let hero = (0.62 + 0.11 * (seed % 3) as f32, 0.55 + 0.1 * (seed % 4) as f32);
    light += 0.7 * (-(((x - hero.0) * 4.0).powi(2) + ((y - hero.1) * 4.0).powi(2))).exp();
    for (at, cloak, face) in [
        (hero, 0x2fa36b, 0xffd9b3),
        ((1.18, 0.5), 0x9a3fd0, 0xb8ff9a),
        ((1.36, 0.72), 0x9a3fd0, 0xb8ff9a),
    ] {
        color = mix(
            color,
            ink(0x101020),
            0.5 * disc((x, (y - at.1 - 0.045) * 2.2 + at.1), at, 0.036, 0.01),
        );
        color =
            mix(color, ink(cloak), plate((x, y), (at.0, at.1 + 0.008), (0.03, 0.036), 0.024, soft));
        color = mix(color, ink(face), disc((x, y), (at.0, at.1 - 0.024), 0.027, soft));
        color =
            mix(color, ink(cloak), plate((x, y), (at.0, at.1 - 0.046), (0.032, 0.012), 0.01, soft));
    }
    let lit =
        mix(color.map(|c| c * 0.3), [color[0] * 1.12, color[1] * 1.0, color[2] * 0.86], light);
    hud(lit, x, y, wide, soft)
}

/// Fish and light under the sea.
fn deep(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let mut color = mix(ink(0x39c3e6), ink(0x06305e), y);
    let ray = 0.5 + 0.5 * ((x + 0.45 * y) * 11.0 + seed as f32).sin();
    color = mix(color, ink(0xc9fbff), 0.24 * ray * ray * (1.0 - y));
    for (high, shade) in [(0.74, 0x0f4f7e), (0.84, 0x0b3a62)] {
        let edge = high + 0.06 * hills(x, seed as f32 + high * 9.0, 1.5);
        color = mix(color, ink(shade), smooth(-soft, soft, y - edge));
    }
    for weed in 0..12 {
        let root = 0.05 + 0.16 * weed as f32;
        let high = 0.16 + 0.13 * chance(weed, 2, seed);
        if y > 1.0 - high {
            let sway = root + 0.018 * ((y * 22.0) + weed as f32).sin();
            let wide = 0.011 * smooth(1.0 - high, 1.0, y).sqrt();
            let shade = if weed % 3 == 0 { ink(0xff7b8f) } else { ink(0x35c98d) };
            color = mix(color, shade, 1.0 - smooth(wide, wide + soft, (x - sway).abs()));
        }
    }
    for fish in 0..7 {
        let at = (0.2 + 0.23 * fish as f32, 0.2 + 0.46 * chance(fish, 4, seed));
        let size = 0.5 + 0.6 * chance(fish, 5, seed);
        let (dx, dy) = ((x - at.0) / size, (y - at.1) / size);
        let shade = ink([0xffb347, 0xff6f61, 0xfff176][fish as usize % 3]);
        if (-0.095..-0.045).contains(&dx) && dy.abs() < 0.6 * (-0.045 - dx) + 0.004 {
            color = mix(shade, ink(0x000000), 0.15);
        }
        let body = 1.0 - smooth(0.96, 1.04, (dx / 0.062).hypot(dy / 0.034));
        let stripe = if (dx * 48.0).sin() > 0.55 { 0.35 } else { 0.0 };
        color = mix(color, mix(shade, ink(0xffffff), stripe), body);
        color = mix(color, ink(0x12202c), disc((dx, dy), (0.036, -0.006), 0.006, soft));
    }
    for bubble in 0..9 {
        let at = (wide * chance(bubble, 6, seed), chance(bubble, 7, seed));
        let far = (x - at.0).hypot(y - at.1);
        color = mix(color, ink(0xe8fdff), 0.7 * (1.0 - smooth(0.0015, 0.004, (far - 0.013).abs())));
    }
    hud(color, x, y, wide, soft)
}

/// A map for a lower screen.
fn map(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let land = hills(x * 1.4, seed as f32, 1.2) + hills(y * 1.7 + 0.3 * x, 2.0 * seed as f32, 1.3);
    let mut color =
        mix(ink(0x9ad7ea), ink(0xb9e6f2), 0.5 + 0.5 * (y * 60.0 + 3.0 * (x * 9.0).sin()).sin());
    color = mix(color, ink(0xf4e3b2), smooth(-0.16, -0.1, land));
    color = mix(color, ink(0x9fd07f), smooth(-0.02, 0.03, land));
    color = mix(color, ink(0x74b26a), smooth(0.42, 0.46, land));
    let way = 0.5 + 0.16 * (x * 4.3 + seed as f32).sin();
    let dash = if (x * 24.0).fract() < 0.6 { 1.0 } else { 0.0 };
    color = mix(color, ink(0xd9534f), dash * (1.0 - smooth(0.006, 0.006 + soft, (y - way).abs())));
    for town in 0..4 {
        let cx = 0.16 + 0.27 * town as f32;
        let at = (cx, 0.5 + 0.16 * (cx * 4.3 + seed as f32).sin());
        color = mix(color, ink(0xffffff), disc((x, y), at, 0.034, soft));
        let shade = if town == 1 { ink(0x00a7c4) } else { ink(0x5b4a3a) };
        color = mix(color, shade, disc((x, y), at, 0.024, soft));
    }
    let frame = plate((x, y), (wide / 2.0, 0.5), (wide / 2.0 - 0.02, 0.48), 0.03, soft);
    mix(ink(0x5b4a3a), color, frame)
}

/// What somebody carries, for a lower screen.
fn bag(x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let mut color = mix(ink(0x25314a), ink(0x1a2338), y);
    let (columns, side) = (5.0, (wide - 0.12) / 5.0);
    let (bx, by) = ((x - 0.06) / side, (y - 0.2) / side);
    color = mix(
        color,
        ink(0xe9f1ff),
        plate((x, y), (wide / 2.0, 0.1), (wide / 2.0 - 0.06, 0.05), 0.025, soft),
    );
    color = mix(color, ink(0x2b3a5c), plate((x, y), (0.3, 0.1), (0.19, 0.012), 0.012, soft));
    if (0.0..columns).contains(&bx) && (0.0..3.4).contains(&by) {
        let (column, row) = (bx.floor() as i32, by.floor() as i32);
        let at = (bx.fract(), by.fract());
        let edge = soft / side;
        let own = column == 1 && row == 1;
        let ground = if own { ink(0xffd65c) } else { ink(0x3d4d74) };
        color = mix(color, ground, plate(at, (0.5, 0.5), (0.45, 0.45), 0.14, edge));
        color = mix(color, ink(0x2f3c5e), plate(at, (0.5, 0.5), (0.4, 0.4), 0.11, edge));
        let what = chance(column, row, seed + 3);
        let shade = ink([0xff6b6b, 0x6bd5ff, 0x9be15d, 0xffb84d, 0xc79bff][(what * 4.99) as usize]);
        let thing = if what > 0.5 {
            disc(at, (0.5, 0.54), 0.22, edge).max(plate(at, (0.5, 0.3), (0.07, 0.1), 0.03, edge))
        } else {
            plate(at, (0.5, 0.5), (0.2, 0.2), 0.07, edge)
        };
        color = mix(color, shade, thing);
        color = mix(color, ink(0xffffff), 0.5 * disc(at, (0.43, 0.46), 0.05, 0.05));
    }
    color
}

/// The color of a game at a place. Heights go from 0 to 1, and widths up to `wide`.
fn scene(kind: usize, x: f32, y: f32, wide: f32, seed: u32, soft: f32) -> Ink {
    let paint = [runner, space, race, cellar, puzzle, deep][kind % 6];
    paint(x, y, wide, seed, soft)
}

/// One of the pictures as large as it is asked for.
pub fn paint(uri: &str, max: (u32, u32)) -> Option<Image> {
    let seed: u32 = uri.rsplit(':').next()?.parse().ok()?;
    let both = uri.contains("both");
    let full = if both { (1920.0, 2160.0) } else { (1920.0, 1080.0) };
    let scale = (max.0 as f32 / full.0).min(max.1 as f32 / full.1).min(1.0);
    let (w, h) = ((full.0 * scale) as usize, (full.1 * scale) as usize);
    let unit = 1080.0 * scale;
    let soft = 0.8 / unit;
    let mut pixels = Vec::with_capacity(w * h * 4);
    for row in 0..h {
        let y = (row as f32 + 0.5) / unit;
        for column in 0..w {
            let x = (column as f32 + 0.5) / unit;
            let color = if y < 1.0 {
                scene(seed as usize, x, y, 1920.0 / 1080.0, seed, soft)
            } else {
                // The lower screen is narrower and in the middle.
                let (x, y, wide) = (x - 340.0 / 1080.0, y - 1.0, 1240.0 / 1080.0);
                match (0.0..wide).contains(&x) {
                    false => [0.0; 3],
                    true if seed % 2 == 0 => map(x, y, wide, seed, soft),
                    true => bag(x, y, wide, seed, soft),
                }
            };
            pixels.extend(color.map(|c| c.clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }
    Image::new(w as u32, h as u32, pixels)
}

/// Pictures of the last weeks from a device with one or two screens, some by RetroArch and some by the device, and when the games ran.
pub fn shots(games: &[Game], today: i64, alone: bool) -> (Vec<Shot>, Vec<Stretch>) {
    // Which game, how many days ago, the minute of the day, and whether both screens are on it.
    const TAKEN: [(usize, i64, i64, bool); 23] = [
        (0, 0, 893, true),
        (1, 0, 878, true),
        (0, 0, 861, false),
        (2, 0, 640, false),
        (1, 1, 1312, true),
        (3, 1, 1290, false),
        (2, 1, 1241, false),
        (4, 2, 1105, true),
        (5, 2, 1090, false),
        (0, 3, 1230, true),
        (0, 3, 1211, false),
        (3, 4, 990, true),
        (1, 5, 1340, false),
        (1, 5, 1333, true),
        (5, 6, 700, true),
        (2, 8, 1180, true),
        (4, 8, 1166, false),
        (3, 11, 1020, false),
        (0, 12, 1201, false),
        (5, 15, 1111, false),
        (2, 19, 1222, false),
        (1, 24, 1010, false),
        (4, 27, 960, true),
    ];
    let stem = |game: &Game| game.path.trim_end_matches(".rom").to_owned();
    let mut stretches = Vec::new();
    let mut shots = Vec::new();
    for (place, (kind, back, minute, both)) in TAKEN.into_iter().enumerate() {
        let at = (today - back) * 1440 + minute;
        let both = both && !alone;
        let Some(game) = games.get(kind % games.len().max(1)) else { break };
        // Two of them came from somewhere that nobody can tell.
        let known = place != 8 && place != 16;
        let seed = place * 6 + kind;
        let (path, name) = if both || !known || place % 3 == 0 {
            if known {
                stretches.push(Stretch { id: game.id.clone(), from: at - 9, to: at + 4 });
            }
            ("Pictures/Screenshots/".to_owned(), format!("Screenshot_{place:02}.png"))
        } else {
            ("RetroArch/screenshots/".into(), format!("{}-{:06}.png", stem(game), place))
        };
        let name = if both || !known || place % 3 == 0 { name } else { dated(&stem(game), at) };
        shots.push(Shot {
            uri: format!("demo:{}:{seed}", if both { "both" } else { "screen" }),
            path,
            name,
            at,
            width: 1920,
            height: if both { 2160 } else { 1080 },
        });
    }
    (shots, stretches)
}

/// The way RetroArch names a picture. The made-up ones are all from the days before Christmas 2026.
fn dated(stem: &str, at: i64) -> String {
    let (day, minute) = (at.div_euclid(1440), at.rem_euclid(1440));
    // December 1, 2026, and the days of November before it.
    let (month, date) = match day - 20_788 {
        date @ 0.. => (12, date + 1),
        date => (11, date + 31),
    };
    format!("{stem}-26{month:02}{date:02}-{:02}{:02}07.png", minute / 60, minute % 60)
}
