//! The parts of a character that were sculpted before: hair, clothes, hands and shoes. Each is a
//! mesh in a small file, once for a large character and once for a small one.

use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};
use std::sync::{Arc, Mutex};

use super::{HAIRS_COUNT as HAIRS, V3};
use crate::tween::mix;

/// A point of a part: how open it lies, which color it takes, which way a strand runs there, and the
/// two bones that it follows.
#[derive(Debug, Clone, Copy)]
pub(super) struct Dot {
    pub at: V3,
    pub normal: V3,
    pub open: f32,
    pub slot: usize,
    pub way: V3,
    pub bones: [usize; 2],
    /// How much it follows the second one.
    pub share: f32,
}

#[derive(Debug, Default)]
pub(super) struct Sculpt {
    pub dots: Vec<Dot>,
    pub triangles: Vec<u32>,
    pub shade: Shade,
}

/// How much light gets past the hair to the head below it.
#[derive(Debug, Default)]
pub(super) struct Shade {
    size: (usize, usize),
    light: Vec<u8>,
}

impl Shade {
    /// Around from the nose, and down from the top, in radians.
    pub fn at(&self, around: f32, down: f32) -> f32 {
        let (wide, high) = self.size;
        if wide * high == 0 {
            return 1.0;
        }
        let x = ((around / TAU + 0.5) * wide as f32).rem_euclid(wide as f32);
        let y = (down / PI * (high - 1) as f32).clamp(0.0, (high - 1) as f32);
        let (i, j) = (x as usize, y as usize);
        let at =
            |i: usize, j: usize| f32::from(self.light[j.min(high - 1) * wide + i % wide]) / 255.0;
        let (s, t) = (x - i as f32, y - j as f32);
        mix(mix(at(i, j), at(i + 1, j), s), mix(at(i, j + 1), at(i + 1, j + 1), s), t)
    }
}

/// A direction from two bytes.
fn direction(x: u8, y: u8) -> V3 {
    let [x, y] = [x, y].map(|v| f32::from(v as i8) / 127.0);
    let z = 1.0 - x.abs() - y.abs();
    let fold = |a: f32, b: f32| if z < 0.0 { (1.0 - b.abs()).copysign(a) } else { a };
    super::unit([fold(x, y), fold(y, x), z])
}

/// Reads one level of detail. Every number stands in a file as it says how far it is from the one
/// before, with bytes of one kind beside each other, because that takes the least room.
fn read(file: &[u8], large: bool) -> Option<Sculpt> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(file)).read_info().ok()?;
    let mut bytes = vec![0; reader.output_buffer_size()?];
    let size = reader.next_frame(&mut bytes).ok()?.buffer_size();
    bytes.truncate(size);
    let number =
        |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize);
    const DOT: usize = 14;
    let mut start = 4;
    if !large {
        start += 8 + DOT * number(start)? + 2 * number(start + 4)?;
    }
    let mut last = 4;
    for _ in 0..number(0)? {
        last += 8 + DOT * number(last)? + 2 * number(last + 4)?;
    }
    let shade = || {
        let size = (number(last)?, number(last + 4)?);
        let light = bytes.get(last + 8..last + 8 + size.0 * size.1)?.to_vec();
        Some(Shade { size, light })
    };
    let shade = shade();
    let (count, corners) = (number(start)?, number(start + 4)?);
    let dots = bytes.get(start + 8..start + 8 + DOT * count)?;
    let rest = bytes.get(start + 8 + DOT * count..start + 8 + DOT * count + 2 * corners)?;
    let of = |kind: usize, index: usize| dots[kind * count + index];
    let mut place = [0i16; 3];
    let dots = (0..count).map(|i| {
        for (axis, sum) in place.iter_mut().enumerate() {
            let step = i16::from_le_bytes([of(2 * axis, i), of(2 * axis + 1, i)]);
            *sum = sum.wrapping_add(step);
        }
        Dot {
            at: place.map(|v| f32::from(v) / 1024.0),
            normal: direction(of(6, i), of(7, i)),
            open: f32::from(of(8, i)) / 255.0,
            slot: usize::from(of(9, i)),
            way: direction(of(10, i), of(11, i)),
            bones: [usize::from(of(12, i) >> 4), usize::from(of(12, i) & 15)],
            share: f32::from(of(13, i)) / 255.0,
        }
    });
    let dots = dots.collect();
    let mut next = 0;
    let triangles = (0..corners).map(|i| {
        let back = u32::from(u16::from_le_bytes([rest[i], rest[corners + i]]));
        let index = (next as u32).saturating_sub(back);
        next = next.max(index as usize + 1);
        index
    });
    let triangles: Vec<u32> = triangles.collect();
    triangles.iter().all(|t| (*t as usize) < count).then_some(Sculpt {
        dots,
        triangles,
        shade: shade.unwrap_or_default(),
    })
}

/// The small parts that were read, by their file. A page full of small characters needs most of them
/// again and again, and all of them together are only a few megabytes.
static SMALL: Mutex<BTreeMap<usize, Arc<Sculpt>>> = Mutex::new(BTreeMap::new());

/// A sculpted part. One that can't be read is not there, and the others still are.
pub(super) fn part(file: &'static [u8], large: bool) -> Arc<Sculpt> {
    let new = || Arc::new(read(file, large).unwrap_or_default());
    if large || file.is_empty() {
        return new();
    }
    let kept = SMALL.lock().ok().and_then(|kept| kept.get(&file.as_ptr().addr()).cloned());
    kept.unwrap_or_else(|| {
        let part = new();
        if let Ok(mut kept) = SMALL.lock() {
            kept.insert(file.as_ptr().addr(), part.clone());
        }
        part
    })
}

macro_rules! sculpted {
    ($name:literal) => {
        include_bytes!(concat!("../../avatar/", $name, ".png"))
    };
}
pub(super) const HAND: &[u8] = sculpted!("hand");
pub(super) const EAR: &[u8] = sculpted!("ear");
/// Shoes, in the order of the choices. One is no shoe.
pub(super) const SHOES: [&[u8]; 10] = [
    sculpted!("shoe-sneaker"),
    sculpted!("shoe-boots"),
    sculpted!("shoe-sandals"),
    sculpted!("shoe-smart"),
    sculpted!("shoe-slippers"),
    sculpted!("shoe-rain"),
    sculpted!("shoe-high"),
    sculpted!("shoe-flats"),
    sculpted!("shoe-skates"),
    sculpted!("shoe-bare"),
];
/// What is worn above the trousers, in the order of the choices.
pub(super) const TOPS: [&[u8]; 20] = [
    sculpted!("top-sweater"),
    sculpted!("top-tee"),
    sculpted!("top-stripes"),
    sculpted!("top-hoodie"),
    sculpted!("top-jacket"),
    sculpted!("top-smart"),
    sculpted!("top-dungarees"),
    sculpted!("top-dress"),
    sculpted!("top-polo"),
    sculpted!("top-jersey"),
    sculpted!("top-vest"),
    sculpted!("top-suit"),
    sculpted!("top-kimono"),
    sculpted!("top-coat"),
    sculpted!("top-space"),
    sculpted!("top-hero"),
    sculpted!("top-apron"),
    sculpted!("top-track"),
    sculpted!("top-gown"),
    sculpted!("top-dots"),
];
/// Ways to wear trousers, in the order of the choices.
pub(super) const LEGS: [&[u8]; 6] = [
    sculpted!("legs-plain"),
    sculpted!("legs-shorts"),
    sculpted!("legs-skirt"),
    sculpted!("legs-wide"),
    sculpted!("legs-joggers"),
    sculpted!("legs-rolled"),
];

/// The hairstyles, in the order of the choices, and where hair that hangs free is tied. One is bald.
pub(super) const HAIR: [(&[u8], Option<V3>); HAIRS] = [
    (sculpted!("hair-short"), None),
    (sculpted!("hair-straight"), None),
    (sculpted!("hair-swept"), None),
    (sculpted!("hair-spikes"), None),
    (sculpted!("hair-bowl"), None),
    (sculpted!("hair-wavy"), None),
    (sculpted!("hair-bob"), None),
    (sculpted!("hair-long"), None),
    (sculpted!("hair-long_fringe"), None),
    (sculpted!("hair-ponytail"), Some([0.0, 0.62, -1.1])),
    (sculpted!("hair-pigtails"), Some([0.0, 0.2, -0.13])),
    (sculpted!("hair-two_buns"), None),
    (sculpted!("hair-one_bun"), None),
    (sculpted!("hair-afro"), None),
    (sculpted!("hair-curly"), None),
    (sculpted!("hair-long_curls"), None),
    (sculpted!("hair-mohawk"), None),
    (sculpted!("hair-back"), None),
    (sculpted!("hair-buzz"), None),
    (&[], None),
    (sculpted!("hair-braids"), Some([0.0, -0.28, 0.02])),
    (sculpted!("hair-quiff"), None),
    (sculpted!("hair-long_waves"), None),
    (sculpted!("hair-over"), None),
    (sculpted!("hair-pixie"), None),
    (sculpted!("hair-undercut"), None),
    (sculpted!("hair-curtains"), None),
    (sculpted!("hair-mullet"), None),
    (sculpted!("hair-high_ponytail"), Some([0.0, 1.0, -0.62])),
    (sculpted!("hair-side_tail"), Some([-0.95, -0.45, 0.02])),
    (sculpted!("hair-low_bun"), None),
    (sculpted!("hair-top_knot"), None),
    (sculpted!("hair-crown_braid"), None),
    (sculpted!("hair-locs"), None),
    (sculpted!("hair-cornrows"), None),
    (sculpted!("hair-flat_top"), None),
    (sculpted!("hair-long_side"), None),
    (sculpted!("hair-princess"), None),
    (sculpted!("hair-half_up"), None),
    (sculpted!("hair-ringlets"), Some([0.0, 0.1, -0.14])),
    (sculpted!("hair-wavy_bob"), None),
    (sculpted!("hair-sides_only"), None),
    (sculpted!("hair-wild"), None),
    (sculpted!("hair-puffs"), None),
];

/// The hair that covers the ears.
pub(super) const OVER_EARS: [u8; 11] = [6, 7, 8, 15, 20, 22, 33, 36, 37, 38, 40];

/// Beards, in the order of the choices. The first one is none, and the other one
/// without a mesh is painted on.
pub(super) const BEARDS: [&[u8]; 14] = [
    &[],
    sculpted!("beard-moustache"),
    sculpted!("beard-curled"),
    sculpted!("beard-goatee"),
    sculpted!("beard-full"),
    sculpted!("beard-short"),
    sculpted!("beard-long"),
    &[],
    sculpted!("beard-walrus"),
    sculpted!("beard-pencil"),
    sculpted!("beard-strap"),
    sculpted!("beard-chops"),
    sculpted!("beard-dyke"),
    sculpted!("beard-braided"),
];

/// What is on the head, in the order of the choices. The first one is nothing.
pub(super) const HATS: [&[u8]; 25] = [
    &[],
    sculpted!("hat-cap"),
    sculpted!("hat-cap-back"),
    sculpted!("hat-beanie"),
    sculpted!("hat-headphones"),
    sculpted!("hat-crown"),
    sculpted!("hat-cat"),
    sculpted!("hat-bow"),
    sculpted!("hat-band"),
    sculpted!("hat-top"),
    sculpted!("hat-party"),
    sculpted!("hat-flower"),
    sculpted!("hat-wizard"),
    sculpted!("hat-straw"),
    sculpted!("hat-bucket"),
    sculpted!("hat-beret"),
    sculpted!("hat-bunny"),
    sculpted!("hat-cowboy"),
    sculpted!("hat-helmet"),
    sculpted!("hat-flowers"),
    sculpted!("hat-chef"),
    sculpted!("hat-muffs"),
    sculpted!("hat-horns"),
    sculpted!("hat-bandana"),
    sculpted!("hat-nightcap"),
];
